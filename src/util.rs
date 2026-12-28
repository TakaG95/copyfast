//! Funzioni di formattazione condivise tra GUI e CLI.

/// Sotto questa velocità (byte/s) la stima non è abbastanza stabile: meglio
/// mostrare "Calcolo..." che un tempo enorme o ballerino.
pub const MIN_ETA_BPS: f64 = 16.0 * 1024.0;

/// Formatta una quantità di byte in unità leggibili (base 1024).
pub fn fmt_bytes(b: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if b < 1024 {
        return format!("{} B", b);
    }
    let mut v = b as f64;
    let mut i = 0usize;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if v >= 100.0 {
        format!("{:.0} {}", v, UNITS[i])
    } else if v >= 10.0 {
        format!("{:.1} {}", v, UNITS[i])
    } else {
        format!("{:.2} {}", v, UNITS[i])
    }
}

/// Velocità in byte/s.
pub fn fmt_speed(bps: f64) -> String {
    if bps <= 0.0 {
        return "0 B/s".to_string();
    }
    format!("{}/s", fmt_bytes(bps as u64))
}

/// Durata in secondi in formato leggibile e arrotondato:
/// secondi sotto il minuto, minuti e secondi sotto l'ora, ore e minuti sopra.
pub fn fmt_eta(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "--:--".to_string();
    }
    let total = secs.round() as u64;
    if total < 60 {
        format!("{} s", total)
    } else if total < 3600 {
        let m = total / 60;
        let s = total % 60;
        if s == 0 {
            format!("{} min", m)
        } else {
            format!("{} min {} s", m, s)
        }
    } else {
        let h = total / 3600;
        let m = (total % 3600) / 60;
        if m == 0 {
            format!("{} h", h)
        } else {
            format!("{} h {:02} min", h, m)
        }
    }
}

/// ETA in secondi dato lo spazio rimanente e la velocità.
pub fn eta_secs(remaining_bytes: u64, bps: f64) -> f64 {
    if !bps.is_finite() || bps <= 1.0 {
        return f64::NAN;
    }
    remaining_bytes as f64 / bps
}

/// Testo pronto per la stima del tempo rimanente.
/// Mostra "In pausa" quando la copia è ferma, "Calcolo..." quando la velocità
/// è ancora troppo bassa o non stabile, altrimenti "restano ..." arrotondato.
pub fn eta_text(remaining_bytes: u64, bps: f64, paused: bool) -> String {
    if paused {
        return "In pausa".to_string();
    }
    if remaining_bytes == 0 {
        return "restano 0 s".to_string();
    }
    if !bps.is_finite() || bps < MIN_ETA_BPS {
        return "Calcolo...".to_string();
    }
    let secs = eta_secs(remaining_bytes, bps);
    if !secs.is_finite() {
        return "Calcolo...".to_string();
    }
    format!("restano {}", fmt_eta(secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_eta_is_human_readable_and_rounded() {
        assert_eq!(fmt_eta(f64::NAN), "--:--");
        assert_eq!(fmt_eta(-1.0), "--:--");
        assert_eq!(fmt_eta(0.0), "0 s");
        assert_eq!(fmt_eta(44.6), "45 s");
        assert_eq!(fmt_eta(59.6), "1 min");
        assert_eq!(fmt_eta(60.0), "1 min");
        assert_eq!(fmt_eta(125.0), "2 min 5 s");
        assert_eq!(fmt_eta(3600.0), "1 h");
        assert_eq!(fmt_eta(3720.0), "1 h 02 min");
        assert_eq!(fmt_eta(9000.0), "2 h 30 min");
    }

    #[test]
    fn eta_text_uses_clear_states() {
        assert_eq!(eta_text(1000, 0.0, true), "In pausa");
        assert_eq!(eta_text(1000, 1_000_000.0, true), "In pausa");
        assert_eq!(eta_text(1000, 0.0, false), "Calcolo...");
        assert_eq!(eta_text(1000, 100.0, false), "Calcolo...");
        assert_eq!(eta_text(0, 1_000_000.0, false), "restano 0 s");
        assert_eq!(eta_text(10_000_000, 1_000_000.0, false), "restano 10 s");
        assert_eq!(
            eta_text(100_000_000, 1_000_000.0, false),
            "restano 1 min 40 s"
        );
    }
}
