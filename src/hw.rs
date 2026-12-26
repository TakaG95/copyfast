//! Rilevamento hardware per i consigli sui preset (solo GUI, nessuna dipendenza esterna).
//!
//! Legge con le API di sistema di Windows:
//! - thread logici (`available_parallelism`) e core fisici (`GetLogicalProcessorInformation`);
//! - RAM totale (`GlobalMemoryStatusEx`);
//! - tipo di disco di un percorso (`GetDriveTypeW` + `IOCTL_STORAGE_QUERY_PROPERTY`:
//!   bus NVMe/USB e "seek penalty" per capire se e' un disco meccanico).
//!
//! Se una lettura fallisce non genera errori: i consigli diventano generici.

use std::path::{Component, Path, Prefix};

/// Tipo di disco ricavato dal volume.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiskKind {
    Nvme,
    Ssd,
    Hdd,
    /// Disco esterno su bus USB (non rimovibile, es. box o HDD/SSD USB).
    Usb,
    /// Unita' rimovibile (chiavetta USB, scheda SD).
    Removable,
    /// Percorso di rete (condivisione SMB).
    Network,
    Unknown,
}

impl DiskKind {
    pub fn label(self) -> &'static str {
        match self {
            DiskKind::Nvme => "NVMe",
            DiskKind::Ssd => "SSD",
            DiskKind::Hdd => "HDD",
            DiskKind::Usb => "disco USB esterno",
            DiskKind::Removable => "unita' rimovibile",
            DiskKind::Network => "rete",
            DiskKind::Unknown => "tipo sconosciuto",
        }
    }
}

/// Dati hardware letti all'avvio.
#[derive(Clone, Debug)]
pub struct Hardware {
    pub logical: usize,
    pub physical: usize,
    pub ram_bytes: u64,
    pub ok: bool,
}

impl Hardware {
    /// RAM totale in GiB (unita' usata da Windows per i "GB" dichiarati).
    pub fn ram_gib(&self) -> f32 {
        self.ram_bytes as f32 / (1024.0 * 1024.0 * 1024.0)
    }

    /// RAM leggibile, es. "15,7 GB".
    pub fn ram_text(&self) -> String {
        if self.ram_bytes == 0 {
            "RAM sconosciuta".to_string()
        } else {
            format!("{:.1} GB", self.ram_gib()).replace('.', ",")
        }
    }

    /// Riga unica con i valori rilevati, es. "8 thread · 4 core · 15,7 GB RAM".
    pub fn line(&self) -> String {
        if !self.ok {
            return "Hardware non rilevato: consigli generici".to_string();
        }
        let mut parts = vec![format!("{} thread", self.logical)];
        if self.physical > 0 && self.physical != self.logical {
            parts.push(format!("{} core", self.physical));
        }
        parts.push(format!("{} RAM", self.ram_text()));
        parts.join(" · ")
    }
}

/// Consigli per i 4 preset, calcolati sui dati reali.
pub struct Advice {
    /// Testo breve per Risparmio, Bilanciato, Veloce, Massimo (stesso ordine della GUI).
    pub lines: [String; 4],
    /// Indice del preset consigliato (0..3).
    pub recommended: usize,
    /// Motivazione di una riga per il preset consigliato.
    pub reason: String,
    /// Riga con core/RAM rilevati (o avviso generico).
    pub hw_line: String,
}

/// Thread dei 4 preset: stessi valori di `SpeedPreset::threads()` in engine.rs
/// (con fallback 4 se il numero di thread non e' leggibile, come `cpu_count`).
fn preset_threads(logical: usize) -> [usize; 4] {
    let l = if logical == 0 { 4 } else { logical };
    [1, l.clamp(1, 4), l.clamp(2, 8), l.clamp(4, 16)]
}

/// Buffer per thread dei 4 preset in MB (stessi valori di `SpeedPreset::buffer_bytes`).
const PRESET_BUFFER_MB: [usize; 4] = [1, 8, 16, 32];

/// Calcola i consigli per i preset in base a hardware e disco di destinazione.
pub fn advice(hw: &Hardware, dest: Option<DiskKind>) -> Advice {
    let th = preset_threads(hw.logical);
    let mem: [usize; 4] = [
        th[0] * PRESET_BUFFER_MB[0],
        th[1] * PRESET_BUFFER_MB[1],
        th[2] * PRESET_BUFFER_MB[2],
        th[3] * PRESET_BUFFER_MB[3],
    ];
    let ok = hw.ok;
    let logical = hw.logical.max(1);

    let lines: [String; 4] = if !ok {
        [
            format!("{} thread, {} MB di RAM: lascia il PC libero.", th[0], mem[0]),
            format!("{} thread, {} MB di RAM: buon equilibrio, PC fluido.", th[1], mem[1]),
            format!("{} thread, {} MB di RAM: più veloce, può rallentare il PC.", th[2], mem[2]),
            format!("{} thread, {} MB di RAM: molta CPU, il PC può rallentare.", th[3], mem[3]),
        ]
    } else {
        let bil = if th[1] >= logical {
            format!("{} thread (tutti i tuoi), {} MB di RAM: PC fluido.", th[1], mem[1])
        } else {
            format!("{} thread, {} MB di RAM: il PC resta fluido.", th[1], mem[1])
        };
        let vel = if th[2] >= logical {
            format!("{} thread (tutti i core), {} MB di RAM: può rallentare il PC.", th[2], mem[2])
        } else {
            format!("{} thread, {} MB di RAM: può rallentare il PC mentre copia.", th[2], mem[2])
        };
        let max = if th[3] >= logical {
            format!("{} thread (tutta la CPU), {} MB di RAM: il PC può rallentare molto.", th[3], mem[3])
        } else {
            format!("{} thread, {} MB di RAM: usa molta CPU, il PC può rallentare.", th[3], mem[3])
        };
        [format!("{} thread, {} MB di RAM: lascia il PC libero.", th[0], mem[0]), bil, vel, max]
    };

    let ram = hw.ram_gib();
    let fast_disk = matches!(dest, Some(DiskKind::Nvme) | Some(DiskKind::Ssd));
    let (recommended, reason) = if !ok {
        (1usize, "Scelta sicura: buon equilibrio tra velocità e PC libero.".to_string())
    } else if hw.logical <= 2 || ram < 3.5 {
        (0usize, format!("Poche risorse ({} thread, {}): meglio non caricare il PC.", hw.logical, hw.ram_text()))
    } else if hw.logical >= 16 && ram >= 30.0 && fast_disk {
        (3usize, format!("Macchina potente ({} thread, {}, disco veloce): Massimo è gestibile.", hw.logical, hw.ram_text()))
    } else if hw.logical >= 8 && ram >= 15.0 && fast_disk {
        (2usize, format!("{} thread, {} e disco veloce: Veloce è il più adatto.", hw.logical, hw.ram_text()))
    } else if fast_disk {
        (1usize, format!("{} thread e {}: Bilanciato è il miglior compromesso.", hw.logical, hw.ram_text()))
    } else {
        (1usize, format!("{} thread e {}: Bilanciato, con margine per il disco.", hw.logical, hw.ram_text()))
    };

    Advice { lines, recommended, reason, hw_line: hw.line() }
}

/// Hint quando la destinazione e' un disco lento o esterno: il limite e' il disco, non la CPU.
pub fn dest_hint(dest: Option<DiskKind>) -> Option<&'static str> {
    match dest? {
        DiskKind::Hdd => Some("Destinazione: HDD meccanico. Il limite è il disco, non la CPU: i preset più veloci non aiutano."),
        DiskKind::Usb => Some("Destinazione: disco esterno USB. Il limite è il disco o la porta USB, non la CPU."),
        DiskKind::Removable => Some("Destinazione: unità rimovibile (USB o scheda). Il limite è il supporto, non la CPU."),
        DiskKind::Network => Some("Destinazione in rete. Il limite è la rete, non la CPU."),
        _ => None,
    }
}

/// Riga con i dischi rilevati per sorgente e destinazione (solo quelli noti).
pub fn disk_line(src: Option<DiskKind>, dest: Option<DiskKind>) -> Option<String> {
    match (src, dest) {
        (Some(a), Some(b)) if a == b => Some(format!("Disco: {} (sorgente e destinazione)", a.label())),
        (Some(a), Some(b)) => Some(format!("Sorgente: {} · Destinazione: {}", a.label(), b.label())),
        (Some(a), None) => Some(format!("Sorgente: {}", a.label())),
        (None, Some(b)) => Some(format!("Destinazione: {}", b.label())),
        (None, None) => None,
    }
}

/// Legge i dati hardware del PC. Non fallisce mai: se una lettura non riesce, `ok` e' false.
pub fn detect() -> Hardware {
    let logical = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    let physical = platform::physical_cores().unwrap_or(0);
    let ram_bytes = platform::total_ram_bytes().unwrap_or(0);
    Hardware { logical, physical, ram_bytes, ok: logical > 0 && ram_bytes > 0 }
}

/// Chiave del volume di un percorso: "D:" per i dischi locali, "\\\\server\\share" per la rete.
pub fn root_key(path: &Path) -> Option<String> {
    let abs = if path.is_absolute() { path.to_path_buf() } else { std::env::current_dir().ok()?.join(path) };
    match abs.components().next()? {
        Component::Prefix(pre) => match pre.kind() {
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => Some(format!("{}:", (d as char).to_ascii_uppercase())),
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
                Some(format!("\\\\{}\\{}", server.to_string_lossy(), share.to_string_lossy()))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Tipo di disco per un percorso (None se il volume non e' identificabile).
pub fn disk_kind_for_path(path: &Path) -> Option<DiskKind> {
    let root = root_key(path)?;
    Some(platform::disk_kind(&root))
}

#[cfg(windows)]
mod platform {
    use super::DiskKind;
    use core::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalProcessorInformation(buffer: *mut c_void, len: *mut u32) -> i32;
        fn GlobalMemoryStatusEx(buf: *mut MemoryStatusEx) -> i32;
        fn GetDriveTypeW(root: *const u16) -> u32;
        fn CreateFileW(
            name: *const u16,
            access: u32,
            share: u32,
            sec: *mut c_void,
            disposition: u32,
            flags: u32,
            template: *mut c_void,
        ) -> *mut c_void;
        fn DeviceIoControl(
            h: *mut c_void,
            code: u32,
            in_buf: *mut c_void,
            in_len: u32,
            out_buf: *mut c_void,
            out_len: u32,
            returned: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }

    /// SYSTEM_LOGICAL_PROCESSOR_INFORMATION (x64): 32 byte.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Slpi {
        processor_mask: usize,
        relationship: u32,
        _pad: u32,
        _data: [u64; 2],
    }

    #[repr(C)]
    struct MemoryStatusEx {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Core fisici: una voce con Relationship = RelationProcessorCore (0) per ogni core.
    pub fn physical_cores() -> Option<usize> {
        const RELATION_PROCESSOR_CORE: u32 = 0;
        unsafe {
            let mut len: u32 = 0;
            GetLogicalProcessorInformation(std::ptr::null_mut(), &mut len);
            if len == 0 {
                return None;
            }
            let size = std::mem::size_of::<Slpi>();
            let n = len as usize / size;
            if n == 0 {
                return None;
            }
            let mut buf: Vec<Slpi> = vec![Slpi { processor_mask: 0, relationship: 0, _pad: 0, _data: [0; 2] }; n];
            if GetLogicalProcessorInformation(buf.as_mut_ptr() as *mut c_void, &mut len) == 0 {
                return None;
            }
            let count = buf.iter().take(len as usize / size).filter(|s| s.relationship == RELATION_PROCESSOR_CORE).count();
            if count > 0 { Some(count) } else { None }
        }
    }

    pub fn total_ram_bytes() -> Option<u64> {
        let mut m = MemoryStatusEx {
            dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
            dw_memory_load: 0,
            ull_total_phys: 0,
            ull_avail_phys: 0,
            ull_total_page_file: 0,
            ull_avail_page_file: 0,
            ull_total_virtual: 0,
            ull_avail_virtual: 0,
            ull_avail_extended_virtual: 0,
        };
        let ok = unsafe { GlobalMemoryStatusEx(&mut m) };
        if ok != 0 && m.ull_total_phys > 0 { Some(m.ull_total_phys) } else { None }
    }

    /// Tipo di disco del volume indicato da `root` ("D:" oppure "\\\\server\\share").
    pub fn disk_kind(root: &str) -> DiskKind {
        const DRIVE_REMOVABLE: u32 = 2;
        const DRIVE_FIXED: u32 = 3;
        const DRIVE_REMOTE: u32 = 4;
        const DRIVE_CDROM: u32 = 5;
        // IOCTL_STORAGE_QUERY_PROPERTY = CTL_CODE(IOCTL_STORAGE_BASE=0x2d, 0x0500, METHOD_BUFFERED, FILE_ANY_ACCESS)
        const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
        const BUS_USB: u32 = 7;
        const BUS_NVME: u32 = 17;

        let mut root_path = root.to_string();
        if !root_path.ends_with('\\') {
            root_path.push('\\');
        }
        let wroot = wide(&root_path);
        let dtype = unsafe { GetDriveTypeW(wroot.as_ptr()) };
        if dtype == DRIVE_REMOTE {
            return DiskKind::Network;
        }
        if dtype == DRIVE_REMOVABLE {
            return DiskKind::Removable;
        }
        if dtype != DRIVE_FIXED && dtype != DRIVE_CDROM {
            return DiskKind::Unknown;
        }
        // Nome dispositivo del volume: "\\.\D:" oppure "\\.\UNC\server\share".
        let device = if let Some(unc) = root.strip_prefix("\\\\") {
            format!("\\\\.\\UNC\\{}", unc)
        } else {
            format!("\\\\.\\{}", root)
        };
        let wdev = wide(&device);
        // Accesso 0: basta per interrogare le proprieta' del volume senza diritti di admin.
        let handle = unsafe {
            CreateFileW(wdev.as_ptr(), 0, 3 /* FILE_SHARE_READ | FILE_SHARE_WRITE */, std::ptr::null_mut(), 3 /* OPEN_EXISTING */, 0, std::ptr::null_mut())
        };
        if handle.is_null() || handle as isize == -1 {
            return DiskKind::Unknown;
        }

        // 1) STORAGE_DEVICE_PROPERTY (PropertyId 0): BusType e supporto rimovibile.
        let mut bus: u32 = 0;
        let mut desc = [0u8; 512];
        let mut query = [0u8; 12];
        let mut got: u32 = 0;
        let ok_bus = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                query.as_mut_ptr() as *mut c_void,
                query.len() as u32,
                desc.as_mut_ptr() as *mut c_void,
                desc.len() as u32,
                &mut got,
                std::ptr::null_mut(),
            )
        };
        if ok_bus != 0 && got >= 32 {
            bus = u32::from_le_bytes([desc[28], desc[29], desc[30], desc[31]]);
        }

        // 2) DEVICE_SEEK_PENALTY_DESCRIPTOR (PropertyId 7): true = disco rotazionale.
        let mut seek_penalty: Option<bool> = None;
        let mut q2 = [0u8; 12];
        q2[0..4].copy_from_slice(&7u32.to_le_bytes());
        let mut sp = [0u8; 16];
        let ok_seek = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                q2.as_mut_ptr() as *mut c_void,
                q2.len() as u32,
                sp.as_mut_ptr() as *mut c_void,
                sp.len() as u32,
                &mut got,
                std::ptr::null_mut(),
            )
        };
        if ok_seek != 0 && got >= 9 {
            seek_penalty = Some(sp[8] != 0);
        }
        unsafe {
            CloseHandle(handle);
        }

        if bus == BUS_USB {
            return DiskKind::Usb;
        }
        match seek_penalty {
            Some(true) => DiskKind::Hdd,
            Some(false) => {
                if bus == BUS_NVME {
                    DiskKind::Nvme
                } else {
                    DiskKind::Ssd
                }
            }
            None => {
                if bus == BUS_NVME {
                    DiskKind::Nvme
                } else {
                    DiskKind::Unknown
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::DiskKind;

    pub fn physical_cores() -> Option<usize> {
        None
    }
    pub fn total_ram_bytes() -> Option<u64> {
        None
    }
    pub fn disk_kind(_root: &str) -> DiskKind {
        DiskKind::Unknown
    }
}
