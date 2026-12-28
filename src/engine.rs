//! Motore di copia/spostamento: scansione, copia parallela, verifica hash, ripresa, annullamento.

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

pub const PH_SCAN: u8 = 0;
pub const PH_COPY: u8 = 1;
pub const PH_CLEANUP: u8 = 2;
pub const PH_DONE: u8 = 3;
pub const PH_CANCELLED: u8 = 4;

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

/// Converte un percorso nel formato esteso di Windows (`\\?\...`) per supportare
/// percorsi oltre i 260 caratteri.
pub fn to_ext(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if s.starts_with(r"\\?\") {
        return p.to_path_buf();
    }
    let abs = match std::path::absolute(p) {
        Ok(a) => a,
        Err(_) => return p.to_path_buf(),
    };
    let a = abs.to_string_lossy();
    if let Some(rest) = a.strip_prefix(r"\\") {
        PathBuf::from(format!(r"\\?\UNC\{}", rest))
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
    match std::path::absolute(p) {
        Ok(a) => clean(&a),
        Err(_) => clean(p),
    }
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
    Failed(String),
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

fn hash_into_file(path: &Path, hasher: &mut Hasher, buf: &mut [u8]) -> Result<(), CopyErr> {
    let mut f = open_read(path).map_err(fail_io)?;
    loop {
        let n = match f.read(buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(fail_io(e)),
        };
        hasher.update(&buf[..n]);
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
    let mut src = open_read_ext(&src_ext).map_err(|e| fail_io(e))?;
    let meta = src.metadata().map_err(fail_io)?;
    let size = meta.len();
    let mtime = meta.modified().ok();

    if let Some(parent) = task.dst.parent() {
        fs::create_dir_all(to_ext(parent)).map_err(fail_io)?;
    }
    let part = part_path(&task.dst);
    let part_ext = to_ext(&part);

    let mut hasher = Hasher::new(spec.verify);
    // Ripresa: se esiste un file parziale valido, si riparte da lì (e si ri-hasha
    // la parte già su disco per poter verificare il risultato completo).
    let mut start: u64 = 0;
    if spec.resume && !restart {
        if let Ok(pm) = fs::metadata(&part_ext) {
            let plen = pm.len();
            if plen > 0 && plen < size {
                if let Some(h) = hasher.as_mut() {
                    hash_into_file(&part_ext, h, buf)?;
                }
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
        out.seek(SeekFrom::Start(start)).map_err(fail_io)?;
        src.seek(SeekFrom::Start(start)).map_err(fail_io)?;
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

    if let Some(h) = hasher {
        let src_hash = h.finish();
        let mut dst_hasher = Hasher::new(spec.verify).unwrap();
        hash_into_file(&part_ext, &mut dst_hasher, buf)?;
        let dst_hash = dst_hasher.finish();
        if src_hash != dst_hash {
            let _ = fs::remove_file(&part_ext);
            return Err(CopyErr::Failed(
                "Verifica hash fallita: i dati copiati non corrispondono alla sorgente (verrà ritentato)".into(),
            ));
        }
    }

    // Rinomina il file temporaneo nel nome finale.
    if fs::rename(&part_ext, &dst_ext).is_err() {
        let _ = fs::remove_file(&dst_ext);
        fs::rename(&part_ext, &dst_ext).map_err(fail_io)?;
    }
    if let Some(t) = mtime {
        // Conserva la data di modifica originale.
        if let Ok(f) = OpenOptions::new().write(true).open(&dst_ext) {
            let _ = f.set_times(std::fs::FileTimes::new().set_modified(t));
        }
    }
    if spec.mode == Mode::Move {
        // Cancella la sorgente SOLO dopo copia (+ verifica) riuscita.
        if let Err(e) = fs::remove_file(&src_ext) {
            return Err(CopyErr::Failed(format!(
                "Copia riuscita ma cancellazione della sorgente fallita: {}",
                e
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
        // Monitor: velocità (media mobile), tempo attivo, hook di test.
        let mut last_done = shared.done_bytes.load(Relaxed);
        let mut last_t = Instant::now();
        let mut paused_acc = Duration::ZERO;
        let mut paused_start: Option<Instant> = None;
        let mut hook_pause_done = false;
        let mut hook_cancel_done = false;
        while alive.load(Relaxed) > 0 {
            std::thread::sleep(Duration::from_millis(200));
            let now = Instant::now();
            let paused = shared.pause.load(Relaxed);
            if paused {
                if paused_start.is_none() {
                    paused_start = Some(now);
                }
            } else if let Some(ps) = paused_start.take() {
                paused_acc += now - ps;
            }
            let done = shared.done_bytes.load(Relaxed);
            let dt = now.duration_since(last_t).as_secs_f64();
            if dt >= 0.2 {
                let inst = if paused || paused_start.is_some() {
                    0.0
                } else {
                    done.saturating_sub(last_done) as f64 / dt
                };
                let prev = shared.speed_bps.load(Relaxed) as f64;
                let sp = if prev <= 0.0 { inst } else { prev * 0.6 + inst * 0.4 };
                shared.speed_bps.store(sp as u64, Relaxed);
                last_done = done;
                last_t = now;
                shared
                    .elapsed_ms
                    .store((now.duration_since(wall_start) - paused_acc).as_millis() as u64, Relaxed);
            }
            if let Some((at_bytes, ms)) = spec.hooks.pause_at {
                if !hook_pause_done && done >= at_bytes && done < total_bytes {
                    hook_pause_done = true;
                    shared.pause.store(true, Relaxed);
                    std::thread::sleep(Duration::from_millis(ms));
                    shared.pause.store(false, Relaxed);
                    last_done = shared.done_bytes.load(Relaxed);
                    last_t = Instant::now();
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
