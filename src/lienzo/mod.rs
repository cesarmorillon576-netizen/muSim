pub mod pagina;
mod simbolos;

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::circuito::{Circuito, Extremo, Tipo};
use crate::circuito::dominio::{self, Dominio};
use crate::estilo::{
    self, CUADRICULA, MARGEN, PAPEL, PLUMA_AZUL, RESALTADOR, RESALTADOR_VERDE, ROJO, TINTA,
    TINTA_SUAVE, cuadro, mezcla, ruido,
};

pub use simbolos::simbolo;
use simbolos::*;

const PASO: f32 = 30.0;
const AZUL: Color32 = PLUMA_AZUL;
const VERDE: Color32 = Color32::from_rgb(40, 150, 70);
const ESPIRAL: Color32 = Color32::from_rgb(45, 110, 200);
const PLUMA_ROJA: Color32 = Color32::from_rgb(205, 45, 45);

type ArrastreGrupo = ((i32, i32), Vec<(u32, (i32, i32))>);

type CableFantasma = (Vec2, (i32, i32), Vec2, (i32, i32));

struct Marca {
    donde: Vec2,
    t0: f32,
    fantasma: Option<(crate::circuito::Componente, Vec2, f32)>,
    cable: Option<CableFantasma>,
}

struct Vista {
    pos: Vec2,
    angulo: f32,
    nacio: f32,
    pulso: f32,
}

#[derive(Default)]
pub struct Lienzo {
    pub herramienta: Option<(Tipo, u8)>,
    pub seleccion: Option<u32>,
    cable_desde: Option<Extremo>,
    cable_sel: Option<(Extremo, Extremo)>,
    arrastre: Option<(u32, (i32, i32))>,
    origen: Vec2,
    zoom: f32,
    encuadrar: bool,
    sobre_pot: bool,
    vistas: HashMap<u32, Vista>,
    cables_nacidos: HashMap<(Extremo, Extremo), f32>,
    sonda: Option<Vec2>,
    fantasma: Option<(Vec2, f32)>,
    reinicio: Option<f32>,
    pub dominio: Dominio,
    pub frecuencia: f64,
    dominio_previo: Dominio,
    cambio_dominio: f32,
    pub margen: f32,
    pub espiral_derecha: bool,
    lado_sonda: Option<Vec2>,
    pub senalado: Option<(bool, String)>,
    pub rueda_pot: Option<f64>,
    senal_previa: Option<(bool, String)>,
    senal_desde: f32,
    fases: HashMap<usize, f32>,
    cuadro_anterior: f32,
    marcas: Vec<Marca>,
    sello: Option<(f32, &'static str, bool)>,
    pub modo_seleccion: bool,
    pub modo_borrar: bool,
    pub pendiente_conectar: Option<u32>,
    aparecer_ya: bool,
    pub grupo: Vec<u32>,
    pub grupo_cables: Vec<(Extremo, Extremo)>,
    caja: Option<Pos2>,
    arrastre_grupo: Option<ArrastreGrupo>,
    ultimo_rect: Option<Rect>,
    vista_manual: bool,
    medida: (Vec2, f32, bool, f32),
    pub margen_derecho: f32,
    encuadrar_ya: bool,
    meta: Option<(Vec2, f32)>,
}

fn suave(ctx: &egui::Context, id: egui::Id, x: f64) -> f64 {
    let destino = x.max(1e-9).log10() as f32;
    let visto = ctx.animate_value_with_time(id, destino, 0.3);
    if visto <= -8.99 { 0.0 } else { 10f64.powf(visto as f64) }
}

pub struct Electrico<'a> {
    pub cables: &'a [f64],
    pub corrientes: &'a HashMap<String, f64>,
    pub quemados: &'a [String],
    pub lecturas: &'a HashMap<String, String>,
}

fn unidad(tipo: Tipo) -> &'static str {
    match tipo {
        Tipo::Resistencia => "Ω",
        Tipo::Capacitor => "F",
        Tipo::Inductor => "H",
        Tipo::Fuente => " V",
        _ => "",
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Forma {
    Normal,
    Caja,
    Fuente,
}

fn forma(d: Dominio, tipo: Tipo) -> Forma {
    match (d, tipo) {
        (Dominio::Tiempo, _) => Forma::Normal,
        (_, Tipo::Resistencia | Tipo::Capacitor | Tipo::Inductor | Tipo::Electrolitico | Tipo::Foco | Tipo::Fusible) => Forma::Caja,
        (_, Tipo::Fuente | Tipo::Senoidal) => Forma::Fuente,
        _ => Forma::Normal,
    }
}

const BORRAR: f32 = 0.55;
const ESCRIBIR: f32 = 0.7;
const CASCADA: f32 = 0.07;

fn local_a_mundo(angulo: f32, (x, y): (f32, f32)) -> Vec2 {
    Vec2::angled(angulo) * x + Vec2::angled(angulo + FRAC_PI_2) * y
}

fn distancia_a_segmento(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn salir_con_rebote(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c = 1.9;
    1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2)
}

fn acercar(actual: f32, meta: f32, k: f32) -> f32 {
    actual + (meta - actual) * k
}

fn angulo_de(giro: u8) -> f32 {
    giro as f32 * FRAC_PI_2
}

fn mas_cercano(actual: f32, meta: f32) -> f32 {
    let d = (meta - actual).rem_euclid(TAU);
    actual + if d > PI { d - TAU } else { d }
}

fn por_ruta(ruta: &[Pos2; 3], t: f32) -> Pos2 {
    let l1 = ruta[0].distance(ruta[1]);
    if t <= l1 {
        ruta[0] + (ruta[1] - ruta[0]).normalized() * t
    } else {
        ruta[1] + (ruta[2] - ruta[1]).normalized() * (t - l1)
    }
}

fn trazo_parcial(pintor: &egui::Painter, ruta: &[Pos2; 3], hasta: f32, trazo: Stroke) {
    let largo = ruta[0].distance(ruta[1]) + ruta[1].distance(ruta[2]);
    let hasta = hasta.min(largo);
    if hasta <= 0.0 {
        return;
    }
    let semilla = (ruta[0].x as i32 as u32).wrapping_mul(73_856_093) ^ (ruta[2].y as i32 as u32).wrapping_mul(19_349_663);
    let pasos = ((hasta / 26.0).ceil() as usize).max(1);
    let amp = (trazo.width * 0.32).min(1.1);
    let puntos: Vec<Pos2> = (0..=pasos)
        .map(|k| {
            let d = hasta * k as f32 / pasos as f32;
            let q = por_ruta(ruta, d);
            let adelante = por_ruta(ruta, (d + 1.0).min(largo)) - por_ruta(ruta, (d - 1.0).max(0.0));
            let lado = if adelante.length() > 0.0 { adelante.normalized().rot90() } else { Vec2::ZERO };
            let borde = k == 0 || k == pasos;
            q + lado * ruido(semilla.wrapping_add(k as u32)) * amp * if borde { 0.0 } else { 1.0 }
        })
        .collect();
    let esquina = ruta[0].distance(ruta[1]);
    let mut camino = Vec::with_capacity(puntos.len() + 1);
    for (k, q) in puntos.iter().enumerate() {
        let d = hasta * k as f32 / pasos as f32;
        if k > 0 && d > esquina && hasta * (k - 1) as f32 / pasos as f32 <= esquina {
            camino.push(ruta[1]);
        }
        camino.push(*q);
    }
    pintor.add(Shape::line(camino, trazo));
}

impl Lienzo {
    pub fn poner_dominio(&mut self, d: Dominio) {
        self.dominio = d;
        self.dominio_previo = d;
        self.cambio_dominio = -100.0;
    }

    pub fn cambiar_dominio(&mut self, d: Dominio, ahora: f32) {
        if d != self.dominio {
            self.dominio_previo = self.dominio;
            self.dominio = d;
            self.cambio_dominio = ahora;
        }
    }


    pub fn ancla(&self, id: u32, circuito: &Circuito) -> Option<Pos2> {
        let c = circuito.componente(id)?;
        let v = self.vistas.get(&id)?;
        let centro = v.pos + local_a_mundo(v.angulo, c.tipo.centro());
        let alto = (0..c.tipo.patas())
            .map(|p| {
                let (lx, ly) = c.tipo.local()[p as usize];
                (v.pos + local_a_mundo(v.angulo, (lx as f32, ly as f32)) - centro).y.abs()
            })
            .fold(0.0f32, f32::max);
        let abajo = (alto + 0.55).max(0.9) * 1.09 + 0.45;
        Some(self.ultimo_rect?.min + self.origen + (centro + Vec2::new(0.0, abajo)) * self.paso())
    }

    fn borrar_con_animacion(&mut self, circuito: &mut Circuito, id: u32, ahora: f32) {
        if let Some(c) = circuito.componente(id).cloned() {
            let (pos, angulo) = self.vistas.get(&id).map_or((Vec2::new(c.pos.0 as f32, c.pos.1 as f32), angulo_de(c.giro)), |v| (v.pos, v.angulo));
            self.marcas.push(Marca { donde: pos, t0: ahora, fantasma: Some((c, pos, angulo)), cable: None });
        }
        circuito.quitar_y_unir(id);
        self.seleccion = self.seleccion.filter(|s| *s != id);
        self.grupo.retain(|g| *g != id);
    }

    pub fn papel_vacio(&self, tam: [usize; 2], ppp: f32) -> egui::ColorImage {
        let mut img = egui::ColorImage::new(tam, PAPEL);
        let Some(rect) = self.ultimo_rect else { return img };
        let mut raya = |vertical: bool, en: f32, color: Color32, grueso: usize| {
            let k = (en * ppp).round() as i64;
            for d in 0..grueso as i64 {
                let k = k + d;
                if vertical && (0..tam[0] as i64).contains(&k) {
                    for y in 0..tam[1] {
                        img.pixels[y * tam[0] + k as usize] = color;
                    }
                } else if !vertical && (0..tam[1] as i64).contains(&k) {
                    for x in 0..tam[0] {
                        img.pixels[k as usize * tam[0] + x] = color;
                    }
                }
            }
        };
        let (inicio, fin) = (self.rejilla(rect, rect.min), self.rejilla(rect, rect.max));
        let fino = ppp.round().max(1.0) as usize;
        for x in inicio.0 - 1..=fin.0 + 1 {
            raya(true, self.pantalla(rect, (x, 0)).x, CUADRICULA, fino);
        }
        for y in inicio.1 - 1..=fin.1 + 1 {
            raya(false, self.pantalla(rect, (0, y)).y, CUADRICULA, fino);
        }
        raya(true, self.pantalla(rect, (1, 0)).x, MARGEN, (1.5 * ppp).round().max(1.0) as usize);
        img
    }

    pub fn conectar_al_soltar(&self, circuito: &mut Circuito, id: u32) -> bool {
        let rect = self.ultimo_rect.unwrap_or(Rect::from_min_size(Pos2::ZERO, Vec2::splat(4000.0)));
        let Some(c) = circuito.componente(id).cloned() else {
            return false;
        };
        let mut hubo = false;
        let patas: Vec<(Extremo, (i32, i32))> = (0..c.tipo.patas()).map(|p| (Extremo { id, pata: p }, c.pata(p))).collect();
        for (mia, donde) in &patas {
            let otras: Vec<Extremo> = circuito
                .componentes
                .iter()
                .filter(|o| o.id != id)
                .flat_map(|o| (0..o.tipo.patas()).map(move |p| (o, p)))
                .filter(|(o, p)| o.pata(*p) == *donde)
                .map(|(o, p)| Extremo { id: o.id, pata: p })
                .collect();
            for otra in otras {
                if !circuito.cables.iter().any(|&(a, b)| (a == *mia && b == otra) || (a == otra && b == *mia)) {
                    circuito.conectar(*mia, otra);
                    hubo = true;
                }
            }
        }
        let vec = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
        for (a, b) in circuito.cables.clone() {
            if a.id == id || b.id == id {
                continue;
            }
            let (Some(ca), Some(cb)) = (circuito.componente(a.id), circuito.componente(b.id)) else { continue };
            let ruta = self.ruta(rect, vec(ca.pata(a.pata)), circuito.salida(a), vec(cb.pata(b.pata)), circuito.salida(b));
            let l1 = ruta[0].distance(ruta[1]);
            let mut encima: Vec<(f32, Extremo)> = patas
                .iter()
                .filter_map(|(e, donde)| {
                    let q = self.pantalla(rect, *donde);
                    if q.distance(ruta[0]) < 2.0 || q.distance(ruta[2]) < 2.0 {
                        return None;
                    }
                    if distancia_a_segmento(q, ruta[0], ruta[1]) < 2.5 {
                        Some((q.distance(ruta[0]), *e))
                    } else if distancia_a_segmento(q, ruta[1], ruta[2]) < 2.5 {
                        Some((l1 + q.distance(ruta[1]), *e))
                    } else {
                        None
                    }
                })
                .collect();
            if encima.is_empty() {
                continue;
            }
            encima.sort_by(|x, y| x.0.total_cmp(&y.0));
            circuito.cables.retain(|c| *c != (a, b));
            let (primera, ultima) = (encima[0].1, encima[encima.len() - 1].1);
            circuito.conectar(a, primera);
            circuito.conectar(ultima, b);
            hubo = true;
        }
        hubo
    }

    pub fn anunciar(&mut self, antes: &Circuito, despues: &Circuito, texto: &'static str, adelante: bool, ahora: f32) {
        self.marcas.clear();
        let centro = |c: &crate::circuito::Componente| {
            Vec2::new(c.pos.0 as f32, c.pos.1 as f32) + local_a_mundo(angulo_de(c.giro), c.tipo.centro())
        };
        for (k, c) in antes.componentes.iter().enumerate() {
            match despues.componente(c.id) {
                None => {
                    let (pos, angulo) = self.vistas.get(&c.id).map_or((Vec2::new(c.pos.0 as f32, c.pos.1 as f32), angulo_de(c.giro)), |v| (v.pos, v.angulo));
                    self.marcas.push(Marca { donde: pos + local_a_mundo(angulo, c.tipo.centro()), t0: ahora + k as f32 * 0.05, fantasma: Some((c.clone(), pos, angulo)), cable: None });
                }
                Some(nuevo) if nuevo.valor != c.valor || nuevo.pos != c.pos || nuevo.giro != c.giro || nuevo.opcion != c.opcion => {
                    if let Some(v) = self.vistas.get_mut(&c.id) {
                        v.pulso = ahora + 0.15;
                    }
                    self.marcas.push(Marca { donde: centro(nuevo), t0: ahora + k as f32 * 0.05, fantasma: None, cable: None });
                }
                _ => {}
            }
        }
        for (k, c) in despues.componentes.iter().enumerate() {
            if antes.componente(c.id).is_none() {
                self.vistas.remove(&c.id);
                self.marcas.push(Marca { donde: centro(c), t0: ahora + k as f32 * 0.05, fantasma: None, cable: None });
            }
        }
        let vec = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
        for &(a, b) in &antes.cables {
            if despues.cables.contains(&(a, b)) {
                continue;
            }
            let (Some(ca), Some(cb)) = (antes.componente(a.id), antes.componente(b.id)) else { continue };
            self.marcas.push(Marca {
                donde: vec(ca.pata(a.pata)),
                t0: ahora,
                fantasma: None,
                cable: Some((vec(ca.pata(a.pata)), antes.salida(a), vec(cb.pata(b.pata)), antes.salida(b))),
            });
        }
        self.sello = Some((ahora, texto, adelante));
    }

    pub fn reiniciar_sin_animar(&mut self) {
        self.reiniciar();
        self.zoom = 0.0;
        self.meta = None;
        self.aparecer_ya = true;
    }

    pub fn encuadrar_todo(&mut self) {
        self.encuadrar = true;
        self.vista_manual = false;
    }

    pub fn reiniciar(&mut self) {
        self.vistas.clear();
        self.cables_nacidos.clear();
        self.sonda = None;
        self.seleccion = None;
        self.cable_desde = None;
        self.cable_sel = None;
        self.grupo.clear();
        self.grupo_cables.clear();
        self.caja = None;
        self.arrastre = None;
        self.arrastre_grupo = None;
        self.reinicio = None;
        self.encuadrar = true;
        self.vista_manual = false;
    }

    fn paso(&self) -> f32 {
        PASO * if self.zoom > 0.0 { self.zoom } else { 1.0 }
    }

    fn ajustar_vista(&mut self, rect: Rect, circuito: &Circuito, ui: &egui::Ui, encima: bool) {
        let medida = (rect.size(), self.margen, self.espiral_derecha, self.margen_derecho);
        if medida != self.medida {
            let centro = |(tam, margen, derecha, md): (Vec2, f32, bool, f32)| {
                Vec2::new(margen + if derecha { 0.0 } else { 26.0 } + (tam.x - margen - 26.0 - md) / 2.0, 56.0 + (tam.y - 120.0) / 2.0)
            };
            let mismo_tamano = medida.0 == self.medida.0;
            let primera = self.medida.0 == Vec2::ZERO || self.zoom <= 0.0;
            let corrimiento = centro(medida) - centro(self.medida);
            self.medida = medida;
            if primera || !self.vista_manual {
                self.encuadrar = true;
                self.encuadrar_ya = !primera && !mismo_tamano;
            } else {
                self.origen += corrimiento;
            }
        }
        if self.encuadrar {
            self.encuadrar = false;
            let puntos: Vec<(i32, i32)> = circuito
                .componentes
                .iter()
                .flat_map(|c| (0..c.tipo.patas()).map(|p| c.pata(p)))
                .collect();
            if let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
                puntos.iter().map(|p| p.0).min(),
                puntos.iter().map(|p| p.0).max(),
                puntos.iter().map(|p| p.1).min(),
                puntos.iter().map(|p| p.1).max(),
            ) {
                let (ancho, alto) = ((x1 - x0 + 5) as f32, (y1 - y0 + 5) as f32);
                let (arriba, abajo, espiral) = (56.0, 64.0, 26.0);
                let visible = Vec2::new(rect.width() - self.margen - espiral - self.margen_derecho, rect.height() - arriba - abajo);
                let zoom = ((visible.x - 40.0) / (ancho * PASO))
                    .min((visible.y - 20.0) / (alto * PASO))
                    .clamp(0.45, 1.3);
                let centro = Vec2::new((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
                let izquierda = self.margen + if self.espiral_derecha { 0.0 } else { espiral };
                let origen = Vec2::new(izquierda, arriba) + visible / 2.0 - centro * PASO * zoom;
                if self.encuadrar_ya {
                    self.encuadrar_ya = false;
                    self.meta = None;
                    (self.origen, self.zoom) = (origen, zoom);
                } else if self.zoom > 0.0 && !self.vistas.is_empty() {
                    self.meta = Some((origen, zoom));
                } else {
                    (self.origen, self.zoom) = (origen, zoom);
                }
            }
        }
        if let Some((origen, zoom)) = self.meta {
            let k = 1.0 - (-ui.input(|i| i.stable_dt).min(0.05) * 9.0).exp();
            self.origen += (origen - self.origen) * k;
            self.zoom += (zoom - self.zoom) * k;
            if (origen - self.origen).length() < 0.5 && (zoom - self.zoom).abs() < 0.002 {
                (self.origen, self.zoom) = (origen, zoom);
                self.meta = None;
            }
            ui.ctx().request_repaint();
        }
        let rueda = ui.input(|i| i.smooth_scroll_delta.y);
        if rueda != 0.0
            && encima
            && let Some(m) = ui
                .input(|i| i.pointer.hover_pos())
                .filter(|m| rect.contains(*m))
        {
            let mundo = (m - rect.min - self.origen) / self.paso();
            let actual = if self.zoom > 0.0 { self.zoom } else { 1.0 };
            self.zoom = (actual * (rueda * 0.0015).exp()).clamp(0.35, 2.5);
            self.origen = m - rect.min - mundo * self.paso();
            self.vista_manual = true;
            self.meta = None;
        }
    }

    fn pantalla_f(&self, rect: Rect, v: Vec2) -> Pos2 {
        rect.min + self.origen + v * self.paso()
    }

    fn pantalla(&self, rect: Rect, (x, y): (i32, i32)) -> Pos2 {
        self.pantalla_f(rect, Vec2::new(x as f32, y as f32))
    }

    fn rejilla(&self, rect: Rect, p: Pos2) -> (i32, i32) {
        let v = (p - rect.min - self.origen) / self.paso();
        (v.x.round() as i32, v.y.round() as i32)
    }

    fn pata_vista(&self, c: &crate::circuito::Componente, pata: u8) -> Vec2 {
        let Some(v) = self.vistas.get(&c.id) else {
            let (x, y) = c.pata(pata);
            return Vec2::new(x as f32, y as f32);
        };
        let (lx, ly) = c.tipo.local().get(pata as usize).copied().unwrap_or((0, 0));
        v.pos + local_a_mundo(v.angulo, (lx as f32, ly as f32))
    }

    fn ruta(&self, rect: Rect, a: Vec2, sa: (i32, i32), b: Vec2, sb: (i32, i32)) -> [Pos2; 3] {
        let puntaje = |c: Vec2| {
            let hacia = |o: Vec2, s: (i32, i32)| {
                let d = c - o;
                d.x.signum() * s.0 as f32 * f32::from(d.x.abs() > 0.01)
                    + d.y.signum() * s.1 as f32 * f32::from(d.y.abs() > 0.01)
            };
            hacia(a, sa) + hacia(b, sb)
        };
        let opciones = [Vec2::new(b.x, a.y), Vec2::new(a.x, b.y)];
        let esquina = if puntaje(opciones[1]) > puntaje(opciones[0]) {
            opciones[1]
        } else {
            opciones[0]
        };
        [
            self.pantalla_f(rect, a),
            self.pantalla_f(rect, esquina),
            self.pantalla_f(rect, b),
        ]
    }

    fn animar(&mut self, circuito: &Circuito, ahora: f32, dt: f32) -> bool {
        let inicio = *self.reinicio.get_or_insert(ahora);
        let k = 1.0 - (-dt * 16.0).exp();
        let mut moviendo = false;
        self.vistas
            .retain(|id, _| circuito.componente(*id).is_some());
        for (i, c) in circuito.componentes.iter().enumerate() {
            let meta = Vec2::new(c.pos.0 as f32, c.pos.1 as f32);
            let retraso = if ahora - inicio < 0.05 {
                i as f32 * 0.06
            } else {
                0.0
            };
            let ya = self.aparecer_ya;
            let v = self.vistas.entry(c.id).or_insert(Vista {
                pos: meta,
                angulo: angulo_de(c.giro),
                nacio: if ya { -10.0 } else { ahora + retraso },
                pulso: -10.0,
            });
            let meta_angulo = mas_cercano(v.angulo, angulo_de(c.giro));
            v.pos = v.pos + (meta - v.pos) * k;
            v.angulo = acercar(v.angulo, meta_angulo, k);
            if (meta - v.pos).length() < 0.002 {
                v.pos = meta;
            }
            if (meta_angulo - v.angulo).abs() < 0.001 {
                v.angulo = angulo_de(c.giro);
            }
            moviendo |= v.pos != meta
                || (v.angulo - meta_angulo).abs() > 0.001
                || ahora - v.nacio < 0.5
                || ahora - v.pulso < 0.4;
        }
        let ultimo = circuito
            .componentes
            .iter()
            .filter_map(|c| self.vistas.get(&c.id).map(|v| v.nacio))
            .fold(ahora, f32::max);
        self.cables_nacidos
            .retain(|par, _| circuito.cables.contains(par));
        for (i, par) in circuito.cables.iter().enumerate() {
            let arranque = if self.aparecer_ya {
                -10.0
            } else if ahora - inicio < 0.05 {
                ultimo + 0.15 + i as f32 * 0.08
            } else {
                ahora
            };
            let nacio = *self.cables_nacidos.entry(*par).or_insert(arranque);
            moviendo |= ahora - nacio < 0.4;
        }
        self.aparecer_ya = false;
        if let Some(p) = circuito.sonda.and_then(|s| circuito.punto(s)) {
            let meta = Vec2::new(p.0 as f32, p.1 as f32);
            let s = self.sonda.get_or_insert(meta);
            *s = *s + (meta - *s) * k;
            moviendo |= (meta - *s).length() > 0.002;
        } else {
            self.sonda = None;
        }
        moviendo
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui, circuito: &mut Circuito, e: &Electrico) -> bool {
        let rect = ui.max_rect();
        self.ultimo_rect = Some(rect);
        let resp = ui.interact(rect, ui.id().with("lienzo"), Sense::click_and_drag());
        self.ajustar_vista(rect, circuito, ui, resp.hovered() && !self.sobre_pot);
        let paso = self.paso();
        let z = paso / PASO;
        let letra = (18.0 * z).max(9.0);
        let pintor = ui.painter_at(rect);
        let mut cambio = false;
        let raton = resp.hover_pos();
        let (ahora, dt) = ui.input(|i| (i.time as f32, i.stable_dt.min(0.05)));
        let ctx = ui.ctx().clone();

        pintor.rect_filled(rect, 0.0, PAPEL);
        let inicio = self.rejilla(rect, rect.min);
        let fin = self.rejilla(rect, rect.max);
        let fina = Stroke::new(1.0, CUADRICULA);
        for x in inicio.0 - 1..=fin.0 + 1 {
            let px = self.pantalla(rect, (x, 0)).x;
            pintor.line_segment(
                [Pos2::new(px, rect.top()), Pos2::new(px, rect.bottom())],
                fina,
            );
        }
        for y in inicio.1 - 1..=fin.1 + 1 {
            let py = self.pantalla(rect, (0, y)).y;
            pintor.line_segment(
                [Pos2::new(rect.left(), py), Pos2::new(rect.right(), py)],
                fina,
            );
        }
        let margen = self.pantalla(rect, (1, 0)).x;
        pintor.line_segment(
            [
                Pos2::new(margen, rect.top()),
                Pos2::new(margen, rect.bottom()),
            ],
            Stroke::new(1.5, MARGEN),
        );
        let fondo = pintor.clone();
        let pata_bajo = raton.and_then(|m| {
            circuito
                .componentes
                .iter()
                .flat_map(|c| (0..c.tipo.patas()).map(move |pata| (c, pata)))
                .filter(|(c, _)| !((self.modo_seleccion || self.modo_borrar) && self.cable_desde.is_none() && c.tipo == Tipo::Nodo))
                .map(|(c, pata)| {
                    (
                        Extremo { id: c.id, pata },
                        self.pantalla(rect, c.pata(pata)),
                    )
                })
                .filter(|(_, p)| p.distance(m) < 10.0)
                .min_by(|a, b| a.1.distance(m).total_cmp(&b.1.distance(m)))
                .map(|(e, _)| e)
        });
        let componente_bajo = raton.and_then(|m| {
            circuito
                .componentes
                .iter()
                .filter(|c| {
                    let centro = self.pantalla_f(
                        rect,
                        Vec2::new(c.pos.0 as f32, c.pos.1 as f32)
                            + local_a_mundo(angulo_de(c.giro), c.tipo.centro()),
                    );
                    if c.tipo.patas() > 2 && centro.distance(m) < paso * 1.1 {
                        return true;
                    }
                    (0..c.tipo.patas()).any(|p| {
                        let pata = self.pantalla(rect, c.pata(p));
                        distancia_a_segmento(m, centro, pata) < 12.0
                    })
                })
                .map(|c| c.id)
                .next_back()
        });
        let pot_bajo = componente_bajo.filter(|id| {
            circuito
                .componente(*id)
                .is_some_and(|c| c.tipo == Tipo::Potenciometro)
        });
        self.sobre_pot = pot_bajo.is_some() && resp.hovered();
        let rueda = ui.input(|i| i.raw_scroll_delta.y);
        if self.sobre_pot
            && rueda != 0.0
            && let Some(c) = circuito
                .componentes
                .iter_mut()
                .find(|c| Some(c.id) == pot_bajo)
        {
            let mut partes = c.valor.split_whitespace();
            let total = partes.next().unwrap_or("10k").to_string();
            let giro = partes
                .next()
                .and_then(|p| p.trim_end_matches('%').parse::<f64>().ok())
                .unwrap_or(50.0);
            let nuevo = (giro + rueda.signum() as f64 * 5.0).clamp(0.0, 100.0);
            c.valor = format!("{total} {nuevo:.0}");
            self.rueda_pot = Some(ui.input(|i| i.time));
        }
        let cable_bajo = raton
            .filter(|_| pata_bajo.is_none() && componente_bajo.is_none())
            .and_then(|m| {
                circuito.cables.iter().copied().find(|&(a, b)| {
                    let (Some(ca), Some(cb)) =
                        (circuito.componente(a.id), circuito.componente(b.id))
                    else {
                        return false;
                    };
                    let ruta = self.ruta(
                        rect,
                        self.pata_vista(ca, a.pata),
                        circuito.salida(a),
                        self.pata_vista(cb, b.pata),
                        circuito.salida(b),
                    );
                    distancia_a_segmento(m, ruta[0], ruta[1])
                        .min(distancia_a_segmento(m, ruta[1], ruta[2]))
                        < 7.0
                })
            });

        if resp.hovered() {
            let (girar, borrar, escape) = ui.input(|i| {
                (
                    i.key_pressed(Key::R),
                    i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
                    i.key_pressed(Key::Escape),
                )
            });
            if girar && !ctx.wants_keyboard_input() {
                if let Some((_, giro)) = &mut self.herramienta {
                    *giro = (*giro + 1) % 4;
                } else if let Some(c) = self
                    .seleccion
                    .and_then(|id| circuito.componentes.iter_mut().find(|c| c.id == id))
                {
                    c.giro = (c.giro + 1) % 4;
                    cambio = true;
                }
            }
            if borrar && !ctx.wants_keyboard_input() {
                if !self.grupo.is_empty() || !self.grupo_cables.is_empty() {
                    let cables = std::mem::take(&mut self.grupo_cables);
                    circuito.cables.retain(|c| !cables.contains(c));
                    for id in std::mem::take(&mut self.grupo) {
                        circuito.quitar_y_unir(id);
                    }
                    self.seleccion = None;
                    cambio = true;
                } else if let Some(id) = self.seleccion.take() {
                    circuito.quitar_y_unir(id);
                    cambio = true;
                } else if let Some(id) = raton
                    .and_then(|m| {
                        circuito
                            .componentes
                            .iter()
                            .filter(|c| c.tipo == Tipo::Nodo)
                            .find(|c| self.pantalla(rect, c.pos).distance(m) < 10.0)
                            .map(|c| c.id)
                    })
                    .or(self.cable_desde.filter(|e| circuito.componente(e.id).is_some_and(|c| c.tipo == Tipo::Nodo)).map(|e| e.id))
                {
                    self.cable_desde = None;
                    circuito.quitar_y_unir(id);
                    cambio = true;
                } else if let Some(par) = self.cable_sel.take() {
                    circuito.cables.retain(|c| *c != par);
                    cambio = true;
                }
            }
            if escape {
                self.herramienta = None;
                self.cable_desde = None;
                self.seleccion = None;
                self.cable_sel = None;
                self.grupo.clear();
                self.grupo_cables.clear();
            }
        }

        if self.modo_borrar
            && self.herramienta.is_none()
            && (resp.clicked() || resp.dragged_by(egui::PointerButton::Primary))
        {
            if let Some(id) = componente_bajo {
                self.borrar_con_animacion(circuito, id, ahora);
                cambio = true;
            } else if let Some(par) = cable_bajo {
                circuito.cables.retain(|c| *c != par);
                cambio = true;
            }
        }
        if resp.clicked() && !self.modo_borrar {
            if let (Some((tipo, giro)), Some(m)) = (self.herramienta, raton) {
                let id = circuito.agregar(tipo, self.rejilla(rect, m), giro);
                if let Some((pos, angulo)) = self.fantasma.take() {
                    self.vistas.insert(
                        id,
                        Vista {
                            pos,
                            angulo,
                            nacio: ahora,
                            pulso: -10.0,
                        },
                    );
                }
                self.seleccion = Some(id);
                self.herramienta = None;
                self.pendiente_conectar = Some(id);
                cambio = true;
            } else if let Some(pata) = pata_bajo {
                self.seleccion = None;
                match self.cable_desde.take() {
                    Some(desde) => {
                        circuito.conectar(desde, pata);
                        cambio = true;
                    }
                    None => self.cable_desde = Some(pata),
                }
            } else if let Some(id) = componente_bajo {
                if let Some(c) = circuito
                    .componentes
                    .iter_mut()
                    .find(|c| c.id == id && matches!(c.tipo, Tipo::Interruptor | Tipo::Fusible | Tipo::Logica))
                {
                    c.valor = match (c.tipo, c.valor.as_str()) {
                        (Tipo::Fusible, v) => v.replace("fundido", "").trim().to_string(),
                        (Tipo::Logica, "0") => "1".into(),
                        (Tipo::Logica, _) => "0".into(),
                        (_, "cerrado") => "abierto".into(),
                        _ => "cerrado".into(),
                    };
                    cambio = true;
                }
                self.seleccion = Some(id);
                self.cable_sel = None;
                self.cable_desde = None;
                if let Some(v) = self.vistas.get_mut(&id) {
                    v.pulso = ahora;
                }
            } else if let (Some(desde), Some(par), Some(m)) = (self.cable_desde, cable_bajo, raton) {
                self.cable_desde = None;
                let punto = circuito.partir_cable(par, self.rejilla(rect, m));
                circuito.conectar(desde, punto);
                self.cable_sel = None;
                cambio = true;
            } else if let Some(par) = cable_bajo.filter(|_| self.modo_seleccion) {
                if let Some(k) = self.grupo_cables.iter().position(|c| *c == par) {
                    self.grupo_cables.remove(k);
                } else {
                    self.grupo_cables.push(par);
                }
                self.seleccion = None;
            } else if let Some(par) = cable_bajo {
                self.cable_sel = Some(par);
                self.seleccion = None;
            } else if let (Some(desde), Some(m)) = (self.cable_desde, raton) {
                let id = circuito.agregar(Tipo::Nodo, self.rejilla(rect, m), 0);
                let punto = Extremo { id, pata: 0 };
                circuito.conectar(desde, punto);
                self.cable_desde = Some(punto);
                cambio = true;
            } else {
                self.seleccion = None;
                self.cable_sel = None;
                self.grupo.clear();
                self.grupo_cables.clear();
            }
        }
        if resp.double_clicked()
            && !self.modo_borrar
            && self.herramienta.is_none()
            && self.cable_desde.is_none()
            && let (Some(par), Some(m)) = (cable_bajo, raton)
            && circuito.cables.contains(&par)
        {
            self.cable_desde = Some(circuito.partir_cable(par, self.rejilla(rect, m)));
            self.cable_sel = None;
            cambio = true;
        }
        if resp.secondary_clicked()
            && let Some(pata) = pata_bajo
        {
            circuito.sonda = Some(pata);
            cambio = true;
        }
        let en_grupo = componente_bajo.is_some_and(|id| self.grupo.contains(&id));
        if resp.drag_started_by(egui::PointerButton::Primary)
            && self.herramienta.is_none()
            && pata_bajo.is_none()
            && en_grupo
            && let Some(m) = raton
        {
            let inicio = self.rejilla(rect, m);
            let posiciones = circuito
                .componentes
                .iter()
                .filter(|c| self.grupo.contains(&c.id))
                .map(|c| (c.id, c.pos))
                .collect();
            self.arrastre_grupo = Some((inicio, posiciones));
        } else if resp.drag_started_by(egui::PointerButton::Primary)
            && self.herramienta.is_none()
            && !self.modo_borrar
            && let (Some(id), Some(m)) = (componente_bajo.filter(|_| pata_bajo.is_none()), raton)
        {
            let pos = circuito.componente(id).map(|c| c.pos).unwrap_or_default();
            let r = self.rejilla(rect, m);
            self.arrastre = Some((id, (pos.0 - r.0, pos.1 - r.1)));
            self.seleccion = Some(id);
            self.grupo.clear();
        } else if resp.drag_started_by(egui::PointerButton::Primary)
            && !self.modo_borrar
            && self.herramienta.is_none()
            && pata_bajo.is_none()
            && componente_bajo.is_none()
            && let (Some(par), Some(m)) = (cable_bajo.filter(|c| self.cable_sel == Some(*c)), raton)
        {
            let punto = circuito.partir_cable(par, self.rejilla(rect, m));
            self.arrastre = Some((punto.id, (0, 0)));
            self.cable_sel = None;
            cambio = true;
        } else if resp.drag_started_by(egui::PointerButton::Primary)
            && self.modo_seleccion
            && self.herramienta.is_none()
            && pata_bajo.is_none()
        {
            self.caja = raton;
            self.seleccion = None;
        }
        let arrastrando_grupo = self.arrastre_grupo.is_some() && resp.dragged_by(egui::PointerButton::Primary);
        if arrastrando_grupo && let (Some((inicio, posiciones)), Some(m)) = (&self.arrastre_grupo, resp.interact_pointer_pos()) {
            let celda = self.rejilla(rect, m);
            let (dx, dy) = (celda.0 - inicio.0, celda.1 - inicio.1);
            for (id, (x, y)) in posiciones {
                if let Some(c) = circuito.componentes.iter_mut().find(|c| c.id == *id) {
                    c.pos = (x + dx, y + dy);
                }
            }
        }
        let caja_viva = self.caja.is_some() && resp.dragged_by(egui::PointerButton::Primary);
        if !arrastrando_grupo
            && !caja_viva
            && resp.dragged()
            && ((!self.modo_seleccion && !self.modo_borrar) || resp.dragged_by(egui::PointerButton::Middle) || self.arrastre.is_some())
        {
            match (self.arrastre, resp.interact_pointer_pos()) {
                (Some((id, (ox, oy))), Some(m)) => {
                    let r = self.rejilla(rect, m);
                    if let Some(c) = circuito.componentes.iter_mut().find(|c| c.id == id) {
                        c.pos = (r.0 + ox, r.1 + oy);
                    }
                }
                _ => {
                    self.origen += resp.drag_delta();
                    self.vista_manual = true;
                    self.meta = None;
                }
            }
        }
        if resp.drag_stopped() {
            if let Some((id, _)) = self.arrastre {
                if circuito.nodo_sobra(id) {
                    circuito.quitar_y_unir(id);
                    self.seleccion = None;
                    cambio = true;
                } else {
                    self.pendiente_conectar = Some(id);
                }
            }
            self.arrastre = None;
            self.arrastre_grupo = None;
            if let (Some(a), Some(b)) = (self.caja.take(), resp.interact_pointer_pos().or(raton)) {
                let marco = Rect::from_two_pos(a, b);
                self.grupo = circuito
                    .componentes
                    .iter()
                    .filter(|c| {
                        self.vistas.get(&c.id).is_some_and(|v| {
                            marco.contains(self.pantalla_f(rect, v.pos + local_a_mundo(v.angulo, c.tipo.centro())))
                        })
                    })
                    .map(|c| c.id)
                    .collect();
                self.grupo_cables = circuito
                    .cables
                    .iter()
                    .copied()
                    .filter(|&(a, b)| {
                        let (Some(ca), Some(cb)) = (circuito.componente(a.id), circuito.componente(b.id)) else {
                            return false;
                        };
                        let ruta = self.ruta(rect, self.pata_vista(ca, a.pata), circuito.salida(a), self.pata_vista(cb, b.pata), circuito.salida(b));
                        let largo = ruta[0].distance(ruta[1]) + ruta[1].distance(ruta[2]);
                        marco.contains(por_ruta(&ruta, largo / 2.0))
                    })
                    .collect();
            }
        }

        let mut animando = self.animar(circuito, ahora, dt);

        let mut rutas: Vec<[Pos2; 3]> = Vec::new();
        let mut letreros: Vec<Rect> = Vec::new();
        if self.senalado != self.senal_previa {
            self.senal_previa = self.senalado.clone();
            self.senal_desde = ahora;
        }
        let nodos_senalados: Option<Vec<Extremo>> = match &self.senalado {
            Some((true, nodo)) => Some(circuito.netlist().nodos.into_iter().filter(|(_, n)| n == nodo).map(|(e, _)| e).collect()),
            _ => None,
        };
        let mut rutas_senaladas: Vec<([Pos2; 3], f32)> = Vec::new();
        let dt_flechas = (ahora - self.cuadro_anterior).clamp(0.0, 0.1);
        self.cuadro_anterior = ahora;
        let red_de: HashMap<Extremo, String> = if cable_bajo.is_some() { circuito.netlist().nodos } else { HashMap::new() };
        let red_bajo = cable_bajo.and_then(|(a, _)| red_de.get(&a).cloned());
        for (i, &(a, b)) in circuito.cables.iter().enumerate() {
            let (Some(ca), Some(cb)) = (circuito.componente(a.id), circuito.componente(b.id))
            else {
                continue;
            };
            let (pa, pb) = (self.pata_vista(ca, a.pata), self.pata_vista(cb, b.pata));
            let ruta = self.ruta(rect, pa, circuito.salida(a), pb, circuito.salida(b));
            if let Some(nodos) = &nodos_senalados
                && nodos.contains(&a)
            {
                let avance = ((ahora - self.senal_desde) / 0.3).clamp(0.0, 1.0);
                let largo = ruta[0].distance(ruta[1]) + ruta[1].distance(ruta[2]);
                rutas_senaladas.push((ruta, largo * estilo::salida(avance)));
            }
            rutas.push(ruta);
            let largo = ruta[0].distance(ruta[1]) + ruta[1].distance(ruta[2]);
            let nacio = self.cables_nacidos.get(&(a, b)).copied().unwrap_or(0.0);
            let dibujado = largo * estilo::salida((ahora - nacio) / 0.35);
            if dibujado <= 0.0 {
                continue;
            }
            let corriente = e.cables.get(i).copied().unwrap_or(0.0);
            let vivo = corriente.abs() > 1e-6;
            let signo = if corriente < 0.0 { -1.0 } else { 1.0 };
            let corriente = suave(&ctx, ui.id().with(("i_cable", a, b)), corriente.abs()) * signo;
            let brillo = ctx.animate_bool_with_time(
                ui.id().with(("cable", a, b)),
                vivo && dibujado >= largo,
                0.45,
            );
            if brillo > 0.0 {
                let avance = largo * estilo::salida(brillo);
                for (k, desvio) in [(0.0, -1.5), (1.0, 2.0)] {
                    let mover = Vec2::new(desvio * 0.4, desvio) * z;
                    let r = [ruta[0] + mover, ruta[1] + mover, ruta[2] + mover];
                    let ancho = (8.0 + 1.5 * k) * z;
                    trazo_parcial(
                        &pintor,
                        &r,
                        avance,
                        Stroke::new(ancho, RESALTADOR.gamma_multiply(0.32 * brillo)),
                    );
                }
            }
            let elegido = ctx.animate_bool_with_time(
                ui.id().with(("cable_sel", a, b)),
                self.cable_sel == Some((a, b)) || self.grupo_cables.contains(&(a, b)),
                0.15,
            );
            let encima = ctx.animate_bool_with_time(
                ui.id().with(("cable_hover", a, b)),
                cable_bajo == Some((a, b)) || (red_bajo.is_some() && red_de.get(&a) == red_bajo.as_ref()),
                0.12,
            );
            if elegido > 0.0 {
                trazo_parcial(
                    &pintor,
                    &ruta,
                    dibujado,
                    Stroke::new(12.0 * z * elegido, PLUMA_AZUL.gamma_multiply(0.18)),
                );
            }
            if encima > 0.0 && red_bajo.is_some() {
                trazo_parcial(&pintor, &ruta, dibujado, Stroke::new(7.0 * z.max(0.6), PLUMA_ROJA.gamma_multiply(0.22 * encima)));
            }
            trazo_parcial(
                &pintor,
                &ruta,
                dibujado,
                Stroke::new(
                    (2.5 + encima) * z.max(0.6),
                    mezcla(mezcla(TINTA, TINTA_SUAVE, encima * 0.6), AZUL, elegido),
                ),
            );
            if vivo && brillo > 0.0 {
                let velocidad =
                    (30.0 + 35.0 * ((corriente.abs() / 1e-3).log10() as f32).clamp(-0.5, 2.5)) * z;
                let separacion = 34.0 * z;
                let f = cuadro(ahora);
                let fase = self.fases.entry(i).or_insert(0.0);
                *fase = (*fase + dt_flechas * velocidad * signo as f32 / z.max(0.01)).rem_euclid(34.0 * 1000.0);
                let mut d = fase.rem_euclid(34.0) * z;
                let mut n = 0u32;
                while d < largo {
                    let t = d;
                    let borde = (t.min(largo - t) / (14.0 * z)).clamp(0.0, 1.0) * brillo;
                    if borde > 0.05 {
                        let p = por_ruta(&ruta, t);
                        let adelante = por_ruta(
                            &ruta,
                            (t + if corriente > 0.0 { 1.0 } else { -1.0 }).clamp(0.0, largo),
                        );
                        let dir = (adelante - p).normalized();
                        let lado = dir.rot90();
                        let tam = 5.5 * z * borde;
                        let semilla = (i as u32) * 977 + n * 31 + f * 7;
                        let temblor =
                            |k: u32| Vec2::new(ruido(semilla + k), ruido(semilla + k + 50)) * 0.9 * z;
                        let punta = p + dir * tam * 0.6 + temblor(1);
                        let trazo = Stroke::new(2.0 * z.max(0.6), AZUL.gamma_multiply(borde));
                        pintor.line_segment(
                            [p - dir * tam * 0.6 + lado * tam + temblor(2), punta],
                            trazo,
                        );
                        pintor.line_segment(
                            [p - dir * tam * 0.6 - lado * tam + temblor(3), punta],
                            trazo,
                        );
                    }
                    d += separacion;
                    n += 1;
                }
                animando = true;
            }
        }

        let con_senoidal = circuito.componentes.iter().any(|c| c.tipo == Tipo::Senoidal);
        let mut orden: Vec<(f32, f32, u32)> = self.vistas.iter().map(|(id, v)| (v.pos.x, v.pos.y, *id)).collect();
        orden.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let turno: HashMap<u32, f32> = orden.iter().enumerate().map(|(k, (_, _, id))| (*id, k as f32 * CASCADA)).collect();
        let mut utiles: Vec<(bool, Pos2, f32)> = Vec::new();
        if ahora - self.cambio_dominio < BORRAR + ESCRIBIR + CASCADA * orden.len() as f32 {
            animando = true;
        }
        for (ruta, hasta) in &rutas_senaladas {
            trazo_parcial(&pintor, ruta, *hasta, Stroke::new(3.2 * z.max(0.6), PLUMA_ROJA));
        }
        if let Some(nodos) = &nodos_senalados {
            let avance = ((ahora - self.senal_desde) / 0.35).clamp(0.0, 1.0);
            for e in nodos {
                if let Some(c) = circuito.componente(e.id).filter(|c| c.tipo != Tipo::Nodo) {
                    let donde = self.pantalla_f(rect, self.pata_vista(c, e.pata));
                    circulo_a_mano(&pintor, donde, Vec2::splat(9.0 * z.max(0.6)), avance, e.id * 7 + e.pata as u32, ahora, PLUMA_ROJA);
                }
            }
        }
        for c in &circuito.componentes {
            let Some(v) = self.vistas.get(&c.id) else {
                continue;
            };
            let crecer = salir_con_rebote((ahora - v.nacio) / 0.4);
            if crecer <= 0.0 {
                continue;
            }
            let seleccionado = ctx.animate_bool_with_time(
                ui.id().with(("sel", c.id)),
                self.seleccion == Some(c.id) || self.grupo.contains(&c.id),
                0.35,
            );
            let encima = ctx.animate_bool_with_time(
                ui.id().with(("hover", c.id)),
                componente_bajo == Some(c.id),
                0.15,
            );
            let quemado = e.quemados.iter().any(|q| q.eq_ignore_ascii_case(&c.nombre));
            let base = if quemado { ROJO } else { TINTA };
            let color = mezcla(mezcla(base, TINTA_SUAVE, encima * 0.6), AZUL, seleccionado);
            let corriente = suave(
                &ctx,
                ui.id().with(("i", c.id)),
                e.corrientes.iter().find(|(n, _)| n.eq_ignore_ascii_case(&c.nombre)).map(|(_, i)| i.abs()).unwrap_or(0.0),
            );
            let valor_visto = match c.tipo {
                Tipo::Potenciometro => {
                    let mut partes = c.valor.split_whitespace();
                    let total = partes.next().unwrap_or("10k");
                    let giro = partes.next().and_then(|x| x.trim_end_matches('%').parse::<f32>().ok()).unwrap_or(50.0);
                    let visto = ctx.animate_value_with_time(ui.id().with(("giro", c.id)), giro, 0.25);
                    format!("{total} {visto:.1}")
                }
                _ => c.valor.clone(),
            };
            let pulso = {
                let t = ahora - v.pulso;
                if t < 0.4 {
                    1.0 + 0.07 * (t * 22.0).sin() * (1.0 - t / 0.4)
                } else {
                    1.0
                }
            };
            let centro_local = local_a_mundo(v.angulo, c.tipo.centro());
            let centro = v.pos + centro_local;
            let escala = paso * crecer * pulso * (1.0 + 0.04 * encima);
            let base_pos = self.pantalla_f(rect, centro) - centro_local * escala;
            let senalada = matches!(&self.senalado, Some((false, n)) if *n == c.nombre);
            if senalada {
                let medio = self.pantalla_f(rect, centro);
                let mut radio = Vec2::splat(paso * 0.9);
                for p in 0..c.tipo.patas() {
                    let (lx, ly) = c.tipo.local()[p as usize];
                    let pata = base_pos + local_a_mundo(v.angulo, (lx as f32, ly as f32)) * escala;
                    radio = radio.max((pata - medio).abs() + Vec2::splat(paso * 0.7));
                }
                let avance = ((ahora - self.senal_desde) / 0.35).clamp(0.0, 1.0);
                circulo_a_mano(&pintor, medio, radio * 1.08, avance, c.id + 500, ahora, PLUMA_ROJA);
                animando |= avance < 1.0;
            }
            if seleccionado > 0.0 {
                let medio = self.pantalla_f(rect, centro);
                let mut radio = Vec2::splat(paso * 0.9);
                for p in 0..c.tipo.patas() {
                    let (lx, ly) = c.tipo.local()[p as usize];
                    let pata = base_pos + local_a_mundo(v.angulo, (lx as f32, ly as f32)) * escala;
                    radio = radio.max((pata - medio).abs() + Vec2::splat(paso * 0.55));
                }
                circulo_a_mano(&pintor, medio, radio, seleccionado, c.id, ahora, PLUMA_AZUL);
                animando |= seleccionado < 1.0;
            }
            let cerrado = match c.tipo {
                Tipo::Rele => corriente * 100.0 >= 0.7 * crate::circuito::spice::valor(&c.valor).unwrap_or(5.0),
                _ => c.valor == "cerrado",
            };
            let abierto = ctx.animate_bool_with_time(ui.id().with(("palanca", c.id)), !cerrado, 0.18);
            let t = ahora - self.cambio_dominio - turno.get(&c.id).copied().unwrap_or(0.0);
            let (vieja, nueva) = (forma(self.dominio_previo, c.tipo), forma(self.dominio, c.tipo));
            let dibujar = |p: &egui::Painter, f: Forma| match f {
                Forma::Normal => simbolo(p, base_pos, escala, c.tipo, v.angulo, color, corriente, quemado, ahora, abierto, if matches!(c.tipo, Tipo::Led) { &c.opcion } else { &valor_visto }),
                Forma::Caja => impedancia(p, base_pos, escala, v.angulo, color, 1.0),
                Forma::Fuente => fuente_independiente(p, base_pos, escala, v.angulo, color),
            };
            let largo = c.tipo.local().last().map_or(3.0, |l| l.0.max(1) as f32);
            let en_eje = |s: f32, vaiven: f32| base_pos + local_a_mundo(v.angulo, (s, vaiven)) * escala;
            if vieja == nueva || t >= BORRAR + ESCRIBIR {
                dibujar(&pintor, nueva);
            } else if t < 0.0 {
                dibujar(&pintor, vieja);
            } else if t < BORRAR {
                let e = estilo::salida(t / BORRAR);
                let s_e = -0.4 + (largo + 0.8) * e;
                dibujar(&tramo(&pintor, base_pos, escala, v.angulo, s_e, largo + 1.0), vieja);
                utiles.push((false, en_eje(s_e, (t * 18.0).sin() * 0.35), escala));
            } else {
                let w = estilo::salida((t - BORRAR) / ESCRIBIR);
                let s_p = -0.2 + (largo + 0.4) * w;
                dibujar(&tramo(&pintor, base_pos, escala, v.angulo, -1.0, s_p), nueva);
                utiles.push((true, en_eje(s_p, (t * 38.0).sin() * 0.3), escala));
            }
            if quemado {
                animando = true;
            }
            if !matches!(c.tipo, Tipo::Tierra | Tipo::Nodo) && crecer > 0.6 {
                let alfa = ((crecer - 0.6) / 0.4).clamp(0.0, 1.0);
                let medio = self.pantalla_f(rect, centro);
                let vertical = (v.angulo.sin()).abs() > 0.7;
                let cursor_derecha =
                    c.tipo == Tipo::Potenciometro && local_a_mundo(v.angulo, (2.0, -2.0)).x > 0.5;
                let cursor_arriba =
                    c.tipo == Tipo::Potenciometro && local_a_mundo(v.angulo, (2.0, -2.0)).y < -0.5;
                let rayos_derecha = c.tipo == Tipo::Led && local_a_mundo(v.angulo, (0.0, -1.0)).x > 0.5;
                let (etiqueta, alineado) = if vertical && (cursor_derecha || rayos_derecha) {
                    (medio - Vec2::X * paso * 0.9, Align2::RIGHT_CENTER)
                } else if vertical {
                    (medio + Vec2::X * paso * 0.9, Align2::LEFT_CENTER)
                } else if cursor_arriba {
                    (medio + Vec2::Y * paso * 1.4, Align2::CENTER_TOP)
                } else if let Some(alto) = match c.tipo {
                    Tipo::OpAmp => Some(2.1),
                    Tipo::And | Tipo::Nand | Tipo::Or => Some(1.75),
                    Tipo::Transistor | Tipo::Pnp => Some(1.45),
                    Tipo::Rele | Tipo::Transformador => Some(1.95),
                    Tipo::Led => Some(1.3),
                    _ => None,
                } {
                    (medio - Vec2::Y * paso * alto, Align2::CENTER_BOTTOM)
                } else {
                    (medio - Vec2::Y * paso * 0.8, Align2::CENTER_BOTTOM)
                };
                let texto = if matches!(c.tipo, Tipo::Led | Tipo::Diodo) {
                    c.nombre.clone()
                } else if c.tipo == Tipo::Senoidal {
                    let mut p = c.valor.split_whitespace();
                    format!(
                        "{}  {} V  {}Hz",
                        c.nombre,
                        p.next().unwrap_or("?"),
                        p.next().unwrap_or("?")
                    )
                } else if c.tipo == Tipo::Zener {
                    format!("{}  {} V", c.nombre, c.valor)
                } else if c.tipo == Tipo::Potenciometro {
                    let mut p = c.valor.split_whitespace();
                    format!(
                        "{}  {}Ω  {}%",
                        c.nombre,
                        p.next().unwrap_or("?"),
                        p.next().unwrap_or("50")
                    )
                } else if let Some(lectura) = e.lecturas.get(&c.nombre) {
                    format!("{}  {lectura}", c.nombre)
                } else if matches!(c.tipo, Tipo::Transistor | Tipo::Pnp | Tipo::OpAmp | Tipo::And | Tipo::Nand | Tipo::Or | Tipo::Not | Tipo::Amperimetro | Tipo::Voltimetro) {
                    c.nombre.clone()
                } else if c.tipo == Tipo::Foco {
                    let mut p = c.valor.split_whitespace();
                    format!("{}  {} V  {} W", c.nombre, p.next().unwrap_or("?"), p.next().unwrap_or("?"))
                } else if c.tipo == Tipo::Fusible {
                    format!("{}  {} A", c.nombre, c.valor.replace("fundido", " fundido"))
                } else if c.tipo == Tipo::Rele {
                    format!("{}  {} V", c.nombre, c.valor)
                } else if c.tipo == Tipo::Transformador {
                    if c.valor.contains(':') { format!("{}  {}", c.nombre, c.valor) } else { format!("{}  {}:1", c.nombre, c.valor) }
                } else {
                    format!("{}  {}{}", c.nombre, c.valor, unidad(c.tipo))
                };
                let en = |d: Dominio| dominio::etiqueta(c, d, self.frecuencia, con_senoidal).unwrap_or_else(|| texto.clone());
                let (viejo, nuevo) = (en(self.dominio_previo), en(self.dominio));
                let distinto = viejo != nuevo;
                let texto = if !distinto || t >= BORRAR + ESCRIBIR {
                    nuevo
                } else if t < BORRAR {
                    if t < 0.0 { viejo.clone() } else { String::new() }
                } else {
                    let w = ((t - BORRAR) / ESCRIBIR).clamp(0.0, 1.0);
                    let n = (nuevo.chars().count() as f32 * w).ceil() as usize;
                    nuevo.chars().take(n).collect()
                };
                if distinto && (0.0..BORRAR).contains(&t) {
                    pintor.text(
                        etiqueta,
                        alineado,
                        viejo,
                        estilo::mano(letra),
                        color.gamma_multiply(alfa * (1.0 - t / BORRAR)),
                    );
                }
                let letrero = pintor.text(etiqueta, alineado, texto, estilo::mano(letra), color.gamma_multiply(alfa));
                letreros.push(letrero);
            }
            if quemado && crecer > 0.6 {
                humo(&pintor, self.pantalla_f(rect, centro), ahora, c.id, z);
            }
            for pata in 0..c.tipo.patas() {
                let p = self.pantalla_f(rect, self.pata_vista(c, pata));
                let ext = Extremo { id: c.id, pata };
                let activo = ctx.animate_bool_with_time(
                    ui.id().with(("pata", c.id, pata)),
                    pata_bajo == Some(ext) || self.cable_desde == Some(ext),
                    0.12,
                );
                if activo > 0.0 {
                    pintor.circle_filled(p, 9.0 * z * activo, PLUMA_AZUL.gamma_multiply(0.18));
                }
                pintor.circle_filled(
                    p,
                    (3.0 + 2.5 * activo) * z.max(0.6) * crecer.min(1.0),
                    mezcla(TINTA, AZUL, activo),
                );
            }
        }

        if let (Some(a), Some(b)) = (self.caja, raton) {
            let marco = Rect::from_two_pos(a, b);
            pintor.rect_filled(marco, 0.0, PLUMA_AZUL.gamma_multiply(0.07));
            let esquinas = vec![marco.left_top(), marco.right_top(), marco.right_bottom(), marco.left_bottom(), marco.left_top()];
            pintor.add(Shape::dashed_line(&esquinas, Stroke::new(2.0, PLUMA_AZUL), 8.0, 5.0));
            animando = true;
        }
        self.marcas.retain(|m| ahora - m.t0 < 0.95);
        for m in &self.marcas {
            let t = ahora - m.t0;
            if let Some((c, pos, angulo)) = &m.fantasma {
                let base = rect.min + self.origen + *pos * paso;
                let largo = c.tipo.local().iter().map(|l| l.0).max().unwrap_or(3).max(1) as f32;
                let e = estilo::salida((t / 0.8).max(0.0));
                let s_e = -0.4 + (largo + 0.8) * e;
                simbolo(&tramo(&pintor, base, paso, *angulo, s_e, largo + 3.0), base, paso, c.tipo, *angulo, TINTA, 0.0, false, ahora, 1.0, &c.valor);
                if t >= 0.0 {
                    borrador(&pintor, base + local_a_mundo(*angulo, (s_e, (t * 17.0).sin() * 0.4)) * paso, paso * 1.3, (t * 17.0).cos() * 0.2);
                }
                animando = true;
                continue;
            }
            if let Some((a, sa, b, sb)) = m.cable {
                let ruta = self.ruta(rect, a, sa, b, sb);
                let l1 = ruta[0].distance(ruta[1]);
                let largo = l1 + ruta[1].distance(ruta[2]);
                let d = largo * estilo::salida((t / 0.8).max(0.0));
                let mut resto = vec![por_ruta(&ruta, d)];
                if d < l1 {
                    resto.push(ruta[1]);
                }
                resto.push(ruta[2]);
                pintor.add(Shape::line(resto, Stroke::new(2.5 * z.max(0.6), TINTA)));
                if t >= 0.0 && d < largo {
                    borrador(&pintor, por_ruta(&ruta, d) + Vec2::new(0.0, (t * 17.0).sin() * 4.0), paso * 0.9, (t * 17.0).cos() * 0.2);
                }
                animando = true;
                continue;
            }
            if t < 0.0 {
                continue;
            }
            let p = rect.min + self.origen + m.donde * paso;
            let a = t * 14.0;
            pluma(&pintor, p + Vec2::new(a.cos(), a.sin() * 0.6) * paso * 0.6, paso);
            animando = true;
        }
        if let Some((t0, texto, adelante)) = self.sello {
            let t = ahora - t0;
            if t > 1.0 {
                self.sello = None;
            } else {
                let entrada = salir_con_rebote(t / 0.28);
                let alfa = (1.0 - ((t - 0.7) / 0.3).clamp(0.0, 1.0)) * entrada.min(1.0);
                let f = cuadro(ahora);
                let temblor = Vec2::new(ruido(f * 5), ruido(f * 5 + 1)) * 2.0 * (1.0 - t).max(0.0);
                let escala_sello = 1.6 - 0.6 * entrada;
                let centro = Pos2::new(rect.center().x + self.margen / 2.0, rect.top() + 74.0) + temblor;
                let tam = Vec2::new(220.0, 58.0) * escala_sello;
                let inclinacion: f32 = if adelante { 0.05 } else { -0.05 };
                let girar = |d: Vec2| centro + Vec2::new(d.x * inclinacion.cos() - d.y * inclinacion.sin(), d.x * inclinacion.sin() + d.y * inclinacion.cos());
                let esquinas = |m: f32| vec![girar(Vec2::new(-tam.x / 2.0 - m, -tam.y / 2.0 - m)), girar(Vec2::new(tam.x / 2.0 + m, -tam.y / 2.0 - m)), girar(Vec2::new(tam.x / 2.0 + m, tam.y / 2.0 + m)), girar(Vec2::new(-tam.x / 2.0 - m, tam.y / 2.0 + m))];
                let tinta_alfa = TINTA.gamma_multiply(alfa);
                let sombra: Vec<Pos2> = esquinas(0.0).into_iter().map(|q| q + Vec2::splat(7.0 * escala_sello)).collect();
                pintor.add(Shape::convex_polygon(sombra, tinta_alfa, Stroke::NONE));
                pintor.add(Shape::convex_polygon(esquinas(0.0), estilo::NOTA.gamma_multiply(alfa), Stroke::new(3.0, tinta_alfa)));
                let mut interior = esquinas(-5.0 * escala_sello);
                interior.push(interior[0]);
                pintor.add(Shape::line(interior, Stroke::new(1.4, tinta_alfa.gamma_multiply(0.6))));
                if t < 0.35 {
                    let golpe = 1.0 - t / 0.35;
                    for k in 0..6 {
                        let dir = Vec2::angled(k as f32 / 6.0 * TAU + 0.4);
                        let desde = centro + dir * Vec2::new(tam.x * 0.62, tam.y * 0.9);
                        pintor.line_segment([desde, desde + dir * 16.0 * golpe], Stroke::new(2.4, tinta_alfa.gamma_multiply(golpe)));
                    }
                }
                let icono = girar(Vec2::new(-tam.x / 2.0 + 30.0 * escala_sello, 0.0));
                let radio = 11.0 * escala_sello;
                let giro = if adelante { 1.0 } else { -1.0 };
                let arco: Vec<Pos2> = (0..=14)
                    .map(|k| {
                        let a = -2.6 + 2.9 * k as f32 / 14.0;
                        icono + Vec2::new(a.cos() * giro, a.sin()) * radio
                    })
                    .collect();
                let punta = *arco.last().unwrap_or(&icono);
                pintor.add(Shape::line(arco, Stroke::new(2.6, tinta_alfa)));
                pintor.line_segment([punta, punta + Vec2::new(-6.0 * giro, -1.0) * escala_sello], Stroke::new(2.6, tinta_alfa));
                pintor.line_segment([punta, punta + Vec2::new(-giro, -7.0) * escala_sello], Stroke::new(2.6, tinta_alfa));
                let galeria = pintor.layout_no_wrap(texto.to_string(), estilo::mano(30.0 * escala_sello), tinta_alfa);
                let origen_texto = girar(Vec2::new(-tam.x / 2.0 + 54.0 * escala_sello, -galeria.size().y / 2.0));
                pintor.add(egui::epaint::TextShape::new(origen_texto, galeria, tinta_alfa).with_angle(inclinacion));
                animando = true;
            }
        }
        if self.modo_borrar && self.herramienta.is_none()
            && let Some(m) = raton
        {
            ctx.set_cursor_icon(egui::CursorIcon::None);
            let tallando = resp.dragged_by(egui::PointerButton::Primary);
            let vaiven = if tallando { Vec2::new((ahora * 40.0).sin(), (ahora * 27.0).cos()) * 3.0 } else { Vec2::ZERO };
            borrador(&pintor, m + Vec2::new(6.0, 10.0) + vaiven, 34.0, if tallando { (ahora * 27.0).cos() * 0.15 } else { 0.0 });
        }
        for (es_pluma, punta, escala) in utiles {
            if es_pluma {
                pluma(&pintor, punta, escala);
            } else {
                borrador(&pintor, punta, escala, 0.0);
            }
        }

        if let Some(s) = self.sonda {
            let p = self.pantalla_f(rect, s);
            pintor.circle_filled(p, 11.0 * z, RESALTADOR_VERDE.gamma_multiply(0.55));
            pintor.circle_stroke(p, 7.0 * z, Stroke::new(2.0 * z.max(0.6), VERDE));
            let cuerpos: Vec<Pos2> = circuito
                .componentes
                .iter()
                .filter_map(|c| {
                    let v = self.vistas.get(&c.id)?;
                    Some(self.pantalla_f(rect, v.pos + local_a_mundo(v.angulo, c.tipo.centro())))
                })
                .collect();
            let libre = |q: Pos2| {
                let cables = rutas
                    .iter()
                    .flat_map(|r| [(r[0], r[1]), (r[1], r[2])])
                    .map(|(a, b)| distancia_a_segmento(q, a, b))
                    .fold(f32::INFINITY, f32::min);
                let piezas = cuerpos.iter().map(|c| c.distance(q) - paso).fold(f32::INFINITY, f32::min);
                let textos = letreros.iter().map(|r| r.expand(4.0).distance_to_pos(q)).fold(f32::INFINITY, f32::min);
                cables.min(piezas).min(textos)
            };
            let medio = |d: Vec2| p + d * (13.0 + if d.x != 0.0 { 20.0 } else { 8.0 }) * z;
            let mejor = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
                .into_iter()
                .max_by(|a, b| libre(medio(*a)).total_cmp(&libre(medio(*b))))
                .unwrap_or(Vec2::Y);
            let lado = match self.lado_sonda {
                Some(anterior) if libre(medio(anterior)) + 12.0 * z >= libre(medio(mejor)) => anterior,
                _ => mejor,
            };
            self.lado_sonda = Some(lado);
            let alineado = if lado.x > 0.5 {
                Align2::LEFT_CENTER
            } else if lado.x < -0.5 {
                Align2::RIGHT_CENTER
            } else if lado.y < 0.0 {
                Align2::CENTER_BOTTOM
            } else {
                Align2::CENTER_TOP
            };
            pintor.text(p + lado * 13.0 * z, alineado, "sonda", estilo::mano((17.0 * z).max(9.0)), VERDE);
        }

        if let (Some(d), Some(m)) = (self.cable_desde, raton)
            && let Some(c) = circuito.componente(d.id)
        {
            let desde = self.pata_vista(c, d.pata);
            let hasta = (m - rect.min - self.origen) / paso;
            let ruta = self.ruta(rect, desde, circuito.salida(d), hasta, (0, 0));
            let largo = ruta[0].distance(ruta[1]) + ruta[1].distance(ruta[2]);
            let mut t = (ahora * 40.0).rem_euclid(12.0);
            while t < largo {
                pintor.line_segment(
                    [por_ruta(&ruta, t), por_ruta(&ruta, (t + 7.0).min(largo))],
                    Stroke::new(2.0, AZUL),
                );
                t += 12.0;
            }
            animando = true;
        }

        if let Some((tipo, giro)) = self.herramienta {
            if let Some(m) = raton {
                let meta = (m - rect.min - self.origen) / paso;
                let celda = {
                    let (x, y) = self.rejilla(rect, m);
                    Vec2::new(x as f32, y as f32)
                };
                let (pos, angulo) = self.fantasma.get_or_insert((meta, angulo_de(giro)));
                let k = 1.0 - (-dt * 22.0).exp();
                *pos = *pos + (celda - *pos) * k;
                let meta_angulo = mas_cercano(*angulo, angulo_de(giro));
                *angulo = acercar(*angulo, meta_angulo, k);
                let (pos, angulo) = (*pos, *angulo);
                simbolo(
                    &pintor,
                    self.pantalla_f(rect, pos),
                    paso,
                    tipo,
                    angulo,
                    AZUL.gamma_multiply(0.55),
                    0.0,
                    false,
                    ahora,
                    1.0,
                    "",
                );
                animando = true;
            }
        } else {
            self.fantasma = None;
        }

        self.espiral(&fondo, rect);

        if animando {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        } else if !circuito.componentes.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(166));
        }
        if circuito.limpiar_nodos(self.cable_desde.map(|e| e.id)) {
            cambio = true;
        }
        cambio
    }

    fn espiral(&self, pintor: &egui::Painter, rect: Rect) {
        let sombra = Color32::from_rgb(214, 206, 186);
        let (borde, lado) = if self.espiral_derecha { (rect.right(), -1.0) } else { (rect.left() + self.margen, 1.0) };
        let mut y = rect.top() + 8.0 + self.origen.y.rem_euclid(26.0);
        while y < rect.bottom() - 10.0 {
            let agujero = Pos2::new(borde + 13.0 * lado, y);
            pintor.circle_filled(agujero, 4.5, sombra);
            pintor.add(Shape::line(
                vec![
                    Pos2::new(borde - 2.0 * lado, y - 5.0),
                    Pos2::new(borde + 7.0 * lado, y - 4.0),
                    Pos2::new(borde + 12.0 * lado, y - 1.0),
                    Pos2::new(borde + 13.0 * lado, y + 2.0),
                ],
                Stroke::new(3.0, ESPIRAL),
            ));
            y += 26.0;
        }
    }
}

#[cfg(test)]
mod autoconexion {
    use super::*;

    fn tramo_de_cable() -> (Circuito, u32, u32) {
        let mut c = Circuito::default();
        let r1 = c.agregar(Tipo::Resistencia, (0, 0), 0);
        let r2 = c.agregar(Tipo::Resistencia, (20, 0), 0);
        c.conectar(Extremo { id: r1, pata: 1 }, Extremo { id: r2, pata: 0 });
        (c, r1, r2)
    }

    #[test]
    fn una_pieza_sobre_el_cable_queda_en_serie() {
        for x in [5, 8, 12, 15] {
            let (mut c, r1, r2) = tramo_de_cable();
            let led = c.agregar(Tipo::Led, (x, 0), 0);
            assert!(Lienzo::default().conectar_al_soltar(&mut c, led), "x = {x}");
            let e = |id, pata| Extremo { id, pata };
            assert!(c.cables.contains(&(e(r1, 1), e(led, 0))), "x = {x}: {:?}", c.cables);
            assert!(c.cables.contains(&(e(led, 1), e(r2, 0))), "x = {x}: {:?}", c.cables);
            assert_eq!(c.cables.len(), 2, "el cable viejo se quita");
        }
    }

    #[test]
    fn una_patita_sobre_el_cable_hace_una_t() {
        let (mut c, r1, r2) = tramo_de_cable();
        let d = c.agregar(Tipo::Diodo, (9, 0), 1);
        assert!(Lienzo::default().conectar_al_soltar(&mut c, d));
        let e = |id, pata| Extremo { id, pata };
        assert!(c.cables.contains(&(e(r1, 1), e(d, 0))) && c.cables.contains(&(e(d, 0), e(r2, 0))), "{:?}", c.cables);
    }

    #[test]
    fn patita_sobre_patita_se_conecta_y_lejos_no_pasa_nada() {
        let (mut c, _, r2) = tramo_de_cable();
        let cap = c.agregar(Tipo::Capacitor, (23, 0), 0);
        assert!(Lienzo::default().conectar_al_soltar(&mut c, cap));
        assert!(c.cables.contains(&(Extremo { id: cap, pata: 0 }, Extremo { id: r2, pata: 1 })));
        let lejos = c.agregar(Tipo::Capacitor, (40, 10), 0);
        assert!(!Lienzo::default().conectar_al_soltar(&mut c, lejos));
    }
}
