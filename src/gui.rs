//! Interfaccia grafica di CopyFast - tema "Moderno".
//!
//! Rampa neutra scura "ink" (#0E131E, #171C27, #1B202B, #252A35, #090E19),
//! accent arancione (#F46A12 / testo chiaro #FFB693), blu terziario per la
//! destinazione (#009AF3 / #99CBFF). Superfici con profondita' (luce in alto,
//! ombra in basso), pillole e raggi generosi, testi in sentence case.
//! Struttura: barra superiore con marchio e pillola Operazione, colonna
//! "Preset velocita'", Sorgente -> Destinazione, dock azioni con opzioni
//! avanzate, coda con righe di trasferimento. Il momento ricco e' lo strumento
//! del trasferimento attivo: velocita' in cifre grandi e traccia live dei
//! campioni reali di `shared.speed_bps`.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Margin, Rect, Sense,
    Stroke, StrokeKind, Ui,
};

use crate::engine::{
    self, JobHandle, JobReport, JobSpec, Mode, SpeedPreset, Verify, PH_CLEANUP, PH_COPY, PH_SCAN,
    PH_VERIFY,
};
use crate::hw;
use crate::power;
use crate::util::{eta_text, fmt_bytes, fmt_eta, fmt_speed};
use crate::ui_kit::*;

// ------------------------------------------------------------ palette "Moderno"






// ------------------------------------------------------------ logo e font

const TRACE_MAX: usize = 150; // ~30 s a 200 ms per campione




// ------------------------------------------------------------ profondita' e helper di disegno






// ------------------------------------------------------------ controlli disegnati a mano








/// Controllo segmentato (scelta singola) dentro un pozzetto. Ritorna true se cambia.
fn segmented<T: PartialEq + Copy>(ui: &mut Ui, current: &mut T, opts: &[(T, &str)]) -> bool {
    let font = f_ui(12.5);
    let seg_h = 26.0;
    let pad = 4.0;
    let pad_x = 14.0;
    let widths: Vec<f32> = opts
        .iter()
        .map(|(_, l)| ui.painter().layout_no_wrap((*l).to_string(), font.clone(), TEXT).size().x + pad_x * 2.0)
        .collect();
    let total_w: f32 = widths.iter().sum::<f32>() + pad * 2.0;
    let (track, _) = ui.allocate_exact_size(vec2(total_w, seg_h + pad * 2.0), Sense::hover());
    depth_well(ui.painter(), track, 17);
    let mut x = track.left() + pad;
    let mut changed = false;
    for (i, (val, label)) in opts.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(x, track.top() + pad), vec2(widths[i], seg_h));
        let selected = *current == *val;
        let resp = ui
            .interact(rect, ui.scope_id().with(("seg", label, i)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let hovered = resp.hovered();
        let fill = if selected {
            if hovered { ORANGE_HOVER } else { ORANGE }
        } else if hovered {
            SURFACE_HI
        } else {
            Color32::TRANSPARENT
        };
        if fill != Color32::TRANSPARENT {
            let r = CornerRadius::same(13);
            if selected {
                ui.painter().rect_filled(rect.translate(vec2(0.0, 2.0)), r, Color32::from_black_alpha(50));
            }
            ui.painter().rect_filled(rect, r, fill);
        }
        let col = if selected { ON_PRIMARY } else if hovered { TEXT } else { TEXT2 };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, *label, font.clone(), col);
        if resp.clicked() && !selected {
            *current = *val;
            changed = true;
        }
        x += widths[i];
    }
    changed
}

/// Pillola di scelta singola per la barra superiore (Operazione): ritorna true se cambia.
/// L'evidenziazione scorre con un breve movimento tra Copia e Sposta.
#[allow(clippy::too_many_arguments)]
fn op_pill<T: PartialEq + Copy>(
    ui: &mut Ui,
    current: &mut T,
    opts: &[(T, &str, &str)],
    ax: &mut f32,
    aw: &mut f32,
    tx: &mut f32,
    tw_out: &mut f32,
    dt: f32,
) -> bool {
    let pad = 4.0;
    let font = f_ui(13.0);
    let widths: Vec<f32> = opts
        .iter()
        .map(|(_, l, _)| ui.painter().layout_no_wrap((*l).to_string(), font.clone(), TEXT).size().x + 20.0 + 22.0)
        .collect();
    let seg_h = 30.0;
    let total_w: f32 = widths.iter().sum::<f32>() + pad * 2.0;
    let (track, _) = ui.allocate_exact_size(vec2(total_w, seg_h + pad * 2.0), Sense::hover());
    depth_pill(ui.painter(), track, SURFACE_LOW);
    let mut xs = Vec::with_capacity(opts.len());
    let mut x = track.left() + pad;
    for w in &widths {
        xs.push(x);
        x += *w;
    }
    let sel_idx = opts.iter().position(|(v, _, _)| *v == *current).unwrap_or(0);
    *tx = xs[sel_idx];
    *tw_out = widths[sel_idx];
    if *aw <= 0.0 {
        *ax = *tx;
        *aw = *tw_out;
    } else {
        approach(ax, *tx, dt, 20.0);
        approach(aw, *tw_out, dt, 20.0);
    }
    let p = ui.painter().clone();
    let rr = CornerRadius::same(15);
    // pillola selezionata scorrevole
    let hl = Rect::from_min_size(pos2(*ax, track.top() + pad), vec2(*aw, seg_h));
    p.rect_filled(hl.translate(vec2(0.0, 3.0)), rr, Color32::from_rgba_unmultiplied(0xF4, 0x6A, 0x12, 70));
    p.rect_filled(hl, rr, PRIMARY);
    let top = Rect::from_min_max(hl.min + vec2(12.0, 1.0), pos2(hl.max.x - 12.0, hl.min.y + 2.0));
    p.rect_filled(top, 0.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 90));
    let mut changed = false;
    for (i, (val, label, ic)) in opts.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(xs[i], track.top() + pad), vec2(widths[i], seg_h));
        let selected = i == sel_idx;
        let resp = ui
            .interact(rect, ui.scope_id().with(("op", label, i)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let hovered = resp.hovered();
        let pressed = hovered && ui.input(|i| i.pointer.primary_down());
        if hovered && !selected {
            p.rect_filled(rect, rr, if pressed { SURFACE_HIGHEST } else { SURFACE_HI });
        }
        let dy = if selected { 0.0 } else if pressed { 1.0 } else if hovered { -1.0 } else { 0.0 };
        let col = if selected { ON_PRIMARY } else if hovered { TEXT } else { TEXT2 };
        let c = rect.center() + vec2(0.0, dy);
        let tw = p.layout_no_wrap((*label).to_string(), font.clone(), col).size().x;
        let x0 = c.x - (tw + 22.0) * 0.5;
        draw_icon_at(&p, ic, pos2(x0 + 8.0, c.y), col, 16.0);
        p.text(pos2(x0 + 22.0, c.y), Align2::LEFT_CENTER, *label, font.clone(), col);
        if resp.clicked() && !selected {
            *current = *val;
            changed = true;
        }
    }
    changed
}








/// Trama della velocita' live: linea arancio su griglia silenziosa, vero dato misurato.
fn throughput_trace(p: &egui::Painter, rect: Rect, samples: &VecDeque<f32>) {
    let p = p.with_clip_rect(rect);
    for i in 0..3 {
        let y = rect.top() + rect.height() * (i as f32 / 2.0);
        p.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(1.0, Color32::from_rgb(0x22, 0x27, 0x32)));
    }
    if samples.len() < 2 {
        p.text(rect.center(), Align2::CENTER_CENTER, "In attesa dei primi campioni", f_ui(12.0), MUTED);
        return;
    }
    let peak = samples.iter().cloned().fold(0.0f32, f32::max).max(1.0);
    let scale = peak * 1.15;
    let pts: Vec<egui::Pos2> = samples
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + rect.width() * (i as f32 / (TRACE_MAX - 1) as f32);
            let y = rect.bottom() - rect.height() * (v / scale).clamp(0.0, 1.0) * 0.92;
            pos2(x, y)
        })
        .collect();
    let last = pts[pts.len() - 1];
    p.add(egui::Shape::line(pts.clone(), Stroke::new(2.0, ORANGE)));
    p.circle_filled(last, 3.0, PRIMARY);
    p.circle_filled(last, 1.4, ORANGE);
    p.text(
        pos2(rect.left() + 4.0, rect.top() + 2.0),
        Align2::LEFT_TOP,
        fmt_speed(peak as f64),
        f_mono(11.0),
        MUTED,
    );
    p.text(
        pos2(rect.right() - 2.0, rect.bottom() - 2.0),
        Align2::RIGHT_BOTTOM,
        "30 s",
        f_mono(11.0),
        MUTED,
    );
}

fn status_dot(p: &egui::Painter, c: egui::Pos2, color: Color32, r: f32) {
    p.circle_filled(c, r + 3.0, color.gamma_multiply(0.28));
    p.circle_filled(c, r, color);
}

// ------------------------------------------------------------ animazioni (solo GUI, mai il motore)





/// Icona "scambia" con due frecce opposte, ruotabile (animazione al clic).
fn draw_swap_icon(p: &egui::Painter, c: egui::Pos2, color: Color32, size: f32, angle: f32) {
    let r = size * 0.5;
    let (s, co) = angle.sin_cos();
    let rot = |x: f32, y: f32| -> egui::Pos2 { c + vec2(x * co - y * s, x * s + y * co) };
    let st = Stroke::new(1.9, color);
    // freccia in alto: verso destra
    let a0 = rot(-r * 0.58, -r * 0.26);
    let a1 = rot(r * 0.58, -r * 0.26);
    p.line_segment([a0, a1], st);
    p.line_segment([a1, rot(r * 0.22, -r * 0.58)], st);
    p.line_segment([a1, rot(r * 0.22, r * 0.06)], st);
    // freccia in basso: verso sinistra
    let b0 = rot(r * 0.58, r * 0.26);
    let b1 = rot(-r * 0.58, r * 0.26);
    p.line_segment([b0, b1], st);
    p.line_segment([b1, rot(-r * 0.22, -r * 0.06)], st);
    p.line_segment([b1, rot(-r * 0.22, r * 0.58)], st);
}

// ------------------------------------------------------------ stato dell'app

enum JobState {
    Queued,
    Running(JobHandle),
    Done(JobReport),
}

struct Entry {
    id: usize,
    born: Instant,
    title: String,
    meta: String,
    spec: JobSpec,
    state: JobState,
}

#[derive(Clone, Copy, PartialEq)]
enum ToastKind {
    Ok,
    Info,
    Error,
}

struct Toast {
    text: String,
    kind: ToastKind,
    born: Instant,
}

/// Dati di una riga della coda, gia' estratti per il disegno.
#[derive(Clone)]
struct RowView {
    id: usize,
    born: Instant,
    title: String,
    meta: String,
    frac: f32,
    line: String,
    status: String,
    done_bytes: u64,
    done_secs: f32,
    running: bool,
    paused: bool,
    verifying: bool,
    done: bool,
    badge: String,
    badge_primary: bool,
}

/// Riga in uscita: resta per ~220 ms mentre si chiude con dissolvenza.
struct Ghost {
    view: RowView,
    born: Instant,
}

pub struct CopyFastApp {
    sources: Vec<PathBuf>,
    src_input: String,
    dest_input: String,
    mode: Mode,
    verify: Verify,
    preset: SpeedPreset,
    threads: usize,
    buffer_mb: usize,
    resume: bool,
    advanced: bool,
    queue: Vec<Entry>,
    active: Option<usize>,
    next_id: usize,
    tx: Sender<(usize, JobReport)>,
    rx: Receiver<(usize, JobReport)>,
    last_report: Option<(String, JobReport)>,
    trace: VecDeque<f32>,
    trace_at: Instant,
    logo: Option<egui::TextureHandle>,
    // animazioni: aggiornate in logic() a partire da tempo e stato reali
    active_t: f32,
    summary_t: f32,
    adv_t: f32,
    drop_t: f32,
    flow_t: f32,
    preset_t: [f32; 4],
    custom_t: f32,
    op_x: f32,
    op_w: f32,
    op_tx: f32,
    op_tw: f32,
    swap_at: Option<Instant>,
    smooth: HashMap<usize, (f32, f64)>,
    toast: Option<Toast>,
    ghosts: Vec<Ghost>,
    // Blocco stand-by attivo finché c'è un trasferimento in corso.
    sleep: Option<power::SleepGuard>,
    // hardware rilevato all'avvio e cache del tipo di disco per volume (es. "D:")
    hw: hw::Hardware,
    disk_cache: HashMap<String, hw::DiskKind>,
}

impl CopyFastApp {
    fn new(cc: &eframe::CreationContext<'_>) -> CopyFastApp {
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);
        let logo = Some(cc.egui_ctx.load_texture(
            "copyfast-logo",
            egui::ColorImage::from_rgba_unmultiplied([256, 256], LOGO_RGBA),
            egui::TextureOptions::LINEAR,
        ));
        let (tx, rx) = channel();
        let preset = SpeedPreset::Bilanciato;
        CopyFastApp {
            sources: Vec::new(),
            src_input: String::new(),
            dest_input: String::new(),
            mode: Mode::Copy,
            verify: Verify::Blake3,
            preset,
            threads: preset.threads(),
            buffer_mb: preset.buffer_bytes() / (1024 * 1024),
            resume: true,
            advanced: false,
            queue: Vec::new(),
            active: None,
            next_id: 1,
            tx,
            rx,
            last_report: None,
            trace: VecDeque::with_capacity(TRACE_MAX),
            trace_at: Instant::now(),
            logo,
            active_t: 0.0,
            summary_t: 0.0,
            adv_t: 0.0,
            drop_t: 0.0,
            flow_t: flow_height(0),
            preset_t: [0.0, 1.0, 0.0, 0.0],
            custom_t: 0.0,
            op_x: 0.0,
            op_w: 0.0,
            op_tx: 0.0,
            op_tw: 0.0,
            swap_at: None,
            smooth: HashMap::new(),
            toast: None,
            ghosts: Vec::new(),
            sleep: None,
            hw: hw::detect(),
            disk_cache: HashMap::new(),
        }
    }

    /// Tipo di disco di un percorso, con cache per volume (una sola lettura per unità).
    fn disk_kind_cached(&mut self, path: &Path) -> Option<hw::DiskKind> {
        let key = hw::root_key(path)?;
        let kind = if let Some(k) = self.disk_cache.get(&key) {
            *k
        } else {
            let k = hw::disk_kind_for_path(path).unwrap_or(hw::DiskKind::Unknown);
            self.disk_cache.insert(key, k);
            k
        };
        if kind == hw::DiskKind::Unknown {
            None
        } else {
            Some(kind)
        }
    }

    fn add_source(&mut self, p: PathBuf) -> bool {
        let s = p.to_string_lossy().to_string();
        if s.trim().is_empty() {
            return false;
        }
        let p = PathBuf::from(s.trim());
        if self.sources.iter().any(|x| x == &p) {
            return false;
        }
        self.sources.push(p);
        true
    }

    fn show_toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        self.toast = Some(Toast {
            text: text.into(),
            kind,
            born: Instant::now(),
        });
    }

    fn commit_source_input(&mut self) {
        let txt = self.src_input.trim().trim_matches('"').to_string();
        if !txt.is_empty() {
            let p = PathBuf::from(&txt);
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| txt.clone());
            if self.add_source(p) {
                self.show_toast(format!("Aggiunto: {}", name), ToastKind::Ok);
            } else {
                self.show_toast(format!("Già presente: {}", name), ToastKind::Info);
            }
            self.src_input.clear();
        }
    }

    fn set_notice(&mut self, msg: &str, error: bool) {
        let kind = if error { ToastKind::Error } else { ToastKind::Info };
        self.show_toast(msg, kind);
    }

    fn swap_paths(&mut self) {
        let dest = self.dest_input.trim().trim_matches('"').to_string();
        if self.sources.len() == 1 && !dest.is_empty() {
            // Una sola sorgente gia' aggiunta: scambia quella con la destinazione.
            let old = self.sources[0].clone();
            self.sources[0] = PathBuf::from(dest);
            self.dest_input = old.display().to_string();
            self.src_input.clear();
            self.show_toast("Sorgente e destinazione scambiate", ToastKind::Info);
        } else if self.sources.is_empty() {
            std::mem::swap(&mut self.src_input, &mut self.dest_input);
            self.show_toast("Sorgente e destinazione scambiate", ToastKind::Info);
        } else {
            self.show_toast("Con più sorgenti, rimuovine finché ne resta una per scambiare", ToastKind::Info);
        }
        self.swap_at = Some(Instant::now());
    }

    fn add_job(&mut self) {
        self.commit_source_input();
        if self.sources.is_empty() {
            self.set_notice("Aggiungi almeno una sorgente", true);
            return;
        }
        let dest = self.dest_input.trim().trim_matches('"').to_string();
        if dest.is_empty() {
            self.set_notice("Indica la cartella di destinazione", true);
            return;
        }
        let mut spec = JobSpec::new(self.sources.clone(), PathBuf::from(&dest));
        spec.mode = self.mode;
        spec.verify = self.verify;
        spec.threads = self.threads.clamp(1, 32);
        spec.buffer_bytes = self.buffer_mb.clamp(1, 256) * 1024 * 1024;
        spec.resume = self.resume;
        let names = self
            .sources
            .iter()
            .map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| p.display().to_string())
            })
            .collect::<Vec<_>>()
            .join(", ");
        let title = names;
        let id = self.next_id;
        self.next_id += 1;
        let meta = format!("{} -> {}", self.sources[0].display(), dest);
        self.queue.push(Entry {
            id,
            born: Instant::now(),
            title: title.clone(),
            meta,
            spec,
            state: JobState::Queued,
        });
        self.show_toast(format!("Aggiunto alla coda: {}", truncate_str(&title, 48)), ToastKind::Info);
    }

    fn start_next(&mut self) {
        if self.active.is_some() {
            return;
        }
        let idx = self.queue.iter().position(|e| matches!(e.state, JobState::Queued));
        if let Some(idx) = idx {
            let spec = self.queue[idx].spec.clone();
            let id = self.queue[idx].id;
            let tx = self.tx.clone();
            let handle = engine::spawn_job(spec, move |report| {
                let _ = tx.send((id, report));
            });
            self.queue[idx].state = JobState::Running(handle);
            self.active = Some(idx);
            self.trace.clear();
            self.trace_at = Instant::now() - Duration::from_millis(200);
        }
    }

    fn poll_channel(&mut self) {
        while let Ok((id, report)) = self.rx.try_recv() {
            if let Some(idx) = self.queue.iter().position(|e| e.id == id) {
                let title = self.queue[idx].title.clone();
                self.queue[idx].state = JobState::Done(report.clone());
                if self.active == Some(idx) {
                    self.active = None;
                }
                let (msg, kind) = if report.cancelled {
                    (format!("Annullato: {}", truncate_str(&title, 48)), ToastKind::Info)
                } else if report.failed_files > 0 || !report.errors.is_empty() {
                    (format!("Completato con errori: {}", truncate_str(&title, 48)), ToastKind::Error)
                } else if report.verify != Verify::None {
                    (format!("Verifica superata: {} · {}", truncate_str(&title, 40), fmt_eta(report.active.as_secs_f64())), ToastKind::Ok)
                } else {
                    (format!("Completato: {} · {}", truncate_str(&title, 40), fmt_eta(report.active.as_secs_f64())), ToastKind::Ok)
                };
                self.show_toast(msg, kind);
                self.last_report = Some((title, report));
            }
        }
    }
}

// ------------------------------------------------------------ disegno delle sezioni

impl CopyFastApp {
    fn top_bar(&mut self, ui: &mut Ui) {
        let full = ui.available_rect_before_wrap();
        let (bar, _) = ui.allocate_exact_size(vec2(full.width(), 52.0), Sense::hover());
        // Brand a sinistra: logo 44px con ombra, "CopyFast" (Fast in corsivo arancio), sottotitolo.
        let mut x = bar.left();
        if let Some(tex) = &self.logo {
            let r = Rect::from_min_size(pos2(x, bar.top() + 2.0), vec2(44.0, 44.0));
            let p = ui.painter();
            p.rect_filled(r.translate(vec2(0.0, 4.0)).expand(2.0), CornerRadius::same(14), Color32::from_black_alpha(90));
            p.image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            x += 56.0;
        }
        let p = ui.painter().clone();
        let base = bar.top() + 22.0;
        let w1 = p.layout_no_wrap("Copy".into(), f_semi(21.0), TEXT).size().x;
        p.text(pos2(x, base), Align2::LEFT_CENTER, "Copy", f_semi(21.0), TEXT);
        // "Fast" in corsivo arancio: Segoe UI corsivo non caricato -> usiamo semibold arancio.
        p.text(pos2(x + w1, base), Align2::LEFT_CENTER, "Fast", f_semi(21.0), ORANGE);
        let w2 = p.layout_no_wrap("Fast".into(), f_semi(21.0), TEXT).size().x;
        p.text(pos2(x + w1 + w2 + 10.0, base + 1.0), Align2::LEFT_CENTER, "x64 · portable", f_mono(11.5), MUTED);
        // Tratto arancione sotto il marchio (firma del logo)
        let sx = x + 2.0;
        let sy = bar.top() + 34.0;
        let mut prev = pos2(sx, sy);
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let pt = pos2(sx + 96.0 * t, sy + ((t * std::f32::consts::PI).sin()) * 2.6);
            p.line_segment([prev, pt], Stroke::new(2.2, ORANGE));
            prev = pt;
        }
        p.text(pos2(x + 2.0, bar.top() + 39.0), Align2::LEFT_TOP, "Trasferimento ad alta velocità", f_ui(11.5), TEXT2);

        // Pillola Operazione al centro
        let pill_w = 186.0;
        let pill_rect = Rect::from_center_size(pos2(bar.center().x, bar.center().y), vec2(pill_w, 38.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(pill_rect)
                .layout(egui::Layout::left_to_right(Align::Center)),
        );
        let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.001, 0.1);
        op_pill(
            &mut child,
            &mut self.mode,
            &[(Mode::Copy, "Copia", "copy"), (Mode::Move, "Sposta", "move")],
            &mut self.op_x,
            &mut self.op_w,
            &mut self.op_tx,
            &mut self.op_tw,
            dt,
        );

        // Stato motore + controlli finestra a destra
        let mut right = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(pos2(bar.right() - 340.0, bar.top()), bar.right_bottom()))
                .layout(egui::Layout::right_to_left(Align::Center)),
        );
        let close = btn_ghost(&mut right, "Chiudi", 30.0, MUTED, true);
        if close.clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // pallino motore
        let rp = right.painter().clone();
        let st_rect = Rect::from_center_size(pos2(bar.right() - 210.0, bar.center().y), vec2(132.0, 30.0));
        depth_pill(&rp, st_rect, SURFACE_LOW);
        let t = self.active_t.clamp(0.0, 1.0);
        let col = mix(ORANGE, PRIMARY, t);
        let pulse = 3.5 + 0.6 * t;
        status_dot(&rp, pos2(st_rect.left() + 16.0, st_rect.center().y), col, pulse);
        let status_txt = if t > 0.5 { "Trasferimento attivo" } else { "Motore pronto" };
        rp.text(pos2(st_rect.left() + 28.0, st_rect.center().y), Align2::LEFT_CENTER, status_txt, f_mono(11.5), mix(TEXT, TEXT2, t));
        ui.interact(st_rect, ui.scope_id().with("engine-status"), Sense::hover());
        // Pillola "Stand-by bloccato" accanto allo stato motore, se c'è spazio.
        if power::is_blocked() {
            let sb_txt = "Stand-by bloccato";
            let sb_font = f_mono(11.0);
            let sb_tw = rp.layout_no_wrap(sb_txt.into(), sb_font.clone(), TEXT2).size().x;
            let sb_w = sb_tw + 46.0;
            let sb_right = st_rect.left() - 8.0;
            let sb_rect = Rect::from_min_size(pos2(sb_right - sb_w, st_rect.top()), vec2(sb_w, 30.0));
            if sb_rect.left() >= pill_rect.right() + 8.0 {
                depth_pill(&rp, sb_rect, SURFACE_LOW);
                status_dot(&rp, pos2(sb_rect.left() + 16.0, sb_rect.center().y), POS, 3.3);
                rp.text(
                    pos2(sb_rect.left() + 28.0, sb_rect.center().y),
                    Align2::LEFT_CENTER,
                    sb_txt,
                    sb_font,
                    TEXT2,
                );
            }
        }
    }

}

impl CopyFastApp {
    fn sidebar(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let inner_w = w - 48.0;
        let p0 = ui.painter().clone();

        // Dati hardware (letti all'avvio) e dischi di sorgente/destinazione (cache per volume).
        let dest_kind = {
            let d = self.dest_input.trim().trim_matches('"').to_string();
            if d.is_empty() {
                None
            } else {
                self.disk_kind_cached(Path::new(&d))
            }
        };
        let src_kind = match self.sources.first().cloned() {
            Some(p) => self.disk_kind_cached(&p),
            None => None,
        };
        let adv = hw::advice(&self.hw, dest_kind);
        let hint = hw::dest_hint(dest_kind);
        let disks = hw::disk_line(src_kind, dest_kind);

        // Testi impaginati prima di allocare: l'altezza della scheda resta esatta.
        let g_hw = p0.layout(adv.hw_line.clone(), f_mono(10.5), MUTED, inner_w);
        let g_disks = disks.as_ref().map(|s| p0.layout(s.clone(), f_mono(10.5), MUTED, inner_w));
        let g_adv: Vec<_> = adv
            .lines
            .iter()
            .map(|s| p0.layout(s.clone(), f_ui(11.0), MUTED, inner_w - 4.0))
            .collect();
        let g_reason = p0.layout(adv.reason.clone(), f_ui(11.0), TEXT2, inner_w - 4.0);
        let g_hint = hint.map(|t| p0.layout(t.to_string(), f_ui(11.0), TEXT2, inner_w - 34.0));
        let wrap_resume = inner_w - 28.0;
        let g_res1 = p0.layout("Riprendi e salta i file già copiati e identici".into(), f_ui(12.5), TEXT, wrap_resume);
        let g_res2 = p0.layout("Confronta dimensione e hash prima di sovrascrivere.".into(), f_ui(11.5), MUTED, wrap_resume);

        // Altezza totale (stessi passi del disegno qui sotto).
        const TOP: f32 = 26.0;
        const ROW_H: f32 = 36.0;
        const ADV_GAP: f32 = 5.0;
        const BLOCK_GAP: f32 = 10.0;
        const BADGE_H: f32 = 20.0;
        let mut hh: f32 = TOP + 16.0 + g_hw.size().y;
        if let Some(gd) = &g_disks {
            hh += 3.0 + gd.size().y;
        }
        hh += 14.0;
        for i in 0..4 {
            hh += ROW_H + ADV_GAP + g_adv[i].size().y + BLOCK_GAP;
            if i == adv.recommended {
                hh += 2.0 + BADGE_H + 4.0 + g_reason.size().y + 2.0;
            }
        }
        hh += 14.0;
        hh += 1.0 + 18.0;
        hh += 4.0 + g_res1.size().y + 8.0 + g_res2.size().y;
        if let Some(gh) = &g_hint {
            hh += 14.0 + 1.0 + 12.0 + gh.size().y + 20.0;
        }
        hh += 28.0;
        let side_h = hh;

        let (rect, _) = ui.allocate_exact_size(vec2(w, side_h), Sense::hover());
        depth_card(ui.painter(), rect, 20);
        let p = ui.painter().clone();
        let x0 = rect.left() + 24.0;
        let mut y = rect.top() + TOP;

        // Intestazione
        p.text(pos2(x0, y), Align2::LEFT_CENTER, "Preset velocità", f_semi(13.0), TEXT2);
        let tele = format!("{}T · {} MB", self.threads, self.buffer_mb);
        p.text(pos2(rect.right() - 24.0, y), Align2::RIGHT_CENTER, tele, f_mono(11.5), PRIMARY);
        y += 16.0;

        // Valori rilevati: thread, core, RAM e tipo di disco.
        p.galley(pos2(x0, y), g_hw.clone(), MUTED);
        y += g_hw.size().y;
        if let Some(gd) = &g_disks {
            y += 3.0;
            p.galley(pos2(x0, y), gd.clone(), MUTED);
            y += gd.size().y;
        }
        y += 14.0;

        // Voci preset: ognuna con il costo reale (thread e RAM) e il badge del consigliato.
        let opts = [
            (SpeedPreset::Risparmio, "Risparmio"),
            (SpeedPreset::Bilanciato, "Bilanciato"),
            (SpeedPreset::Veloce, "Veloce"),
            (SpeedPreset::Massimo, "Massimo"),
        ];
        for (idx, (val, label)) in opts.into_iter().enumerate() {
            let spec_s = format!("{}T · {} MB", val.threads(), val.buffer_bytes() / (1024 * 1024));
            let rr = Rect::from_min_size(pos2(x0, y), vec2(inner_w, ROW_H));
            let sel_t = self.preset_t[idx].clamp(0.0, 1.0);
            let resp = ui
                .interact(rr, ui.scope_id().with(("preset", label)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let hov = resp.hovered();
            let pressed = hov && ui.input(|i| i.pointer.primary_down());
            let base = mix(SURFACE, SURFACE_HI, if hov { 1.0 } else { 0.0 });
            let fill = mix(base, if hov { ORANGE_DARK_HOVER } else { ORANGE_DARK }, sel_t);
            // piccolo movimento al passaggio / alla pressione
            let dy = if pressed { 1.0 } else if hov { -1.0 } else { 0.0 };
            let vr = rr.translate(vec2(0.0, dy));
            p.rect_filled(vr, CornerRadius::same(10), fill);
            if sel_t > 0.01 {
                p.rect_stroke(vr, CornerRadius::same(10), Stroke::new(1.0, fade(Color32::from_rgb(0xFF, 0xB6, 0x93), 0.38 * sel_t)), StrokeKind::Inside);
            }
            let lc = mix(if hov { TEXT } else { TEXT2 }, TEXT, sel_t);
            let sc = mix(MUTED, ON_ORANGE_DARK, sel_t);
            p.text(pos2(vr.left() + 14.0, vr.center().y), Align2::LEFT_CENTER, label, f_semi(13.0), lc);
            p.text(pos2(vr.right() - 14.0, vr.center().y), Align2::RIGHT_CENTER, spec_s, f_mono(11.0), sc);
            if resp.clicked() {
                self.preset = val;
                self.threads = val.threads();
                self.buffer_mb = val.buffer_bytes() / (1024 * 1024);
            }
            y += ROW_H + ADV_GAP;

            // Riga di consiglio: costo reale del preset su questo PC.
            p.galley(pos2(x0 + 2.0, y), g_adv[idx].clone(), MUTED);
            y += g_adv[idx].size().y + BLOCK_GAP;

            // Badge "Consigliato per il tuo PC" + motivazione.
            if idx == adv.recommended {
                y += 2.0;
                let bfont = f_semi(10.5);
                let bt = "Consigliato per il tuo PC";
                let tw = p.layout_no_wrap(bt.into(), bfont.clone(), POS).size().x;
                let pill = Rect::from_min_size(pos2(x0 + 2.0, y), vec2(tw + 36.0, BADGE_H));
                p.rect_filled(pill, CornerRadius::same(10), mix(SURFACE_HI, POS, 0.18));
                p.rect_stroke(pill, CornerRadius::same(10), Stroke::new(1.0, fade(POS, 0.55)), StrokeKind::Inside);
                draw_icon_at(&p, "check", pos2(pill.left() + 13.0, pill.center().y), POS, 11.0);
                p.text(pos2(pill.left() + 24.0, pill.center().y), Align2::LEFT_CENTER, bt, bfont, POS);
                y += BADGE_H + 4.0;
                p.galley(pos2(x0 + 2.0, y), g_reason.clone(), TEXT2);
                y += g_reason.size().y + 2.0;
            }
        }

        // Nota "Personalizzato": compare con dissolvenza quando si modificano thread o buffer.
        if self.custom_t > 0.01 {
            p.text(
                pos2(x0, y + 7.0),
                Align2::LEFT_CENTER,
                "Personalizzato (thread e buffer modificati)",
                f_ui(11.5),
                fade(MUTED, self.custom_t),
            );
        }
        y += 14.0;

        // Separatore
        p.rect_filled(Rect::from_min_size(pos2(x0, y), vec2(inner_w, 1.0)), 0.0, Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 80));
        y += 18.0;

        // Riprendi intelligente
        let rr = Rect::from_min_size(pos2(x0, y), vec2(18.0, 18.0));
        let resp = ui.interact(rr, ui.scope_id().with("resume-box"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let hov = resp.hovered();
        p.rect_filled(rr.translate(vec2(0.0, 1.0)), CornerRadius::same(5), Color32::from_black_alpha(70));
        p.rect_filled(rr, CornerRadius::same(5), if self.resume { PRIMARY } else if hov { SURFACE_HI } else { WELL_BG });
        p.rect_stroke(rr, CornerRadius::same(5), Stroke::new(1.0, if self.resume { PRIMARY } else { OUTLINE }), StrokeKind::Inside);
        if self.resume {
            let c = rr.min;
            let pts = vec![pos2(c.x + 4.4, c.y + 9.3), pos2(c.x + 7.6, c.y + 12.3), pos2(c.x + 13.6, c.y + 5.6)];
            p.add(egui::Shape::line(pts, Stroke::new(2.0, ON_PRIMARY)));
        }
        let g1 = if hov {
            p.layout("Riprendi e salta i file già copiati e identici".into(), f_ui(12.5), PRIMARY, wrap_resume)
        } else {
            g_res1.clone()
        };
        let h1 = g1.size().y;
        p.galley(pos2(x0 + 28.0, y - 4.0), g1, if hov { PRIMARY } else { TEXT });
        p.galley(pos2(x0 + 28.0, y - 4.0 + h1 + 8.0), g_res2.clone(), MUTED);
        if resp.clicked() {
            self.resume = !self.resume;
        }
        y += 4.0 + g_res1.size().y + 8.0 + g_res2.size().y;

        // Hint per destinazione lenta o esterna: il limite è il disco, non la CPU.
        if let Some(gh) = &g_hint {
            y += 14.0;
            p.rect_filled(Rect::from_min_size(pos2(x0, y), vec2(inner_w, 1.0)), 0.0, Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 80));
            y += 1.0 + 12.0;
            let box_h = gh.size().y + 20.0;
            let br = Rect::from_min_size(pos2(x0, y), vec2(inner_w, box_h));
            p.rect_filled(br, CornerRadius::same(10), mix(SURFACE, WARN, 0.10));
            p.rect_stroke(br, CornerRadius::same(10), Stroke::new(1.0, fade(mix(OUTLINE, WARN, 0.45), 0.9)), StrokeKind::Inside);
            draw_icon_at(&p, "drive", pos2(br.left() + 16.0, br.top() + 17.5), WARN, 13.0);
            p.galley(pos2(br.left() + 28.0, br.top() + 10.0), gh.clone(), TEXT2);
        }
    }

    fn flow_card(&mut self, ui: &mut Ui) {
        // Layout a tre colonne: Sorgente | pulsante scambia | Destinazione.
        // Le etichette "Sorgente" e "Destinazione" stanno sopra le due schede.
        let full_w = ui.available_width();
        let gap = 16.0;
        let mid_w = 72.0;
        let col_w = ((full_w - mid_w - gap * 2.0) * 0.5).floor();
        let mut pick_files = false;
        let mut pick_folder = false;
        let mut add_typed = false;
        let mut pick_dest = false;
        let mut remove_source: Option<usize> = None;
        let flow_h = self.flow_t.max(80.0);
        let drop_t = self.drop_t.clamp(0.0, 1.0);

        // Etichette sopra le schede: il verso del trasferimento e' chiaro a colpo d'occhio.
        let old_sp = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 6.0;
        let (lab, _) = ui.allocate_exact_size(vec2(full_w, 20.0), Sense::hover());
        ui.spacing_mut().item_spacing.y = old_sp;
        let p0 = ui.painter().clone();
        let src_x = lab.left();
        let dst_x = lab.left() + col_w + gap + mid_w + gap;
        draw_icon_at(&p0, "folder", pos2(src_x + 10.0, lab.center().y), PRIMARY, 14.0);
        p0.text(pos2(src_x + 22.0, lab.center().y), Align2::LEFT_CENTER, "Sorgente", f_semi(13.5), TEXT);
        if col_w >= 300.0 {
            let sub = if self.mode == Mode::Copy { "copia in" } else { "sposta in" };
            let sw = p0.layout_no_wrap("Sorgente".into(), f_semi(13.5), TEXT).size().x;
            p0.text(pos2(src_x + 22.0 + sw + 10.0, lab.center().y + 1.0), Align2::LEFT_CENTER, format!("{}", sub), f_mono(11.0), MUTED);
        }
        draw_icon_at(&p0, "dest", pos2(dst_x + 10.0, lab.center().y), TERTIARY_CONTAINER, 14.0);
        p0.text(pos2(dst_x + 22.0, lab.center().y), Align2::LEFT_CENTER, "Destinazione", f_semi(13.5), TEXT);

        let top = ui.cursor().top();
        let swap_anim = self.swap_at.map(|t| (t.elapsed().as_secs_f32() / 0.38).clamp(0.0, 1.0)).unwrap_or(0.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            // ---------------- Sorgente
            let (src_rect, _) = ui.allocate_exact_size(vec2(col_w, flow_h), Sense::hover());
            depth_card(ui.painter(), src_rect, 20);
            let p = ui.painter().clone();
            // Evidenziazione animata quando si trascinano file sopra la finestra.
            if drop_t > 0.01 {
                p.rect_stroke(src_rect, CornerRadius::same(20), Stroke::new(1.0 + 1.2 * drop_t, fade(PRIMARY, 0.35 + 0.65 * drop_t)), StrokeKind::Inside);
            }
            // Intestazione scheda: conteggio a sinistra, pulsanti a destra
            let n = self.sources.len();
            draw_icon_at(&p, "folder", pos2(src_rect.left() + 34.0, src_rect.top() + 32.0), PRIMARY, 18.0);
            if n == 0 {
                p.text(pos2(src_rect.left() + 48.0, src_rect.top() + 32.0), Align2::LEFT_CENTER, "Nessun file aggiunto", f_ui(12.5), MUTED);
            } else {
                let txt = n.to_string();
                let tw_n = p.layout_no_wrap(txt.clone(), f_mono(11.5), PRIMARY).size().x;
                let pill = Rect::from_min_size(pos2(src_rect.left() + 48.0, src_rect.top() + 21.0), vec2((tw_n + 18.0).max(30.0), 22.0));
                p.rect_filled(pill, CornerRadius::same(11), ORANGE_DARK);
                p.rect_stroke(pill, CornerRadius::same(11), Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xB6, 0x93, 110)), StrokeKind::Inside);
                p.text(pill.center(), Align2::CENTER_CENTER, txt, f_mono(11.5), PRIMARY);
            }

            // chip a destra: + Aggiungi, File…, Cartella… (con piccolo movimento)
            let chips = [("add", "Aggiungi"), ("file", "File…"), ("folder", "Cartella…")];
            let mut cx = src_rect.right() - 24.0;
            let cy = src_rect.top() + 32.0;
            for (ic, label) in chips.iter().rev() {
                let tw = p.layout_no_wrap((*label).to_string(), f_ui(11.5), TEXT).size().x;
                let w = tw + if *ic == "add" { 44.0 } else { 24.0 };
                let cr = Rect::from_center_size(pos2(cx - w * 0.5, cy), vec2(w, 26.0));
                let resp = ui.interact(cr, ui.scope_id().with(("chip", ic)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let hov = resp.hovered();
                let pressed = hov && ui.input(|i| i.pointer.primary_down());
                let dy = if pressed { 1.0 } else if hov { -1.0 } else { 0.0 };
                let cr = cr.translate(vec2(0.0, dy));
                depth_pill(&p, cr, if *ic == "add" || hov { SURFACE_HI } else { SURFACE });
                if *ic == "add" {
                    draw_icon_at(&p, "add", pos2(cr.left() + 16.0, cr.center().y), PRIMARY, 13.0);
                    p.text(pos2(cr.left() + 26.0, cr.center().y), Align2::LEFT_CENTER, *label, f_ui(11.5), TEXT);
                } else {
                    p.text(cr.center(), Align2::CENTER_CENTER, *label, f_ui(11.5), if hov { TEXT } else { TEXT2 });
                }
                if resp.clicked() {
                    if *ic == "add" {
                        if self.src_input.trim().is_empty() { pick_files = true; } else { add_typed = true; }
                    } else if *ic == "file" {
                        pick_files = true;
                    } else {
                        pick_folder = true;
                    }
                }
                cx -= w + 8.0;
            }

            // Pozzetto incassato: campo per un nuovo percorso + elenco delle sorgenti aggiunte.
            let well_h = (flow_h - 84.0).max(40.0);
            let well = Rect::from_min_size(pos2(src_rect.left() + 24.0, src_rect.top() + 60.0), vec2(src_rect.width() - 48.0, well_h));
            depth_well(&p, well, 14);
            if drop_t > 0.01 {
                p.rect_filled(well, CornerRadius::same(14), fade(ORANGE, 0.10 * drop_t));
            }
            let base_border = Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 110);
            p.rect_stroke(well, CornerRadius::same(14), Stroke::new(1.0 + 0.8 * drop_t, mix(base_border, PRIMARY, drop_t)), StrokeKind::Inside);
            let placeholder = if self.sources.is_empty() {
                "Percorso di un file o di una cartella"
            } else {
                "Aggiungi un altro percorso…"
            };
            let field_rect = Rect::from_min_max(pos2(well.left() + 16.0, well.top() + 12.0), pos2(well.right() - 12.0, well.top() + 44.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field_rect).layout(egui::Layout::left_to_right(Align::Center)));
            let resp = text_field(&mut child, &mut self.src_input, placeholder, field_rect.width());
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                add_typed = true;
            }
            p.rect_filled(Rect::from_min_size(pos2(well.left() + 16.0, well.top() + 52.0), vec2(well.width() - 32.0, 1.0)), 0.0, Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 70));
            // Il contenuto del pozzetto resta dentro il pozzetto mentre l'altezza si anima.
            let pc = p.with_clip_rect(Rect::from_min_max(well.min, pos2(well.max.x, well.max.y - 2.0)));
            if self.sources.is_empty() {
                let line_y = well.bottom() - 24.0;
                draw_icon_at(&pc, "upload", pos2(well.left() + 24.0, line_y), mix(MUTED, PRIMARY, drop_t), 15.0);
                if drop_t > 0.5 {
                    pc.text(pos2(well.left() + 38.0, line_y), Align2::LEFT_CENTER, "Rilascia qui per aggiungere", f_semi(11.5), fade(PRIMARY, drop_t));
                } else {
                    pc.text(pos2(well.left() + 38.0, line_y), Align2::LEFT_CENTER, "Trascina file o cartelle qui", f_ui(11.5), MUTED);
                }
                pc.text(pos2(well.right() - 14.0, line_y), Align2::RIGHT_CENTER, "Nessuna sorgente", f_mono(11.0), MUTED);
            } else {
                // Elenco visibile delle sorgenti prese (fino a 3 righe, poi il contatore).
                let shown = self.sources.len().min(3);
                let row_h = 28.0;
                let mut ry = well.top() + 58.0;
                for i in 0..shown {
                    let path = self.sources[i].clone();
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.display().to_string());
                    let is_dir = path.is_dir();
                    let row = Rect::from_min_size(pos2(well.left() + 10.0, ry), vec2(well.width() - 20.0, 26.0));
                    p.rect_filled(row, CornerRadius::same(8), SURFACE);
                    p.rect_stroke(row, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 14)), StrokeKind::Inside);
                    draw_icon_at(&p, if is_dir { "folder" } else { "file" }, pos2(row.left() + 15.0, row.center().y), PRIMARY, 14.0);
                    let max_w = row.width() - 29.0 - 32.0;
                    let shown_name = truncate_to(&p, name, f_mono(12.0), max_w);
                    p.text(pos2(row.left() + 29.0, row.center().y), Align2::LEFT_CENTER, shown_name, f_mono(12.0), TEXT);
                    let xr = Rect::from_center_size(pos2(row.right() - 15.0, row.center().y), vec2(22.0, 22.0));
                    let xresp = ui.interact(xr, ui.scope_id().with(("rm-src", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    if xresp.hovered() {
                        p.rect_filled(xr, CornerRadius::same(11), SURFACE_HI);
                    }
                    draw_icon_at(&p, "close", xr.center(), if xresp.hovered() { PRIMARY } else { MUTED }, 11.0);
                    if xresp.clicked() {
                        remove_source = Some(i);
                    }
                    if xresp.hovered() {
                        show_hint(ui, row, &path.display().to_string());
                    }
                    ry += row_h;
                }
                let extra = self.sources.len().saturating_sub(3);
                if extra > 0 {
                    p.text(pos2(well.left() + 14.0, ry + 2.0), Align2::LEFT_CENTER, format!("+{} altre sorgenti", extra), f_mono(11.0), TEXT2);
                }
                // Riga di conferma in basso: quante sorgenti sono pronte.
                let line_y = well.bottom() - 17.0;
                let n = self.sources.len();
                let ok_txt = if n == 1 { "1 sorgente pronta".to_string() } else { format!("{} sorgenti pronte", n) };
                draw_icon_at(&p, "check", pos2(well.left() + 24.0, line_y), POS, 14.0);
                p.text(pos2(well.left() + 38.0, line_y), Align2::LEFT_CENTER, ok_txt, f_semi(11.5), POS);
                let hint_txt = if drop_t > 0.5 { "Rilascia per aggiungere" } else { "Trascina qui per aggiungere" };
                pc.text(pos2(well.right() - 14.0, line_y), Align2::RIGHT_CENTER, hint_txt, f_ui(11.0), mix(MUTED, PRIMARY, drop_t));
            }

            // ---------------- Pulsante scambia al centro: icona + testo, con rotazione breve al clic
            let mid_cx = src_rect.right() + gap + mid_w * 0.5;
            let sr = Rect::from_center_size(pos2(mid_cx, src_rect.top() + flow_h * 0.5), vec2(64.0, 64.0));
            let mresp = ui.interact(sr, ui.scope_id().with("swap"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let mhov = mresp.hovered();
            let mpressed = mhov && ui.input(|i| i.pointer.primary_down());
            let mdy = if mpressed { 1.5 } else if mhov { -1.5 } else { 0.0 };
            let mr = sr.translate(vec2(0.0, mdy));
            let pulse = (swap_anim * std::f32::consts::PI).sin().abs();
            p.rect_filled(mr.translate(vec2(0.0, 5.0)).expand(1.0), CornerRadius::same(18), Color32::from_black_alpha(80));
            p.rect_filled(mr, CornerRadius::same(18), mix(if mhov { SURFACE_HIGHEST } else { SURFACE_HI }, ORANGE_DARK, 0.55 * pulse));
            p.rect_stroke(
                mr,
                CornerRadius::same(18),
                Stroke::new(1.0 + 0.8 * pulse, mix(Color32::from_rgba_unmultiplied(0xA8, 0x8A, 0x7E, 110), PRIMARY, (if mhov { 0.6f32 } else { 0.0 }).max(pulse))),
                StrokeKind::Inside,
            );
            let angle = std::f32::consts::PI * ease_out(swap_anim);
            draw_swap_icon(&p, pos2(mr.center().x, mr.center().y - 9.0), PRIMARY, 21.0, angle);
            p.text(pos2(mr.center().x, mr.center().y + 18.0), Align2::CENTER_CENTER, "Scambia", f_semi(10.5), if mhov { TEXT } else { TEXT2 });
            if mresp.clicked() {
                self.swap_paths();
            }
            if mresp.hovered() {
                show_hint(ui, sr, "Scambia sorgente e destinazione");
            }

            // ---------------- Destinazione
            let dst_rect = Rect::from_min_size(pos2(src_rect.right() + gap + mid_w + gap, src_rect.top()), vec2(col_w, flow_h));
            depth_card(ui.painter(), dst_rect, 20);
            let dest_txt = self.dest_input.trim().trim_matches('"').to_string();
            draw_icon_at(&p, "dest", pos2(dst_rect.left() + 34.0, dst_rect.top() + 32.0), TERTIARY_CONTAINER, 18.0);
            if dest_txt.is_empty() {
                p.text(pos2(dst_rect.left() + 48.0, dst_rect.top() + 32.0), Align2::LEFT_CENTER, "Nessuna cartella scelta", f_ui(12.5), MUTED);
            } else {
                let room = (dst_rect.width() - 48.0 - 110.0).max(80.0);
                p.text(pos2(dst_rect.left() + 48.0, dst_rect.top() + 32.0), Align2::LEFT_CENTER, truncate_to(&p, dest_txt, f_mono(12.0), room), f_mono(12.0), TEXT2);
            }
            // chip Sfoglia… (con piccolo movimento)
            let lab = "Sfoglia…";
            let tw = p.layout_no_wrap(lab.into(), f_ui(11.5), TEXT).size().x;
            let bw = tw + 44.0;
            let br = Rect::from_center_size(pos2(dst_rect.right() - 24.0 - bw * 0.5, dst_rect.top() + 32.0), vec2(bw, 26.0));
            let bresp = ui.interact(br, ui.scope_id().with("browse-dest"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let bhov = bresp.hovered();
            let bpressed = bhov && ui.input(|i| i.pointer.primary_down());
            let bdy = if bpressed { 1.0 } else if bhov { -1.0 } else { 0.0 };
            let br = br.translate(vec2(0.0, bdy));
            depth_pill(&p, br, if bhov { SURFACE_HIGHEST } else { SURFACE_HI });
            draw_icon_at(&p, "folder", pos2(br.left() + 16.0, br.center().y), PRIMARY, 13.0);
            p.text(pos2(br.left() + 26.0, br.center().y), Align2::LEFT_CENTER, lab, f_ui(11.5), TEXT);
            if bresp.clicked() {
                pick_dest = true;
            }

            let dwell = Rect::from_min_size(pos2(dst_rect.left() + 24.0, dst_rect.top() + 60.0), vec2(dst_rect.width() - 48.0, well_h));
            depth_well(&p, dwell, 14);
            p.rect_stroke(dwell, CornerRadius::same(14), Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x00, 0x33, 0x55, 160)), StrokeKind::Inside);
            let frect = Rect::from_min_max(pos2(dwell.left() + 16.0, dwell.top() + 12.0), pos2(dwell.right() - 12.0, dwell.top() + 44.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(frect).layout(egui::Layout::left_to_right(Align::Center)));
            text_field(&mut child, &mut self.dest_input, "Cartella in cui copiare o spostare", frect.width());
            let line_y = dwell.bottom() - 22.0;
            p.rect_filled(Rect::from_min_size(pos2(dwell.left() + 16.0, dwell.top() + 52.0), vec2(dwell.width() - 32.0, 1.0)), 0.0, Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 70));
            draw_icon_at(&p, "drive", pos2(dwell.left() + 24.0, line_y), TERTIARY_CONTAINER, 15.0);
            p.text(pos2(dwell.left() + 38.0, line_y), Align2::LEFT_CENTER, "Cartella di destinazione", f_ui(11.5), MUTED);
            let space = dest_free_space(&self.dest_input);
            match space {
                Some(free) => {
                    p.text(pos2(dwell.right() - 14.0, line_y), Align2::RIGHT_CENTER, format!("{} liberi", fmt_bytes(free)), f_mono(11.0), PRIMARY);
                }
                None => {
                    p.text(pos2(dwell.right() - 14.0, line_y), Align2::RIGHT_CENTER, "Unità locale", f_mono(11.0), MUTED);
                }
            }
        });
        let _ = top;

        if let Some(i) = remove_source {
            if i < self.sources.len() {
                let removed = self.sources.remove(i);
                let name = removed
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| removed.display().to_string());
                self.show_toast(format!("Rimosso: {}", name), ToastKind::Info);
            }
        }
        if pick_files {
            if let Some(files) = rfd::FileDialog::new().set_title("Scegli i file").pick_files() {
                let mut added = 0usize;
                for f in files {
                    if self.add_source(f) {
                        added += 1;
                    }
                }
                if added == 1 {
                    self.show_toast("Aggiunto 1 file", ToastKind::Ok);
                } else if added > 1 {
                    self.show_toast(format!("Aggiunti {} file", added), ToastKind::Ok);
                }
            }
        }
        if pick_folder {
            if let Some(dir) = rfd::FileDialog::new().set_title("Scegli la cartella").pick_folder() {
                let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| dir.display().to_string());
                if self.add_source(dir) {
                    self.show_toast(format!("Aggiunta cartella: {}", name), ToastKind::Ok);
                } else {
                    self.show_toast(format!("Già presente: {}", name), ToastKind::Info);
                }
            }
        }
        if pick_dest {
            if let Some(dir) = rfd::FileDialog::new().set_title("Scegli la destinazione").pick_folder() {
                self.dest_input = dir.display().to_string();
                let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| dir.display().to_string());
                self.show_toast(format!("Destinazione: {}", name), ToastKind::Info);
            }
        }
        if add_typed {
            self.commit_source_input();
        }
    }

    fn action_dock(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let drawer_t = self.adv_t.clamp(0.0, 1.0);
        let drawer_a = ease_out(drawer_t);
        let dock_h = 76.0 + 180.0 * drawer_a;
        let (rect, _) = ui.allocate_exact_size(vec2(w, dock_h), Sense::hover());
        depth_card(ui.painter(), rect, 20);
        let p = ui.painter().clone();
        let row_cy = rect.top() + 38.0;
        // Chip "Opzioni avanzate"
        let summary = format!(
            "{} · {}T · {} MB",
            self.verify.label(),
            self.threads,
            self.buffer_mb
        );
        let tw1 = p.layout_no_wrap("Opzioni avanzate".into(), f_ui(12.5), TEXT).size().x;
        let tw2 = p.layout_no_wrap(summary.clone(), f_mono(11.5), MUTED).size().x;
        let chip_w = 18.0 + 20.0 + tw1 + 10.0 + tw2 + 12.0 + 18.0 + 16.0;
        let chip = Rect::from_min_size(pos2(rect.left() + 22.0, row_cy - 17.0), vec2(chip_w, 34.0));
        let cresp = ui.interact(chip, ui.scope_id().with("adv-toggle"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let chov = cresp.hovered();
        let cpress = chov && ui.input(|i| i.pointer.primary_down());
        let cdy = if cpress { 1.0 } else if chov { -1.0 } else { 0.0 };
        let chip_v = chip.translate(vec2(0.0, cdy));
        p.rect_filled(chip_v, CornerRadius::same(17), if chov { SURFACE_HI } else { SURFACE });
        draw_icon_at(&p, "tune", pos2(chip_v.left() + 18.0, chip_v.center().y), PRIMARY, 15.0);
        p.text(pos2(chip_v.left() + 32.0, chip_v.center().y), Align2::LEFT_CENTER, "Opzioni avanzate", f_ui(12.5), TEXT);
        p.text(pos2(chip_v.left() + 32.0 + tw1 + 10.0, chip_v.center().y), Align2::LEFT_CENTER, summary, f_mono(11.5), MUTED);
        // Chevron: ruota da "giu'" a "su" seguendo l'apertura del pannello.
        let ar = pos2(chip_v.right() - 20.0, chip_v.center().y);
        let ang = std::f32::consts::PI * drawer_a;
        let (sa, ca) = ang.sin_cos();
        let rot = |x: f32, y: f32| -> egui::Pos2 { ar + vec2(x * ca - y * sa, x * sa + y * ca) };
        p.add(egui::Shape::line(vec![rot(-4.5, -2.0), rot(0.0, 2.5), rot(4.5, -2.0)], Stroke::new(1.6, if chov { PRIMARY } else { MUTED })));
        if cresp.clicked() {
            self.advanced = !self.advanced;
        }
        if chov {
            show_hint(ui, chip, if self.advanced { "Nascondi le opzioni avanzate" } else { "Mostra verifica, thread e buffer" });
        }

        // CTA a destra: Aggiungi alla coda (con icona bolt)
        let cta_w = 214.0;
        let cta_rect = Rect::from_min_size(pos2(rect.right() - 24.0 - cta_w, row_cy - 22.0), vec2(cta_w, 44.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cta_rect).layout(egui::Layout::left_to_right(Align::Center)));
        if btn_icon(&mut child, "bolt", "Aggiungi alla coda", 44.0, true, true).clicked() {
            self.add_job();
        }

        if drawer_t > 0.01 {
            // Divisore
            let ly = rect.top() + 76.0;
            let clip = rect;
            p.rect_filled(Rect::from_min_size(pos2(rect.left() + 24.0, ly), vec2(rect.width() - 48.0, 1.0)), 0.0, Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, (80.0 * drawer_a) as u8));
            let cols_x = [rect.left() + 24.0, rect.left() + 24.0 + 300.0, rect.left() + 24.0 + 600.0];
            // Verifica integrita'
            let y = ly + 18.0;
            p.text(pos2(cols_x[0], y), Align2::LEFT_TOP, "Verifica integrità", f_ui(12.5), fade(TEXT2, drawer_a));
            let mut c = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_size(pos2(cols_x[0], y + 22.0), vec2(290.0, 36.0)))
                    .layout(egui::Layout::left_to_right(Align::Center)),
            );
            c.set_clip_rect(clip);
            segmented(&mut c, &mut self.verify, &[(Verify::None, "Nessuna"), (Verify::Xxh3, "xxHash3"), (Verify::Blake3, "BLAKE3")]);
            // Thread e Buffer
            p.text(pos2(cols_x[1], y), Align2::LEFT_TOP, "Thread paralleli", f_ui(12.5), fade(TEXT2, drawer_a));
            let mut c = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_size(pos2(cols_x[1], y + 22.0), vec2(260.0, 36.0)))
                    .layout(egui::Layout::left_to_right(Align::Center)),
            );
            c.set_clip_rect(clip);
            let r = egui::Frame::new()
                .fill(WELL_BG)
                .stroke(Stroke::new(1.0, Color32::from_black_alpha(110)))
                .corner_radius(CornerRadius::same(17))
                .inner_margin(Margin::symmetric(16, 5))
                .show(&mut c, |ui| {
                    ui.add(egui::DragValue::new(&mut self.threads).range(1..=16).speed(0.1))
                });
            if r.inner.changed() && self.preset != SpeedPreset::Personalizzato {
                self.preset = SpeedPreset::Personalizzato;
            }
            p.text(pos2(cols_x[2], y), Align2::LEFT_TOP, "Buffer I/O", f_ui(12.5), fade(TEXT2, drawer_a));
            let mut c = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_size(pos2(cols_x[2], y + 22.0), vec2(260.0, 36.0)))
                    .layout(egui::Layout::left_to_right(Align::Center)),
            );
            c.set_clip_rect(clip);
            let r = egui::Frame::new()
                .fill(WELL_BG)
                .stroke(Stroke::new(1.0, Color32::from_black_alpha(110)))
                .corner_radius(CornerRadius::same(17))
                .inner_margin(Margin::symmetric(16, 5))
                .show(&mut c, |ui| {
                    ui.add(egui::DragValue::new(&mut self.buffer_mb).range(1..=64).speed(0.1).suffix(" MB"))
                });
            if r.inner.changed() && self.preset != SpeedPreset::Personalizzato {
                self.preset = SpeedPreset::Personalizzato;
            }
            // Riprendi (la casella e' anche nella colonna sinistra: qui il toggle compatto)
            let mut dummy = self.resume;
            let mut c = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_size(pos2(cols_x[0], y + 80.0), vec2(520.0, 30.0)))
                    .layout(egui::Layout::left_to_right(Align::Center)),
            );
            c.set_clip_rect(clip);
            if toggle(&mut c, &mut dummy, "Riprendi e salta i file già copiati e identici", false) {
                self.resume = dummy;
            }
        }
    }

    fn instrument_card(&mut self, ui: &mut Ui) {
        let idx = match self.active {
            Some(i) if i < self.queue.len() => i,
            _ => return,
        };
        struct Snap {
            phase: u8,
            paused: bool,
            speed: f64,
            total: u64,
            done: u64,
            verify_done: u64,
            done_files: u64,
            total_files: u64,
            skipped: u64,
            failed: u64,
            threads: usize,
            workers: Vec<(String, u64, u64)>,
        }
        let snap = match &self.queue[idx].state {
            JobState::Running(h) => {
                let sh = &h.shared;
                Snap {
                    phase: sh.phase.load(Ordering::Relaxed),
                    paused: h.is_paused(),
                    speed: sh.speed_bps.load(Ordering::Relaxed) as f64,
                    total: sh.total_bytes.load(Ordering::Relaxed),
                    done: sh.done_bytes.load(Ordering::Relaxed),
                    verify_done: sh.verify_done_bytes.load(Ordering::Relaxed),
                    done_files: sh.done_files.load(Ordering::Relaxed),
                    total_files: sh.total_files.load(Ordering::Relaxed),
                    skipped: sh.skipped_files.load(Ordering::Relaxed),
                    failed: sh.failed_files.load(Ordering::Relaxed),
                    threads: self.queue[idx].spec.threads,
                    workers: sh.active.lock().map(|g| g.iter().map(|w| (w.name.clone(), w.done, w.total)).collect()).unwrap_or_default(),
                }
            }
            _ => return,
        };
        let title = self.queue[idx].title.clone();
        let meta = self.queue[idx].meta.clone();
        let verify_label = self.queue[idx].spec.verify.label().to_string();
        let mut toggle_pause = false;
        let mut cancel = false;

        // Entrata morbida della scheda: parte da 0 e cresce fino all'altezza piena.
        let pres = ease_out(self.active_t.clamp(0.0, 1.0));
        if pres <= 0.01 {
            return;
        }
        let verifying = snap.phase == PH_VERIFY;
        let verify_frac = if snap.total > 0 {
            (snap.verify_done.min(snap.total) as f32 / snap.total as f32).clamp(0.0, 1.0)
        } else if snap.total_files > 0 {
            ((snap.done_files + snap.failed).min(snap.total_files) as f32 / snap.total_files as f32)
                .clamp(0.0, 1.0)
        } else {
            1.0
        };
        let extra_rows = if snap.phase == PH_COPY { snap.workers.iter().filter(|(_, _, t)| *t > 0).count().min(4) } else { 0 };
        let h_full = 196.0 + extra_rows as f32 * 20.0;
        let h = h_full * pres;
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        depth_card(ui.painter(), rect, 20);
        // Tutto il contenuto resta ritagliato dentro la scheda mentre cresce.
        let p = ui.painter().clone().with_clip_rect(rect);
        // Valori smussati: la velocita' in cifre e la barra non scattano a ogni campione.
        let (sm_frac, sm_speed) = self.smooth.get(&self.queue[idx].id).copied().unwrap_or((
            if snap.total > 0 { snap.done as f32 / snap.total as f32 } else { 0.0 },
            snap.speed,
        ));
        let sm_frac = if snap.phase == PH_SCAN { 0.0 } else { sm_frac };

        // Intestazione: pallino stato + testo, titolo e badge verifica
        let (label, col) = match snap.phase {
            PH_SCAN => ("Scansione", PRIMARY),
            PH_COPY => {
                if snap.paused {
                    ("In pausa", PRIMARY)
                } else {
                    ("Trasferimento attivo", ORANGE)
                }
            }
            PH_VERIFY => ("Verifica in corso, attendere...", PRIMARY),
            PH_CLEANUP => ("Pulizia cartelle sorgente", ORANGE),
            _ => ("Chiusura", ORANGE),
        };
        let status_center = pos2(rect.left() + 30.0, rect.top() + 30.0);
        if verifying {
            let t = ui.input(|i| i.time) as f32;
            draw_spinner(&p, status_center, 6.5, t * 5.0, PRIMARY);
        } else {
            status_dot(&p, status_center, col, 4.0);
        }
        p.text(pos2(rect.left() + 42.0, rect.top() + 30.0), Align2::LEFT_CENTER, label, f_ui(12.5), PRIMARY);
        p.text(pos2(rect.left() + 42.0 + p.layout_no_wrap(label.into(), f_ui(12.5), TEXT).size().x + 16.0, rect.top() + 30.0), Align2::LEFT_CENTER, title.clone(), f_semi(13.5), TEXT2);

        // Cifra grande: velocità di copia oppure percentuale di verifica
        let (big, unit) = if snap.phase == PH_SCAN {
            ("—".to_string(), String::new())
        } else if verifying {
            (format!("{:.0}%", verify_frac * 100.0), String::new())
        } else {
            fmt_bytes_speed(sm_speed)
        };
        let bw = p.layout_no_wrap(big.clone(), f_mono(44.0), TEXT).size().x;
        p.text(pos2(rect.left() + 26.0, rect.top() + 70.0), Align2::LEFT_TOP, big, f_mono(44.0), TEXT);
        if !unit.is_empty() {
            p.text(pos2(rect.left() + 26.0 + bw + 10.0, rect.top() + 96.0), Align2::LEFT_TOP, unit, f_mono(15.0), PRIMARY);
        }
        // Meta sotto la cifra
        let meta_line = if snap.phase == PH_SCAN {
            "Sto contando file e dimensioni".to_string()
        } else if verifying {
            format!(
                "{} · {} / {} verificati · {}/{} file",
                verify_label,
                fmt_bytes(snap.verify_done.min(snap.total)),
                fmt_bytes(snap.total),
                (snap.done_files + snap.failed).min(snap.total_files),
                snap.total_files
            )
        } else {
            let pct = if snap.total > 0 { snap.done as f64 / snap.total as f64 * 100.0 } else { 0.0 };
            let eta = if snap.phase == PH_COPY {
                format!(
                    " · {}",
                    eta_text(snap.total.saturating_sub(snap.done), sm_speed, snap.paused)
                )
            } else {
                String::new()
            };
            format!("{} / {} · {:.0}%{}", fmt_bytes(snap.done), fmt_bytes(snap.total), pct, eta)
        };
        p.text(pos2(rect.left() + 28.0, rect.top() + 124.0), Align2::LEFT_TOP, meta_line, f_mono(12.0), TEXT2);
        p.text(pos2(rect.left() + 28.0, rect.top() + 142.0), Align2::LEFT_TOP, meta.clone(), f_mono(11.0), MUTED);

        // Traccia live a destra
        let tr = Rect::from_min_max(pos2(rect.right() - 24.0 - 380.0, rect.top() + 24.0), pos2(rect.right() - 24.0, rect.top() + 104.0));
        depth_well(&p, tr.expand(8.0), 12);
        throughput_trace(&p, tr, &self.trace);
        let trace_caption = if verifying {
            "Velocità di copia · copia completata"
        } else {
            "Velocità negli ultimi 30 secondi"
        };
        p.text(pos2(tr.left() + 2.0, tr.bottom() + 16.0), Align2::LEFT_CENTER, trace_caption, f_ui(11.0), MUTED);

        // Barra di avanzamento: copia (interpolata) oppure verifica
        let frac = if verifying { verify_frac } else { sm_frac };
        let bar = Rect::from_min_size(pos2(rect.left() + 28.0, rect.top() + 162.0), vec2(rect.width() - 56.0, 6.0));
        progress_rect(&p, bar, frac, if verifying { PRIMARY } else { ORANGE });

        // Riga bassa: percentuale, saltati/errori, pulsanti
        let by = rect.top() + 186.0;
        p.text(pos2(rect.left() + 28.0, by), Align2::LEFT_CENTER, format!("{:.0}%", frac * 100.0), f_mono(12.0), TEXT);
        let mut tx = rect.left() + 28.0 + 44.0;
        if snap.phase == PH_COPY {
            let eta = eta_text(snap.total.saturating_sub(snap.done), sm_speed, snap.paused);
            let eta_col = if snap.paused { PRIMARY } else { MUTED };
            p.text(pos2(tx, by), Align2::LEFT_CENTER, &eta, f_mono(12.0), eta_col);
            tx += p.layout_no_wrap(eta, f_mono(12.0), MUTED).size().x + 16.0;
        } else if verifying {
            let s = "Verifica BLAKE3 in corso";
            p.text(pos2(tx, by), Align2::LEFT_CENTER, s, f_mono(12.0), PRIMARY);
            tx += p.layout_no_wrap(s.into(), f_mono(12.0), PRIMARY).size().x + 16.0;
        }
        if snap.skipped > 0 {
            let s = format!("{} saltati", snap.skipped);
            p.text(pos2(tx, by), Align2::LEFT_CENTER, &s, f_mono(12.0), MUTED);
            tx += p.layout_no_wrap(s, f_mono(12.0), MUTED).size().x + 16.0;
        }
        if snap.failed > 0 {
            p.text(pos2(tx, by), Align2::LEFT_CENTER, format!("{} errori", snap.failed), f_mono(12.0), ERROR_FG);
        }
        // Pulsanti a destra: Annulla + Pausa/Riprendi
        let cancel_rect = Rect::from_min_size(pos2(rect.right() - 24.0 - 94.0, by - 15.0), vec2(94.0, 30.0));
        let pause_label = if snap.paused { "Riprendi" } else { "Pausa" };
        let pause_w = 104.0f32;
        let pause_rect = Rect::from_min_size(pos2(cancel_rect.left() - 8.0 - pause_w, by - 15.0), vec2(pause_w, 30.0));
        if pres > 0.6 {
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(cancel_rect).layout(egui::Layout::left_to_right(Align::Center)));
            c.set_clip_rect(rect);
            if btn_secondary(&mut c, "Annulla", 30.0, true).clicked() {
                cancel = true;
            }
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(pause_rect).layout(egui::Layout::left_to_right(Align::Center)));
            c.set_clip_rect(rect);
            if btn_icon(&mut c, if snap.paused { "play" } else { "pause" }, pause_label, 30.0, false, !verifying).clicked()
                && !verifying
            {
                toggle_pause = true;
            }
        }
        let _ = verify_label;
        let _ = snap.threads;
        let _ = snap.done_files;
        let _ = snap.total_files;

        // Thread in corso
        if snap.phase == PH_COPY {
            let active: Vec<&(String, u64, u64)> = snap.workers.iter().filter(|(_, _, t)| *t > 0).collect();
            if !active.is_empty() {
                let mut ty = rect.top() + 210.0;
                for (i, (name, done, total)) in active.iter().take(4).enumerate() {
                    p.text(pos2(rect.left() + 28.0, ty), Align2::LEFT_CENTER, format!("Thread {}", i + 1), f_mono(11.0), MUTED);
                    p.text(pos2(rect.left() + 92.0, ty), Align2::LEFT_CENTER, name.clone(), f_mono(11.0), TEXT2);
                    p.text(pos2(rect.right() - 28.0, ty), Align2::RIGHT_CENTER, format!("{} / {}", fmt_bytes(*done), fmt_bytes(*total)), f_mono(11.0), MUTED);
                    ty += 20.0;
                }
            }
        }

        if let JobState::Running(h) = &self.queue[idx].state {
            if toggle_pause {
                h.pause(!snap.paused);
            }
            if cancel {
                h.cancel();
            }
        }
    }

    fn queue_card(&mut self, ui: &mut Ui) {
        let mut rows: Vec<RowView> = Vec::with_capacity(self.queue.len());
        for e in &self.queue {
            let ver = if e.spec.verify == Verify::None { "Senza verifica".to_string() } else { e.spec.verify.label().to_string() };
            let (frac, line, status, running, paused, done, badge, badge_primary, done_bytes, done_secs, verifying) = match &e.state {
                JobState::Queued => (0.0f32, "In attesa nella coda".to_string(), "In attesa".to_string(), false, false, false, ver, true, 0u64, 0f32, false),
                JobState::Running(h) => {
                    let sh = &h.shared;
                    let phase = sh.phase.load(Ordering::Relaxed);
                    let total = sh.total_bytes.load(Ordering::Relaxed);
                    let done_b = sh.done_bytes.load(Ordering::Relaxed).min(total.max(1));
                    let raw_speed = sh.speed_bps.load(Ordering::Relaxed) as f64;
                    let raw_frac = if total > 0 { done_b as f32 / total as f32 } else { 0.0 };
                    let (sm_frac, sm_speed) = self.smooth.get(&e.id).copied().unwrap_or((raw_frac, raw_speed));
                    let paused = h.is_paused();
                    let verifying = phase == PH_VERIFY;
                    let total_files = sh.total_files.load(Ordering::Relaxed);
                    let done_files_now = sh.done_files.load(Ordering::Relaxed) + sh.failed_files.load(Ordering::Relaxed);
                    let verify_done = sh.verify_done_bytes.load(Ordering::Relaxed);
                    let vfrac = if total > 0 {
                        (verify_done.min(total) as f32 / total as f32).clamp(0.0, 1.0)
                    } else if total_files > 0 {
                        (done_files_now.min(total_files) as f32 / total_files as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let frac = if phase == PH_SCAN { 0.0 } else if verifying { vfrac } else { sm_frac };
                    let (line, status) = if phase == PH_SCAN {
                        (
                            format!("{} file, {}", sh.scan_files.load(Ordering::Relaxed), fmt_bytes(sh.scan_bytes.load(Ordering::Relaxed))),
                            "Scansione".to_string(),
                        )
                    } else if verifying {
                        (
                            format!("Verifica {} · {}/{} file", e.spec.verify.label(), done_files_now.min(total_files), total_files),
                            "Verifica in corso".to_string(),
                        )
                    } else if paused {
                        (format!("In pausa · {}", fmt_bytes(done_b)), "In pausa".to_string())
                    } else {
                        let eta = eta_text(total.saturating_sub(done_b), sm_speed, false);
                        (format!("{} · {}", fmt_speed(sm_speed), eta), "In corso".to_string())
                    };
                    (frac, line, status, true, paused, false, ver, true, done_b, 0.0, verifying)
                }
                JobState::Done(r) => {
                    let (status, frac, badge, bp) = if r.cancelled {
                        ("Annullato".to_string(), if r.total_bytes > 0 { r.done_bytes as f32 / r.total_bytes as f32 } else { 0.0 }, "Annullato".to_string(), false)
                    } else if r.failed_files > 0 || !r.errors.is_empty() {
                        ("Completato con errori".to_string(), 1.0, "Errori".to_string(), false)
                    } else if r.verify != Verify::None {
                        ("Verifica superata".to_string(), 1.0, "Verifica superata".to_string(), true)
                    } else {
                        ("Completato".to_string(), 1.0, "Completato".to_string(), true)
                    };
                    let line = fmt_eta(r.active.as_secs_f64());
                    (frac, line, status, false, false, true, badge, bp, r.done_bytes, r.active.as_secs_f32(), false)
                }
            };
            rows.push(RowView {
                id: e.id,
                born: e.born,
                title: e.title.clone(),
                meta: e.meta.clone(),
                frac,
                line,
                status,
                done_bytes,
                done_secs,
                running,
                paused,
                verifying,
                done,
                badge,
                badge_primary,
            });
        }

        // Righe in uscita: dissolvenza e chiusura dell'altezza per ~220 ms.
        let now = Instant::now();
        let mut ghost_views: Vec<(RowView, f32)> = Vec::new();
        self.ghosts.retain(|g| {
            let t = (now.duration_since(g.born).as_secs_f32() / 0.22).clamp(0.0, 1.0);
            if t < 1.0 {
                ghost_views.push((g.view.clone(), 1.0 - t));
                true
            } else {
                false
            }
        });

        let mut act_pause: Option<usize> = None; // id del lavoro
        let mut act_remove: Option<usize> = None; // id del lavoro
        let mut act_clear_done = false;
        let mut act_clear_all = false;

        let row_h = 92.0;
        let empty_h = 92.0;
        let row_in = |born: Instant| -> f32 { ease_out((now.duration_since(born).as_secs_f32() / 0.24).clamp(0.0, 1.0)) };
        let rows_total_h: f32 = rows.iter().map(|r| row_in(r.born) * (row_h + 10.0)).sum();
        let ghosts_total_h: f32 = ghost_views.iter().map(|(_, rem)| ease_out(*rem) * (row_h + 10.0)).sum();
        let show_empty = rows.is_empty() && ghost_views.is_empty();
        let content_h = if show_empty { 70.0 + empty_h + 20.0 } else { 70.0 + rows_total_h + ghosts_total_h + 14.0 };
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, content_h), Sense::hover());
        depth_card(ui.painter(), rect, 20);
        let p = ui.painter().clone();

        // Intestazione: "Coda" + badge conteggio, azioni a destra
        p.text(pos2(rect.left() + 24.0, rect.top() + 32.0), Align2::LEFT_CENTER, "Coda", f_semi(18.0), TEXT);
        let tw = p.layout_no_wrap("Coda".into(), f_semi(18.0), TEXT).size().x;
        let count = format!("{}", rows.len());
        let cb = Rect::from_center_size(pos2(rect.left() + 24.0 + tw + 22.0, rect.top() + 32.0), vec2(26.0, 22.0));
        depth_pill(&p, cb, SURFACE_HI);
        p.text(cb.center(), Align2::CENTER_CENTER, count, f_mono(11.5), PRIMARY);
        // Indicazione sempre visibile in coda mentre la copia è in corso.
        if power::is_blocked() {
            let sbt = "Stand-by bloccato";
            let sbf = f_mono(10.5);
            let sbtw = p.layout_no_wrap(sbt.into(), sbf.clone(), POS).size().x;
            let sbr = Rect::from_min_size(
                pos2(cb.right() + 10.0, rect.top() + 32.0 - 11.0),
                vec2(sbtw + 38.0, 22.0),
            );
            p.rect_filled(sbr, CornerRadius::same(11), mix(SURFACE_HI, POS, 0.14));
            p.rect_stroke(
                sbr,
                CornerRadius::same(11),
                Stroke::new(1.0, fade(POS, 0.4)),
                StrokeKind::Inside,
            );
            status_dot(&p, pos2(sbr.left() + 15.0, sbr.center().y), POS, 3.0);
            p.text(
                pos2(sbr.left() + 26.0, sbr.center().y),
                Align2::LEFT_CENTER,
                sbt,
                sbf,
                POS,
            );
        }
        // bottoni intestazione
        let clear_lab = "Svuota coda";
        let done_lab = "Rimuovi completati";
        let twc = p.layout_no_wrap(clear_lab.into(), f_ui(12.0), TEXT2).size().x;
        let twd = p.layout_no_wrap(done_lab.into(), f_ui(12.0), TEXT2).size().x;
        let wc = twc + 24.0;
        let wd = twd + 24.0;
        let cr = Rect::from_center_size(pos2(rect.right() - 24.0 - wc * 0.5, rect.top() + 32.0), vec2(wc, 28.0));
        let dr = Rect::from_center_size(pos2(cr.left() - 8.0 - wd * 0.5, rect.top() + 32.0), vec2(wd, 28.0));
        let has_done = rows.iter().any(|r| r.done);
        let c_resp = ui.interact(cr, ui.scope_id().with("clear-all"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let d_resp = ui.interact(dr, ui.scope_id().with("clear-done"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if c_resp.hovered() && !rows.is_empty() {
            p.rect_filled(cr, CornerRadius::same(14), ERROR_BG);
        }
        if d_resp.hovered() && has_done {
            p.rect_filled(dr, CornerRadius::same(14), SURFACE_HI);
        }
        let cc = if c_resp.hovered() && !rows.is_empty() { ERROR_FG } else if rows.is_empty() { TEXT2.gamma_multiply(0.45) } else { TEXT2 };
        let dc = if d_resp.hovered() && has_done { TEXT } else if !has_done { TEXT2.gamma_multiply(0.45) } else { TEXT2 };
        p.text(cr.center(), Align2::CENTER_CENTER, clear_lab, f_ui(12.0), cc);
        p.text(dr.center(), Align2::CENTER_CENTER, done_lab, f_ui(12.0), dc);
        if c_resp.clicked() && !rows.is_empty() {
            act_clear_all = true;
        }
        if d_resp.clicked() && has_done {
            act_clear_done = true;
        }

        if show_empty {
            let er = Rect::from_min_size(pos2(rect.left() + 24.0, rect.top() + 70.0), vec2(rect.width() - 48.0, empty_h));
            p.rect_filled(er, CornerRadius::same(12), SURFACE);
            draw_icon_at(&p, "inbox", pos2(er.center().x, er.top() + 24.0), MUTED, 22.0);
            p.text(pos2(er.center().x, er.top() + 48.0), Align2::CENTER_CENTER, "Nessun trasferimento in coda", f_semi(13.5), TEXT);
            p.text(pos2(er.center().x, er.top() + 68.0), Align2::CENTER_CENTER, "Aggiungi una sorgente e una destinazione qui sopra per iniziare", f_ui(11.5), TEXT2);
        } else {
            let mut y = rect.top() + 70.0;
            for row in rows.iter() {
                // Entrata morbida: dissolvenza + scivolamento verso l'alto, con l'altezza che cresce.
                let e = row_in(row.born);
                let slide = (1.0 - e) * 10.0;
                let rr = Rect::from_min_size(pos2(rect.left() + 24.0, y + slide), vec2(rect.width() - 48.0, row_h));
                let hov_row = e > 0.9 && ui.rect_contains_pointer(rr);
                let row_bg = fade(mix(SURFACE, SURFACE_HI, if hov_row { 0.45 } else { 0.0 }), e);
                p.rect_filled(rr, CornerRadius::same(12), row_bg);
                p.rect_stroke(rr, CornerRadius::same(12), Stroke::new(1.0, fade(Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, if hov_row { 34 } else { 14 }), e)), StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(rr.min + vec2(12.0, 1.0), vec2(rr.width() - 24.0, 1.0)), 0.0, fade(Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 18), e));
                // cerchio icona a sinistra
                let icx = rr.left() + 36.0;
                let icy = rr.top() + row_h * 0.5;
                let (ic, iccol, icbg) = if row.done {
                    ("check", POS, Color32::from_rgb(0x22, 0x3A, 0x2E))
                } else {
                    ("copy", PRIMARY, ORANGE_DARK)
                };
                p.circle_filled(pos2(icx, icy), 20.0, fade(icbg, e));
                draw_icon_at(&p, ic, pos2(icx, icy), fade(iccol, e), 18.0);
                // titolo + badge
                let tx = rr.left() + 68.0;
                let ty = rr.top() + 26.0;
                let title_w = p.layout_no_wrap(row.title.clone(), f_semi(14.0), TEXT).size().x;
                p.text(pos2(tx, ty), Align2::LEFT_CENTER, row.title.clone(), f_semi(14.0), fade(TEXT, e));
                let bw = p.layout_no_wrap(row.badge.clone(), f_mono(11.0), PRIMARY).size().x + 16.0;
                let br = Rect::from_min_size(pos2(tx + title_w + 10.0, ty - 10.0), vec2(bw, 20.0));
                p.rect_filled(br, CornerRadius::same(10), fade(if row.badge_primary { ORANGE_DARK } else { SURFACE_HI }, e));
                p.text(br.center(), Align2::CENTER_CENTER, row.badge.clone(), f_mono(11.0), fade(if row.badge_primary { PRIMARY } else { TEXT2 }, e));
                // meta (percorso)
                let max_meta = (rr.right() - 260.0 - tx).max(80.0);
                p.text(pos2(tx, rr.top() + 48.0), Align2::LEFT_CENTER, truncate_to(&p, row.meta.clone(), f_mono(11.5), max_meta), f_mono(11.5), fade(MUTED, e));
                // barra progresso (interpolata)
                let bar = Rect::from_min_size(pos2(tx, rr.top() + 66.0), vec2((rr.right() - 250.0 - tx).max(80.0), 6.0));
                progress_rect(&p, bar, row.frac, fade(if row.done { POS } else { ORANGE }, e));
                // a destra: testo + pulsante tondo (con piccolo movimento)
                let bx = rr.right() - 34.0;
                let btn = Rect::from_center_size(pos2(bx, icy), vec2(36.0, 36.0));
                let (kind, label_txt) = if row.running {
                    (if row.paused { "play" } else { "pause" }, if row.paused { "Riprendi" } else { "Pausa" })
                } else {
                    ("close", "Rimuovi")
                };
                let interactive = !(row.running && row.verifying);
                let bresp = ui.interact(
                    btn,
                    ui.scope_id().with(("qbtn", row.id)),
                    if interactive { Sense::click() } else { Sense::hover() },
                );
                let bresp = if interactive {
                    bresp.on_hover_cursor(CursorIcon::PointingHand)
                } else {
                    bresp
                };
                let bhover = e > 0.9 && interactive && bresp.hovered();
                let bpressed = bhover && ui.input(|i| i.pointer.primary_down());
                let bdy = if bpressed { 1.0 } else if bhover { -1.0 } else { 0.0 };
                let btnv = btn.translate(vec2(0.0, bdy));
                p.rect_filled(btnv, CornerRadius::same(18), fade(if bhover { SURFACE_HIGHEST } else { SURFACE_HI }, e));
                let icol = if !interactive { TEXT2.gamma_multiply(0.45) } else if bhover { PRIMARY } else { TEXT2 };
                draw_icon_at(&p, kind, btnv.center(), fade(icol, e), 16.0);
                if e > 0.9 && interactive && bresp.clicked() {
                    if row.running {
                        act_pause = Some(row.id);
                    } else {
                        act_remove = Some(row.id);
                    }
                }
                if bhover && interactive {
                    show_hint(ui, btn, label_txt);
                }
                let rx = bx - 26.0;
                if row.running {
                    // due righe: velocita'/eta' in arancio chiaro, dati sotto
                    p.text(pos2(rx, rr.top() + 30.0), Align2::RIGHT_CENTER, row.line.clone(), f_mono(12.0), fade(PRIMARY, e));
                    p.text(pos2(rx, rr.top() + 50.0), Align2::RIGHT_CENTER, format!("{:.0}% · {}", row.frac * 100.0, row.status.clone()), f_mono(11.0), fade(TEXT2, e));
                } else if row.done {
                    p.text(pos2(rx, rr.top() + 30.0), Align2::RIGHT_CENTER, fmt_bytes(row.done_bytes), f_mono(12.0), fade(TEXT, e));
                    let timing = if row.status == "Verifica superata" || row.status == "Completato" {
                        format!("{} in {}", row.status, fmt_eta(row.done_secs as f64))
                    } else {
                        row.status.clone()
                    };
                    p.text(pos2(rx, rr.top() + 50.0), Align2::RIGHT_CENTER, timing, f_mono(11.0), fade(MUTED, e));
                } else {
                    p.text(pos2(rx, rr.top() + 30.0), Align2::RIGHT_CENTER, "In attesa", f_mono(12.0), fade(TEXT2, e));
                }
                y += (row_h + 10.0) * e;
            }
            // Righe in uscita: dissolvenza + chiusura verso l'alto
            for (g, rem) in ghost_views.iter() {
                let ga = rem.clamp(0.0, 1.0);
                let grow = ease_out(*rem);
                let gr = Rect::from_min_size(pos2(rect.left() + 24.0, y), vec2(rect.width() - 48.0, (row_h * grow).max(1.0)));
                let gp = p.with_clip_rect(gr);
                let full = Rect::from_min_size(gr.min, vec2(gr.width(), row_h));
                gp.rect_filled(full, CornerRadius::same(12), fade(SURFACE, ga));
                gp.rect_stroke(full, CornerRadius::same(12), Stroke::new(1.0, fade(Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 14), ga)), StrokeKind::Inside);
                let icy = full.top() + row_h * 0.5;
                gp.circle_filled(pos2(full.left() + 36.0, icy), 20.0, fade(Color32::from_rgb(0x22, 0x3A, 0x2E), ga));
                draw_icon_at(&gp, "check", pos2(full.left() + 36.0, icy), fade(POS, ga), 18.0);
                gp.text(pos2(full.left() + 68.0, full.top() + 26.0), Align2::LEFT_CENTER, g.title.clone(), f_semi(14.0), fade(TEXT, ga));
                gp.text(
                    pos2(full.left() + 68.0, full.top() + 48.0),
                    Align2::LEFT_CENTER,
                    truncate_to(&p, g.meta.clone(), f_mono(11.5), (full.width() - 330.0).max(80.0)),
                    f_mono(11.5),
                    fade(MUTED, ga),
                );
                y += (row_h + 10.0) * grow;
            }
        }

        if let Some(id) = act_pause {
            if let Some(e) = self.queue.iter().find(|e| e.id == id) {
                if let JobState::Running(h) = &e.state {
                    h.pause(!h.is_paused());
                }
            }
        }
        if let Some(id) = act_remove {
            if let Some(idx) = self.queue.iter().position(|e| e.id == id) {
                if matches!(self.queue[idx].state, JobState::Done(_)) {
                    if let Some(rv) = rows.iter().find(|r| r.id == id) {
                        self.ghosts.push(Ghost { view: rv.clone(), born: Instant::now() });
                    }
                    self.queue.remove(idx);
                    self.smooth.remove(&id);
                    if let Some(a) = self.active {
                        if a == idx {
                            self.active = None;
                        } else if idx < a {
                            self.active = Some(a - 1);
                        }
                    }
                    self.show_toast("Rimosso dalla coda", ToastKind::Info);
                }
            }
        }
        if act_clear_done {
            let active_id = self.active.map(|i| self.queue[i].id);
            for e in &self.queue {
                if matches!(e.state, JobState::Done(_)) {
                    if self.ghosts.len() < 6 {
                        if let Some(rv) = rows.iter().find(|r| r.id == e.id) {
                            self.ghosts.push(Ghost { view: rv.clone(), born: Instant::now() });
                        }
                    }
                    self.smooth.remove(&e.id);
                }
            }
            self.queue.retain(|e| !matches!(e.state, JobState::Done(_)));
            self.active = active_id.and_then(|id| self.queue.iter().position(|e| e.id == id));
        }
        if act_clear_all {
            let active_id = self.active.map(|i| self.queue[i].id);
            for e in &self.queue {
                if Some(e.id) != active_id {
                    if self.ghosts.len() < 6 {
                        if let Some(rv) = rows.iter().find(|r| r.id == e.id) {
                            self.ghosts.push(Ghost { view: rv.clone(), born: Instant::now() });
                        }
                    }
                    self.smooth.remove(&e.id);
                }
            }
            self.queue.retain(|e| Some(e.id) == active_id);
            self.active = active_id.and_then(|id| self.queue.iter().position(|e| e.id == id));
        }
    }

    fn summary_card(&mut self, ui: &mut Ui) {
        // Riepilogo compatto dell'ultimo lavoro concluso, in linea col tema.
        let (title, r) = match &self.last_report {
            Some(x) => (x.0.clone(), x.1.clone()),
            None => return,
        };
        let verified_ok = r.verify != Verify::None
            && !r.cancelled
            && r.failed_files == 0
            && r.errors.is_empty();
        let (status, col) = if r.cancelled {
            ("Annullato", PRIMARY)
        } else if r.failed_files > 0 || !r.errors.is_empty() {
            ("Completato con errori", ERROR_FG)
        } else if verified_ok {
            ("Verifica superata", POS)
        } else {
            ("Completato", POS)
        };
        // Entrata morbida: altezza che cresce + contenuto ritagliato dentro la scheda.
        let pres = ease_out(self.summary_t.clamp(0.0, 1.0));
        if pres <= 0.01 {
            return;
        }
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 104.0 * pres), Sense::hover());
        depth_card(ui.painter(), rect, 20);
        let p = ui.painter().clone().with_clip_rect(rect);
        let a = pres;
        status_dot(&p, pos2(rect.left() + 30.0, rect.top() + 26.0), fade(col, a), 4.0);
        p.text(pos2(rect.left() + 42.0, rect.top() + 26.0), Align2::LEFT_CENTER, status, f_ui(12.5), fade(col, a));
        p.text(pos2(rect.left() + 42.0 + p.layout_no_wrap(status.into(), f_ui(12.5), TEXT).size().x + 14.0, rect.top() + 26.0), Align2::LEFT_CENTER, title, f_mono(11.5), fade(MUTED, a));
        let stats = [
            ("File copiati", format!("{}", r.done_files)),
            ("Dati", fmt_bytes(r.done_bytes)),
            ("Tempo attivo", format!("{:.1} s", r.active.as_secs_f64())),
            ("Velocità media", fmt_speed(r.avg_bps)),
            (
                "Verifica",
                if r.verify == Verify::None {
                    "Nessuna".to_string()
                } else if r.cancelled {
                    "—".to_string()
                } else {
                    "Superata".to_string()
                },
            ),
        ];
        let mut x = rect.left() + 24.0;
        for (i, (lab, val)) in stats.iter().enumerate() {
            let cell_w = ((rect.width() - 48.0) / 5.0).floor();
            if i > 0 {
                p.rect_filled(Rect::from_min_size(pos2(x - 8.0, rect.top() + 50.0), vec2(1.0, 38.0)), 0.0, fade(Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 80), a));
            }
            p.text(pos2(x + 4.0, rect.top() + 54.0), Align2::LEFT_TOP, *lab, f_ui(11.0), fade(MUTED, a));
            p.text(pos2(x + 4.0, rect.top() + 70.0), Align2::LEFT_TOP, val.clone(), f_mono(18.0), fade(if i == 3 { PRIMARY } else { TEXT }, a));
            x += cell_w;
        }
    }
}

/// Piccolo arco rotante per la fase di verifica (animato dal tempo della GUI).
fn draw_spinner(p: &egui::Painter, c: egui::Pos2, r: f32, angle: f32, color: Color32) {
    let segs = 16;
    for i in 0..segs {
        let a0 = angle + i as f32 * 0.32;
        let a1 = a0 + 0.32;
        let alpha = ((i as f32 + 1.0) / segs as f32).clamp(0.12, 1.0);
        p.line_segment(
            [
                c + vec2(a0.cos() * r, a0.sin() * r),
                c + vec2(a1.cos() * r, a1.sin() * r),
            ],
            Stroke::new(2.0, color.gamma_multiply(alpha)),
        );
    }
}

/// Barra di avanzamento su un rettangolo gia' noto.
fn progress_rect(p: &egui::Painter, rect: Rect, frac: f32, color: Color32) {
    let r = (rect.height() * 0.5).round() as u8;
    p.rect_filled(rect, CornerRadius::same(r), WELL_BG);
    p.rect_stroke(rect, CornerRadius::same(r), Stroke::new(1.0, Color32::from_black_alpha(90)), StrokeKind::Inside);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        let w = (rect.width() * f).max(rect.height());
        let fill = Rect::from_min_size(rect.min, vec2(w.min(rect.width()), rect.height()));
        p.rect_filled(fill, CornerRadius::same(r), color);
        if rect.height() >= 5.0 {
            let top = Rect::from_min_max(fill.min + vec2(r as f32, 1.0), pos2(fill.max.x - r as f32, fill.min.y + 2.0));
            p.rect_filled(top, 0.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 255, 80));
        }
    }
}

/// Altezza della riga Sorgente/Destinazione in base alle sorgenti aggiunte.
fn flow_height(n_sources: usize) -> f32 {
    if n_sources == 0 {
        182.0
    } else {
        let rows = n_sources.min(3) as f32;
        let extra = if n_sources > 3 { 18.0 } else { 0.0 };
        60.0 + (52.0 + rows * 28.0 + extra + 34.0) + 24.0
    }
}

/// Formatta la velocita' in due parti: cifra e unita' (per la cifra grande).
fn fmt_bytes_speed(bps: f64) -> (String, String) {
    let s = fmt_speed(bps);
    match s.find(' ') {
        Some(i) => (s[..i].to_string(), s[i + 1..].to_string()),
        None => (s, String::new()),
    }
}

/// Tronca una stringa a un numero massimo di caratteri, con "…".
fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        s.chars().take(max_chars.saturating_sub(1)).collect::<String>() + "…"
    }
}

/// Tronca una stringa con "…" se supera la larghezza data.
fn truncate_to(p: &egui::Painter, text: String, font: FontId, max_w: f32) -> String {
    if p.layout_no_wrap(text.clone(), font.clone(), TEXT).size().x <= max_w {
        return text;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let cand: String = chars[..mid].iter().collect::<String>() + "…";
        if p.layout_no_wrap(cand, font.clone(), TEXT).size().x <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo].iter().collect::<String>() + "…"
}

/// Tooltip leggero in stile tema per un controllo.
fn show_hint(ui: &Ui, rect: Rect, text: &str) {
    let p = ui.painter();
    let galley = p.layout_no_wrap(text.to_string(), f_ui(11.5), TEXT);
    let w = galley.size().x + 20.0;
    let h = 24.0;
    let tip = Rect::from_center_size(pos2(rect.center().x, rect.bottom() + 18.0), vec2(w, h));
    let cr = CornerRadius::same(12);
    p.rect_filled(tip.translate(vec2(0.0, 3.0)), cr, Color32::from_black_alpha(80));
    p.rect_filled(tip, cr, SURFACE_HIGHEST);
    p.rect_stroke(tip, cr, Stroke::new(1.0, OUTLINE), StrokeKind::Inside);
    p.galley(pos2(tip.left() + 10.0, tip.center().y - galley.size().y * 0.5), galley, TEXT);
}

/// Spazio libero (approssimato, in byte) della cartella di destinazione, se esiste.
fn dest_free_space(dest: &str) -> Option<u64> {
    let d = dest.trim().trim_matches('"');
    if d.is_empty() {
        return None;
    }
    let mut path = PathBuf::from(d);
    while !path.exists() {
        if !path.pop() {
            return None;
        }
    }
    let p = path.to_string_lossy().to_string();
    let p = if p.len() == 2 && p.ends_with(':') { format!("{}\\", p) } else { p };
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDiskFreeSpaceExW(dir: *const u16, free: *mut u64, total: *mut u64, total_free: *mut u64) -> i32;
        }
        let wide: Vec<u16> = std::ffi::OsStr::new(&p).encode_wide().chain(std::iter::once(0)).collect();
        let mut free = 0u64;
        let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
        if ok != 0 { Some(free) } else { None }
    }
    #[cfg(not(windows))]
    {
        let _ = p;
        None
    }
}

impl eframe::App for CopyFastApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_channel();
        self.start_next();
        // Il blocco vale per tutta la copia, anche in pausa, e si toglie a
        // fine copia, annullamento o errore. Il motore ha la sua guardia:
        // questa tiene allineata l'interfaccia (pillola "Stand-by bloccato").
        let copy_active = self.active.is_some()
            || self
                .queue
                .iter()
                .any(|e| matches!(e.state, JobState::Running(_)));
        if copy_active && self.sleep.is_none() {
            self.sleep = Some(power::SleepGuard::acquire());
        } else if !copy_active && self.sleep.is_some() {
            self.sleep = None;
        }
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);

        // File trascinati nella finestra
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() {
            let mut added = 0usize;
            let mut last = String::new();
            for f in dropped {
                let p = f.path().to_path_buf();
                if !p.as_os_str().is_empty() {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| p.display().to_string());
                    if self.add_source(p) {
                        added += 1;
                        last = name;
                    }
                }
            }
            if added == 1 {
                self.show_toast(format!("Aggiunto: {}", truncate_str(&last, 48)), ToastKind::Ok);
            } else if added > 1 {
                self.show_toast(format!("Aggiunti {} file", added), ToastKind::Ok);
            }
        }

        // Valori smussati del lavoro attivo: servono solo al disegno, il motore non li aspetta.
        if let Some(idx) = self.active {
            if let Some(JobState::Running(h)) = self.queue.get(idx).map(|e| &e.state) {
                let id = self.queue[idx].id;
                let sh = &h.shared;
                let total = sh.total_bytes.load(Ordering::Relaxed);
                let done = sh.done_bytes.load(Ordering::Relaxed).min(total.max(1));
                let frac_true = if total > 0 { done as f32 / total as f32 } else { 0.0 };
                let sp_true = sh.speed_bps.load(Ordering::Relaxed) as f64;
                let phase_now = sh.phase.load(Ordering::Relaxed);
                let paused_now = h.is_paused();
                let e = self.smooth.entry(id).or_insert((0.0, sp_true));
                let k = 1.0 - (-dt * 9.0).exp();
                e.0 += (frac_true - e.0) * k;
                if (frac_true - e.0).abs() < 0.0004 || e.0 > frac_true {
                    e.0 = frac_true;
                }
                let ks = 1.0 - (-(dt as f64) * 5.0).exp();
                e.1 += (sp_true - e.1) * ks;
                if (sp_true - e.1).abs() <= sp_true.abs() * 0.002 + 1.0 {
                    e.1 = sp_true;
                }
                if self.trace_at.elapsed() >= Duration::from_millis(200)
                    && phase_now == PH_COPY
                    && !paused_now
                {
                    self.trace_at = Instant::now();
                    let v = sp_true as f32;
                    if self.trace.len() >= TRACE_MAX {
                        self.trace.pop_front();
                    }
                    self.trace.push_back(v);
                }
            }
        }

        // Animazioni di stato: avvicinamento esponenziale ai valori bersaglio.
        let dragging = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let act_t = if self.active.is_some() { 1.0 } else { 0.0 };
        let sum_t = if self.active.is_none() && self.last_report.is_some() { 1.0 } else { 0.0 };
        let adv_t = if self.advanced { 1.0 } else { 0.0 };
        let drop_t = if dragging { 1.0 } else { 0.0 };
        let flow_t = flow_height(self.sources.len());
        approach(&mut self.active_t, act_t, dt, 11.0);
        approach(&mut self.summary_t, sum_t, dt, 10.0);
        approach(&mut self.adv_t, adv_t, dt, 12.0);
        approach(&mut self.drop_t, drop_t, dt, 14.0);
        approach(&mut self.flow_t, flow_t, dt, 11.0);
        let sel = match self.preset {
            SpeedPreset::Risparmio => Some(0),
            SpeedPreset::Bilanciato => Some(1),
            SpeedPreset::Veloce => Some(2),
            SpeedPreset::Massimo => Some(3),
            _ => None,
        };
        let mut preset_busy = false;
        for i in 0..4 {
            let t = if sel == Some(i) { 1.0 } else { 0.0 };
            let v = approach(&mut self.preset_t[i], t, dt, 16.0);
            if (v - t).abs() > 0.002 {
                preset_busy = true;
            }
        }
        let custom_t = if self.preset == SpeedPreset::Personalizzato { 1.0 } else { 0.0 };
        let cv = approach(&mut self.custom_t, custom_t, dt, 12.0);
        if (cv - custom_t).abs() > 0.002 {
            preset_busy = true;
        }
        if let Some(t0) = self.swap_at {
            if t0.elapsed() >= Duration::from_millis(420) {
                self.swap_at = None;
            }
        }
        self.ghosts.retain(|g| g.born.elapsed() < Duration::from_millis(240));
        if let Some(t) = &self.toast {
            if t.born.elapsed() >= Duration::from_millis(2800) {
                self.toast = None;
            }
        }

        // Ridisegno: ~60 fps durante trasferimento o animazioni, 4 fps a riposo.
        let busy = self.active.is_some()
            || self.swap_at.is_some()
            || self.toast.is_some()
            || !self.ghosts.is_empty()
            || preset_busy
            || (self.active_t - act_t).abs() > 0.001
            || (self.summary_t - sum_t).abs() > 0.001
            || (self.adv_t - adv_t).abs() > 0.001
            || (self.drop_t - drop_t).abs() > 0.001
            || (self.flow_t - flow_t).abs() > 0.05
            || (self.op_x - self.op_tx).abs() > 0.1
            || (self.op_w - self.op_tw).abs() > 0.1;
        if busy {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let screen = ui.max_rect();
        let p = ui.painter().clone();
        paint_page(&p, screen);

        // Barra superiore trasparente (usa lo sfondo della pagina)
        egui::Panel::top("top")
            .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin { left: 24, right: 24, top: 14, bottom: 0 }))
            .show(ui, |ui| {
                self.top_bar(ui);
                ui.add_space(8.0);
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin { left: 24, right: 24, top: 8, bottom: 24 }))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let avail = ui.available_width();
                    let w = avail.min(1272.0);
                    let pad = ((avail - w) / 2.0).max(0.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(pad);
                        ui.vertical(|ui| {
                            ui.set_width(w);
                            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);

                            // Riga principale: colonna preset (264) + area di lavoro
                            let side_w = 264.0;
                            let gap = 16.0;
                            let main_w = w - side_w - gap;
                            let side_h: f32 = 700.0;
                            let flow_h: f32 = 26.0 + flow_height(self.sources.len());
                            let dock_h = 76.0 + 180.0 * ease_out(self.adv_t.clamp(0.0, 1.0));
                            let top_block_h = flow_h + 12.0 + dock_h + 12.0;
                            let active_h = if self.active.is_some() { 240.0 } else { 0.0 };
                            let summary_h = if self.active.is_none() && self.last_report.is_some() { 130.0 } else { 0.0 };
                            let col_h = (top_block_h + active_h + summary_h + 8.0).max(side_h);
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                // ---- Colonna sinistra
                                ui.allocate_ui_with_layout(vec2(side_w, col_h), egui::Layout::top_down(Align::Min), |ui| {
                                    self.sidebar(ui);
                                });
                                // ---- Area di lavoro
                                ui.allocate_ui_with_layout(vec2(main_w, col_h), egui::Layout::top_down(Align::Min), |ui| {
                                    ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                                    if self.active.is_some() && self.active_t > 0.01 {
                                        self.instrument_card(ui);
                                        ui.add_space(4.0);
                                    }
                                    self.flow_card(ui);
                                    ui.add_space(4.0);
                                    self.action_dock(ui);
                                    if self.active.is_none() && self.last_report.is_some() && self.summary_t > 0.01 {
                                        self.summary_card(ui);
                                    }
                                    ui.add_space(4.0);
                                    self.queue_card(ui);
                                });
                            });
                            ui.add_space(24.0);
                        });
                    });
                });
            });

        // Messaggio di stato in sovrimpressione (dissolvenza + scorrimento).
        let ctx = ui.ctx().clone();
        render_toast(&ctx, &self.toast);
        if self.toast.is_some() || self.swap_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }
}

/// Messaggio di stato in basso: entra dal basso con dissolvenza, esce con dissolvenza.
#[allow(deprecated)]
fn render_toast(ctx: &egui::Context, toast: &Option<Toast>) {
    let Some(t) = toast else { return };
    let elapsed = t.born.elapsed().as_secs_f32();
    let life = 2.8f32;
    let appear = ease_out((elapsed / 0.18).clamp(0.0, 1.0));
    let leaving = ((elapsed - (life - 0.30)) / 0.30).clamp(0.0, 1.0);
    let alpha = appear * (1.0 - ease_out(leaving));
    let slide = (1.0 - appear) * 16.0 + ease_out(leaving) * 10.0;
    let (icon_kind, accent) = match t.kind {
        ToastKind::Ok => ("check", POS),
        ToastKind::Info => ("bolt", PRIMARY),
        ToastKind::Error => ("close", ERROR_FG),
    };
    let text = t.text.clone();
    egui::Area::new(egui::Id::new("cf_toast"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -24.0))
        .interactable(false)
        .show(ctx, |ui| {
            let font = f_ui(12.5);
            let galley = ui.painter().layout_no_wrap(text.clone(), font.clone(), TEXT);
            let w = galley.size().x + 58.0;
            let h = 40.0;
            let (rect, _) = ui.allocate_exact_size(vec2(w, h + 18.0), Sense::hover());
            let pill = Rect::from_min_size(pos2(rect.left(), rect.top() + 8.0 + slide), vec2(w, h));
            let p = ui.painter();
            let cr = CornerRadius::same(20);
            p.rect_filled(pill.translate(vec2(0.0, 6.0)).expand(2.0), cr, fade(Color32::from_black_alpha(90), alpha));
            p.rect_filled(pill, cr, fade(SURFACE_HIGHEST, alpha));
            p.rect_stroke(pill, cr, Stroke::new(1.0, fade(mix(OUTLINE, accent, 0.55), alpha)), StrokeKind::Inside);
            let ic = pos2(pill.left() + 22.0, pill.center().y);
            p.circle_filled(ic, 12.0, fade(mix(SURFACE_HI, accent, 0.22), alpha));
            draw_icon_at(p, icon_kind, ic, fade(accent, alpha), 13.0);
            p.text(pos2(pill.left() + 42.0, pill.center().y), Align2::LEFT_CENTER, text.clone(), font, fade(TEXT, alpha));
        });
}

/// Nasconde la console quando la GUI viene aperta con doppio clic (console tutta nostra).
#[cfg(windows)]
fn hide_console_if_owned() {
    use core::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleWindow() -> *mut c_void;
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
        fn FreeConsole() -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
    }
    unsafe {
        let hwnd = GetConsoleWindow();
        if hwnd.is_null() {
            return;
        }
        let mut pid = 0u32;
        let n = GetConsoleProcessList(&mut pid, 1);
        if n <= 1 {
            ShowWindow(hwnd, 0); // SW_HIDE
            FreeConsole();
        }
    }
}

#[cfg(not(windows))]
fn hide_console_if_owned() {}

pub fn run_gui() -> i32 {
    hide_console_if_owned();
    let icon = egui::IconData {
        rgba: LOGO_RGBA.to_vec(),
        width: 256,
        height: 256,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 1000.0])
            .with_min_inner_size([1060.0, 760.0])
            .with_title("CopyFast")
            .with_icon(Arc::new(icon)),
        // Rendering Direct3D (wgpu): su Windows evita le finestre bianche
        // che il backend OpenGL (glow) puo' mostrare con alcuni driver/display.
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let res = eframe::run_native(
        "CopyFast",
        options,
        Box::new(|cc| Ok(Box::new(CopyFastApp::new(cc)))),
    );
    match res {
        Ok(()) => 0,
        Err(e) => {
            let msg = format!("Impossibile avviare l'interfaccia grafica: {}", e);
            eprintln!("{}", msg);
            let _ = rfd::MessageDialog::new()
                .set_title("CopyFast")
                .set_description(&msg)
                .set_level(rfd::MessageLevel::Error)
                .show();
            1
        }
    }
}
