//! Kit UI di CopyFast: palette "Moderno", font, stile e controlli
//! disegnati a mano. Usato dalla GUI di CopyFast.
#![allow(dead_code)]

use eframe::egui;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Margin, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui,
};

pub const BG: Color32 = Color32::from_rgb(0x0E, 0x13, 0x1E); // pagina

pub const BG_TOP: Color32 = Color32::from_rgb(0x14, 0x19, 0x24); // Atmosfera: bagliore caldo in alto

pub const BG_BOT: Color32 = Color32::from_rgb(0x09, 0x0E, 0x19); // Atmosfera: fondo profondo

pub const SURFACE_LOW: Color32 = Color32::from_rgb(0x17, 0x1C, 0x27); // scheda

pub const SURFACE: Color32 = Color32::from_rgb(0x1B, 0x20, 0x2B); // riga, controllo

pub const SURFACE_HI: Color32 = Color32::from_rgb(0x25, 0x2A, 0x35); // pillola, hover

pub const SURFACE_HIGHEST: Color32 = Color32::from_rgb(0x30, 0x35, 0x41); // hover forte

pub const WELL_BG: Color32 = Color32::from_rgb(0x09, 0x0E, 0x19); // pozzetto incassato (campi)

pub const OUTLINE: Color32 = Color32::from_rgb(0x3A, 0x42, 0x55); // bordo neutro

pub const HAIRLINE: Color32 = Color32::from_rgb(0x2A, 0x2F, 0x3B); // bordo 1px

pub const TEXT: Color32 = Color32::from_rgb(0xDE, 0xE2, 0xF2); // primario

pub const TEXT2: Color32 = Color32::from_rgb(0xC4, 0xC7, 0xD7); // secondario

pub const MUTED: Color32 = Color32::from_rgb(0x8A, 0x92, 0xA6); // didascalie

pub const PRIMARY: Color32 = Color32::from_rgb(0xFF, 0xB6, 0x93); // CTA: testo chiaro su arancio

pub const ON_PRIMARY: Color32 = Color32::from_rgb(0x56, 0x1F, 0x00);

pub const ORANGE: Color32 = Color32::from_rgb(0xF4, 0x6A, 0x12); // accent

pub const ORANGE_HOVER: Color32 = Color32::from_rgb(0xF4, 0x7C, 0x2E);

pub const ORANGE_DARK: Color32 = Color32::from_rgb(0x74, 0x34, 0x11); // pillola selezionata

pub const ORANGE_DARK_HOVER: Color32 = Color32::from_rgb(0x8A, 0x3F, 0x16);

pub const ON_ORANGE_DARK: Color32 = Color32::from_rgb(0xF9, 0x9F, 0x73);

pub const TERTIARY: Color32 = Color32::from_rgb(0x99, 0xCB, 0xFF); // blu destinazione

pub const TERTIARY_CONTAINER: Color32 = Color32::from_rgb(0x00, 0x9A, 0xF3);

pub const ON_TERTIARY: Color32 = Color32::from_rgb(0x00, 0x33, 0x55);

pub const ERROR_BG: Color32 = Color32::from_rgb(0x93, 0x00, 0x0A);

pub const ERROR_FG: Color32 = Color32::from_rgb(0xFF, 0xDA, 0xD6);

pub const POS: Color32 = Color32::from_rgb(0x7F, 0xD1, 0xA2);

pub const WARN: Color32 = Color32::from_rgb(0xFF, 0xB6, 0x93);

pub const LOGO_RGBA: &[u8] = include_bytes!("../assets/logo_256.rgba");

pub fn f_ui(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn f_semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Semibold".into()))
}

pub fn f_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Mono".into()))
}

pub fn rt(text: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(text).font(font).color(color)
}

/// Carica Segoe UI / Segoe UI Semibold / Consolas dai font di sistema di Windows
/// (nessun font ridistribuito nel binario). Se mancano, restano i font interni di egui.
pub fn setup_fonts(ctx: &egui::Context) {
    use egui::FontData;
    use std::sync::Arc as SArc;
    let mut fonts = egui::FontDefinitions::default();
    let prop_default = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mono_default = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let dir = std::path::Path::new(r"C:\Windows\Fonts");
    let load = |file: &str, alias: &str, fonts: &mut egui::FontDefinitions| -> bool {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => {
                fonts.font_data.insert(alias.to_string(), SArc::new(FontData::from_owned(bytes)));
                true
            }
            Err(_) => false,
        }
    };
    let mut prop = prop_default.clone();
    let mut semi = prop_default.clone();
    let mut mono = mono_default;
    if load("segoeui.ttf", "cg-ui", &mut fonts) {
        prop.insert(0, "cg-ui".into());
    }
    if load("seguisb.ttf", "cg-semi", &mut fonts) {
        semi.insert(0, "cg-semi".into());
    } else if prop.first().map(|s| s == "cg-ui").unwrap_or(false) {
        semi = prop.clone();
    }
    if load("consola.ttf", "cg-mono", &mut fonts) {
        mono.insert(0, "cg-mono".into());
    }
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(FontFamily::Name("Semibold".into()), semi);
    fonts.families.insert(FontFamily::Name("Mono".into()), mono);
    ctx.set_fonts(fonts);
}

pub fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE_LOW;
    v.window_stroke = Stroke::new(1.0, OUTLINE);
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = WELL_BG;
    v.faint_bg_color = SURFACE_LOW;
    v.hyperlink_color = PRIMARY;
    v.error_fg_color = ERROR_FG;
    v.warn_fg_color = WARN;
    v.selection.bg_fill = Color32::from_rgb(0x74, 0x34, 0x11);
    v.selection.stroke = Stroke::new(1.0, PRIMARY);
    v.override_text_color = Some(TEXT);
    let r = CornerRadius::same(10);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = SURFACE_LOW;
    w.noninteractive.weak_bg_fill = SURFACE_LOW;
    w.noninteractive.bg_stroke = Stroke::new(1.0, OUTLINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT2);
    w.noninteractive.corner_radius = r;
    w.inactive.bg_fill = SURFACE;
    w.inactive.weak_bg_fill = SURFACE;
    w.inactive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = r;
    w.inactive.expansion = 0.0;
    w.hovered.bg_fill = SURFACE_HI;
    w.hovered.weak_bg_fill = SURFACE_HI;
    w.hovered.bg_stroke = Stroke::new(1.0, OUTLINE);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = SURFACE_HIGHEST;
    w.active.weak_bg_fill = SURFACE_HIGHEST;
    w.active.bg_stroke = Stroke::new(1.0, PRIMARY);
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;
    w.open.bg_fill = SURFACE_HI;
    w.open.weak_bg_fill = SURFACE_HI;
    w.open.bg_stroke = Stroke::new(1.0, HAIRLINE);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = r;
    w.open.expansion = 0.0;
    style.visuals = v;
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.interact_size = vec2(40.0, 32.0);
    style.spacing.scroll.foreground_color = false;
    style.spacing.scroll.bar_width = 8.0;
    ctx.set_style_of(egui::Theme::Dark, style);
}

/// Rettangolo con raggio, riempimento e bordo.
pub fn paint_rect(p: &egui::Painter, rect: Rect, r: u8, fill: Color32, stroke: Stroke) {
    if fill != Color32::TRANSPARENT {
        p.rect_filled(rect, CornerRadius::same(r), fill);
    }
    if stroke != Stroke::NONE {
        p.rect_stroke(rect, CornerRadius::same(r), stroke, StrokeKind::Inside);
    }
}

/// Scheda con profondita': ombra morbida sotto, luce in alto, bordo tenue.
pub fn depth_card(p: &egui::Painter, rect: Rect, r: u8) {
    let cr = CornerRadius::same(r);
    p.rect_filled(rect.translate(vec2(0.0, 6.0)).expand(3.0), cr, Color32::from_black_alpha(70));
    p.rect_filled(rect.translate(vec2(0.0, 10.0)).expand(6.0), cr, Color32::from_black_alpha(32));
    p.rect_filled(rect, cr, SURFACE_LOW);
    p.rect_stroke(rect, cr, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xA8, 0x8A, 0x7E, 46)), StrokeKind::Inside);
    let top = Rect::from_min_max(rect.min + vec2(r as f32, 1.0), pos2(rect.max.x - r as f32, rect.min.y + 2.0));
    p.rect_filled(top, 0.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 16));
}

/// Poppetto incassato: fondo piu' scuro, ombra interna in alto, luce in basso.
pub fn depth_well(p: &egui::Painter, rect: Rect, r: u8) {
    let cr = CornerRadius::same(r);
    p.rect_filled(rect, cr, WELL_BG);
    p.rect_stroke(rect, cr, Stroke::new(1.0, Color32::from_black_alpha(110)), StrokeKind::Inside);
    let top = Rect::from_min_max(rect.min + vec2(r as f32, 1.0), pos2(rect.max.x - r as f32, rect.min.y + 3.0));
    p.rect_filled(top, 0.0, Color32::from_black_alpha(96));
}

/// Pillola con profondita' (chip, controlli segmentati).
pub fn depth_pill(p: &egui::Painter, rect: Rect, fill: Color32) {
    let cr = CornerRadius::same(18);
    p.rect_filled(rect.translate(vec2(0.0, 3.0)), cr, Color32::from_black_alpha(60));
    p.rect_filled(rect, cr, fill);
    if fill == SURFACE_LOW || fill == SURFACE_HI {
        p.rect_stroke(rect, cr, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xA8, 0x8A, 0x7E, 36)), StrokeKind::Inside);
    }
    let top = Rect::from_min_max(rect.min + vec2(12.0, 1.0), pos2(rect.max.x - 12.0, rect.min.y + 2.0));
    p.rect_filled(top, 0.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 30));
}

/// Riempimento della pagina: gradiente verticale continuo (alto piu' chiaro,
/// fondo profondo), bagliore caldo tenue in alto e riflesso blu in basso.
/// Ogni riga e' un rettangolo pieno di 1 px: nessuna sovrapposizione, nessuna fascia.
pub fn paint_page(p: &egui::Painter, rect: Rect) {
    let warm = Color32::from_rgb(0xF4, 0x6A, 0x12);
    let blue = Color32::from_rgb(0x00, 0x9A, 0xF3);
    let y0 = rect.top().floor() as i32;
    let y1 = rect.bottom().ceil() as i32;
    let h = rect.height().max(1.0);
    let warm_h = 190.0f32;
    let blue_h = 280.0f32;
    for y in y0..y1 {
        let dy = y as f32 - rect.top();
        let t = (dy / h).clamp(0.0, 1.0);
        let mut col = if t < 0.34 {
            BG_TOP.lerp_to_gamma(BG, t / 0.34)
        } else {
            BG.lerp_to_gamma(BG_BOT, (t - 0.34) / 0.66)
        };
        if dy < warm_h {
            let k = 1.0 - dy / warm_h;
            col = col.lerp_to_gamma(warm, 0.085 * k * k);
        }
        let from_bottom = rect.bottom() - (y as f32 + 1.0);
        if from_bottom < blue_h {
            let k = 1.0 - from_bottom / blue_h;
            col = col.lerp_to_gamma(blue, 0.075 * k * k);
        }
        p.rect_filled(Rect::from_min_max(pos2(rect.left(), y as f32), pos2(rect.right(), y as f32 + 1.0)), 0.0, col);
    }
}

pub struct Btn {
    fill: Color32,
    hover: Color32,
    pressed: Color32,
    stroke: Stroke,
    text: Color32,
    radius: u8,
    font: FontId,
    pad_x: f32,
    on_dark: bool,
}

pub fn button(ui: &mut Ui, label: &str, st: &Btn, height: f32, min_w: f32, enabled: bool) -> egui::Response {
    let tw = ui.painter().layout_no_wrap(label.to_string(), st.font.clone(), st.text).size().x;
    let w = (tw + st.pad_x * 2.0).max(min_w);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), sense);
    let hovered = enabled && resp.hovered();
    let pressed = hovered && ui.input(|i| i.pointer.primary_down());
    let fill = if !enabled {
        if st.fill == Color32::TRANSPARENT { Color32::TRANSPARENT } else { st.fill.gamma_multiply(0.45) }
    } else if pressed {
        st.pressed
    } else if hovered {
        st.hover
    } else {
        st.fill
    };
    let p = ui.painter();
    // Piccolo movimento: sale di 1 px al passaggio, scende di 1 px alla pressione.
    let dy = if !enabled { 0.0 } else if pressed { 1.0 } else if hovered { -1.0 } else { 0.0 };
    let vr = rect.translate(vec2(0.0, dy));
    if st.on_dark {
        paint_rect(p, vr, st.radius, fill, st.stroke);
        if fill == SURFACE_HI || fill == SURFACE_HIGHEST {
            p.rect_stroke(vr, CornerRadius::same(st.radius), Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 22)), StrokeKind::Inside);
        }
    } else {
        if hovered && !pressed {
            p.rect_filled(vr.translate(vec2(0.0, 4.0)).expand(2.0), CornerRadius::same((height * 0.5) as u8 + 2), Color32::from_rgba_unmultiplied(0xF4, 0x6A, 0x12, 44));
        }
        paint_rect(p, vr, st.radius, fill, st.stroke);
    }
    let col = if enabled { st.text } else { st.text.gamma_multiply(0.45) };
    p.text(vr.center(), Align2::CENTER_CENTER, label, st.font.clone(), col);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// CTA principale: pillola chiara con testo arancio scuro, ombra calda.
pub fn btn_primary(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let st = Btn {
        fill: PRIMARY,
        hover: ORANGE,
        pressed: ORANGE_HOVER,
        stroke: Stroke::NONE,
        text: ON_PRIMARY,
        radius: (height * 0.5) as u8,
        font: f_semi(14.0),
        pad_x: 24.0,
        on_dark: false,
    };
    button(ui, label, &st, height, 0.0, true)
}

/// Bottone secondario a pillola (chip con icona opzionale).
pub fn btn_chip(ui: &mut Ui, label: &str, height: f32, strong: bool, enabled: bool) -> egui::Response {
    let st = Btn {
        fill: if strong { SURFACE_HI } else { SURFACE },
        hover: if strong { SURFACE_HIGHEST } else { SURFACE_HI },
        pressed: SURFACE_HIGHEST,
        stroke: Stroke::NONE,
        text: if strong { TEXT } else { TEXT2 },
        radius: (height * 0.5) as u8,
        font: f_ui(12.5),
        pad_x: 14.0,
        on_dark: true,
    };
    button(ui, label, &st, height, 0.0, enabled)
}

/// Bottone secondario compatto con bordo.
pub fn btn_secondary(ui: &mut Ui, label: &str, height: f32, enabled: bool) -> egui::Response {
    let st = Btn {
        fill: SURFACE_HI,
        hover: SURFACE_HIGHEST,
        pressed: SURFACE_HIGHEST,
        stroke: Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3F, 0x4C)),
        text: TEXT,
        radius: (height * 0.5) as u8,
        font: f_ui(13.0),
        pad_x: 16.0,
        on_dark: true,
    };
    button(ui, label, &st, height, 0.0, enabled)
}

/// Bottone testuale (senza sfondo) per azioni secondarie.
pub fn btn_ghost(ui: &mut Ui, label: &str, height: f32, color: Color32, enabled: bool) -> egui::Response {
    let st = Btn {
        fill: Color32::TRANSPARENT,
        hover: SURFACE,
        pressed: SURFACE_HI,
        stroke: Stroke::NONE,
        text: color,
        radius: (height * 0.5) as u8,
        font: f_ui(12.5),
        pad_x: 12.0,
        on_dark: true,
    };
    button(ui, label, &st, height, 0.0, enabled)
}

/// Icona a linea disegnata col painter (16 px): niente font di icone.
pub fn icon(ui: &mut Ui, kind: &str, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let p = ui.painter();
    let s = Stroke::new(1.6, color);
    let c = rect.center();
    let r = size * 0.5;
    match kind {
        "copy" => {
            let a = Rect::from_center_size(c + vec2(-r * 0.18, -r * 0.18), vec2(size * 0.55, size * 0.55));
            let b = Rect::from_center_size(c + vec2(r * 0.18, r * 0.18), vec2(size * 0.55, size * 0.55));
            p.rect_stroke(a, CornerRadius::same(2), s, StrokeKind::Middle);
            p.rect_stroke(b, CornerRadius::same(2), s, StrokeKind::Middle);
        }
        "move" => {
            let w = size * 0.34;
            let h = size * 0.3;
            let l = Rect::from_center_size(c + vec2(-r * 0.28, 0.0), vec2(w, h));
            p.rect_stroke(l, CornerRadius::same(2), s, StrokeKind::Middle);
            let tip = c + vec2(r * 0.75, 0.0);
            p.line_segment([c + vec2(0.0, 0.0), tip], s);
            p.line_segment([tip, tip + vec2(-r * 0.32, -r * 0.3)], s);
            p.line_segment([tip, tip + vec2(-r * 0.32, r * 0.3)], s);
        }
        "folder" => {
            let body = Rect::from_center_size(c + vec2(0.0, r * 0.12), vec2(size * 0.8, size * 0.58));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.line_segment([body.min + vec2(1.0, -r * 0.32), body.min + vec2(r * 0.55, -r * 0.32)], s);
        }
        "dest" => {
            let body = Rect::from_center_size(c + vec2(0.0, r * 0.1), vec2(size * 0.8, size * 0.58));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            let up = c + vec2(0.0, r * 0.3);
            p.line_segment([up, c + vec2(0.0, -r * 0.45)], s);
            p.line_segment([c + vec2(0.0, -r * 0.45), c + vec2(-r * 0.26, -r * 0.18)], s);
            p.line_segment([c + vec2(0.0, -r * 0.45), c + vec2(r * 0.26, -r * 0.18)], s);
        }
        "arrow" => {
            p.line_segment([c + vec2(-r * 0.55, 0.0), c + vec2(r * 0.55, 0.0)], s);
            p.line_segment([c + vec2(r * 0.55, 0.0), c + vec2(r * 0.15, -r * 0.38)], s);
            p.line_segment([c + vec2(r * 0.55, 0.0), c + vec2(r * 0.15, r * 0.38)], s);
        }
        "swap" => {
            p.line_segment([c + vec2(-r * 0.6, -r * 0.22), c + vec2(r * 0.55, -r * 0.22)], s);
            p.line_segment([c + vec2(r * 0.55, -r * 0.22), c + vec2(r * 0.2, -r * 0.52)], s);
            p.line_segment([c + vec2(r * 0.6, r * 0.22), c + vec2(-r * 0.55, r * 0.22)], s);
            p.line_segment([c + vec2(-r * 0.55, r * 0.22), c + vec2(-r * 0.2, r * 0.52)], s);
        }
        "tune" => {
            for i in 0..3 {
                let y = c.y + (i as f32 - 1.0) * r * 0.5;
                p.line_segment([pos2(c.x - r * 0.65, y), pos2(c.x + r * 0.65, y)], Stroke::new(1.4, color));
                let kx = c.x + if i == 0 { -r * 0.25 } else if i == 1 { r * 0.2 } else { -r * 0.05 };
                p.circle_filled(pos2(kx, y), 1.9, color);
            }
        }
        "bolt" => {
            let pts = vec![
                c + vec2(r * 0.15, -r * 0.7),
                c + vec2(-r * 0.38, r * 0.08),
                c + vec2(0.0, r * 0.08),
                c + vec2(-r * 0.15, r * 0.7),
                c + vec2(r * 0.38, -r * 0.08),
                c + vec2(0.0, -r * 0.08),
                c + vec2(r * 0.15, -r * 0.7),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        "pause" => {
            p.rect_filled(Rect::from_center_size(c + vec2(-r * 0.22, 0.0), vec2(2.6, size * 0.5)), 1.0, color);
            p.rect_filled(Rect::from_center_size(c + vec2(r * 0.22, 0.0), vec2(2.6, size * 0.5)), 1.0, color);
        }
        "play" => {
            let pts = vec![
                c + vec2(-r * 0.3, -r * 0.45),
                c + vec2(r * 0.48, 0.0),
                c + vec2(-r * 0.3, r * 0.45),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        "close" => {
            let d = r * 0.42;
            p.line_segment([c + vec2(-d, -d), c + vec2(d, d)], s);
            p.line_segment([c + vec2(d, -d), c + vec2(-d, d)], s);
        }
        "check" => {
            let pts = vec![c + vec2(-r * 0.45, 0.0), c + vec2(-r * 0.1, r * 0.38), c + vec2(r * 0.5, -r * 0.4)];
            p.add(egui::Shape::line(pts, Stroke::new(1.9, color)));
        }
        "upload" => {
            let base = c + vec2(0.0, r * 0.55);
            p.line_segment([base + vec2(-r * 0.6, 0.0), base + vec2(r * 0.6, 0.0)], s);
            p.line_segment([c + vec2(0.0, r * 0.45), c + vec2(0.0, -r * 0.55)], s);
            p.line_segment([c + vec2(0.0, -r * 0.55), c + vec2(-r * 0.3, -r * 0.25)], s);
            p.line_segment([c + vec2(0.0, -r * 0.55), c + vec2(r * 0.3, -r * 0.25)], s);
        }
        "drive" => {
            let body = Rect::from_center_size(c, vec2(size * 0.82, size * 0.5));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.circle_filled(pos2(body.right() - 3.0, c.y), 1.2, color);
        }
        "inbox" => {
            let body = Rect::from_center_size(c, vec2(size * 0.8, size * 0.62));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.line_segment([body.left_top() + vec2(0.0, size * 0.32), body.right_top() + vec2(0.0, size * 0.32)], s);
        }
        _ => {}
    }
}

/// Disegna un'icona a linea in un punto (per pillole e bottoni composti).
pub fn draw_icon_at(p: &egui::Painter, kind: &str, center: egui::Pos2, color: Color32, size: f32) {
    let rect = Rect::from_center_size(center, vec2(size, size));
    let s = Stroke::new(1.6, color);
    let c = rect.center();
    let r = size * 0.5;
    match kind {
        "copy" => {
            let a = Rect::from_center_size(c + vec2(-r * 0.18, -r * 0.18), vec2(size * 0.55, size * 0.55));
            let b = Rect::from_center_size(c + vec2(r * 0.18, r * 0.18), vec2(size * 0.55, size * 0.55));
            p.rect_stroke(a, CornerRadius::same(2), s, StrokeKind::Middle);
            p.rect_stroke(b, CornerRadius::same(2), s, StrokeKind::Middle);
        }
        "move" => {
            let l = Rect::from_center_size(c + vec2(-r * 0.28, 0.0), vec2(size * 0.34, size * 0.3));
            p.rect_stroke(l, CornerRadius::same(2), s, StrokeKind::Middle);
            let tip = c + vec2(r * 0.75, 0.0);
            p.line_segment([c, tip], s);
            p.line_segment([tip, tip + vec2(-r * 0.32, -r * 0.3)], s);
            p.line_segment([tip, tip + vec2(-r * 0.32, r * 0.3)], s);
        }
        "bolt" => {
            let pts = vec![
                c + vec2(r * 0.15, -r * 0.7),
                c + vec2(-r * 0.38, r * 0.08),
                c + vec2(0.0, r * 0.08),
                c + vec2(-r * 0.15, r * 0.7),
                c + vec2(r * 0.38, -r * 0.08),
                c + vec2(0.0, -r * 0.08),
                c + vec2(r * 0.15, -r * 0.7),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        "folder" => {
            let body = Rect::from_center_size(c + vec2(0.0, r * 0.12), vec2(size * 0.8, size * 0.58));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.line_segment([body.min + vec2(1.0, -r * 0.32), body.min + vec2(r * 0.55, -r * 0.32)], s);
        }
        "dest" => {
            let body = Rect::from_center_size(c + vec2(0.0, r * 0.1), vec2(size * 0.8, size * 0.58));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.line_segment([c + vec2(0.0, r * 0.3), c + vec2(0.0, -r * 0.45)], s);
            p.line_segment([c + vec2(0.0, -r * 0.45), c + vec2(-r * 0.26, -r * 0.18)], s);
            p.line_segment([c + vec2(0.0, -r * 0.45), c + vec2(r * 0.26, -r * 0.18)], s);
        }
        "play" => {
            let pts = vec![
                c + vec2(-r * 0.3, -r * 0.45),
                c + vec2(r * 0.48, 0.0),
                c + vec2(-r * 0.3, r * 0.45),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        "add" => {
            p.line_segment([c + vec2(-r * 0.5, 0.0), c + vec2(r * 0.5, 0.0)], s);
            p.line_segment([c + vec2(0.0, -r * 0.5), c + vec2(0.0, r * 0.5)], s);
        }
        "arrow" => {
            p.line_segment([c + vec2(-r * 0.55, 0.0), c + vec2(r * 0.55, 0.0)], s);
            p.line_segment([c + vec2(r * 0.55, 0.0), c + vec2(r * 0.15, -r * 0.38)], s);
            p.line_segment([c + vec2(r * 0.55, 0.0), c + vec2(r * 0.15, r * 0.38)], s);
        }
        "inbox" => {
            let body = Rect::from_center_size(c, vec2(size * 0.8, size * 0.62));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.line_segment([body.left_top() + vec2(0.0, size * 0.32), body.right_top() + vec2(0.0, size * 0.32)], s);
        }
        "file" => {
            let w = r * 0.62;
            let h = r * 0.86;
            let top_y = c.y - h;
            let pts = vec![
                pos2(c.x - w, top_y),
                pos2(c.x + w * 0.3, top_y),
                pos2(c.x + w, top_y + h * 0.55),
                pos2(c.x + w, c.y + h),
                pos2(c.x - w, c.y + h),
            ];
            p.add(egui::Shape::closed_line(pts, s));
            p.line_segment([pos2(c.x + w * 0.3, top_y), pos2(c.x + w * 0.3, top_y + h * 0.55)], s);
            p.line_segment([pos2(c.x + w * 0.3, top_y + h * 0.55), pos2(c.x + w, top_y + h * 0.55)], s);
        }
        "upload" => {
            let base = c + vec2(0.0, r * 0.55);
            p.line_segment([base + vec2(-r * 0.6, 0.0), base + vec2(r * 0.6, 0.0)], s);
            p.line_segment([c + vec2(0.0, r * 0.45), c + vec2(0.0, -r * 0.55)], s);
            p.line_segment([c + vec2(0.0, -r * 0.55), c + vec2(-r * 0.3, -r * 0.25)], s);
            p.line_segment([c + vec2(0.0, -r * 0.55), c + vec2(r * 0.3, -r * 0.25)], s);
        }
        "drive" => {
            let body = Rect::from_center_size(c, vec2(size * 0.82, size * 0.5));
            p.rect_stroke(body, CornerRadius::same(2), s, StrokeKind::Middle);
            p.circle_filled(pos2(body.right() - 3.0, c.y), 1.2, color);
        }
        "pause" => {
            p.rect_filled(Rect::from_center_size(c + vec2(-r * 0.22, 0.0), vec2(2.6, size * 0.5)), 1.0, color);
            p.rect_filled(Rect::from_center_size(c + vec2(r * 0.22, 0.0), vec2(2.6, size * 0.5)), 1.0, color);
        }
        "close" => {
            let d = r * 0.42;
            p.line_segment([c + vec2(-d, -d), c + vec2(d, d)], s);
            p.line_segment([c + vec2(d, -d), c + vec2(-d, d)], s);
        }
        "check" => {
            let pts = vec![c + vec2(-r * 0.45, 0.0), c + vec2(-r * 0.1, r * 0.38), c + vec2(r * 0.5, -r * 0.4)];
            p.add(egui::Shape::line(pts, Stroke::new(1.9, color)));
        }
        "tune" => {
            for i in 0..3 {
                let y = c.y + (i as f32 - 1.0) * r * 0.5;
                p.line_segment([pos2(c.x - r * 0.65, y), pos2(c.x + r * 0.65, y)], Stroke::new(1.4, color));
                let kx = c.x + if i == 0 { -r * 0.25 } else if i == 1 { r * 0.2 } else { -r * 0.05 };
                p.circle_filled(pos2(kx, y), 1.9, color);
            }
        }
        _ => {}
    }
}

/// Bottone a pillola con icona + etichetta (per "+ Aggiungi", "Sfoglia...", CTA).
pub fn btn_icon(ui: &mut Ui, ic: &str, label: &str, height: f32, primary: bool, enabled: bool) -> egui::Response {
    let font = if primary { f_semi(14.0) } else { f_ui(12.5) };
    let tw = ui.painter().layout_no_wrap(label.to_string(), font.clone(), TEXT).size().x;
    let pad_x = if primary { 22.0 } else { 14.0 };
    let w = tw + 20.0 + pad_x * 2.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), sense);
    let hovered = enabled && resp.hovered();
    let pressed = hovered && ui.input(|i| i.pointer.primary_down());
    let p = ui.painter();
    let r = CornerRadius::same((height * 0.5) as u8);
    let dy = if !enabled { 0.0 } else if pressed { 1.0 } else if hovered { -1.0 } else { 0.0 };
    let vr = rect.translate(vec2(0.0, dy));
    if primary {
        if hovered && !pressed {
            p.rect_filled(vr.translate(vec2(0.0, 4.0)).expand(2.0), CornerRadius::same((height * 0.5) as u8 + 2), Color32::from_rgba_unmultiplied(0xF4, 0x6A, 0x12, 44));
        }
        p.rect_filled(vr.translate(vec2(0.0, 2.0)), r, Color32::from_black_alpha(60));
        let fill = if !enabled { PRIMARY.gamma_multiply(0.5) } else if pressed { ORANGE_HOVER } else if hovered { ORANGE } else { PRIMARY };
        p.rect_filled(vr, r, fill);
        let top = Rect::from_min_max(vr.min + vec2(14.0, 1.0), pos2(vr.max.x - 14.0, vr.min.y + 2.0));
        p.rect_filled(top, 0.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 130));
    } else {
        let fill = if !enabled { SURFACE.gamma_multiply(0.45) } else if pressed { SURFACE_HIGHEST } else if hovered { SURFACE_HIGHEST } else { SURFACE };
        p.rect_filled(vr, r, fill);
        p.rect_stroke(vr, r, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 20)), StrokeKind::Inside);
    }
    let col = if !enabled {
        TEXT2.gamma_multiply(0.45)
    } else if primary {
        ON_PRIMARY
    } else if hovered {
        TEXT
    } else {
        TEXT2
    };
    let ic_col = if primary { ON_PRIMARY } else { PRIMARY };
    let c = vr.center();
    let x0 = c.x - (tw + 20.0) * 0.5;
    draw_icon_at(p, ic, pos2(x0 + 8.0, c.y), ic_col, 15.0);
    p.text(pos2(x0 + 20.0, c.y), Align2::LEFT_CENTER, label, font, col);
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

/// Casella di controllo disegnata a mano (18 px, raggio 5, spunta chiara su arancio).
pub fn toggle(ui: &mut Ui, value: &mut bool, label: &str, strong: bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
        let checked = *value;
        let hovered = resp.hovered();
        let p = ui.painter();
        p.rect_filled(rect.translate(vec2(0.0, 1.0)), CornerRadius::same(5), Color32::from_black_alpha(70));
        p.rect_filled(rect, CornerRadius::same(5), if checked { PRIMARY } else if hovered { SURFACE_HI } else { WELL_BG });
        p.rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.0, if checked { PRIMARY } else { OUTLINE }),
            StrokeKind::Inside,
        );
        if checked {
            let c = rect.min;
            let pts = vec![pos2(c.x + 4.4, c.y + 9.3), pos2(c.x + 7.6, c.y + 12.3), pos2(c.x + 13.6, c.y + 5.6)];
            p.add(egui::Shape::line(pts, Stroke::new(2.0, ON_PRIMARY)));
        }
        let lab = ui.add(
            egui::Label::new(
                RichText::new(label)
                    .font(if strong { f_semi(13.0) } else { f_ui(13.0) })
                    .color(if hovered { PRIMARY } else if strong { TEXT } else { TEXT2 }),
            )
            .sense(Sense::click()),
        );
        if resp.clicked() || lab.clicked() {
            *value = !*value;
            changed = true;
        }
        if resp.hovered() || lab.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    });
    changed
}

/// Barra di avanzamento sottile dentro un pozzetto: riempimento arancio con luce.
pub fn progress(ui: &mut Ui, frac: f32, width: f32, height: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(1.0), height), Sense::hover());
    let p = ui.painter();
    let r = (height * 0.5).round() as u8;
    p.rect_filled(rect, CornerRadius::same(r), WELL_BG);
    p.rect_stroke(rect, CornerRadius::same(r), Stroke::new(1.0, Color32::from_black_alpha(90)), StrokeKind::Inside);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        let w = (rect.width() * f).max(height);
        let fill = Rect::from_min_size(rect.min, vec2(w.min(rect.width()), height));
        p.rect_filled(fill, CornerRadius::same(r), color);
        if height >= 5.0 {
            let top = Rect::from_min_max(fill.min + vec2(r as f32, 1.0), pos2(fill.max.x - r as f32, fill.min.y + 2.0));
            p.rect_filled(top, 0.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 255, 70));
        }
    }
}

pub fn hairline(ui: &mut Ui) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(0x59, 0x42, 0x37, 80));
}

pub fn field_label(ui: &mut Ui, text: &str) {
    ui.label(rt(text, f_ui(12.0), MUTED));
}

pub fn text_field(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(RichText::new(hint).font(f_mono(13.0)).color(Color32::from_rgb(0x6E, 0x7C, 0x8F)))
            .font(f_mono(13.0))
            .text_color(TEXT)
            .desired_width(width)
            .margin(Margin::symmetric(2, 2))
            .frame(egui::Frame::NONE),
    )
}

/// Miscela due colori (t tra 0 e 1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// Applica un'opacita' (0..1) a un colore.
pub fn fade(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * a.clamp(0.0, 1.0)).round() as u8)
}

/// Rallentamento morbido in uscita.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Avvicina `cur` a `target` con una curva esponenziale (frame-rate indipendente).
pub fn approach(cur: &mut f32, target: f32, dt: f32, rate: f32) -> f32 {
    let k = 1.0 - (-dt * rate).exp();
    *cur += (target - *cur) * k;
    if (target - *cur).abs() < 0.0004 {
        *cur = target;
    }
    *cur
}
