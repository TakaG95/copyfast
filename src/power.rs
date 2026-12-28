//! Blocco di stand-by e spegnimento schermo durante le copie.
//!
//! Usa `SetThreadExecutionState` con `ES_CONTINUOUS | ES_SYSTEM_REQUIRED |
//! ES_DISPLAY_REQUIRED` su un thread dedicato che resta vivo finché la copia è
//! in corso. Il blocco non dipende dal fuoco della finestra: è per-thread e
//! vale anche se la finestra è in secondo piano. Viene rilasciato con
//! `ES_CONTINUOUS` quando l'ultima guardia viene chiusa (fine, annullamento o
//! errore della copia, pausa compresa perché la guardia resta attiva).
//! Se il processo termina (anche per panico), Windows rilascia da solo lo stato
//! del thread; in più l'hook di panico chiama `release_all()`.

use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;

#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

struct ActiveBlock {
    count: usize,
    stop: Option<Sender<()>>,
}

static STATE: Mutex<Option<ActiveBlock>> = Mutex::new(None);

/// Guardia RAII: chi la tiene impedisce stand-by e spegnimento dello schermo.
pub struct SleepGuard {
    released: bool,
}

impl SleepGuard {
    /// Attiva il blocco (o incrementa il conteggio se già attivo).
    pub fn acquire() -> SleepGuard {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_mut() {
            Some(active) => {
                active.count += 1;
            }
            None => {
                let stop = spawn_blocker();
                *guard = Some(ActiveBlock { count: 1, stop });
            }
        }
        SleepGuard { released: false }
    }

    /// Rilascia questa guardia; se è l'ultima, toglie il blocco al sistema.
    pub fn release(mut self) {
        self.release_inner();
    }

    fn release_inner(&mut self) {
        if self.released {
            return;
        }
        self.released = true;
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let stop = {
            let Some(active) = guard.as_mut() else { return };
            active.count = active.count.saturating_sub(1);
            if active.count > 0 {
                return;
            }
            active.stop.take()
        };
        *guard = None;
        drop(guard);
        if let Some(tx) = stop {
            let _ = tx.send(());
        }
    }
}

impl Drop for SleepGuard {
    fn drop(&mut self) {
        self.release_inner();
    }
}

/// Indica se il blocco stand-by è attivo in questo momento.
pub fn is_blocked() -> bool {
    STATE
        .lock()
        .map(|g| g.as_ref().map(|a| a.count > 0).unwrap_or(false))
        .unwrap_or(false)
}

/// Ultimo esito della chiamata `SetThreadExecutionState` (true = riuscita).
pub fn last_api_ok() -> bool {
    LAST_API_OK.load(std::sync::atomic::Ordering::SeqCst)
}

/// Rilascia tutte le guardie (usato dall'hook di panico e alla chiusura).
pub fn release_all() {
    let stop = {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        guard.take().and_then(|a| a.stop)
    };
    if let Some(tx) = stop {
        let _ = tx.send(());
        // Lascia al thread il tempo di chiamare SetThreadExecutionState(ES_CONTINUOUS).
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
}

/// Installa l'hook di panico che rilascia sempre il blocco prima di uscire.
/// Va chiamato una volta all'avvio (GUI e CLI).
pub fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        release_all();
        prev(info);
    }));
}

static LAST_API_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Thread dedicato: imposta il blocco e resta in attesa del segnale di rilascio.
/// Lo stato di esecuzione di Windows è per-thread: tenere vivo questo thread
/// mantiene il blocco attivo anche se la finestra non ha il fuoco.
fn spawn_blocker() -> Option<Sender<()>> {
    let (tx, rx) = channel::<()>();
    let (ready_tx, ready_rx) = channel::<bool>();
    let started = std::thread::Builder::new()
        .name("copyfast-sleep-block".into())
        .spawn(move || {
            let ok = platform::block_call();
            let _ = ready_tx.send(ok);
            let _ = rx.recv();
            if ok {
                platform::release_call();
            }
        })
        .is_ok();
    if !started {
        return None;
    }
    let ok = ready_rx.recv().unwrap_or(false);
    LAST_API_OK.store(ok, std::sync::atomic::Ordering::SeqCst);
    if ok {
        Some(tx)
    } else {
        // Il thread termina appena `tx` viene perso; comunque niente blocco.
        drop(tx);
        None
    }
}

#[cfg(windows)]
mod platform {
    pub const ES_CONTINUOUS: u32 = 0x8000_0000;
    pub const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    pub const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }

    pub fn block_call() -> bool {
        unsafe {
            SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) != 0
        }
    }

    pub fn release_call() -> bool {
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) != 0 }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn block_call() -> bool {
        true
    }
    pub fn release_call() -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_blocks_and_releases() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        release_all();
        assert!(!is_blocked());
        let g = SleepGuard::acquire();
        assert!(is_blocked());
        assert!(last_api_ok(), "SetThreadExecutionState deve riuscire");
        drop(g);
        assert!(!is_blocked());
    }

    #[test]
    fn nested_guards_keep_block_until_last() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        release_all();
        let a = SleepGuard::acquire();
        let b = SleepGuard::acquire();
        drop(a);
        assert!(is_blocked());
        drop(b);
        assert!(!is_blocked());
    }

    #[test]
    fn panic_releases_guard() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        release_all();
        let res = std::panic::catch_unwind(|| {
            let _g = SleepGuard::acquire();
            panic!("prova rilascio su panico");
        });
        assert!(res.is_err());
        assert!(!is_blocked());
    }

    #[test]
    fn release_all_clears_block() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        release_all();
        let _a = SleepGuard::acquire();
        let _b = SleepGuard::acquire();
        assert!(is_blocked());
        release_all();
        assert!(!is_blocked());
    }
}
