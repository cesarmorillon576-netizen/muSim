use std::f32::consts::TAU;

use eframe::egui::{self, Align2, Color32, Order, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::estilo::{
    self, CUADRICULA, MARGEN, MU, PAPEL, RESALTADOR, ROJO, TINTA, TINTA_SUAVE, cuadro, ruido,
};

const CAIDA: f32 = 0.38;
const ESTALLIDO: f32 = 0.42;
const LINEAS: f32 = 1.05;
const TITULO: f32 = 1.55;
const SALIDA: f32 = 2.55;
const FIN: f32 = 3.0;

#[derive(Default)]
pub struct Intro {
    inicio: Option<f64>,
    pub terminada: bool,
    pub tapando: bool,
}

fn tramo(t: f32, desde: f32, hasta: f32) -> f32 {
    ((t - desde) / (hasta - desde)).clamp(0.0, 1.0)
}

fn entrar(t: f32) -> f32 {
    t * t * t
}

fn estrella(centro: Pos2, radio: f32, picos: u32, semilla: u32, f: u32) -> Vec<Pos2> {
    (0..picos * 2)
        .map(|k| {
            let largo = if k % 2 == 0 { 1.0 } else { 0.62 };
            let temblor = 1.0 + 0.07 * ruido(semilla + k * 17 + f * 131);
            let a = k as f32 / (picos * 2) as f32 * TAU + 0.03 * ruido(semilla + k + f * 7);
            centro + Vec2::angled(a) * radio * largo * temblor
        })
        .collect()
}

fn poligono(pintor: &egui::Painter, puntos: Vec<Pos2>, relleno: Color32, trazo: Stroke) {
    let centro = puntos.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / puntos.len() as f32;
    let centro = centro.to_pos2();
    for k in 0..puntos.len() {
        let siguiente = puntos[(k + 1) % puntos.len()];
        pintor.add(Shape::convex_polygon(
            vec![centro, puntos[k], siguiente],
            relleno,
            Stroke::NONE,
        ));
    }
    let mut cerrado = puntos.clone();
    cerrado.push(puntos[0]);
    pintor.add(Shape::line(cerrado, trazo));
}

impl Intro {
    pub fn mostrar(&mut self, ctx: &egui::Context) {
        if self.terminada {
            self.tapando = false;
            return;
        }
        let ahora = ctx.input(|i| i.time);
        let inicio = *self.inicio.get_or_insert(ahora);
        let t = (ahora - inicio) as f32;
        self.tapando = t < SALIDA + 0.1;
        if t >= FIN {
            self.terminada = true;
            self.tapando = false;
            return;
        }
        let pantalla = ctx.screen_rect();
        let f = cuadro(t);

        egui::Area::new(egui::Id::new("intro"))
            .order(Order::Tooltip)
            .fixed_pos(Pos2::ZERO)
            .interactable(true)
            .show(ctx, |ui| {
                let resp = ui.allocate_rect(pantalla, Sense::click());
                let tecla = ui.input(|i| {
                    i.events
                        .iter()
                        .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
                });
                if (resp.clicked() || tecla) && t < SALIDA {
                    self.inicio = Some(ahora - SALIDA as f64);
                }

                let levantar = entrar(tramo(t, SALIDA, FIN));
                let hoja = pantalla.translate(Vec2::new(0.0, -pantalla.height() * 1.05 * levantar));
                let pintor = ui.painter().clone();

                let golpe = tramo(t, CAIDA, CAIDA + 0.35);
                let sacudida = if golpe > 0.0 && golpe < 1.0 {
                    Vec2::new(ruido(f * 3 + 1), ruido(f * 3 + 2)) * 14.0 * (1.0 - golpe)
                } else {
                    Vec2::ZERO
                };
                let hoja = hoja.translate(sacudida);
                let centro = hoja.center();

                pintor.rect_filled(hoja.expand(20.0), 0.0, PAPEL);

                let lineas = tramo(t, LINEAS - 0.15, TITULO + 0.4);
                if lineas > 0.0 {
                    let paso = 30.0;
                    let filas = (hoja.height() / paso) as i32 + 1;
                    let columnas = (hoja.width() / paso) as i32 + 1;
                    for y in 0..filas {
                        let retraso = y as f32 / filas as f32 * 0.45;
                        let avance = estilo::salida(((lineas - retraso) / 0.55).clamp(0.0, 1.0));
                        if avance > 0.0 {
                            let py = hoja.top() + y as f32 * paso;
                            pintor.line_segment(
                                [
                                    Pos2::new(hoja.left(), py),
                                    Pos2::new(hoja.left() + hoja.width() * avance, py),
                                ],
                                Stroke::new(1.0, CUADRICULA),
                            );
                        }
                    }
                    for x in 0..columnas {
                        let retraso = x as f32 / columnas as f32 * 0.45 + 0.1;
                        let avance = estilo::salida(((lineas - retraso) / 0.55).clamp(0.0, 1.0));
                        if avance > 0.0 {
                            let px = hoja.left() + x as f32 * paso;
                            pintor.line_segment(
                                [
                                    Pos2::new(px, hoja.top()),
                                    Pos2::new(px, hoja.top() + hoja.height() * avance),
                                ],
                                Stroke::new(1.0, CUADRICULA),
                            );
                        }
                    }
                    let margen = estilo::salida(tramo(lineas, 0.3, 0.9));
                    let mx = hoja.left() + 60.0;
                    pintor.line_segment(
                        [
                            Pos2::new(mx, hoja.top()),
                            Pos2::new(mx, hoja.top() + hoja.height() * margen),
                        ],
                        Stroke::new(2.0, MARGEN),
                    );
                }

                let explosion = tramo(t, ESTALLIDO, ESTALLIDO + 0.75);
                if explosion > 0.0 && explosion < 1.0 {
                    let crece = estilo::salida(tramo(explosion, 0.0, 0.35));
                    let se_va = tramo(explosion, 0.55, 1.0);
                    let radio = 60.0 + 420.0 * crece;
                    if se_va < 1.0 {
                        let alcance = radio * (1.0 + 0.6 * se_va);
                        for k in 0..18u32 {
                            let a = k as f32 / 18.0 * TAU + 0.2 * ruido(k * 9);
                            let dir = Vec2::angled(a);
                            let r0 = alcance * (0.95 + 0.25 * crece);
                            let r1 = r0 + 60.0 + 40.0 * ruido(k * 5 + f);
                            pintor.line_segment(
                                [centro + dir * r0, centro + dir * r1],
                                Stroke::new(5.0 * (1.0 - se_va), TINTA),
                            );
                        }
                        let escala = 1.0 - 0.9 * entrar(se_va);
                        poligono(
                            &pintor,
                            estrella(centro, radio * 1.12 * escala, 13, 11, f),
                            ROJO,
                            Stroke::new(5.0, TINTA),
                        );
                        poligono(
                            &pintor,
                            estrella(centro, radio * 0.86 * escala, 11, 77, f),
                            RESALTADOR,
                            Stroke::new(4.0, TINTA),
                        );
                    }
                }

                let caida = tramo(t, 0.0, CAIDA);
                let tam_final = 120.0;
                let escala = if caida < 1.0 {
                    4.0 - 3.0 * entrar(caida)
                } else {
                    let r = tramo(t, CAIDA, CAIDA + 0.3);
                    1.0 + 0.18 * (r * 14.0).sin() * (1.0 - r)
                };
                let alfa = estilo::salida(caida.min(1.0) * 1.4).min(1.0);
                let tam = tam_final * escala;
                let caja = Rect::from_center_size(
                    centro - Vec2::new(0.0, 30.0 * estilo::salida(tramo(t, TITULO, TITULO + 0.4))),
                    Vec2::splat(tam),
                );
                let sombra = 12.0 * escala.min(1.5);
                pintor.rect_filled(
                    caja.translate(Vec2::splat(sombra)),
                    0.0,
                    TINTA.gamma_multiply(alfa),
                );
                pintor.rect_filled(caja, 0.0, MU.gamma_multiply(alfa));
                pintor.rect_stroke(
                    caja,
                    0.0,
                    Stroke::new(6.0, TINTA.gamma_multiply(alfa)),
                    egui::StrokeKind::Inside,
                );
                pintor.text(
                    caja.center() + Vec2::new(0.0, -tam * 0.03),
                    Align2::CENTER_CENTER,
                    "µ",
                    egui::FontId::proportional(tam * 0.72),
                    Color32::WHITE.gamma_multiply(alfa),
                );

                let titulo = tramo(t, TITULO, TITULO + 0.6);
                if titulo > 0.0 {
                    let texto = "simulador de circuitos";
                    let letras = (texto.chars().count() as f32 * titulo).ceil() as usize;
                    let visible: String = texto.chars().take(letras).collect();
                    let base = caja.center_bottom() + Vec2::new(0.0, 34.0);
                    pintor.text(
                        base + Vec2::new(0.0, 62.0),
                        Align2::CENTER_TOP,
                        visible,
                        estilo::mano(26.0),
                        TINTA_SUAVE,
                    );
                    let subrayado = estilo::salida(tramo(t, TITULO + 0.25, TITULO + 0.7));
                    let ancho = 150.0 * subrayado;
                    let y = base.y + 60.0;
                    estilo::marcatextos(
                        &pintor,
                        Rect::from_min_max(
                            Pos2::new(base.x - 75.0, y - 50.0),
                            Pos2::new(base.x - 75.0 + 150.0, y),
                        ),
                        ancho / 150.0,
                        RESALTADOR.gamma_multiply(0.5),
                    );
                    pintor.text(base, Align2::CENTER_TOP, "µSim", estilo::mano(54.0), TINTA);
                }

                if t < SALIDA {
                    pintor.text(
                        hoja.center_bottom() - Vec2::new(0.0, 24.0),
                        Align2::CENTER_BOTTOM,
                        "clic para saltar",
                        estilo::mano(16.0),
                        TINTA_SUAVE.gamma_multiply(tramo(t, 1.0, 1.4)),
                    );
                }
                pintor.line_segment(
                    [hoja.left_bottom(), hoja.right_bottom()],
                    Stroke::new(4.0 * levantar.min(0.2) * 5.0, TINTA),
                );
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}
