//! Funzioni di formattazione condivise tra GUI e CLI.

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

/// Durata in secondi come mm:ss oppure h:mm:ss.
pub fn fmt_eta(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "--:--".to_string();
    }
    let s = secs.ceil() as u64;
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{:02}:{:02}", m, sec)
    }
}

/// ETA in secondi dato lo spazio rimanente e la velocità.
pub fn eta_secs(remaining_bytes: u64, bps: f64) -> f64 {
    if bps <= 1.0 {
        return f64::NAN;
    }
    remaining_bytes as f64 / bps
}
