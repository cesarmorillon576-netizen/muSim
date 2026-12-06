use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke,
    TextStyle, Visuals,
};

pub const PAPEL: Color32 = Color32::from_rgb(250, 246, 234);
pub const PAPEL_CLARO: Color32 = Color32::from_rgb(255, 253, 246);
pub const TINTA: Color32 = Color32::from_rgb(28, 36, 64);
pub const TINTA_SUAVE: Color32 = Color32::from_rgb(105, 112, 135);
pub const CUADRICULA: Color32 = Color32::from_rgb(196, 218, 236);
pub const MARGEN: Color32 = Color32::from_rgb(232, 150, 150);
pub const RESALTADOR: Color32 = Color32::from_rgb(232, 245, 70);
pub const RESALTADOR_VERDE: Color32 = Color32::from_rgb(120, 220, 110);
pub const PLUMA_AZUL: Color32 = Color32::from_rgb(40, 95, 200);
pub const ROJO: Color32 = Color32::from_rgb(220, 60, 50);
pub const MU: Color32 = Color32::from_rgb(70, 140, 235);
pub const NOTA: Color32 = Color32::from_rgb(255, 238, 140);

pub fn mezcla(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        m(a.r(), b.r()),
        m(a.g(), b.g()),
        m(a.b(), b.b()),
        m(a.a(), b.a()),
    )
}

pub fn marcatextos(pintor: &egui::Painter, rect: egui::Rect, avance: f32, color: Color32) {
    if avance <= 0.0 {
        return;
    }
    let r = rect.shrink2(egui::vec2(0.0, rect.height() * 0.14));
    let derecha = r.left() + r.width() * avance.clamp(0.0, 1.0);
    pintor.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(r.left() + 2.0, r.top() + 2.0),
            egui::pos2(derecha, r.top()),
            egui::pos2(derecha - 2.0, r.bottom()),
            egui::pos2(r.left(), r.bottom() - 1.0),
        ],
        color,
        Stroke::NONE,
    ));
}

pub fn pestana(ui: &mut egui::Ui, activo: bool, texto: &str) -> egui::Response {
    let galeria = ui
        .painter()
        .layout_no_wrap(texto.to_string(), mano(20.0), TINTA);
    let tam = galeria.size() + egui::vec2(16.0, 8.0);
    let (rect, resp) = ui.allocate_exact_size(tam, egui::Sense::click());
    let ctx = ui.ctx();
    let a = ctx.animate_bool_with_time(resp.id.with("a"), activo, 0.28);
    let h = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.18);
    let avance = a.max(h * 0.999);
    let color = mezcla(RESALTADOR.gamma_multiply(0.45), RESALTADOR, a);
    marcatextos(ui.painter(), rect, avance, color);
    let empuje = if resp.is_pointer_button_down_on() {
        1.0
    } else {
        0.0
    };
    ui.painter()
        .galley(rect.min + egui::vec2(8.0, 4.0 + empuje), galeria, TINTA);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn mano(tamano: f32) -> FontId {
    FontId::proportional(tamano)
}

pub fn aplicar(ctx: &egui::Context) {
    let mut fuentes = FontDefinitions::default();
    fuentes.font_data.insert(
        "mano".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/PatrickHand-Regular.ttf"
        ))),
    );
    if let Some(familia) = fuentes.families.get_mut(&FontFamily::Proportional) {
        familia.insert(0, "mano".into());
        familia.push("Hack".into());
    }
    ctx.set_fonts(fuentes);

    let mut v = Visuals::light();
    let tinta = Stroke::new(2.0, TINTA);
    v.panel_fill = PAPEL;
    v.window_fill = PAPEL_CLARO;
    v.faint_bg_color = PAPEL;
    v.extreme_bg_color = PAPEL_CLARO;
    v.code_bg_color = PAPEL_CLARO;
    v.window_stroke = tinta;
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    let dura = Shadow { offset: [4, 4], blur: 0, spread: 0, color: TINTA };
    v.window_shadow = dura;
    v.popup_shadow = dura;
    v.selection.bg_fill = RESALTADOR;
    v.selection.stroke = Stroke::new(1.5, TINTA);
    v.hyperlink_color = PLUMA_AZUL;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::ZERO;
        w.fg_stroke = Stroke::new(1.5, TINTA);
        w.bg_stroke = tinta;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_fill = PAPEL;
    v.widgets.noninteractive.weak_bg_fill = PAPEL;
    v.widgets.inactive.bg_fill = PAPEL_CLARO;
    v.widgets.inactive.weak_bg_fill = PAPEL_CLARO;
    v.widgets.hovered.bg_fill = RESALTADOR;
    v.widgets.hovered.weak_bg_fill = RESALTADOR;
    v.widgets.active.bg_fill = RESALTADOR;
    v.widgets.active.weak_bg_fill = RESALTADOR;
    v.widgets.open.weak_bg_fill = RESALTADOR;
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.text_styles.insert(TextStyle::Body, mano(19.0));
        s.text_styles.insert(TextStyle::Button, mano(19.0));
        s.text_styles.insert(TextStyle::Heading, mano(28.0));
        s.text_styles.insert(TextStyle::Small, mano(15.0));
        s.text_styles
            .insert(TextStyle::Monospace, FontId::monospace(14.0));
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.0);
        s.spacing.menu_margin = egui::Margin::same(8);
        s.animation_time = 0.3;
    });
}

pub fn ruido(semilla: u32) -> f32 {
    let mut x = semilla
        .wrapping_mul(747_796_405)
        .wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    x = (x >> 22) ^ x;
    x as f32 / u32::MAX as f32 * 2.0 - 1.0
}

pub fn cuadro(tiempo: f32) -> u32 {
    (tiempo * 8.0) as u32
}

pub fn boton(
    ui: &mut egui::Ui,
    tam: egui::Vec2,
    fondo: Color32,
    contenido: impl FnOnce(&egui::Painter, egui::Rect, Color32),
) -> egui::Response {
    let (zona, resp) = ui.allocate_exact_size(tam + egui::vec2(4.0, 4.0), egui::Sense::click());
    let ctx = ui.ctx();
    let presion =
        ctx.animate_bool_with_time(resp.id.with("p"), resp.is_pointer_button_down_on(), 0.06);
    let encima = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let base = egui::Rect::from_min_size(zona.min, tam);
    let hundido = 4.0 * presion - 1.0 * encima;
    let cara = base.translate(egui::vec2(hundido, hundido));
    let pintor = ui.painter();
    pintor.rect_filled(base.translate(egui::vec2(4.0, 4.0)), 0.0, TINTA);
    pintor.rect_filled(cara, 0.0, mezcla(fondo, RESALTADOR, encima * 0.35));
    pintor.rect_stroke(cara, 0.0, Stroke::new(2.5, TINTA), egui::StrokeKind::Inside);
    contenido(pintor, cara, TINTA);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn salida(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn escalon(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
