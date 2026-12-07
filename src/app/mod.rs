mod abajo;
mod archivos;
mod asistentes;
mod dibujo;
mod hojas;
mod menu;
mod simulacion;

#[cfg(test)]
use abajo::senal_de;
use dibujo::capturando;

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};
use egui_plot::{Line, Plot, PlotPoints, VLine};

use crate::circuito::{self, Circuito, Tipo, dominio, spice};
use crate::ia::{self, voz};
use crate::lienzo::{self, pagina};
use crate::mcp::{self, servidor};
use crate::vision::{self, camara};
use crate::{estilo, intro, reporte};


#[derive(PartialEq, Clone, Copy)]
enum Abajo {
    Osciloscopio,
    Netlist,
    Valores,
    Formulas,
}

#[derive(PartialEq, Clone, Copy)]
enum Izquierda {
    Componentes,
    Circuitos,
}

#[derive(PartialEq, Clone, Copy)]
enum Mu {
    Chat,
    Camara,
    Rapidas,
}

type Ejemplo = (&'static str, fn() -> Circuito);

const EJEMPLOS: [Ejemplo; 6] = [
    ("LED con 25 V", Circuito::ejemplo_led),
    ("Divisor de voltaje", Circuito::ejemplo_divisor),
    ("Filtro RC pasa bajos", Circuito::ejemplo_filtro),
    ("Potenciómetro y LED", Circuito::ejemplo_potenciometro),
    ("Transistor como interruptor", Circuito::ejemplo_transistor),
    ("Amplificador no inversor", Circuito::ejemplo_amplificador),
];

pub struct App {
    circuito: Circuito,
    lienzo: lienzo::Lienzo,
    cables: Vec<f64>,
    corrientes: HashMap<String, f64>,
    lecturas: HashMap<String, String>,
    quemados: Vec<String>,
    tran: Option<Tran>,
    estado_previo: Vec<(String, f64)>,
    voz_activa: bool,
    voz: Option<mpsc::Sender<String>>,
    osc_tiempo: bool,
    netlist: String,
    nodo: String,
    puntos: Vec<[f64; 2]>,
    corte: Option<f64>,
    mensaje: String,
    valores: Vec<String>,
    peticion: String,
    pidiendo: Option<(Receiver<Result<ia::Respuesta, String>>, Instant)>,
    chat: Vec<(bool, String, Vec<String>)>,
    ver_izquierda: bool,
    ver_abajo: bool,
    ver_mu: bool,
    izquierda: Izquierda,
    abajo: Abajo,
    mu: Mu,
    filtro: String,
    simulando: bool,
    confirmar_borrado: bool,
    intro: intro::Intro,
    alto_abajo: f32,
    camara: camara::Camara,
    captura: Option<std::path::PathBuf>,
    leyendo: Option<Receiver<Result<Circuito, String>>>,
    pedido_en: (usize, String),
    aviso_foto: String,
    capturando: Option<f64>,
    transferencia: Option<Result<dominio::Transferencia, String>>,
    calculando_h: Option<Receiver<Result<dominio::Transferencia, String>>>,
    clave_h: String,
    fasores: Result<Vec<(String, f64, f64)>, String>,
    zona_lienzo: Rect,
    historial: Vec<Circuito>,
    futuro: Vec<Circuito>,
    firma: String,
    vista_osc: u32,
    osc_ancho: Option<f64>,
    osc_escala: f64,
    historia: Vec<[f64; 2]>,
    t_osc: f64,
    t_local: Option<f64>,
    nodo_osc: String,
    previo: Circuito,
    restaurando: bool,
    snapshots: Vec<(String, Circuito)>,
    netlist_editada: Option<String>,
    aviso_netlist: String,
    guardando: Option<String>,
    foto_al_lado: bool,
    dialogo: Option<(bool, mpsc::Receiver<Option<std::path::PathBuf>>)>,
    reloj: f64,
    hojas: Vec<Hoja>,
    hoja_actual: usize,
    pagina: Option<pagina::Pagina>,
    accion_pendiente: Option<Accion>,
    hojas_marcadas: Vec<usize>,
    flotantes: Vec<Rect>,
    sobre: Option<pagina::Pagina>,
    osc_ventana: bool,
    rect_taller: Option<Rect>,
    ac_pendiente: bool,
    calculando: Option<Receiver<simulacion::Calculo>>,
    clave_analisis: String,
    mu_recibe: (f64, f64),
    mcp_vivo: Option<Receiver<(String, mpsc::Sender<Option<String>>)>>,
    mcp_apagar: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    aviso_mcp: Option<(String, f64)>,
    fasor_pendiente: bool,
    senal: Option<(bool, String)>,
    senal_cambio: f64,
    ultimo_fasor: f64,
    fotos: HashMap<usize, (std::sync::Arc<egui::ColorImage>, Rect)>,
    ancho_biblioteca: f32,
}

const REPRODUCCION: f64 = 4.0;

#[derive(Default)]
struct Hoja {
    circuito: Circuito,
    historial: Vec<Circuito>,
    futuro: Vec<Circuito>,
    dominio: dominio::Dominio,
    frecuencia: f64,
    vista: Vista,
    medidas: Option<Medidas>,
}

#[derive(Default)]
struct Medidas {
    tran: Option<Tran>,
    cables: Vec<f64>,
    corrientes: HashMap<String, f64>,
    lecturas: HashMap<String, String>,
    quemados: Vec<String>,
    valores: Vec<String>,
    puntos: Vec<[f64; 2]>,
    corte: Option<f64>,
    clave: String,
    estado_previo: Vec<(String, f64)>,
    mensaje: String,
    historia: Vec<[f64; 2]>,
    t_osc: f64,
    t_local: Option<f64>,
    nodo_osc: String,
    salida: f64,
}

#[derive(Clone, Copy)]
struct Vista {
    simulando: bool,
    ver_abajo: bool,
    abajo: Abajo,
    osc_tiempo: bool,
    osc_ventana: bool,
}

impl Default for Vista {
    fn default() -> Self {
        Vista { simulando: false, ver_abajo: true, abajo: Abajo::Valores, osc_tiempo: true, osc_ventana: false }
    }
}

#[derive(Clone, Copy)]
enum Accion {
    Reiniciar,
    IrA(usize),
    BorrarHoja,
    Snapshot,
}
const ANCHO_BIBLIOTECA: f32 = 250.0;

fn aparicion_biblioteca(ctx: &egui::Context, abierta: bool) -> f32 {
    let t = ctx.animate_bool_with_time(egui::Id::new("biblioteca"), abierta, 0.35);
    if abierta {
        egui::emath::easing::cubic_out(t)
    } else {
        1.0 - egui::emath::easing::cubic_out(1.0 - t)
    }
}

struct Tran {
    serie: spice::Serie,
    ncables: usize,
    comps: Vec<String>,
    sonda: Option<usize>,
    duracion: f64,
    inicio: Option<f64>,
}

impl Tran {
    fn plegar(&self, t: f64, periodo: Option<f64>) -> f64 {
        match periodo.filter(|p| *p > 0.0 && *p < self.duracion) {
            Some(p) if t > self.duracion => {
                let tramo = p * (0.25 * self.duracion / p).floor().max(1.0);
                self.duracion - tramo + (t - self.duracion).rem_euclid(tramo)
            }
            _ => t,
        }
    }

    fn momento(&self, ahora: f64, periodo: Option<f64>) -> Option<(f64, bool)> {
        let inicio = self.inicio?;
        let avance = (ahora - inicio) / REPRODUCCION;
        if avance < 1.0 {
            return Some((avance * self.duracion, true));
        }
        let p = periodo.filter(|p| *p > 0.0 && *p < self.duracion)?;
        let tramo = p * (0.25 * self.duracion / p).floor().max(1.0);
        let extra = (avance - 1.0) * self.duracion;
        Some((self.duracion - tramo + extra.rem_euclid(tramo), false))
    }
}

fn segundos(t: f64) -> String {
    match t {
        t if t >= 1.0 => format!("{t:.2} s"),
        t if t >= 1e-3 => format!("{:.2} ms", t * 1e3),
        t => format!("{:.0} µs", t * 1e6),
    }
}

fn hz(f: f64) -> String {
    let (v, unidad) = if f >= 1e6 { (f / 1e6, "MHz") } else if f >= 1e3 { (f / 1e3, "kHz") } else { (f, "Hz") };
    let texto = match v {
        v if v >= 100.0 => format!("{v:.0}"),
        v if v >= 10.0 => format!("{v:.1}"),
        v => format!("{v:.2}"),
    };
    let texto = if texto.contains('.') { texto.trim_end_matches('0').trim_end_matches('.').to_string() } else { texto };
    format!("{texto} {unidad}")
}

impl App {
    pub fn nueva() -> Self {
        let mut app = Self {
            circuito: Circuito::ejemplo_led(),
            lienzo: lienzo::Lienzo::default(),
            cables: Vec::new(),
            corrientes: HashMap::new(),
            lecturas: HashMap::new(),
            quemados: Vec::new(),
            tran: None,
            estado_previo: Vec::new(),
            voz_activa: true,
            voz: None,
            osc_tiempo: true,
            netlist: String::new(),
            nodo: String::new(),
            puntos: Vec::new(),
            corte: None,
            mensaje: String::new(),
            valores: Vec::new(),
            peticion: String::new(),
            pidiendo: None,
            chat: Vec::new(),
            ver_izquierda: true,
            ver_abajo: true,
            ver_mu: false,
            izquierda: Izquierda::Componentes,
            abajo: Abajo::Valores,
            mu: Mu::Chat,
            filtro: String::new(),
            simulando: false,
            confirmar_borrado: false,
            intro: intro::Intro::default(),
            alto_abajo: 0.0,
            camara: camara::Camara::default(),
            captura: None,
            leyendo: None,
            pedido_en: (0, String::new()),
            aviso_foto: String::new(),
            capturando: None,
            transferencia: None,
            calculando_h: None,
            clave_h: String::new(),
            fasores: Ok(Vec::new()),
            zona_lienzo: Rect::NOTHING,
            historial: Vec::new(),
            futuro: Vec::new(),
            firma: String::new(),
            vista_osc: 0,
            osc_ancho: None,
            osc_escala: 1.0,
            historia: Vec::new(),
            t_osc: 0.0,
            t_local: None,
            nodo_osc: String::new(),
            previo: Circuito::default(),
            restaurando: false,
            snapshots: Vec::new(),
            netlist_editada: None,
            aviso_netlist: String::new(),
            guardando: None,
            dialogo: None,
            foto_al_lado: false,
            reloj: 0.0,
            hojas: vec![Hoja::default()],
            hoja_actual: 0,
            pagina: None,
            accion_pendiente: None,
            hojas_marcadas: Vec::new(),
            flotantes: Vec::new(),
            sobre: None,
            osc_ventana: false,
            rect_taller: None,
            ac_pendiente: false,
            calculando: None,
            clave_analisis: String::new(),
            mu_recibe: (0.0, 0.0),
            mcp_vivo: None,
            mcp_apagar: None,
            aviso_mcp: None,
            fasor_pendiente: false,
            senal: None,
            senal_cambio: 0.0,
            ultimo_fasor: 0.0,
            fotos: HashMap::new(),
            ancho_biblioteca: ANCHO_BIBLIOTECA,
        };
        app.sincronizar();
        app
    }

    fn periodo_senoidal(&self) -> Option<f64> {
        self.circuito
            .componentes
            .iter()
            .filter(|c| c.tipo == Tipo::Senoidal)
            .filter_map(|c| spice::valor(c.valor.split_whitespace().nth(1)?))
            .filter(|f| *f > 0.0)
            .map(|f| 1.0 / f)
            .reduce(f64::max)
    }

    pub(super) fn sincronizar(&mut self) {
        let firma = format!("{:?}{:?}{:?}", self.circuito.componentes, self.circuito.cables, self.circuito.sonda);
        if firma != self.firma {
            if !self.firma.is_empty() && !self.restaurando {
                self.historial.push(std::mem::replace(&mut self.previo, self.circuito.clone()));
                if self.historial.len() > 200 {
                    self.historial.remove(0);
                }
                self.futuro.clear();
            }
            self.previo = self.circuito.clone();
            self.firma = firma;
            self.netlist_editada = None;
        }
        self.netlist = self.circuito.netlist().texto;
        self.nodo = self.circuito.nodo_sonda().unwrap_or_default();
        self.analizar();
        self.recalcular_dominio();
    }
}

pub static HIJOS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn anotar_hijo(pid: String, agregar: bool) {
    if let Ok(mut h) = HIJOS.lock() {
        h.retain(|x| *x != pid);
        if agregar {
            h.push(pid);
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let pids = HIJOS.lock().map(|h| h.clone()).unwrap_or_default();
        for pid in pids {
            let _ = std::process::Command::new("kill").args(["-TERM", "--", &pid]).status();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.reloj = ctx.input(|i| i.time);
        let capturas: Vec<std::sync::Arc<egui::ColorImage>> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
                .collect()
        });
        if let Some(imagen) = capturas.last()
            && let Some(accion) = self.accion_pendiente.take()
        {
            let mut limpia = (**imagen).clone();
            let ppp = ctx.pixels_per_point();
            let cuadriculado = self.lienzo.papel_vacio(limpia.size, ppp);
            for r in self.flotantes.iter().chain(&self.rect_taller) {
                let x0 = (r.min.x * ppp).max(0.0) as usize;
                let y0 = (r.min.y * ppp).max(0.0) as usize;
                let x1 = ((r.max.x * ppp) as usize).min(limpia.width());
                let y1 = ((r.max.y * ppp) as usize).min(limpia.height());
                let ancho = limpia.width();
                for y in y0..y1 {
                    for x in x0..x1 {
                        limpia.pixels[y * ancho + x] = cuadriculado.pixels[y * ancho + x];
                    }
                }
            }
            let imagen = &limpia;
            let corrido = if self.ver_izquierda { self.ancho_biblioteca + 18.0 } else { 0.0 };
            let zona = if self.lienzo.espiral_derecha {
                Rect::from_min_max(Pos2::new(self.zona_lienzo.left() + corrido, self.zona_lienzo.top()), Pos2::new(self.zona_lienzo.right() - 24.0, self.zona_lienzo.bottom()))
            } else {
                Rect::from_min_max(Pos2::new(self.zona_lienzo.left() + corrido + 24.0, self.zona_lienzo.top()), self.zona_lienzo.max)
            };
            let lado = self.lienzo.espiral_derecha;
            let pantalla = Rect::from_min_size(Pos2::ZERO, Vec2::new(limpia.width() as f32, limpia.height() as f32) / ctx.pixels_per_point());
            let cabe = zona.intersect(pantalla).width() >= 8.0 && zona.intersect(pantalla).height() >= 8.0;
            if matches!(accion, Accion::Snapshot) {
                if cabe {
                    let mu = self.zona_lienzo.right_bottom() - Vec2::new(if self.lienzo.espiral_derecha { 68.0 } else { 44.0 }, 44.0);
                    self.sobre = Some(
                        pagina::Pagina::nueva(ctx, &limpia, zona, pagina::Vuelo::Sobre, self.reloj)
                            .con_destino(mu),
                    );
                    self.mu_recibe = (self.reloj + 1.8, self.reloj + 2.35);
                }
                self.hacer(accion);
            } else {
            let guardada = match accion {
                Accion::IrA(k) if k < self.hoja_actual => Some(
                    self.fotos
                        .get(&k)
                        .filter(|(_, donde)| (donde.min - zona.min).length() < 3.0 && (donde.max - zona.max).length() < 3.0)
                        .map(|(f, _)| f.clone())
                        .unwrap_or_else(|| std::sync::Arc::new(self.lienzo.papel_vacio(limpia.size, ctx.pixels_per_point()))),
                ),
                _ => None,
            };
            self.pagina = cabe.then(|| match (accion, guardada) {
                (Accion::Reiniciar | Accion::BorrarHoja, _) => pagina::Pagina::nueva(ctx, imagen, zona, pagina::Vuelo::Arrugar, self.reloj).con_espiral_a_la_derecha(lado),
                (_, Some(anterior)) => pagina::Pagina::nueva(ctx, &anterior, zona, pagina::Vuelo::Regresar, self.reloj).con_espiral_a_la_derecha(lado).con_debajo(ctx, imagen),
                (Accion::IrA(_) | Accion::Snapshot, None) => pagina::Pagina::nueva(ctx, imagen, zona, pagina::Vuelo::Avanzar, self.reloj).con_espiral_a_la_derecha(lado),
            });
            if matches!(accion, Accion::BorrarHoja) {
                self.fotos.clear();
            } else {
                self.fotos.insert(self.hoja_actual, (std::sync::Arc::new(limpia.clone()), zona));
            }
            self.hacer(accion);
            }
        }
        if let Some(rx) = &self.calculando {
            match rx.try_recv() {
                Ok(c) => {
                    self.calculando = None;
                    self.aplicar_calculo(c);
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(30)),
                Err(TryRecvError::Disconnected) => self.calculando = None,
            }
        }
        self.revisar_ia(ctx);
        self.atender_mcp(ctx);
        self.avanzar_osc(self.reloj);
        let osc_visible = self.osc_tiempo && (self.osc_ventana || (self.ver_abajo && self.abajo == Abajo::Osciloscopio));
        if osc_visible && self.simulando && self.tran.as_ref().is_some_and(|t| t.sonda.is_some()) {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        if self.leyendo.is_none() {
            self.capturando = None;
        }
        if self.ver_mu && self.mu == Mu::Camara && self.capturando.is_none() {
            self.camara.encender(ctx);
        } else if self.capturando.is_none() {
            self.camara.apagar();
        }
        self.camara.actualizar(ctx);
        self.revisar_foto(ctx);
        if let Some(rx) = &self.calculando_h {
            match rx.try_recv() {
                Ok(r) => {
                    self.transferencia = Some(r);
                    self.calculando_h = None;
                    self.recalcular_dominio();
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.calculando_h = None,
            }
        }
        self.menu(ctx);
        let antes = self.senal.take();
        self.panel_abajo(ctx);
        if self.senal != antes {
            self.senal_cambio = self.reloj;
        }
        if self.senal.is_some() && self.reloj - self.senal_cambio < 0.45 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        self.lienzo.senalado = self.senal.clone();
        if self.osc_ventana {
            let mut abierta = true;
            egui::Window::new(egui::RichText::new("Osciloscopio").font(estilo::mano(22.0)).color(estilo::TINTA))
                .id(egui::Id::new("osciloscopio_flotante"))
                .order(egui::Order::Foreground)
                .open(&mut abierta)
                .collapsible(false)
                .resizable(true)
                .default_size([640.0, 330.0])
                .min_size([380.0, 220.0])
                .default_pos(ctx.screen_rect().center() - Vec2::new(320.0, 200.0))
                .frame(
                    egui::Frame::new()
                        .fill(estilo::PAPEL_CLARO)
                        .stroke(egui::Stroke::new(2.5, estilo::TINTA))
                        .shadow(egui::Shadow { offset: [7, 7], blur: 0, spread: 0, color: estilo::TINTA })
                        .inner_margin(egui::Margin::same(12)),
                )
                .show(ctx, |ui| self.osciloscopio(ui, true));
            if !abierta {
                self.osc_ventana = false;
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| self.lienzo(ui));
        self.biblioteca(ctx);
        self.menu_mu(ctx);
        self.confirmar(ctx);
        if self.pagina.as_ref().is_some_and(|p| p.terminada(self.reloj)) {
            self.pagina = None;
        }
        self.ventana_guardar(ctx);
        self.atender_dialogo(ctx);
        if !ctx.wants_keyboard_input() {
            let (z, y, mayus) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::Z), i.modifiers.command && i.key_pressed(egui::Key::Y), i.modifiers.shift));
            if y || (z && mayus) {
                self.rehacer();
            } else if z {
                self.deshacer();
            }
        }
        self.intro.mostrar(ctx);
        if self.intro.tapando {
            self.lienzo.reiniciar();
            if let Some(tr) = &mut self.tran {
                tr.inicio = None;
            }
        }
    }
}

#[cfg(test)]
mod pruebas_app {
    use super::*;

    #[test]
    fn con_senoidal_la_animacion_sigue_en_los_ultimos_ciclos() {
        let tr = Tran { serie: spice::Serie { tiempo: vec![], valores: vec![] }, ncables: 0, comps: vec![], sonda: None, duracion: 0.3, inicio: Some(0.0) };
        assert_eq!(tr.momento(REPRODUCCION / 2.0, Some(1e-3)), Some((0.15, true)));
        assert_eq!(tr.momento(REPRODUCCION * 2.0, None), None, "sin senoidal se detiene");
        for k in 1..50 {
            let (t, primera) = tr.momento(REPRODUCCION + k as f64 * 0.37, Some(1e-3)).unwrap();
            assert!(!primera && t <= 0.3 + 1e-9 && t >= 0.3 - 0.075 - 1e-9, "{t}");
        }
    }

    #[test]
    fn el_osciloscopio_sigue_corriendo_y_se_pausa_al_cambiar_de_hoja() {
        let mut app = App::nueva();
        app.circuito = Circuito::ejemplo_filtro();
        app.sincronizar();
        app.simulando = true;
        app.analizar();
        let duracion = app.tran.as_ref().expect("el filtro tiene transitorio").duracion;
        app.tran.as_mut().unwrap().inicio = Some(0.0);
        app.reloj = 0.0;
        app.avanzar_osc(REPRODUCCION * 3.0);
        assert!((app.t_osc - 3.0 * duracion).abs() < 1e-9, "sigue después de la ventana: {}", app.t_osc);
        assert!(app.historia.last().is_some_and(|p| (p[0] - app.t_osc * 1e3).abs() < 1e-6));
        let antes = app.t_osc;
        app.reloj = REPRODUCCION * 3.0;
        app.cambiar_hoja(1);
        app.reloj += 50.0;
        app.cambiar_hoja(0);
        assert!(app.simulando && app.tran.is_some(), "regresa sin recalcular");
        app.avanzar_osc(app.reloj);
        assert!((app.t_osc - antes).abs() < 1e-9, "estaba en pausa: {} contra {}", app.t_osc, antes);
        app.avanzar_osc(app.reloj + REPRODUCCION);
        assert!((app.t_osc - antes - duracion).abs() < 1e-9);
    }

    #[test]
    fn cada_hoja_recuerda_su_osciloscopio_y_su_simulacion() {
        let mut app = App::nueva();
        app.simulando = true;
        app.osc_ventana = true;
        app.abajo = Abajo::Osciloscopio;
        app.cambiar_hoja(1);
        assert!(!app.simulando && !app.osc_ventana, "la hoja nueva empieza limpia");
        assert!(app.abajo == Abajo::Valores);
        app.cambiar_hoja(0);
        assert!(app.simulando && app.osc_ventana && app.abajo == Abajo::Osciloscopio);
    }

    #[test]
    fn deshacer_y_rehacer_recorren_los_cambios() {
        let mut app = App::nueva();
        app.circuito = Circuito::ejemplo_divisor();
        app.sincronizar();
        let original = app.circuito.netlist().texto;
        for valor in ["2k", "4.7k", "10k"] {
            app.circuito.componentes[1].valor = valor.into();
            app.sincronizar();
        }
        let ultimo = app.circuito.netlist().texto;
        for _ in 0..3 {
            app.deshacer();
        }
        assert_eq!(app.circuito.netlist().texto, original);
        app.deshacer();
        assert_ne!(app.circuito.netlist().texto, original, "regresa al LED de inicio");
        app.rehacer();
        for _ in 0..3 {
            app.rehacer();
        }
        assert_eq!(app.circuito.netlist().texto, ultimo);
        app.deshacer();
        app.circuito.componentes[0].valor = "1".into();
        app.sincronizar();
        assert!(app.futuro.is_empty(), "un cambio nuevo borra lo que se podía rehacer");
    }

    #[test]
    fn ctrl_z_despues_de_soltar_quita_solo_la_conexion() {
        let mut app = App::nueva();
        let mut c = Circuito::default();
        let r1 = c.agregar(Tipo::Resistencia, (0, 0), 0);
        let r2 = c.agregar(Tipo::Resistencia, (20, 0), 0);
        c.conectar(circuito::Extremo { id: r1, pata: 1 }, circuito::Extremo { id: r2, pata: 0 });
        app.circuito = c;
        app.sincronizar();
        let cables_antes = app.circuito.cables.clone();
        let led = app.circuito.agregar(Tipo::Led, (8, 0), 0);
        app.sincronizar();
        assert!(app.lienzo.conectar_al_soltar(&mut app.circuito, led));
        app.sincronizar();
        assert_eq!(app.circuito.cables.len(), 2);
        app.deshacer();
        assert!(app.circuito.componente(led).is_some(), "la pieza se queda");
        assert_eq!(app.circuito.cables, cables_antes, "vuelve el cable original");
        app.deshacer();
        assert!(app.circuito.componente(led).is_none(), "el segundo Ctrl+Z quita la pieza");
    }

    #[test]
    fn cada_hoja_guarda_su_circuito_y_su_historial() {
        let mut app = App::nueva();
        app.circuito = Circuito::ejemplo_divisor();
        app.sincronizar();
        app.circuito.componentes[1].valor = "2k".into();
        app.sincronizar();
        let hoja1 = app.circuito.netlist().texto;
        let pasos1 = app.historial.len();
        app.cambiar_hoja(1);
        assert!(app.circuito.componentes.is_empty(), "la hoja nueva empieza vacía");
        assert!(app.historial.is_empty());
        app.circuito = Circuito::ejemplo_filtro();
        app.sincronizar();
        let hoja2 = app.circuito.netlist().texto;
        app.cambiar_hoja(0);
        assert_eq!(app.circuito.netlist().texto, hoja1);
        assert_eq!(app.historial.len(), pasos1, "el deshacer de la hoja 1 sigue ahí");
        app.deshacer();
        assert!(app.circuito.netlist().texto.contains("1k"));
        app.cambiar_hoja(1);
        assert_eq!(app.circuito.netlist().texto, hoja2);
        assert_eq!(app.hojas.len(), 2);
    }

    #[test]
    fn borrar_hojas_deja_las_demas_en_orden() {
        let mut app = App::nueva();
        for k in 1..4 {
            app.cambiar_hoja(k);
            app.circuito.agregar(Tipo::Resistencia, (0, 0), 0);
            for _ in 0..k {
                app.circuito.agregar(Tipo::Capacitor, (5, 0), 0);
            }
            app.sincronizar();
        }
        app.cambiar_hoja(2);
        let piezas = |app: &App| app.circuito.componentes.len();
        assert_eq!(piezas(&app), 3);
        let ctx = egui::Context::default();
        app.borrar_hoja(&ctx, 1);
        assert_eq!(app.hojas.len(), 3);
        assert_eq!(app.hoja_actual, 1, "la hoja actual se recorre");
        assert_eq!(piezas(&app), 3, "sigues en la misma hoja");
        app.hacer(Accion::BorrarHoja);
        assert_eq!(app.hojas.len(), 2);
        assert_eq!(piezas(&app), 4, "quedas en la hoja de al lado");
    }

    #[test]
    fn cada_hoja_conserva_su_dominio_y_se_aplica_a_las_marcadas() {
        let mut app = App::nueva();
        app.elegir_dominio(dominio::Dominio::S, 0.0);
        app.cambiar_hoja(1);
        assert_eq!(app.lienzo.dominio, dominio::Dominio::Tiempo, "la hoja nueva empieza en el tiempo");
        app.cambiar_hoja(2);
        app.cambiar_hoja(0);
        assert_eq!(app.lienzo.dominio, dominio::Dominio::S, "la hoja 1 recuerda su dominio");
        app.hojas_marcadas = vec![2];
        app.elegir_dominio(dominio::Dominio::Fasor, 0.0);
        assert_eq!(app.hojas[2].dominio, dominio::Dominio::Fasor, "la marcada también cambia");
        assert_eq!(app.hojas[1].dominio, dominio::Dominio::Tiempo, "la no marcada se queda igual");
        app.cambiar_hoja(2);
        assert_eq!(app.lienzo.dominio, dominio::Dominio::Fasor);
    }

    #[test]
    fn cada_linea_senala_su_pieza_o_su_nodo() {
        let c = Circuito::ejemplo_led();
        for (linea, esperado) in [
            ("V(n2) = 8.04V", Some((true, "n2"))),
            ("I(D1) = 24.4mA", Some((false, "D1"))),
            ("🔥 D1: 24.4 mA (límite 20 mA)", Some((false, "D1"))),
            ("✓ R1: 0.196 W (límite 0.25 W)", Some((false, "R1"))),
            ("Z_R1 = 330Ω = 330∠0.0°", Some((false, "R1"))),
            ("V1 = 10∠0° V (como si fuera senoidal de 10 V)", Some((false, "V1"))),
            ("ω = 2π·f = 2π·1kHz = 6.28k rad/s", None),
        ] {
            assert_eq!(senal_de(linea, &c), esperado.map(|(b, n)| (b, n.to_string())), "{linea}");
        }
    }

    #[test]
    fn el_cuaderno_completo_se_guarda_y_regresa_igual() {
        let mut app = App::nueva();
        app.circuito = Circuito::ejemplo_divisor();
        app.sincronizar();
        app.elegir_dominio(dominio::Dominio::S, 0.0);
        app.cambiar_hoja(1);
        app.circuito = Circuito::ejemplo_led();
        app.sincronizar();
        app.lienzo.frecuencia = 2500.0;
        app.elegir_dominio(dominio::Dominio::Fasor, 0.0);
        app.lienzo.frecuencia = 2500.0;
        app.snapshots.push(("Snapshot 1".into(), Circuito::ejemplo_filtro()));
        let guardado = app.cuaderno();
        let mut otra = App::nueva();
        otra.abrir_cuaderno(&guardado).unwrap();
        assert_eq!(otra.hojas.len(), 2);
        assert_eq!(otra.hoja_actual, 1);
        assert_eq!(otra.netlist, Circuito::ejemplo_led().netlist().texto);
        assert_eq!(otra.lienzo.dominio, dominio::Dominio::Fasor);
        assert_eq!(otra.lienzo.frecuencia, 2500.0);
        assert_eq!(otra.snapshots.len(), 1);
        otra.cambiar_hoja(0);
        assert_eq!(otra.netlist, Circuito::ejemplo_divisor().netlist().texto);
        assert_eq!(otra.lienzo.dominio, dominio::Dominio::S);
        assert_eq!(Circuito::de_archivo(&guardado).unwrap().netlist().texto, Circuito::ejemplo_led().netlist().texto, "el MCP abre la hoja actual");
    }

    #[test]
    fn la_ventana_de_tiempo_se_ajusta_a_la_descarga() {
        let serie = spice::Serie {
            tiempo: (0..=100).map(|k| k as f64 * 0.03).collect(),
            valores: vec![(0..=100).map(|k| (-(k as f64 * 0.03) / 0.15).exp()).collect()],
        };
        let t = simulacion::estabiliza(&serie);
        assert!((0.5..0.7).contains(&t), "{t}");
        let plana = spice::Serie { tiempo: vec![0.0, 1.0], valores: vec![vec![2.0, 2.0]] };
        assert_eq!(simulacion::estabiliza(&plana), 0.0);
    }

    #[test]
    fn el_electrolitico_al_reves_se_quema() {
        for (al_reves, se_quema) in [(false, false), (true, true)] {
            let mut app = App::nueva();
            let mut c = Circuito::default();
            let v = c.agregar(Tipo::Fuente, (0, 0), 1);
            let r = c.agregar(Tipo::Resistencia, (3, 0), 0);
            let ce = c.agregar(Tipo::Electrolitico, (8, 0), 0);
            c.componentes.iter_mut().find(|x| x.id == v).unwrap().valor = "9".into();
            c.componentes.iter_mut().find(|x| x.id == ce).unwrap().valor = "100u".into();
            let e = |id, pata| circuito::Extremo { id, pata };
            let (mas, menos) = if al_reves { (1, 0) } else { (0, 1) };
            c.conectar(e(v, 0), e(r, 0));
            c.conectar(e(r, 1), e(ce, mas));
            c.conectar(e(ce, menos), e(v, 1));
            app.circuito = c;
            app.simulando = true;
            app.sincronizar();
            let nombre = app.circuito.componente(ce).unwrap().nombre.clone();
            assert_eq!(app.quemados.contains(&nombre), se_quema, "al revés {al_reves}: {:?} {:?}", app.quemados, app.valores);
        }
    }

    #[test]
    fn el_fusible_se_funde_solo_si_pasa_de_su_corriente() {
        for (carga, se_funde) in [("10", true), ("20", false), ("4.7", true)] {
            let mut app = App::nueva();
            let mut c = Circuito::default();
            let v = c.agregar(Tipo::Fuente, (0, 0), 1);
            let f = c.agregar(Tipo::Fusible, (3, 0), 0);
            let r = c.agregar(Tipo::Resistencia, (8, 0), 0);
            for (id, valor) in [(v, "10"), (f, "0.6"), (r, carga)] {
                c.componentes.iter_mut().find(|x| x.id == id).unwrap().valor = valor.into();
            }
            let e = |id, pata| circuito::Extremo { id, pata };
            c.conectar(e(v, 0), e(f, 0));
            c.conectar(e(f, 1), e(r, 0));
            c.conectar(e(r, 1), e(v, 1));
            app.circuito = c;
            app.simulando = true;
            app.sincronizar();
            let fusible = app.circuito.componente(f).unwrap();
            assert_eq!(fusible.valor.contains("fundido"), se_funde, "carga {carga}");
            let i = app.corrientes.get("F1").copied().unwrap_or(0.0).abs();
            assert_eq!(i < 1e-6, se_funde, "carga {carga}: {i}");
        }
    }
}
