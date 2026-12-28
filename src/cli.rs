//! Interfaccia a riga di comando: stessi motori della GUI.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use clap::{Parser, Subcommand, ValueEnum};

use crate::engine::{self, JobReport, JobSpec, Mode, SpeedPreset, Verify};
use crate::util::{eta_secs, fmt_bytes, fmt_eta, fmt_speed};

#[derive(Parser, Debug)]
#[command(
    name = "copyfast",
    version,
    about = "CopyFast - copia e spostamento file veloce (senza parametri apre la GUI)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Option<Cmd>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum PresetArg {
    Risparmio,
    Bilanciato,
    Veloce,
    Massimo,
}

impl From<PresetArg> for SpeedPreset {
    fn from(p: PresetArg) -> SpeedPreset {
        match p {
            PresetArg::Risparmio => SpeedPreset::Risparmio,
            PresetArg::Bilanciato => SpeedPreset::Bilanciato,
            PresetArg::Veloce => SpeedPreset::Veloce,
            PresetArg::Massimo => SpeedPreset::Massimo,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum VerifyArg {
    None,
    Xxh3,
    Blake3,
}

impl From<VerifyArg> for Verify {
    fn from(v: VerifyArg) -> Verify {
        match v {
            VerifyArg::None => Verify::None,
            VerifyArg::Xxh3 => Verify::Xxh3,
            VerifyArg::Blake3 => Verify::Blake3,
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// Copia file o cartelle nella destinazione
    Copy(TransferArgs),
    /// Sposta file o cartelle (copia, verifica, poi cancella la sorgente)
    Move(TransferArgs),
    /// Calcola l'hash di un file
    Hash {
        /// File da calcolare
        file: PathBuf,
        #[arg(long, value_enum, default_value = "blake3")]
        algo: VerifyArg,
    },
    /// Confronta due file (o due cartelle) con un hash
    Verify {
        /// Sorgente
        a: PathBuf,
        /// Copia da verificare
        b: PathBuf,
        #[arg(long, value_enum, default_value = "blake3")]
        algo: VerifyArg,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// Apre la interfaccia grafica
    Gui,
}

#[derive(clap::Args, Debug)]
pub struct TransferArgs {
    /// File o cartelle di partenza (uno o più)
    #[arg(required = true, num_args = 1..)]
    pub sources: Vec<PathBuf>,
    /// Cartella di destinazione
    pub dest: PathBuf,
    /// Verifica di integrità dopo la copia
    #[arg(long, value_enum, default_value = "none")]
    pub verify: VerifyArg,
    /// Preset di velocità (thread + buffer): risparmio, bilanciato, veloce, massimo
    #[arg(long, value_enum)]
    pub preset: Option<PresetArg>,
    /// Numero di thread di copia (sovrascrive il preset; default: min(CPU, 4))
    #[arg(long)]
    pub threads: Option<usize>,
    /// Dimensione buffer per thread in MB (sovrascrive il preset; default: 8)
    #[arg(long)]
    pub buffer_mb: Option<usize>,
    /// Sovrascrive sempre (disattiva ripresa e salto dei file identici)
    #[arg(long)]
    pub no_resume: bool,
    /// Non stampare l'avanzamento periodico
    #[arg(long)]
    pub quiet: bool,
    /// [test] mette in pausa dopo N MB per X millisecondi
    #[arg(long, hide = true)]
    pub pause_at_mb: Option<u64>,
    #[arg(long, hide = true)]
    pub pause_ms: Option<u64>,
    /// [test] annulla dopo N MB copiati
    #[arg(long, hide = true)]
    pub cancel_at_mb: Option<u64>,
}

fn print_summary(report: &JobReport, verify: Verify) {
    let azione = if report.mode_copy { "Copia" } else { "Spostamento" };
    println!("---- Riepilogo {azione} ----");
    println!(
        "File: {} copiati, {} saltati (già identici), {} ripresi da parziale, {} con errori (su {})",
        report.done_files, report.skipped_files, report.resumed_files, report.failed_files, report.total_files
    );
    println!(
        "Dati: {} su {} in {:.1} s (attivi {:.1} s) - media {}",
        fmt_bytes(report.done_bytes),
        fmt_bytes(report.total_bytes),
        report.duration.as_secs_f64(),
        report.active.as_secs_f64(),
        fmt_speed(report.avg_bps)
    );
    println!("Verifica: {}", if verify == Verify::None { "nessuna".to_string() } else { verify.label().to_string() });
    if report.cancelled {
        println!("Stato: ANNULLATO (rilancia lo stesso comando per riprendere)");
    } else if report.failed_files == 0 && report.errors.is_empty() {
        println!("Stato: COMPLETATO");
    } else {
        println!("Stato: COMPLETATO CON ERRORI");
    }
    for (path, err) in report.errors.iter().take(20) {
        println!("  ERRORE {}: {}", path, err);
    }
    if report.errors.len() > 20 {
        println!("  ... e altri {} errori", report.errors.len() - 20);
    }
}

fn run_transfer(args: TransferArgs, mode: Mode) -> i32 {
    let preset: SpeedPreset = args.preset.map(SpeedPreset::from).unwrap_or(SpeedPreset::Bilanciato);
    let mut spec = JobSpec::new(args.sources.clone(), args.dest.clone());
    spec.mode = mode;
    spec.verify = args.verify.into();
    preset.apply(&mut spec);
    if let Some(t) = args.threads {
        spec.threads = t.clamp(1, 32);
    }
    if let Some(b) = args.buffer_mb {
        spec.buffer_bytes = b.clamp(1, 256) * 1024 * 1024;
    }
    spec.resume = !args.no_resume;
    spec.hooks.cancel_at = args.cancel_at_mb.map(|mb| mb * 1024 * 1024);
    spec.hooks.pause_at = match (args.pause_at_mb, args.pause_ms) {
        (Some(mb), Some(ms)) => Some((mb * 1024 * 1024, ms)),
        _ => None,
    };

    let preset_name = if args.threads.is_some()
        || args.buffer_mb.is_some()
        || preset == SpeedPreset::Personalizzato
    {
        "personalizzato".to_string()
    } else {
        preset.label().to_string()
    };
    println!(
        "{}: {} -> {} | preset {} | thread {} | buffer {} MB | verifica {} | ripresa {}",
        mode.label(),
        args.sources
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", "),
        args.dest.display(),
        preset_name,
        spec.threads,
        spec.buffer_bytes / (1024 * 1024),
        spec.verify.label(),
        if spec.resume { "sì" } else { "no" }
    );

    // Tiene il blocco stand-by anche durante la stampa dell'esito, così il log
    // mostra il passaggio da bloccato a rilasciato.
    let sleep_hold = crate::power::SleepGuard::acquire();
    println!(
        "Stand-by e spegnimento schermo bloccati durante la copia (attivo: {}, API Windows ok: {})",
        crate::power::is_blocked(),
        crate::power::last_api_ok()
    );
    let shared = engine::new_shared();
    // Ctrl+C: primo colpo annulla in modo pulito (i file parziali restano per la ripresa),
    // secondo colpo termina subito.
    let hits = AtomicUsize::new(0);
    {
        let s = shared.clone();
        let _ = ctrlc::set_handler(move || {
            let n = hits.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                eprintln!("\nAnnullamento richiesto... (premi di nuovo Ctrl+C per uscire subito)");
                s.cancel.store(true, Ordering::Relaxed);
                s.pause.store(false, Ordering::Relaxed);
            } else {
                std::process::exit(130);
            }
        });
    }

    let report = engine::run_job_blocking(&spec, &shared);
    drop(sleep_hold);
    println!(
        "Blocco stand-by rilasciato (attivo: {})",
        crate::power::is_blocked()
    );
    print_summary(&report, spec.verify);
    if report.cancelled {
        3
    } else if report.failed_files > 0 || !report.errors.is_empty() {
        1
    } else {
        0
    }
}

fn cmd_hash(file: &PathBuf, algo: VerifyArg) -> i32 {
    let verify: Verify = algo.into();
    if verify == Verify::None {
        eprintln!("Specifica un algoritmo: --algo xxh3 oppure --algo blake3");
        return 4;
    }
    let t = Instant::now();
    match engine::hash_file(file, verify, 4 * 1024 * 1024) {
        Ok((digest, size)) => {
            let secs = t.elapsed().as_secs_f64();
            println!("{}  {}", engine::hex(&digest), file.display());
            println!(
                "{} | {} | {} | {}",
                verify.label(),
                fmt_bytes(size),
                fmt_speed(if secs > 0.0 { size as f64 / secs } else { 0.0 }),
                fmt_eta(secs)
            );
            0
        }
        Err(e) => {
            eprintln!("Errore leggendo {}: {}", file.display(), e);
            1
        }
    }
}

fn cmd_verify(a: &PathBuf, b: &PathBuf, algo: VerifyArg, threads: usize) -> i32 {
    let verify: Verify = algo.into();
    if verify == Verify::None {
        eprintln!("Specifica un algoritmo: --algo xxh3 oppure --algo blake3");
        return 4;
    }
    let ea = engine::to_ext(a);
    let eb = engine::to_ext(b);
    let ma = match std::fs::metadata(&ea) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Errore su {}: {}", a.display(), e);
            return 1;
        }
    };
    let mb = match std::fs::metadata(&eb) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Errore su {}: {}", b.display(), e);
            return 1;
        }
    };
    if ma.is_dir() && mb.is_dir() {
        // Confronto ricorsivo: elenca i file di A, cerca lo stesso percorso relativo in B.
        let mut list = Vec::new();
        for e in walkdir::WalkDir::new(&ea).follow_links(false).into_iter().filter_map(|e| e.ok()) {
            if e.file_type().is_file() {
                if let Ok(rel) = e.path().strip_prefix(&ea) {
                    list.push((e.path().to_path_buf(), rel.to_path_buf()));
                }
            }
        }
        let missing = std::sync::atomic::AtomicUsize::new(0);
        let mismatch = std::sync::atomic::AtomicUsize::new(0);
        let n = list.len();
        if n == 0 {
            println!("Nessun file da verificare in {}", a.display());
            return 0;
        }
        let q = std::sync::Mutex::new(list);
        std::thread::scope(|s| {
            for _ in 0..threads.clamp(1, 32).min(n) {
                s.spawn(|| loop {
                    let item = { q.lock().unwrap().pop() };
                    let (pa, rel) = match item {
                        Some(x) => x,
                        None => break,
                    };
                    let pb = b.join(&rel);
                    match engine::hash_file(&pb, verify, 4 * 1024 * 1024) {
                        Err(_) => {
                            missing.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            println!("MANCANTE {}", rel.display());
                        }
                        Ok((hb, _)) => match engine::hash_file(&pa, verify, 4 * 1024 * 1024) {
                            Ok((ha, _)) => {
                                if ha != hb {
                                    mismatch.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                    println!("DIVERSO {}", rel.display());
                                }
                            }
                            Err(e) => {
                                mismatch.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                println!("ERRORE {}: {}", rel.display(), e);
                            }
                        },
                    }
                });
            }
        });
        let missing = missing.load(std::sync::atomic::Ordering::Relaxed);
        let mismatch = mismatch.load(std::sync::atomic::Ordering::Relaxed);
        println!(
            "Verifica {} su {} file: {} mancanti, {} diversi",
            verify.label(),
            n,
            missing,
            mismatch
        );
        return if missing == 0 && mismatch == 0 { 0 } else { 2 };
    }
    if ma.is_dir() != mb.is_dir() {
        println!("DIVERSO: una sorgente è una cartella e l'altra no");
        return 2;
    }
    if ma.len() != mb.len() {
        println!("DIVERSO: dimensione {} contro {}", fmt_bytes(ma.len()), fmt_bytes(mb.len()));
        return 2;
    }
    let ta = Instant::now();
    let ha = match engine::hash_file(a, verify, 4 * 1024 * 1024) {
        Ok((h, _)) => h,
        Err(e) => {
            eprintln!("Errore leggendo {}: {}", a.display(), e);
            return 1;
        }
    };
    let hb = match engine::hash_file(b, verify, 4 * 1024 * 1024) {
        Ok((h, _)) => h,
        Err(e) => {
            eprintln!("Errore leggendo {}: {}", b.display(), e);
            return 1;
        }
    };
    let secs = ta.elapsed().as_secs_f64();
    println!("A: {}  {}", engine::hex(&ha), a.display());
    println!("B: {}  {}", engine::hex(&hb), b.display());
    if ha == hb {
        println!(
            "UGUALI ({}, {}, letti {} in {} - {})",
            verify.label(),
            fmt_bytes(ma.len()),
            fmt_bytes(ma.len() * 2),
            fmt_eta(secs),
            fmt_speed(if secs > 0.0 { (ma.len() * 2) as f64 / secs } else { 0.0 })
        );
        0
    } else {
        println!("DIVERSI ({})", verify.label());
        2
    }
}

pub fn run(cli: Cli) -> i32 {
    match cli.cmd {
        None | Some(Cmd::Gui) => crate::gui::run_gui(),
        Some(Cmd::Copy(a)) => run_transfer(a, Mode::Copy),
        Some(Cmd::Move(a)) => run_transfer(a, Mode::Move),
        Some(Cmd::Hash { file, algo }) => cmd_hash(&file, algo),
        Some(Cmd::Verify { a, b, algo, threads }) => cmd_verify(&a, &b, algo, threads),
    }
}

/// Messaggio mostrato quando in CLI non ci sono progressi da mostrare.
#[allow(dead_code)]
pub fn eta_text(done: u64, total: u64, bps: f64) -> String {
    let rem = total.saturating_sub(done);
    fmt_eta(eta_secs(rem, bps))
}
