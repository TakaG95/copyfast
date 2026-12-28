//! Motore di copia/spostamento: scansione, copia parallela, verifica hash, ripresa, annullamento.

use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

/// FILE_FLAG_SEQUENTIAL_SCAN: suggerisce a Windows di leggere in modo sequenziale
/// (sfrutta meglio la cache e fa prefetch).
#[cfg(windows)]
const FILE_FLAG_SEQUENTIAL_SCAN: u32 = 0x0800_0000;

/// Tentativi massimi per la rinomina finale quando il file è occupato.
const RENAME_RETRY_ATTEMPTS: u32 = 40;
/// Tentativi massimi per rimuovere un file temporaneo occupato.
const REMOVE_RETRY_ATTEMPTS: u32 = 20;

fn retry_delay_ms(attempt: u32) -> u64 {
    (attempt.min(10) as u64) * 50
}

fn is_sharing_error(e: &std::io::Error) -> bool {
    matches!(e.raw_os_error(), Some(5) | Some(32) | Some(33))
}

pub const PH_SCAN: u8 = 0;
pub const PH_COPY: u8 = 1;
pub const PH_CLEANUP: u8 = 2;
pub const PH_DONE: u8 = 3;
pub const PH_CANCELLED: u8 = 4;
pub const PH_VERIFY: u8 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Copy,
    Move,
}

impl Mode {
    pub fn label(&self) -> &'static str {
        match self {
            Mode::Copy => "Copia",
            Mode::Move => "Sposta",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verify {
    None,
    Xxh3,
    Blake3,
}

impl Verify {
    pub fn label(&self) -> &'static str {
        match self {
            Verify::None => "Nessuna",
            Verify::Xxh3 => "xxHash3 (veloce)",
            Verify::Blake3 => "BLAKE3 (sicuro)",
        }
    }
}

/// Preset di velocità: combinazioni pronte di thread e buffer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpeedPreset {
    Risparmio,
    Bilanciato,
    Veloce,
    Massimo,
    Personalizzato,
}

fn cpu_count() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
}

impl SpeedPreset {
    pub fn label(&self) -> &'static str {
        match self {
            SpeedPreset::Risparmio => "Risparmio risorse",
            SpeedPreset::Bilanciato => "Bilanciato",
            SpeedPreset::Veloce => "Veloce",
            SpeedPreset::Massimo => "Massima velocità",
            SpeedPreset::Personalizzato => "Personalizzato",
        }
    }

    /// Numero di thread del preset (0 per "Personalizzato": non cambiare).
    pub fn threads(&self) -> usize {
        match self {
            SpeedPreset::Risparmio => 1,
            SpeedPreset::Bilanciato => cpu_count().clamp(1, 4),
            SpeedPreset::Veloce => cpu_count().clamp(2, 8),
            SpeedPreset::Massimo => cpu_count().clamp(4, 16),
            SpeedPreset::Personalizzato => 0,
        }
    }

    /// Dimensione buffer per thread in byte (0 per "Personalizzato": non cambiare).
    pub fn buffer_bytes(&self) -> usize {
        match self {
            SpeedPreset::Risparmio => 1 * 1024 * 1024,
            SpeedPreset::Bilanciato => 8 * 1024 * 1024,
            SpeedPreset::Veloce => 16 * 1024 * 1024,
            SpeedPreset::Massimo => 32 * 1024 * 1024,
            SpeedPreset::Personalizzato => 0,
        }
    }

    /// Applica il preset a una specifica di lavoro.
    pub fn apply(&self, spec: &mut JobSpec) {
        if *self == SpeedPreset::Personalizzato {
            return;
        }
        spec.threads = self.threads().clamp(1, 32);
        spec.buffer_bytes = self.buffer_bytes();
    }
}

// ---------------------------------------------------------------- hash

pub enum Hasher {
    Xxh3(xxhash_rust::xxh3::Xxh3),
    Blake3(blake3::Hasher),
}

impl Hasher {
    pub fn new(v: Verify) -> Option<Hasher> {
        match v {
            Verify::None => None,
            Verify::Xxh3 => Some(Hasher::Xxh3(xxhash_rust::xxh3::Xxh3::new())),
            Verify::Blake3 => Some(Hasher::Blake3(blake3::Hasher::new())),
        }
    }
    pub fn update(&mut self, data: &[u8]) {
        match self {
            Hasher::Xxh3(h) => h.update(data),
            Hasher::Blake3(h) => {
                h.update(data);
            }
        }
    }
    pub fn finish(self) -> [u8; 32] {
        let mut out = [0u8; 32];
        match self {
            Hasher::Xxh3(h) => out[..8].copy_from_slice(&h.digest().to_le_bytes()),
            Hasher::Blake3(h) => out.copy_from_slice(h.finalize().as_bytes()),
        }
        out
    }
}

pub fn hex(digest: &[u8]) -> String {
    let mut s = String::with_capacity(digest.len() * 2);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Rinomina/sposta il file sostituendo l'eventuale destinazione, con l'API
/// Windows `MoveFileExW` (stesso volume, scrittura through). Su altri sistemi
/// usa `std::fs::rename`.
#[cfg(windows)]
fn move_file_replace(part: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(
            lp_existing_file_name: *const u16,
            lp_new_file_name: *const u16,
            dw_flags: u32,
        ) -> i32;
    }
    let old: Vec<u16> = part
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let new: Vec<u16> = dst
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let ok = unsafe {
        MoveFileExW(
            old.as_ptr(),
            new.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok != 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(windows))]
fn move_file_replace(part: &Path, dst: &Path) -> std::io::Result<()> {
    fs::rename(part, dst)
}

fn read_block(f: &mut File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0usize;
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// Confronta due file byte per byte (usato solo quando la rinomina è bloccata).
fn files_equal(a: &Path, b: &Path) -> std::io::Result<bool> {
    let ma = fs::metadata(a)?;
    let mb = fs::metadata(b)?;
    if ma.len() != mb.len() {
        return Ok(false);
    }
    if ma.len() == 0 {
        return Ok(true);
    }
    let mut fa = open_read(a)?;
    let mut fb = open_read(b)?;
    let mut ba = vec![0u8; 256 * 1024];
    let mut bb = vec![0u8; 256 * 1024];
    loop {
        let na = read_block(&mut fa, &mut ba)?;
        let nb = read_block(&mut fb, &mut bb)?;
        if na != nb {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
        if ba[..na] != bb[..nb] {
            return Ok(false);
        }
    }
}

/// Rimuove un file ritentando se è occupato da un altro processo.
fn remove_file_retry(path: &Path, shared: Option<&Shared>) -> std::io::Result<()> {
    let mut last_err: Option<std::io::Error> = None;
    for attempt in 0..REMOVE_RETRY_ATTEMPTS {
        if shared.map(|s| s.cancel.load(Relaxed)).unwrap_or(false) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "annullato",
            ));
        }
        match fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                if !is_sharing_error(&e)
                    && e.kind() != std::io::ErrorKind::PermissionDenied
                {
                    return Err(e);
                }
                last_err = Some(e);
            }
        }
        if attempt + 1 < REMOVE_RETRY_ATTEMPTS {
            std::thread::sleep(Duration::from_millis(retry_delay_ms(attempt + 1)));
        }
    }
    Err(last_err.unwrap_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::Other, "rimozione non riuscita")
    }))
}

/// Porta il file temporaneo al nome finale. Se il file finale esiste già ed è
/// identico byte per byte, rimuove il temporaneo e considera il lavoro riuscito.
/// Se la rinomina è bloccata (antivirus, Explorer, altro processo) ritenta più
/// volte con attese brevi; solo un blocco persistente diventa un errore chiaro.
fn finalize_part(part_ext: &Path, dst_ext: &Path, shared: &Shared) -> Result<(), CopyErr> {
    if dst_ext.is_file() {
        if let Ok(true) = files_equal(part_ext, dst_ext) {
            return match remove_file_retry(part_ext, Some(shared)) {
                Ok(()) => Ok(()),
                Err(_) if shared.cancel.load(Relaxed) => Err(CopyErr::Cancelled),
                Err(e) => Err(CopyErr::Final(format!(
                    "Il file di destinazione '{}' è già identico e verificato, ma non è stato possibile rimuovere il temporaneo '{}': {}",
                    clean(dst_ext).display(),
                    clean(part_ext).display(),
                    e
                ))),
            };
        }
    }
    let mut last_err: Option<std::io::Error> = None;
    for attempt in 0..RENAME_RETRY_ATTEMPTS {
        if shared.cancel.load(Relaxed) {
            return Err(CopyErr::Cancelled);
        }
        match move_file_replace(part_ext, dst_ext) {
            Ok(()) => return Ok(()),
            Err(e) => {
                // Un file finale in sola lettura non può essere sostituito:
                // togli l'attributo e ritenta.
                if e.raw_os_error() == Some(5) {
                    if let Ok(md) = fs::metadata(dst_ext) {
                        if md.is_file() && md.permissions().readonly() {
                            let mut perms = md.permissions();
                            #[allow(clippy::permissions_set_readonly_false)]
                            perms.set_readonly(false);
                            let _ = fs::set_permissions(dst_ext, perms);
                        }
                    }
                }
                last_err = Some(e);
            }
        }
        if attempt + 1 < RENAME_RETRY_ATTEMPTS {
            std::thread::sleep(Duration::from_millis(retry_delay_ms(attempt + 1)));
        }
    }
    if shared.cancel.load(Relaxed) {
        return Err(CopyErr::Cancelled);
    }
    let e = last_err.unwrap_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::Other,
            "errore di rinomina sconosciuto",
        )
    });
    let hint = if is_sharing_error(&e) {
        "Il file di destinazione o il temporaneo è in uso da un altro processo (per esempio antivirus, Explorer o un programma che ha aperto il file). Chiudi il programma e riprova."
    } else if e.kind() == std::io::ErrorKind::PermissionDenied {
        "Controlla i permessi della cartella di destinazione e che il file non sia in uso."
    } else {
        "Controlla la cartella di destinazione e riprova."
    };
    Err(CopyErr::Final(format!(
        "Rinomina finale non riuscita per '{}': {}. {}\nFile temporaneo: {}",
        clean(dst_ext).display(),
        e,
        hint,
        clean(part_ext).display()
    )))
}

/// Calcola l'hash di un file leggendolo a blocchi. Restituisce (hash, byte letti).
pub fn hash_file(path: &Path, verify: Verify, buf_size: usize) -> std::io::Result<([u8; 32], u64)> {
    let mut f = open_read(&to_ext(path))?;
    let mut h = Hasher::new(verify).expect("algoritmo di hash non valido");
    let mut buf = vec![0u8; buf_size.max(64 * 1024)];
    let mut total = 0u64;
    loop {
        let n = match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        h.update(&buf[..n]);
        total += n as u64;
    }
    Ok((h.finish(), total))
}

// ---------------------------------------------------------------- percorsi

/// Normalizza i separatori (`/` -> `\`) e toglie spazi e punti finali dai
/// componenti, come fa Windows sui percorsi normali. È importante farlo PRIMA
/// di aggiungere `\\?\`: in modalità estesa Windows non normalizza più nulla.
fn normalize_components(p: &Path) -> PathBuf {
    use std::path::Component;
    let raw = p.to_string_lossy().replace('/', "\\");
    let mut out = PathBuf::new();
    for comp in Path::new(&raw).components() {
        match comp {
            Component::Normal(part) => {
                let s = part.to_string_lossy();
                let trimmed = s.trim_end_matches(|c| c == ' ' || c == '.');
                if !trimmed.is_empty() {
                    out.push(trimmed);
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        p.to_path_buf()
    } else {
        out
    }
}

/// Converte un percorso nel formato esteso di Windows (`\\?\...`) per supportare
/// percorsi oltre i 260 caratteri. Normalizza prima relative, `/` e spazi finali.
pub fn to_ext(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if s.starts_with(r"\\?\") {
        return p.to_path_buf();
    }
    let norm = normalize_components(p);
    let abs = match std::path::absolute(&norm) {
        Ok(a) => normalize_components(&a),
        Err(_) => norm,
    };
    let a = abs.to_string_lossy();
    if let Some(rest) = a.strip_prefix(r"\\") {
        PathBuf::from(format!(r"\\?\UNC\{}", rest))
    } else if a.starts_with(r"\\?\") {
        abs
    } else {
        PathBuf::from(format!(r"\\?\{}", a))
    }
}

/// Toglie il prefisso `\\?\` per mostrare percorsi leggibili.
pub fn clean(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{}", rest))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p.to_path_buf()
    }
}

pub fn abs_clean(p: &Path) -> PathBuf {
    clean(&to_ext(p))
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

fn part_path(dst: &Path) -> PathBuf {
    let mut name = dst.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".copyfast.part");
    match dst.parent() {
        Some(p) => p.join(name),
        None => PathBuf::from(name),
    }
}

#[cfg(windows)]
fn open_read_ext(p: &Path) -> std::io::Result<File> {
    OpenOptions::new().read(true).custom_flags(FILE_FLAG_SEQUENTIAL_SCAN).open(p)
}
#[cfg(not(windows))]
fn open_read_ext(p: &Path) -> std::io::Result<File> {
    OpenOptions::new().read(true).open(p)
}

fn open_read(p: &Path) -> std::io::Result<File> {
    open_read_ext(p)
}

// ---------------------------------------------------------------- stato condiviso

#[derive(Clone, Debug, Default)]
pub struct WorkerFile {
    pub name: String,
    pub done: u64,
    pub total: u64,
}

pub struct Shared {
    pub phase: AtomicU8,
    pub pause: AtomicBool,
    pub cancel: AtomicBool,
    pub total_bytes: AtomicU64,
    pub done_bytes: AtomicU64,
    pub total_files: AtomicU64,
    pub done_files: AtomicU64,
    pub skipped_files: AtomicU64,
    pub resumed_files: AtomicU64,
    pub failed_files: AtomicU64,
    pub scan_files: AtomicU64,
    pub scan_bytes: AtomicU64,
    pub speed_bps: AtomicU64,
    /// Byte riletti e verificati sui file già scritti (fase di verifica).
    pub verify_done_bytes: AtomicU64,
    pub elapsed_ms: AtomicU64,
    pub failed: Mutex<Vec<(String, String)>>,
    /// File in corso per ogni thread (slot = indice del thread).
    pub active: Mutex<Vec<WorkerFile>>,
}

impl Shared {
    fn new() -> Shared {
        Shared {
            phase: AtomicU8::new(PH_SCAN),
            pause: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            total_bytes: AtomicU64::new(0),
            done_bytes: AtomicU64::new(0),
            total_files: AtomicU64::new(0),
            done_files: AtomicU64::new(0),
            skipped_files: AtomicU64::new(0),
            resumed_files: AtomicU64::new(0),
            failed_files: AtomicU64::new(0),
            scan_files: AtomicU64::new(0),
            scan_bytes: AtomicU64::new(0),
            speed_bps: AtomicU64::new(0),
            verify_done_bytes: AtomicU64::new(0),
            elapsed_ms: AtomicU64::new(0),
            failed: Mutex::new(Vec::new()),
            active: Mutex::new(Vec::new()),
        }
    }
}

/// Opzioni usate solo dai test automatici (pausa/annullamento programmati).
#[derive(Clone, Debug, Default)]
pub struct Hooks {
    /// (dopo N byte copiati, pausa per M millisecondi)
    pub pause_at: Option<(u64, u64)>,
    /// annulla dopo N byte copiati
    pub cancel_at: Option<u64>,
    /// Solo per i test: attesa per ogni blocco durante la verifica.
    pub verify_sleep_ms: u64,
}

#[derive(Clone, Debug)]
pub struct JobSpec {
    pub sources: Vec<PathBuf>,
    pub dest: PathBuf,
    pub mode: Mode,
    pub verify: Verify,
    pub threads: usize,
    pub buffer_bytes: usize,
    /// true: salta i file già presenti e identici (dimensione + data) e riprende i `.copyfast.part`.
    /// false: sovrascrive sempre.
    pub resume: bool,
    pub retries: u32,
    pub hooks: Hooks,
}

impl JobSpec {
    pub fn new(sources: Vec<PathBuf>, dest: PathBuf) -> JobSpec {
        let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        JobSpec {
            sources,
            dest,
            mode: Mode::Copy,
            verify: Verify::None,
            threads: cpus.clamp(1, 4),
            buffer_bytes: 8 * 1024 * 1024,
            resume: true,
            retries: 2,
            hooks: Hooks::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct JobReport {
    pub mode_copy: bool,
    pub verify: Verify,
    pub cancelled: bool,
    pub total_files: u64,
    pub done_files: u64,
    pub skipped_files: u64,
    pub resumed_files: u64,
    pub failed_files: u64,
    pub total_bytes: u64,
    pub done_bytes: u64,
    /// Tempo totale trascorso (inclusa pausa).
    pub duration: Duration,
    /// Tempo attivo (esclusa pausa).
    pub active: Duration,
    pub avg_bps: f64,
    pub errors: Vec<(String, String)>,
}

impl Default for Verify {
    fn default() -> Self {
        Verify::None
    }
}

#[derive(Default, Clone, Debug)]
struct FileTask {
    src: PathBuf,
    dst: PathBuf,
    size: u64,
}

#[derive(Default, Debug)]
struct Plan {
    files: Vec<FileTask>,
    create_dirs: Vec<PathBuf>,
    src_dirs: Vec<PathBuf>,
    errors: Vec<(String, String)>,
}

enum CopyErr {
    Cancelled,
    /// Errore ritentabile ricopiando il file (verifica, sorgente cambiata, I/O).
    Failed(String),
    /// Errore definitivo dopo i tentativi interni (rinomina o cancellazione sorgente).
    Final(String),
}

fn fail_io(e: std::io::Error) -> CopyErr {
    CopyErr::Failed(e.to_string())
}

fn mtime_close(a: Option<SystemTime>, b: Option<SystemTime>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            let da = a.duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            let db = b.duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            (da - db).abs() <= 2.0
        }
        _ => false,
    }
}

// ---------------------------------------------------------------- scansione

fn add_file(src: PathBuf, dst: PathBuf, spec: &JobSpec, shared: &Shared, plan: &mut Plan) {
    let meta = match fs::metadata(to_ext(&src)) {
        Ok(m) => m,
        Err(e) => {
            plan.errors.push((clean(&src).display().to_string(), e.to_string()));
            return;
        }
    };
    let size = meta.len();
    let src_mtime = meta.modified().ok();
    let part = to_ext(&part_path(&dst));
    if spec.resume {
        if let Ok(dm) = fs::metadata(to_ext(&dst)) {
            if dm.is_file() && dm.len() == size && mtime_close(dm.modified().ok(), src_mtime) {
                // Il file finale è già valido: elimina un eventuale temporaneo rimasto.
                if fs::metadata(&part).map(|m| m.is_file()).unwrap_or(false) {
                    let _ = remove_file_retry(&part, None);
                }
                shared.skipped_files.fetch_add(1, Relaxed);
                return;
            }
        }
        if let Ok(pm) = fs::metadata(&part) {
            if pm.len() > 0 && pm.len() <= size {
                shared.resumed_files.fetch_add(1, Relaxed);
            }
        }
    } else {
        let _ = fs::remove_file(&part);
    }
    shared.scan_files.fetch_add(1, Relaxed);
    shared.scan_bytes.fetch_add(size, Relaxed);
    plan.files.push(FileTask { src, dst, size });
}

fn scan(spec: &JobSpec, shared: &Shared) -> Result<Plan, String> {
    let mut plan = Plan::default();
    let dest_root = abs_clean(&spec.dest);
    if spec.sources.is_empty() {
        return Err("Nessuna sorgente indicata.".into());
    }
    fs::create_dir_all(to_ext(&dest_root))
        .map_err(|e| format!("Impossibile creare la destinazione '{}': {}", dest_root.display(), e))?;
    if !fs::metadata(to_ext(&dest_root)).map(|m| m.is_dir()).unwrap_or(false) {
        return Err(format!("La destinazione '{}' non è una cartella.", dest_root.display()));
    }

    for raw in &spec.sources {
        if shared.cancel.load(Relaxed) {
            break;
        }
        let src = abs_clean(raw);
        let meta = match fs::metadata(to_ext(&src)) {
            Ok(m) => m,
            Err(e) => {
                plan.errors.push((src.display().to_string(), format!("Sorgente non accessibile: {}", e)));
                continue;
            }
        };
        if meta.is_file() {
            let name = match src.file_name() {
                Some(n) => n.to_os_string(),
                None => {
                    plan.errors.push((src.display().to_string(), "Nome file non valido".into()));
                    continue;
                }
            };
            let dst = dest_root.join(&name);
            if same_path(&src, &dst) {
                plan.errors.push((src.display().to_string(), "Sorgente e destinazione coincidono".into()));
                continue;
            }
            if let Ok(dm) = fs::metadata(to_ext(&dst)) {
                if dm.is_dir() {
                    plan.errors.push((src.display().to_string(), "La destinazione è una cartella con lo stesso nome".into()));
                    continue;
                }
            }
            add_file(src, dst, spec, shared, &mut plan);
        } else if meta.is_dir() {
            let name = match src.file_name() {
                Some(n) => n.to_os_string(),
                None => {
                    plan.errors.push((src.display().to_string(), "Cartella sorgente non valida".into()));
                    continue;
                }
            };
            let dst_dir = dest_root.join(&name);
            // La destinazione non deve stare dentro la sorgente (copia infinita).
            let s_low = format!("{}\\", src.to_string_lossy().to_lowercase());
            let d_low = dst_dir.to_string_lossy().to_lowercase();
            if d_low == src.to_string_lossy().to_lowercase() || d_low.starts_with(&s_low) {
                plan.errors.push((src.display().to_string(), "La destinazione è dentro la sorgente".into()));
                continue;
            }
            if let Ok(dm) = fs::metadata(to_ext(&dst_dir)) {
                if !dm.is_dir() {
                    plan.errors.push((src.display().to_string(), "Esiste un file con lo stesso nome nella destinazione".into()));
                    continue;
                }
            }
            plan.create_dirs.push(dst_dir.clone());
            if spec.mode == Mode::Move {
                plan.src_dirs.push(src.clone());
            }
            let src_ext = to_ext(&src);
            let mut walk_errors: Vec<(PathBuf, String)> = Vec::new();
            for entry in WalkDir::new(&src_ext).follow_links(false).into_iter() {
                if shared.cancel.load(Relaxed) {
                    break;
                }
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        let p = e.path().map(clean).unwrap_or_default();
                        walk_errors.push((p, e.to_string()));
                        continue;
                    }
                };
                if entry.depth() == 0 {
                    continue;
                }
                let ft = entry.file_type();
                if ft.is_symlink() || !(ft.is_file() || ft.is_dir()) {
                    continue; // collegamenti e file speciali: saltati
                }
                let rel = match entry.path().strip_prefix(&src_ext) {
                    Ok(r) => clean(r),
                    Err(_) => continue,
                };
                let s_path = src.join(&rel);
                let d_path = dst_dir.join(&rel);
                if ft.is_dir() {
                    plan.create_dirs.push(d_path);
                    if spec.mode == Mode::Move {
                        plan.src_dirs.push(s_path);
                    }
                } else {
                    add_file(s_path, d_path, spec, shared, &mut plan);
                }
            }
            plan.errors.extend(walk_errors.into_iter().map(|(p, e)| (p.display().to_string(), e)));
        } else {
            plan.errors.push((src.display().to_string(), "Tipo di file non supportato".into()));
        }
    }
    Ok(plan)
}

// ---------------------------------------------------------------- copia

fn wait_if_paused(shared: &Shared) -> bool {
    loop {
        if shared.cancel.load(Relaxed) {
            return true;
        }
        if !shared.pause.load(Relaxed) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn slot_add(shared: &Shared, slot: usize, n: u64) {
    if let Ok(mut guard) = shared.active.lock() {
        if let Some(w) = guard.get_mut(slot) {
            w.done += n;
        }
    }
}

fn hash_into_file(
    path: &Path,
    hasher: &mut Hasher,
    buf: &mut [u8],
    shared: &Shared,
    hooks: &Hooks,
) -> Result<u64, CopyErr> {
    let mut f = open_read(path).map_err(fail_io)?;
    let mut total = 0u64;
    loop {
        if shared.cancel.load(Relaxed) {
            shared.verify_done_bytes.fetch_sub(total, Relaxed);
            return Err(CopyErr::Cancelled);
        }
        let n = match f.read(buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => {
                shared.verify_done_bytes.fetch_sub(total, Relaxed);
                return Err(fail_io(e));
            }
        };
        hasher.update(&buf[..n]);
        total += n as u64;
        shared.verify_done_bytes.fetch_add(n as u64, Relaxed);
        if hooks.verify_sleep_ms > 0 {
            std::thread::sleep(Duration::from_millis(hooks.verify_sleep_ms));
        }
    }
    Ok(total)
}

/// Legge i primi `len` byte della sorgente e li aggiunge all'hash, per
/// verificare anche la parte già presente in un file temporaneo ripreso.
fn hash_source_prefix(
    src: &mut File,
    len: u64,
    hasher: &mut Hasher,
    buf: &mut [u8],
) -> Result<(), CopyErr> {
    src.seek(SeekFrom::Start(0)).map_err(fail_io)?;
    let mut left = len;
    while left > 0 {
        let want = left.min(buf.len() as u64) as usize;
        let n = match src.read(&mut buf[..want]) {
            Ok(0) => {
                return Err(CopyErr::Failed(
                    "La sorgente è terminata prima del previsto (file modificato durante la copia?)".into(),
                ))
            }
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(fail_io(e)),
        };
        hasher.update(&buf[..n]);
        left -= n as u64;
    }
    Ok(())
}

fn try_copy_file(
    task: &FileTask,
    spec: &JobSpec,
    shared: &Shared,
    buf: &mut [u8],
    slot: usize,
    restart: bool,
) -> Result<(), CopyErr> {
    let src_ext = to_ext(&task.src);
    let dst_ext = to_ext(&task.dst);
    let mut src = open_read_ext(&src_ext).map_err(fail_io)?;
    let meta = src.metadata().map_err(fail_io)?;
    let size = meta.len();
    let mtime = meta.modified().ok();

    if let Some(parent) = task.dst.parent() {
        fs::create_dir_all(to_ext(parent)).map_err(fail_io)?;
    }
    let part = part_path(&task.dst);
    let part_ext = to_ext(&part);

    let mut hasher = Hasher::new(spec.verify);
    // Ripresa: se esiste un file parziale valido, si riparte dalla sua lunghezza.
    let mut start: u64 = 0;
    if spec.resume && !restart {
        if let Ok(pm) = fs::metadata(&part_ext) {
            let plen = pm.len();
            if plen > 0 && plen < size {
                start = plen;
                shared.done_bytes.fetch_add(plen, Relaxed);
                slot_add(shared, slot, plen);
            }
        }
    }

    let mut out = OpenOptions::new()
        .write(true)
        .create(true)
        .open(&part_ext)
        .map_err(fail_io)?;
    if start == 0 {
        out.set_len(0).map_err(fail_io)?;
    } else {
        if let Some(h) = hasher.as_mut() {
            // L'hash della sorgente deve venire dalla sorgente, non dal file
            // temporaneo ripreso: così una parte corrotta viene scoperta.
            hash_source_prefix(&mut src, start, h, buf)?;
        }
        src.seek(SeekFrom::Start(start)).map_err(fail_io)?;
        out.seek(SeekFrom::Start(start)).map_err(fail_io)?;
    }

    let mut remaining = size - start;
    while remaining > 0 {
        if wait_if_paused(shared) {
            let _ = out.flush();
            return Err(CopyErr::Cancelled);
        }
        let want = remaining.min(buf.len() as u64) as usize;
        let n = match src.read(&mut buf[..want]) {
            Ok(0) => {
                return Err(CopyErr::Failed(
                    "La sorgente è terminata prima del previsto (file modificato durante la copia?)".into(),
                ))
            }
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(fail_io(e)),
        };
        out.write_all(&buf[..n]).map_err(fail_io)?;
        if let Some(h) = hasher.as_mut() {
            h.update(&buf[..n]);
        }
        remaining -= n as u64;
        shared.done_bytes.fetch_add(n as u64, Relaxed);
        slot_add(shared, slot, n as u64);
    }
    out.flush().map_err(fail_io)?;
    if spec.verify != Verify::None || spec.mode == Mode::Move {
        // I dati devono essere sul disco prima di verificare o cancellare la sorgente.
        out.sync_all().map_err(fail_io)?;
    }
    drop(out);

    // La sorgente non deve essere cambiata mentre veniva copiata.
    let src_after = match fs::metadata(&src_ext) {
        Ok(m) => m,
        Err(e) => {
            let _ = remove_file_retry(&part_ext, Some(shared));
            return Err(CopyErr::Failed(format!(
                "Impossibile controllare la sorgente dopo la copia: {}. Il file temporaneo è stato rimosso.",
                e
            )));
        }
    };
    let size_after = src_after.len();
    let mtime_after = src_after.modified().ok();
    let size_changed = size_after != size;
    let mtime_changed = match (mtime, mtime_after) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    };
    if size_changed || mtime_changed {
        let _ = remove_file_retry(&part_ext, Some(shared));
        let mut why: Vec<String> = Vec::new();
        if size_changed {
            why.push(format!("dimensione {} -> {} byte", size, size_after));
        }
        if mtime_changed {
            why.push("data di modifica cambiata".to_string());
        }
        return Err(CopyErr::Failed(format!(
            "La sorgente è cambiata durante la copia ({}). Il file temporaneo è stato rimosso: riprova quando il file non è più in scrittura.",
            why.join(", ")
        )));
    }

    let part_len = fs::metadata(&part_ext).map_err(fail_io)?.len();
    if part_len != size {
        let _ = remove_file_retry(&part_ext, Some(shared));
        return Err(CopyErr::Failed(format!(
            "Verifica dimensione fallita: il file copiato misura {} byte invece di {}. Il file temporaneo è stato rimosso.",
            part_len, size
        )));
    }

    if let Some(h) = hasher {
        let src_hash = h.finish();
        let mut dst_hasher = Hasher::new(spec.verify).unwrap();
        let dst_len = match hash_into_file(&part_ext, &mut dst_hasher, buf, shared, &spec.hooks) {
            Ok(n) => n,
            Err(CopyErr::Failed(e)) => {
                let _ = remove_file_retry(&part_ext, Some(shared));
                return Err(CopyErr::Failed(format!(
                    "Impossibile rileggere il file copiato per la verifica {}: {}. Il file temporaneo è stato rimosso.",
                    spec.verify.label(),
                    e
                )));
            }
            Err(other) => return Err(other),
        };
        let dst_hash = dst_hasher.finish();
        if dst_len != size || src_hash != dst_hash {
            // La verifica di questo tentativo non è valida: riazzera i byte
            // verificati così un eventuale nuovo tentativo riparte da zero.
            shared
                .verify_done_bytes
                .fetch_sub(dst_len.min(size), Relaxed);
            let _ = remove_file_retry(&part_ext, Some(shared));
            return Err(CopyErr::Failed(format!(
                "Verifica {} fallita: il file copiato non corrisponde alla sorgente (sorgente: {} byte, hash {}; copia: {} byte, hash {}). Il file temporaneo è stato rimosso.",
                spec.verify.label(),
                size,
                hex(&src_hash),
                dst_len,
                hex(&dst_hash)
            )));
        }
    }

    // Porta il temporaneo al nome finale (con tentativi se occupato).
    finalize_part(&part_ext, &dst_ext, shared)?;

    if let Some(t) = mtime {
        // Conserva la data di modifica originale.
        if let Ok(f) = OpenOptions::new().write(true).open(&dst_ext) {
            let _ = f.set_times(std::fs::FileTimes::new().set_modified(t));
        }
    }
    if spec.mode == Mode::Move {
        // Cancella la sorgente SOLO dopo copia (+ verifica) riuscita.
        if let Err(e) = fs::remove_file(&src_ext) {
            return Err(CopyErr::Final(format!(
                "Copia completata ma cancellazione della sorgente non riuscita per '{}': {}. Il file di destinazione '{}' è completo e verificato.",
                clean(&src_ext).display(),
                e,
                clean(&dst_ext).display()
            )));
        }
    }
    Ok(())
}

fn process_file(
    task: &FileTask,
    spec: &JobSpec,
    shared: &Shared,
    buf: &mut [u8],
    slot: usize,
) {
    let attempts = spec.retries + 1;
    let mut last_err = String::new();
    for attempt in 0..attempts {
        if shared.cancel.load(Relaxed) {
            return;
        }
        match try_copy_file(task, spec, shared, buf, slot, attempt > 0) {
            Ok(()) => {
                shared.done_files.fetch_add(1, Relaxed);
                return;
            }
            Err(CopyErr::Cancelled) => return,
            Err(CopyErr::Failed(e)) => {
                last_err = e;
                if attempt + 1 < attempts {
                    std::thread::sleep(Duration::from_millis(300));
                }
            }
            Err(CopyErr::Final(e)) => {
                last_err = e;
                break;
            }
        }
    }
    if !shared.cancel.load(Relaxed) {
        shared.failed_files.fetch_add(1, Relaxed);
        if let Ok(mut f) = shared.failed.lock() {
            f.push((clean(&task.src).display().to_string(), last_err));
        }
    }
}

fn run_job(spec: &JobSpec, shared: &Arc<Shared>) -> JobReport {
    // Per tutta la durata del lavoro (scansione, copia, pausa, pulizia) il PC
    // non va in stand-by e lo schermo resta acceso. La guardia rilascia il
    // blocco quando run_job termina, in caso di annullamento o errore.
    let _sleep_guard = crate::power::SleepGuard::acquire();
    let wall_start = Instant::now();
    let mut report = JobReport {
        mode_copy: spec.mode == Mode::Copy,
        verify: spec.verify,
        ..Default::default()
    };

    // 1. Scansione
    let mut plan = match scan(spec, shared) {
        Ok(p) => p,
        Err(e) => {
            shared.failed.lock().unwrap().push((spec.dest.display().to_string(), e));
            shared.phase.store(PH_DONE, Relaxed);
            report.errors = shared.failed.lock().unwrap().clone();
            report.failed_files = shared.failed_files.load(Relaxed);
            report.skipped_files = shared.skipped_files.load(Relaxed);
            report.duration = wall_start.elapsed();
            report.active = report.duration;
            return report;
        }
    };
    let scan_errors = std::mem::take(&mut plan.errors);
    shared.failed.lock().unwrap().extend(scan_errors);

    // Cartelle vuote da creare (per la copia) e file da copiare.
    for d in &plan.create_dirs {
        let _ = fs::create_dir_all(to_ext(d));
    }

    let total_bytes = shared.scan_bytes.load(Relaxed);
    let total_files = shared.scan_files.load(Relaxed);
    shared.total_bytes.store(total_bytes, Relaxed);
    shared.total_files.store(total_files, Relaxed);
    shared.phase.store(PH_COPY, Relaxed);

    // 2. Copia parallela + monitoraggio velocità
    let files = Arc::new(std::mem::take(&mut plan.files));
    let cancelled_scan = shared.cancel.load(Relaxed);
    let paused_total = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let mut monitor = None;
    if !cancelled_scan && !files.is_empty() {
        // I worker girano in thread separati; il thread corrente fa da monitor.
        let n_threads = spec.threads.clamp(1, 32).min(files.len());
        {
            let mut a = shared.active.lock().unwrap();
            a.clear();
            a.resize(n_threads, WorkerFile::default());
        }
        let next = Arc::new(AtomicUsize::new(0));
        let alive = Arc::new(AtomicUsize::new(0));
        let mut handles = Vec::new();
        for slot in 0..n_threads {
            let shared_w = shared.clone();
            let files_w = files.clone();
            let next_w = next.clone();
            let alive_w = alive.clone();
            let spec_w = spec.clone();
            alive.fetch_add(1, Relaxed);
            if let Ok(h) = std::thread::Builder::new()
                .name(format!("copyfast-w{}", slot))
                .spawn(move || {
                    let mut buf = vec![0u8; spec_w.buffer_bytes.max(64 * 1024)];
                    loop {
                        if wait_if_paused(&shared_w) {
                            break;
                        }
                        let i = next_w.fetch_add(1, Relaxed);
                        if i >= files_w.len() {
                            break;
                        }
                        let task = &files_w[i];
                        if let Ok(mut a) = shared_w.active.lock() {
                            if let Some(w) = a.get_mut(slot) {
                                w.name = task.src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                                w.done = 0;
                                w.total = task.size;
                            }
                        }
                        process_file(task, &spec_w, &shared_w, &mut buf, slot);
                        if let Ok(mut a) = shared_w.active.lock() {
                            if let Some(w) = a.get_mut(slot) {
                                w.name.clear();
                                w.done = 0;
                                w.total = 0;
                            }
                        }
                    }
                    alive_w.fetch_sub(1, Relaxed);
                })
            {
                handles.push(h);
            } else {
                alive.fetch_sub(1, Relaxed);
            }
        }
        // Monitor: velocità (media mobile sugli ultimi 3 s, aggiornata ogni 500 ms),
        // tempo attivo, fase di verifica e hook di test.
        let mut speed_samples: VecDeque<(Instant, u64)> = VecDeque::new();
        let mut last_speed_update = Instant::now() - Duration::from_secs(1);
        let mut paused_acc = Duration::ZERO;
        let mut paused_start: Option<Instant> = None;
        let mut hook_pause_done = false;
        let mut hook_cancel_done = false;
        // Con gli hook di test attivi il monitor controlla più spesso, così
        // pausa/annullamento programmati scattano anche su file piccoli.
        let monitor_ms = if spec.hooks.pause_at.is_some() || spec.hooks.cancel_at.is_some()
        {
            20
        } else {
            200
        };
        while alive.load(Relaxed) > 0 {
            std::thread::sleep(Duration::from_millis(monitor_ms));
            let now = Instant::now();
            let paused = shared.pause.load(Relaxed);
            if paused {
                if paused_start.is_none() {
                    paused_start = Some(now);
                }
                speed_samples.clear();
            } else if let Some(ps) = paused_start.take() {
                paused_acc += now - ps;
                speed_samples.clear();
            }
            let done = shared.done_bytes.load(Relaxed);
            // Tutti i byte sono stati copiati ma i worker stanno ancora
            // rileggendo i file per la verifica: passa alla fase dedicata.
            if spec.verify != Verify::None
                && total_bytes > 0
                && done >= total_bytes
                && shared.phase.load(Relaxed) == PH_COPY
            {
                shared.phase.store(PH_VERIFY, Relaxed);
                shared.speed_bps.store(0, Relaxed);
            }
            if !paused {
                speed_samples.push_back((now, done));
                while speed_samples.len() > 1
                    && now.duration_since(speed_samples.front().unwrap().0)
                        > Duration::from_secs(3)
                {
                    speed_samples.pop_front();
                }
            }
            if now.duration_since(last_speed_update) >= Duration::from_millis(500) {
                last_speed_update = now;
                if paused || shared.phase.load(Relaxed) == PH_VERIFY {
                    shared.speed_bps.store(0, Relaxed);
                } else if let Some(&(t0, b0)) = speed_samples.front() {
                    let span = now.duration_since(t0).as_secs_f64();
                    if span >= 0.5 {
                        let sp = done.saturating_sub(b0) as f64 / span;
                        shared.speed_bps.store(sp as u64, Relaxed);
                    }
                } else {
                    shared.speed_bps.store(0, Relaxed);
                }
            }
            shared
                .elapsed_ms
                .store((now.duration_since(wall_start) - paused_acc).as_millis() as u64, Relaxed);
            if let Some((at_bytes, ms)) = spec.hooks.pause_at {
                if !hook_pause_done && done >= at_bytes && done < total_bytes {
                    hook_pause_done = true;
                    shared.pause.store(true, Relaxed);
                    std::thread::sleep(Duration::from_millis(ms));
                    shared.pause.store(false, Relaxed);
                    speed_samples.clear();
                    last_speed_update = Instant::now() - Duration::from_secs(1);
                }
            }
            if let Some(at) = spec.hooks.cancel_at {
                if !hook_cancel_done && done >= at {
                    hook_cancel_done = true;
                    shared.cancel.store(true, Relaxed);
                }
            }
        }
        for h in handles {
            let _ = h.join();
        }
        paused_total.store(paused_acc.as_millis() as u64, Relaxed);
        monitor = Some(paused_acc);
    }
    let _ = monitor;

    // 3. Pulizia cartelle sorgente per lo spostamento
    if spec.mode == Mode::Move && !shared.cancel.load(Relaxed) {
        shared.phase.store(PH_CLEANUP, Relaxed);
        plan.src_dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
        for d in &plan.src_dirs {
            let _ = fs::remove_dir(to_ext(d)); // rimuove solo se vuota
        }
    }

    // 4. Riepilogo
    let cancelled = shared.cancel.load(Relaxed);
    shared.speed_bps.store(0, Relaxed);
    shared.phase.store(if cancelled { PH_CANCELLED } else { PH_DONE }, Relaxed);
    report.cancelled = cancelled;
    report.total_files = shared.total_files.load(Relaxed);
    report.done_files = shared.done_files.load(Relaxed);
    report.skipped_files = shared.skipped_files.load(Relaxed);
    report.resumed_files = shared.resumed_files.load(Relaxed);
    report.failed_files = shared.failed_files.load(Relaxed);
    report.total_bytes = total_bytes;
    report.done_bytes = shared.done_bytes.load(Relaxed);
    report.duration = wall_start.elapsed();
    let paused = Duration::from_millis(paused_total.load(Relaxed));
    let active = report.duration.saturating_sub(paused);
    report.active = active;
    let secs = active.as_secs_f64();
    report.avg_bps = if secs > 0.001 { report.done_bytes as f64 / secs } else { 0.0 };
    report.errors = shared.failed.lock().map(|g| g.clone()).unwrap_or_default();
    // Se la scansione è stata annullata non ci sono file: riporta almeno lo stato.
    if cancelled && report.total_files == 0 {
        report.total_bytes = 0;
    }
    report
}

pub struct JobHandle {
    pub shared: Arc<Shared>,
}

impl JobHandle {
    pub fn pause(&self, on: bool) {
        self.shared.pause.store(on, Relaxed);
    }
    pub fn is_paused(&self) -> bool {
        self.shared.pause.load(Relaxed)
    }
    pub fn cancel(&self) {
        self.shared.cancel.store(true, Relaxed);
        self.shared.pause.store(false, Relaxed);
    }
}

/// Avvia un lavoro in un thread dedicato. `on_done` viene chiamato alla fine con il riepilogo.
pub fn spawn_job(spec: JobSpec, on_done: impl FnOnce(JobReport) + Send + 'static) -> JobHandle {
    let shared = Arc::new(Shared::new());
    let s2 = shared.clone();
    let _ = std::thread::Builder::new()
        .name("copyfast-job".into())
        .spawn(move || {
            let report = run_job(&spec, &s2);
            on_done(report);
        });
    JobHandle { shared }
}

/// Crea lo stato condiviso (usato dalla CLI per collegare Ctrl+C all'annullamento).
pub fn new_shared() -> Arc<Shared> {
    Arc::new(Shared::new())
}

/// Esegue un lavoro nel thread corrente (usato dalla CLI).
pub fn run_job_blocking(spec: &JobSpec, shared: &Arc<Shared>) -> JobReport {
    run_job(spec, shared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempTree {
        path: PathBuf,
    }

    impl TempTree {
        fn new(tag: &str) -> TempTree {
            let n = TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "copyfast-test-{}-{}-{}",
                tag,
                std::process::id(),
                n
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            TempTree { path }
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn write_pattern(path: &Path, size: usize, seed: u8) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut block = vec![0u8; 64 * 1024];
        for (i, b) in block.iter_mut().enumerate() {
            *b = seed
                .wrapping_add((i % 251) as u8)
                .wrapping_mul(31)
                .wrapping_add(17);
        }
        let mut f = File::create(path).unwrap();
        let mut written = 0usize;
        while written < size {
            let n = (size - written).min(block.len());
            f.write_all(&block[..n]).unwrap();
            written += n;
        }
        f.sync_all().ok();
    }

    fn base_spec(src: &Path, dst_dir: &Path, verify: Verify) -> JobSpec {
        let mut spec = JobSpec::new(vec![src.to_path_buf()], dst_dir.to_path_buf());
        spec.verify = verify;
        spec.threads = 1;
        spec.buffer_bytes = 256 * 1024;
        spec.retries = 0;
        spec
    }

    #[cfg(windows)]
    fn lock_shared_read(path: &Path) -> File {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ: permette la lettura, blocca rinomina/cancellazione.
        OpenOptions::new()
            .read(true)
            .share_mode(0x1)
            .open(path)
            .unwrap()
    }

    #[cfg(not(windows))]
    fn lock_shared_read(path: &Path) -> File {
        File::open(path).unwrap()
    }

    #[test]
    fn rename_blocked_by_other_process_retries_and_succeeds() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("rename_block");
        let src = t.path.join("archivio.rar");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        write_pattern(&src, 2 * 1024 * 1024, 7);
        let dst = dst_dir.join("archivio.rar");
        write_pattern(&dst, 512 * 1024, 99); // contenuto diverso: va sostituito

        let held = lock_shared_read(&dst);
        let releaser = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(450));
            drop(held);
        });

        let mut spec = base_spec(&src, &dst_dir, Verify::Blake3);
        spec.resume = false;
        let report = run_job_blocking(&spec, &new_shared());
        releaser.join().unwrap();

        assert_eq!(report.failed_files, 0, "errori: {:?}", report.errors);
        assert_eq!(report.done_files, 1);
        assert!(!part_path(&dst).exists(), "il temporaneo non deve restare");
        assert_eq!(fs::metadata(&dst).unwrap().len(), fs::metadata(&src).unwrap().len());
        let (h_src, _) = hash_file(&src, Verify::Blake3, 256 * 1024).unwrap();
        let (h_dst, _) = hash_file(&dst, Verify::Blake3, 256 * 1024).unwrap();
        assert_eq!(h_src, h_dst);
    }

    #[test]
    fn locked_destination_with_identical_bytes_is_success_without_part() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("identical_locked");
        let src = t.path.join("archivio.rar");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        write_pattern(&src, 2 * 1024 * 1024, 11);
        let dst = dst_dir.join("archivio.rar");
        fs::copy(&src, &dst).unwrap();
        let _held = lock_shared_read(&dst);

        let mut spec = base_spec(&src, &dst_dir, Verify::Blake3);
        spec.resume = false;
        let report = run_job_blocking(&spec, &new_shared());

        assert_eq!(report.failed_files, 0, "errori: {:?}", report.errors);
        assert_eq!(report.done_files, 1);
        assert!(!part_path(&dst).exists(), "il temporaneo non deve restare");
        let (h_src, _) = hash_file(&src, Verify::Blake3, 256 * 1024).unwrap();
        let (h_dst, _) = hash_file(&dst, Verify::Blake3, 256 * 1024).unwrap();
        assert_eq!(h_src, h_dst);
    }

    #[test]
    fn source_changed_during_copy_is_reported_without_part() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("source_changed");
        let src = t.path.join("archivio_in_scrittura.rar");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        write_pattern(&src, 96 * 1024 * 1024, 5);
        let dst = dst_dir.join("archivio_in_scrittura.rar");

        let mut spec = base_spec(&src, &dst_dir, Verify::Blake3);
        spec.buffer_bytes = 128 * 1024;
        spec.hooks.pause_at = Some((512 * 1024, 900));
        let shared = new_shared();
        let shared_w = shared.clone();
        let src_w = src.clone();
        let watcher = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline {
                if shared_w.pause.load(Relaxed) {
                    let mut f = OpenOptions::new().append(true).open(&src_w).unwrap();
                    f.write_all(&[0xAAu8; 4096]).unwrap();
                    f.sync_all().ok();
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            panic!("la pausa di prova non è scattata");
        });

        let report = run_job_blocking(&spec, &shared);
        watcher.join().unwrap();

        assert_eq!(report.failed_files, 1);
        assert!(
            report
                .errors
                .iter()
                .any(|(_, e)| e.contains("sorgente è cambiata")),
            "errori: {:?}",
            report.errors
        );
        assert!(!part_path(&dst).exists(), "il temporaneo non deve restare");
        assert!(!dst.exists(), "il file finale non deve essere creato");
    }

    #[test]
    fn corrupt_resume_prefix_fails_verification_with_clear_message() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("verify_fail");
        let src = t.path.join("archivio.rar");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        write_pattern(&src, 2 * 1024 * 1024, 3);
        let dst = dst_dir.join("archivio.rar");
        let part = part_path(&dst);
        // Temporaneo ripreso con prefisso corrotto: la verifica deve fallire.
        let mut bad = fs::read(&src).unwrap();
        for b in bad.iter_mut().take(1024 * 1024) {
            *b ^= 0x5A;
        }
        fs::write(&part, &bad[..1024 * 1024]).unwrap();

        let spec = base_spec(&src, &dst_dir, Verify::Blake3);
        let report = run_job_blocking(&spec, &new_shared());

        assert_eq!(report.failed_files, 1);
        let msg = report
            .errors
            .iter()
            .map(|(_, e)| e.as_str())
            .collect::<Vec<_>>()
            .join(" | ");
        assert!(msg.contains("Verifica BLAKE3"), "errore: {}", msg);
        assert!(msg.contains("fallita"), "errore: {}", msg);
        assert!(msg.contains("hash"), "errore: {}", msg);
        assert!(!part.exists(), "il temporaneo non deve restare");
        assert!(!dst.exists(), "il file finale non deve essere creato");
    }

    #[test]
    fn skipped_identical_file_removes_stale_part() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("stale_part");
        let src = t.path.join("archivio.rar");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        write_pattern(&src, 1024 * 1024, 17);
        let dst = dst_dir.join("archivio.rar");
        fs::copy(&src, &dst).unwrap();
        let t_src = fs::metadata(&src).unwrap().modified().unwrap();
        let f = OpenOptions::new().write(true).open(&dst).unwrap();
        f.set_times(std::fs::FileTimes::new().set_modified(t_src)).unwrap();
        drop(f);
        let stale = part_path(&dst);
        fs::write(&stale, b"resto").unwrap();

        let spec = base_spec(&src, &dst_dir, Verify::Blake3);
        let report = run_job_blocking(&spec, &new_shared());

        assert_eq!(report.failed_files, 0, "errori: {:?}", report.errors);
        assert_eq!(report.skipped_files, 1);
        assert!(!stale.exists(), "il temporaneo vecchio deve essere rimosso");
    }

    #[test]
    fn large_rar_copy_and_move_with_verify() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("large_rar");
        let src = t.path.join("archivio_grande.rar");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        write_pattern(&src, 96 * 1024 * 1024, 13);
        let dst = dst_dir.join("archivio_grande.rar");

        let mut spec = base_spec(&src, &dst_dir, Verify::Blake3);
        spec.threads = 2;
        spec.buffer_bytes = 1024 * 1024;
        let report = run_job_blocking(&spec, &new_shared());
        assert_eq!(report.failed_files, 0, "errori: {:?}", report.errors);
        assert_eq!(report.done_files, 1);
        assert!(!part_path(&dst).exists());
        assert_eq!(fs::metadata(&dst).unwrap().len(), 96 * 1024 * 1024);
        let (h_src, _) = hash_file(&src, Verify::Blake3, 1024 * 1024).unwrap();
        let (h_dst, _) = hash_file(&dst, Verify::Blake3, 1024 * 1024).unwrap();
        assert_eq!(h_src, h_dst);

        // Spostamento con verifica xxHash3.
        let src_m = t.path.join("archivio_da_spostare.rar");
        write_pattern(&src_m, 32 * 1024 * 1024, 21);
        let dst_m = dst_dir.join("archivio_da_spostare.rar");
        let mut spec_m = base_spec(&src_m, &dst_dir, Verify::Xxh3);
        spec_m.mode = Mode::Move;
        let report_m = run_job_blocking(&spec_m, &new_shared());
        assert_eq!(report_m.failed_files, 0, "errori: {:?}", report_m.errors);
        assert!(!src_m.exists(), "la sorgente spostata deve sparire");
        assert!(dst_m.exists());
        assert!(!part_path(&dst_m).exists());
    }

    #[test]
    fn to_ext_normalizes_slashes_relative_and_trailing_spaces() {
        assert_eq!(
            to_ext(Path::new("C:/pippo/gamma ")),
            PathBuf::from(r"\\?\C:\pippo\gamma")
        );
        assert_eq!(
            to_ext(Path::new(r"\\server\share\dir ")),
            PathBuf::from(r"\\?\UNC\server\share\dir")
        );
        let rel = to_ext(Path::new("cartella/file.bin"));
        let s = rel.to_string_lossy();
        assert!(
            s.starts_with(r"\\?\") && s.ends_with(r"\cartella\file.bin"),
            "percorso relativo normalizzato: {}",
            s
        );
    }

    #[test]
    fn long_path_beyond_300_chars_copy_verify_and_final_rename() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("long_path");
        let mut src_dir = t.path.join("sorgente");
        for i in 0..8 {
            src_dir.push(format!("cartella_livello_{:02}_lunga", i));
        }
        let fname = format!("{}termine.bin", "nome_file_molto_lungo_".repeat(3));
        let src = src_dir.join(&fname);
        let mut dst_root = t.path.join("destinazione");
        for i in 0..8 {
            dst_root.push(format!("destinazione_livello_{:02}_lunga", i));
        }
        assert!(
            src.to_string_lossy().len() > 300,
            "sorgente troppo corta: {}",
            src.to_string_lossy().len()
        );
        assert!(
            dst_root.to_string_lossy().len() > 300,
            "destinazione troppo corta: {}",
            dst_root.to_string_lossy().len()
        );
        // Input con barre in stile Unix e spazi finali: il motore deve
        // normalizzarli prima di applicare il prefisso esteso.
        let messy_src = PathBuf::from(format!("{}   ", src.to_string_lossy().replace('\\', "/")));
        let messy_dest = PathBuf::from(format!(
            "{}   ",
            dst_root.to_string_lossy().replace('\\', "/")
        ));
        write_pattern(&to_ext(&src), 512 * 1024, 31);

        let mut spec = base_spec(&messy_src, &messy_dest, Verify::Blake3);
        spec.buffer_bytes = 128 * 1024;
        let shared = new_shared();
        let report = run_job_blocking(&spec, &shared);

        assert_eq!(report.failed_files, 0, "errori: {:?}", report.errors);
        assert_eq!(report.done_files, 1);
        let dst = dst_root.join(&fname);
        assert!(
            dst.to_string_lossy().len() > 300,
            "destinazione finale troppo corta: {}",
            dst.to_string_lossy().len()
        );
        let md = fs::metadata(to_ext(&dst)).expect("file finale lungo non trovato");
        assert_eq!(md.len(), 512 * 1024);
        let (h_src, _) = hash_file(&src, Verify::Blake3, 128 * 1024).unwrap();
        let (h_dst, _) = hash_file(&dst, Verify::Blake3, 128 * 1024).unwrap();
        assert_eq!(h_src, h_dst);
        assert!(
            !to_ext(&part_path(&dst)).exists(),
            "il file temporaneo .copyfast.part non deve restare"
        );
        assert_eq!(shared.verify_done_bytes.load(Relaxed), 512 * 1024);
    }

    #[test]
    fn verification_phase_reports_progress() {
        let _lock = crate::power::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t = TempTree::new("verify_phase");
        let src = t.path.join("grande.bin");
        let dst_dir = t.path.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();
        let size = 8 * 1024 * 1024u64;
        write_pattern(&src, size as usize, 41);
        let mut spec = base_spec(&src, &dst_dir, Verify::Blake3);
        spec.buffer_bytes = 256 * 1024;
        spec.hooks.verify_sleep_ms = 25;
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = spawn_job(spec, move |rep| {
            let _ = tx.send(rep);
        });
        let mut saw_verify = false;
        let mut saw_partial = false;
        let mut report = None;
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if handle.shared.phase.load(Relaxed) == PH_VERIFY {
                saw_verify = true;
                let v = handle.shared.verify_done_bytes.load(Relaxed);
                if v > 0 && v < size {
                    saw_partial = true;
                }
            }
            if let Ok(rep) = rx.try_recv() {
                report = Some(rep);
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let report = report.expect("lavoro non completato entro il tempo");
        assert_eq!(report.failed_files, 0, "errori: {:?}", report.errors);
        assert!(saw_verify, "fase PH_VERIFY mai osservata");
        assert!(saw_partial, "avanzamento della verifica mai osservato");
        assert_eq!(handle.shared.verify_done_bytes.load(Relaxed), size);
    }
}
