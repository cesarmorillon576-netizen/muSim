pub mod dominio;
pub mod spice;

use std::collections::{HashMap, HashSet, VecDeque};

pub const LARGO: i32 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo {
    Resistencia,
    Capacitor,
    Led,
    Fuente,
    Tierra,
    Diodo,
    Inductor,
    Interruptor,
    Zener,
    Senoidal,
    Potenciometro,
    Transistor,
    OpAmp,
    Nodo,
    Amperimetro,
    Voltimetro,
    Foco,
    Fusible,
    Electrolitico,
    Pnp,
    And,
    Nand,
    Or,
    Not,
    Rele,
    Transformador,
    Logica,
}

fn local_a_y(c: &Componente) -> f32 {
    let (cx, cy) = c.tipo.centro();
    let (dx, dy) = c.direccion();
    cx * dy as f32 + cy * dx as f32
}

pub fn relacion_transformador(valor: &str) -> f64 {
    let partes: Vec<f64> = valor.split(':').filter_map(|x| crate::circuito::spice::valor(x.trim())).collect();
    match partes[..] {
        [np, ns] if ns > 0.0 => np / ns,
        [n, ..] => n,
        [] => 2.0,
    }
    .max(1e-3)
}

pub struct Sugerencia {
    pub insertar: String,
    pub etiqueta: String,
}

#[derive(Debug)]
pub struct Pieza {
    pub nombre: String,
    pub tipo: Tipo,
    pub valor: String,
    pub opcion: Option<String>,
    pub nodos: Vec<String>,
}

pub const CATEGORIAS: [(&str, &[Tipo]); 6] = [
    ("Pasivos", &[Tipo::Resistencia, Tipo::Potenciometro, Tipo::Capacitor, Tipo::Electrolitico, Tipo::Inductor, Tipo::Transformador]),
    ("Fuentes", &[Tipo::Fuente, Tipo::Senoidal, Tipo::Tierra]),
    ("Semiconductores", &[Tipo::Diodo, Tipo::Zener, Tipo::Led, Tipo::Transistor, Tipo::Pnp, Tipo::OpAmp]),
    ("Interruptores y protección", &[Tipo::Interruptor, Tipo::Rele, Tipo::Fusible]),
    ("Medición y salida", &[Tipo::Amperimetro, Tipo::Voltimetro, Tipo::Foco]),
    ("Lógica", &[Tipo::Logica, Tipo::And, Tipo::Nand, Tipo::Or, Tipo::Not]),
];

pub const COLORES_LED: [(&str, f64, (u8, u8, u8)); 6] = [
    ("rojo", 1.8, (235, 50, 50)),
    ("naranja", 2.0, (245, 140, 30)),
    ("amarillo", 2.1, (235, 200, 30)),
    ("verde", 2.2, (40, 180, 70)),
    ("azul", 3.1, (50, 110, 230)),
    ("blanco", 3.2, (200, 200, 215)),
];

impl Tipo {
    pub fn nombre(self) -> &'static str {
        match self {
            Tipo::Resistencia => "Resistencia",
            Tipo::Capacitor => "Capacitor",
            Tipo::Led => "LED",
            Tipo::Fuente => "Fuente DC",
            Tipo::Tierra => "Tierra",
            Tipo::Diodo => "Diodo",
            Tipo::Inductor => "Inductor",
            Tipo::Interruptor => "Interruptor",
            Tipo::Zener => "Zener",
            Tipo::Senoidal => "Fuente senoidal",
            Tipo::Potenciometro => "Potenciómetro",
            Tipo::Transistor => "Transistor NPN",
            Tipo::OpAmp => "Amp. operacional",
            Tipo::Nodo => "Nodo",
            Tipo::Amperimetro => "Amperímetro",
            Tipo::Voltimetro => "Voltímetro",
            Tipo::Foco => "Foco",
            Tipo::Fusible => "Fusible",
            Tipo::Electrolitico => "Electrolítico",
            Tipo::Pnp => "Transistor PNP",
            Tipo::And => "Compuerta AND",
            Tipo::Nand => "Compuerta NAND",
            Tipo::Or => "Compuerta OR",
            Tipo::Not => "Compuerta NOT",
            Tipo::Rele => "Relé",
            Tipo::Transformador => "Transformador",
            Tipo::Logica => "Entrada lógica",
        }
    }

    fn prefijo(self) -> &'static str {
        match self {
            Tipo::Resistencia => "R",
            Tipo::Capacitor => "C",
            Tipo::Led => "D",
            Tipo::Fuente => "V",
            Tipo::Tierra => "GND",
            Tipo::Diodo => "D",
            Tipo::Inductor => "L",
            Tipo::Interruptor => "SW",
            Tipo::Zener => "D",
            Tipo::Senoidal => "V",
            Tipo::Potenciometro => "RV",
            Tipo::Transistor => "Q",
            Tipo::OpAmp => "U",
            Tipo::Nodo => "J",
            Tipo::Amperimetro => "AM",
            Tipo::Voltimetro => "VM",
            Tipo::Foco => "LP",
            Tipo::Fusible => "F",
            Tipo::Electrolitico => "CE",
            Tipo::Pnp => "Q",
            Tipo::And | Tipo::Nand | Tipo::Or | Tipo::Not => "U",
            Tipo::Rele => "K",
            Tipo::Transformador => "T",
            Tipo::Logica => "IN",
        }
    }

    fn valor(self) -> &'static str {
        match self {
            Tipo::Resistencia => "1k",
            Tipo::Capacitor => "100n",
            Tipo::Led => "LED",
            Tipo::Fuente => "5",
            Tipo::Tierra => "",
            Tipo::Diodo => "DIODO",
            Tipo::Inductor => "10m",
            Tipo::Interruptor => "abierto",
            Tipo::Zener => "5.1",
            Tipo::Senoidal => "5 1k",
            Tipo::Potenciometro => "10k 50",
            Tipo::Transistor => "2N2222",
            Tipo::OpAmp => "12",
            Tipo::Nodo => "",
            Tipo::Amperimetro | Tipo::Voltimetro => "",
            Tipo::Foco => "12 5",
            Tipo::Fusible => "1",
            Tipo::Electrolitico => "100u",
            Tipo::Pnp => "2N3906",
            Tipo::And | Tipo::Nand | Tipo::Or | Tipo::Not => "5",
            Tipo::Rele => "5",
            Tipo::Transformador => "200:100",
            Tipo::Logica => "1",
        }
    }

    pub fn local(self) -> &'static [(i32, i32)] {
        match self {
            Tipo::Tierra | Tipo::Nodo | Tipo::Logica => &[(0, 0)],
            Tipo::Potenciometro => &[(0, 0), (4, 0), (2, -2)],
            Tipo::Transistor | Tipo::Pnp => &[(0, 0), (2, -2), (2, 2)],
            Tipo::OpAmp | Tipo::And | Tipo::Nand | Tipo::Or => &[(0, -1), (0, 1), (4, 0)],
            Tipo::Rele | Tipo::Transformador => &[(0, 0), (0, 3), (4, 0), (4, 3)],
            _ => &[(0, 0), (LARGO, 0)],
        }
    }

    pub fn salidas(self) -> &'static [(i32, i32)] {
        match self {
            Tipo::Tierra => &[(-1, 0)],
            Tipo::Nodo => &[(0, 0)],
            Tipo::Logica => &[(1, 0)],
            Tipo::Potenciometro => &[(-1, 0), (1, 0), (0, -1)],
            Tipo::Transistor | Tipo::Pnp => &[(-1, 0), (0, -1), (0, 1)],
            Tipo::OpAmp | Tipo::And | Tipo::Nand | Tipo::Or => &[(-1, 0), (-1, 0), (1, 0)],
            Tipo::Rele | Tipo::Transformador => &[(-1, 0), (-1, 0), (1, 0), (1, 0)],
            _ => &[(-1, 0), (1, 0)],
        }
    }

    pub fn centro(self) -> (f32, f32) {
        match self {
            Tipo::Tierra => (0.6, 0.0),
            Tipo::Nodo => (0.0, 0.0),
            Tipo::Logica => (-1.4, 0.0),
            Tipo::Potenciometro => (2.0, -0.6),
            Tipo::Transistor | Tipo::Pnp => (1.3, 0.0),
            Tipo::OpAmp | Tipo::And | Tipo::Nand | Tipo::Or => (2.0, 0.0),
            Tipo::Rele | Tipo::Transformador => (2.0, 1.5),
            _ => (LARGO as f32 / 2.0, 0.0),
        }
    }

    pub fn opcion(self) -> &'static str {
        match self {
            Tipo::Led => "rojo",
            Tipo::Diodo => "1N4148",
            Tipo::Resistencia => "¼ W",
            Tipo::Capacitor => "50 V",
            Tipo::Electrolitico => "25 V",
            _ => "",
        }
    }

    pub fn opciones(self) -> &'static [&'static str] {
        match self {
            Tipo::Led => &["rojo", "naranja", "amarillo", "verde", "azul", "blanco"],
            Tipo::Diodo => &["1N4148", "1N4007"],
            Tipo::Resistencia => &["¼ W", "½ W", "1 W", "2 W", "5 W"],
            Tipo::Capacitor => &["16 V", "50 V", "100 V", "250 V"],
            Tipo::Electrolitico => &["16 V", "25 V", "50 V", "63 V"],
            _ => &[],
        }
    }

    pub fn patas(self) -> u8 {
        self.local().len() as u8
    }
}

#[derive(Clone, Debug)]
pub struct Componente {
    pub id: u32,
    pub tipo: Tipo,
    pub nombre: String,
    pub valor: String,
    pub opcion: String,
    pub pos: (i32, i32),
    pub giro: u8,
}

impl Componente {
    pub fn direccion(&self) -> (i32, i32) {
        [(1, 0), (0, 1), (-1, 0), (0, -1)][self.giro as usize % 4]
    }

    pub fn girar(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let (dx, dy) = self.direccion();
        (x * dx - y * dy, x * dy + y * dx)
    }

    pub fn pata(&self, pata: u8) -> (i32, i32) {
        let local = self
            .tipo
            .local()
            .get(pata as usize)
            .copied()
            .unwrap_or((0, 0));
        let (x, y) = self.girar(local);
        (self.pos.0 + x, self.pos.1 + y)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Extremo {
    pub id: u32,
    pub pata: u8,
}

#[derive(Clone, Default, Debug)]
pub struct Circuito {
    pub componentes: Vec<Componente>,
    pub cables: Vec<(Extremo, Extremo)>,
    pub sonda: Option<Extremo>,
    siguiente: u32,
}

pub struct Netlist {
    pub texto: String,
    pub nodos: HashMap<Extremo, String>,
}

impl Componente {
    pub fn aguanta(&self) -> Option<f64> {
        if !matches!(self.tipo, Tipo::Resistencia | Tipo::Capacitor | Tipo::Electrolitico) {
            return None;
        }
        let texto = if self.opcion.is_empty() { self.tipo.opcion() } else { &self.opcion };
        let numero = texto.split_whitespace().next()?;
        match numero {
            "¼" => Some(0.25),
            "½" => Some(0.5),
            otro => otro.parse().ok(),
        }
    }

    fn opcion_que_aguanta(tipo: Tipo, x: f64) -> Option<String> {
        tipo.opciones().iter().find(|o| Componente { tipo, opcion: o.to_string(), ..Componente::vacio() }.aguanta().is_some_and(|a| (a - x).abs() < 1e-9)).map(|o| o.to_string())
    }

    fn vacio() -> Self {
        Componente { id: 0, tipo: Tipo::Nodo, nombre: String::new(), valor: String::new(), opcion: String::new(), pos: (0, 0), giro: 0 }
    }
}

impl Circuito {
    pub fn agregar(&mut self, tipo: Tipo, pos: (i32, i32), giro: u8) -> u32 {
        self.siguiente += 1;
        let id = self.siguiente;
        let n = (1..)
            .find(|n| {
                let nombre = format!("{}{n}", tipo.prefijo());
                !self
                    .componentes
                    .iter()
                    .any(|c| c.nombre.eq_ignore_ascii_case(&nombre))
            })
            .unwrap_or(1);
        self.componentes.push(Componente {
            id,
            tipo,
            nombre: format!("{}{n}", tipo.prefijo()),
            valor: tipo.valor().to_string(),
            opcion: tipo.opcion().to_string(),
            pos,
            giro,
        });
        id
    }

    pub fn juntar(&mut self, otro: &Circuito) {
        let puntos = |c: &Circuito| -> Vec<(i32, i32)> { c.componentes.iter().flat_map(|k| (0..k.tipo.patas()).map(|p| k.pata(p)).chain([k.pos])).collect() };
        let (mios, suyos) = (puntos(self), puntos(otro));
        let dx = match (mios.iter().map(|p| p.0).max(), suyos.iter().map(|p| p.0).min()) {
            (Some(a), Some(b)) => a - b + 6,
            _ => 0,
        };
        let dy = match (mios.iter().map(|p| p.1).min(), suyos.iter().map(|p| p.1).min()) {
            (Some(a), Some(b)) => a - b,
            _ => 0,
        };
        let mut nuevos = HashMap::new();
        for k in &otro.componentes {
            let id = self.agregar(k.tipo, (k.pos.0 + dx, k.pos.1 + dy), k.giro);
            if let Some(c) = self.componentes.iter_mut().find(|c| c.id == id) {
                c.valor = k.valor.clone();
                c.opcion = k.opcion.clone();
            }
            nuevos.insert(k.id, id);
        }
        let mover = |e: Extremo| nuevos.get(&e.id).map(|&id| Extremo { id, pata: e.pata });
        for &(a, b) in &otro.cables {
            if let (Some(a), Some(b)) = (mover(a), mover(b)) {
                self.conectar(a, b);
            }
        }
        if self.sonda.is_none() {
            self.sonda = otro.sonda.and_then(mover);
        }
    }

    pub fn unir_cercanas(&mut self, patas: &[Extremo]) {
        let pos: Vec<(i32, i32)> = patas.iter().map(|e| self.punto(*e).unwrap_or((0, 0))).collect();
        let mut dentro = vec![false; patas.len()];
        if let Some(d) = dentro.first_mut() {
            *d = true;
        }
        for _ in 1..patas.len() {
            let mejor = (0..patas.len())
                .filter(|&i| dentro[i])
                .flat_map(|i| (0..patas.len()).filter(|&j| !dentro[j]).map(move |j| (i, j)))
                .min_by_key(|&(i, j)| (pos[i].0 - pos[j].0).abs() + (pos[i].1 - pos[j].1).abs());
            let Some((i, j)) = mejor else { break };
            dentro[j] = true;
            self.conectar(patas[i], patas[j]);
        }
    }

    pub fn nombre_libre(&self, deseado: &str, menos: u32) -> String {
        let usado = |n: &str| self.componentes.iter().any(|c| c.id != menos && c.nombre.eq_ignore_ascii_case(n));
        if !usado(deseado) {
            return deseado.to_string();
        }
        let raiz = deseado.trim_end_matches(|c: char| c.is_ascii_digit());
        let desde = deseado[raiz.len()..].parse::<u32>().map_or(2, |n| n + 1);
        (desde..).map(|n| format!("{raiz}{n}")).find(|n| !usado(n)).unwrap_or_else(|| deseado.to_string())
    }

    pub fn conectar(&mut self, a: Extremo, b: Extremo) {
        let repetido = self
            .cables
            .iter()
            .any(|&(x, y)| (x, y) == (a, b) || (x, y) == (b, a));
        if a != b && !repetido {
            self.cables.push((a, b));
        }
    }

    pub fn quitar(&mut self, id: u32) {
        self.componentes.retain(|c| c.id != id);
        self.cables.retain(|(a, b)| a.id != id && b.id != id);
        if self.sonda.is_some_and(|s| s.id == id) {
            self.sonda = None;
        }
    }

    pub fn componente(&self, id: u32) -> Option<&Componente> {
        self.componentes.iter().find(|c| c.id == id)
    }

    pub fn salida(&self, e: Extremo) -> (i32, i32) {
        self.componente(e.id)
            .map(|c| {
                let local = c
                    .tipo
                    .salidas()
                    .get(e.pata as usize)
                    .copied()
                    .unwrap_or((0, 0));
                c.girar(local)
            })
            .unwrap_or((0, 0))
    }

    pub fn punto(&self, e: Extremo) -> Option<(i32, i32)> {
        self.componente(e.id).map(|c| c.pata(e.pata))
    }

    fn extremos(&self) -> Vec<Extremo> {
        self.componentes
            .iter()
            .flat_map(|c| (0..c.tipo.patas()).map(|pata| Extremo { id: c.id, pata }))
            .collect()
    }

    fn tierras(&self, grupo: &HashMap<Extremo, usize>) -> Vec<Extremo> {
        let total = grupo.values().max().map_or(0, |m| m + 1);
        let mut isla: Vec<usize> = (0..total).collect();
        fn raiz(isla: &mut [usize], g: usize) -> usize {
            if isla[g] != g {
                isla[g] = raiz(isla, isla[g]);
            }
            isla[g]
        }
        for c in self.componentes.iter() {
            for pata in 1..c.tipo.patas() {
                let a = raiz(&mut isla, grupo[&Extremo { id: c.id, pata: 0 }]);
                let b = raiz(&mut isla, grupo[&Extremo { id: c.id, pata }]);
                isla[a] = b;
            }
        }
        let candidatos = self
            .componentes
            .iter()
            .filter(|c| c.tipo == Tipo::Tierra)
            .chain(
                self.componentes
                    .iter()
                    .filter(|c| matches!(c.tipo, Tipo::Fuente | Tipo::Senoidal)),
            )
            .map(|c| Extremo {
                id: c.id,
                pata: if c.tipo == Tipo::Tierra { 0 } else { 1 },
            });
        let candidatos: Vec<Extremo> = candidatos.collect();
        let es_tierra = |e: &Extremo| self.componente(e.id).is_some_and(|c| c.tipo == Tipo::Tierra);
        let mut respaldo: Vec<usize> = Vec::new();
        let mut elegidas = Vec::new();
        for e in candidatos {
            let r = raiz(&mut isla, grupo[&e]);
            if es_tierra(&e) {
                elegidas.push(e);
            } else if !respaldo.contains(&r) {
                respaldo.push(r);
                elegidas.push(e);
            }
        }
        elegidas
    }

    fn lineas(&self, nodo: impl Fn(Extremo) -> String) -> String {
        self.componentes
            .iter()
            .filter(|c| !matches!(c.tipo, Tipo::Tierra | Tipo::Nodo))
            .map(|c| {
                let a = nodo(Extremo { id: c.id, pata: 0 });
                let b = nodo(Extremo { id: c.id, pata: 1 });
                let w = || nodo(Extremo { id: c.id, pata: 2 });
                let x = || nodo(Extremo { id: c.id, pata: 3 });
                let n = &c.nombre;
                let numero = |k: usize, defecto: f64| {
                    c.valor.split_whitespace().nth(k).and_then(crate::circuito::spice::valor).unwrap_or(defecto)
                };
                let logica = |expr: String| format!("B{n} {} 0 V=5*({expr})", if c.tipo == Tipo::Not { b.clone() } else { w() });
                let alto = |v: &str| format!("u(V({v})-2.5)");
                match c.tipo {
                    Tipo::Led => format!("{n} {a} {b} LED_{}", c.opcion.to_uppercase()),
                    Tipo::Diodo => format!("{n} {a} {b} {}", if c.opcion == "1N4007" { "DIODO_1N4007" } else { "DIODO" }),
                    Tipo::Amperimetro => format!("V{n} {a} {b} 0"),
                    Tipo::Voltimetro => format!("R{n} {a} {b} 1G"),
                    Tipo::Foco => {
                        let (v, pw) = (numero(0, 12.0), numero(1, 5.0).max(1e-3));
                        format!("R{n} {a} {b} {}", (v * v / pw).max(1e-3))
                    }
                    Tipo::Fusible => format!("R{n} {a} {b} {}", if c.valor.contains("fundido") { "1G" } else { "50m" }),
                    Tipo::Electrolitico => format!("{n} {a} {b} {}", c.valor),
                    Tipo::Pnp => format!("{n} {b} {a} {} QPNP", w()),
                    Tipo::And => logica(format!("{}*{}", alto(&a), alto(&b))),
                    Tipo::Nand => logica(format!("1-{}*{}", alto(&a), alto(&b))),
                    Tipo::Or => logica(format!("1-(1-{})*(1-{})", alto(&a), alto(&b))),
                    Tipo::Not => logica(format!("1-{}", alto(&a))),
                    Tipo::Rele => format!(
                        "R{n}B {a} {b} 100\nS{n} {} {} {a} {b} RELE{}",
                        w(),
                        x(),
                        c.valor.trim().replace('.', "_")
                    ),
                    Tipo::Transformador => {
                        let relacion = relacion_transformador(&c.valor);
                        format!(
                            "R{n}P {a} {n}_p 0.5\nL{n}P {n}_p {b} 1\nR{n}S {} {n}_s 0.5\nL{n}S {n}_s {} {}\nK{n} L{n}P L{n}S 0.999",
                            w(),
                            x(),
                            1.0 / (relacion * relacion)
                        )
                    }
                    Tipo::Potenciometro => {
                        let mut partes = c.valor.split_whitespace();
                        let total = partes.next().and_then(crate::circuito::spice::valor).unwrap_or(10e3);
                        let giro = partes
                            .next()
                            .and_then(|p| p.trim_end_matches('%').parse::<f64>().ok())
                            .unwrap_or(50.0)
                            .clamp(0.0, 100.0)
                            / 100.0;
                        let w = w();
                        let corto = |x: f64| {
                            let t = format!("{x:.4}");
                            t.trim_end_matches('0').trim_end_matches('.').to_string()
                        };
                        format!(
                            "{n}A {a} {w} {}\n{n}B {w} {b} {}",
                            corto((total * (1.0 - giro)).max(1e-3)),
                            corto((total * giro).max(1e-3)),
                            n = c.nombre
                        )
                    }
                    Tipo::Transistor => format!("{} {b} {a} {} QNPN", c.nombre, w()),
                    Tipo::Logica => format!("V{} {a} 0 {}", c.nombre, if c.valor.trim() == "0" { 0 } else { 5 }),
                    Tipo::OpAmp => {
                        let riel = crate::circuito::spice::valor(&c.valor).unwrap_or(12.0).abs();
                        format!(
                            "B{} {} 0 V=max(min(100k*(V({b})-V({a})),{riel}),-{riel})",
                            c.nombre,
                            w()
                        )
                    }
                    Tipo::Fuente => format!("{} {a} {b} {} AC 1", c.nombre, c.valor),
                    Tipo::Zener => format!("{} {a} {b} DZ{}", c.nombre, c.valor.replace('.', "_")),
                    Tipo::Senoidal => {
                        let mut partes = c.valor.split_whitespace();
                        let amplitud = partes.next().unwrap_or("5");
                        let frecuencia = partes.next().unwrap_or("1k");
                        format!("{} {a} {b} SIN(0 {amplitud} {frecuencia}) AC 1", c.nombre)
                    }
                    Tipo::Interruptor => format!(
                        "R{} {a} {b} {}",
                        c.nombre,
                        if c.valor == "cerrado" { "1m" } else { "1G" }
                    ),
                    _ => format!("{} {a} {b} {}", c.nombre, c.valor),
                }
            })
            .chain(self.componentes.iter().filter_map(|c| {
                let numeros: Vec<f64> = c.valor.split_whitespace().filter_map(crate::circuito::spice::valor).collect();
                match c.tipo {
                    Tipo::Foco => Some(format!("* aguanta R{} {}", c.nombre, 2.0 * numeros.get(1).copied().unwrap_or(5.0))),
                    Tipo::Fusible if !c.valor.contains("fundido") => Some(format!("* aguanta R{} {}", c.nombre, numeros.first().copied().unwrap_or(1.0))),
                    _ => {
                        let aguanta = c.aguanta()?;
                        (c.opcion != c.tipo.opcion() && !c.opcion.is_empty()).then(|| format!("* aguanta {} {}", c.nombre, aguanta))
                    }
                }
            }))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn grupos(&self) -> HashMap<Extremo, usize> {
        let extremos = self.extremos();
        let mut padre: HashMap<Extremo, Extremo> = extremos.iter().map(|&e| (e, e)).collect();
        fn raiz(padre: &mut HashMap<Extremo, Extremo>, e: Extremo) -> Extremo {
            let p = padre[&e];
            if p == e {
                return e;
            }
            let r = raiz(padre, p);
            padre.insert(e, r);
            r
        }
        for &(a, b) in &self.cables {
            if padre.contains_key(&a) && padre.contains_key(&b) {
                let (ra, rb) = (raiz(&mut padre, a), raiz(&mut padre, b));
                padre.insert(ra, rb);
            }
        }
        let mut raices: HashMap<Extremo, usize> = HashMap::new();
        let mut grupo = HashMap::new();
        for &e in &extremos {
            let r = raiz(&mut padre, e);
            let n = raices.len();
            grupo.insert(e, *raices.entry(r).or_insert(n));
        }
        grupo
    }

    pub fn netlist(&self) -> Netlist {
        let extremos = self.extremos();
        let grupo = self.grupos();
        let tierras: Vec<usize> = self.tierras(&grupo).iter().map(|e| grupo[e]).collect();
        let mut nombres: HashMap<usize, String> = HashMap::new();
        let mut contador = 0;
        for e in &extremos {
            let g = grupo[e];
            nombres.entry(g).or_insert_with(|| {
                if tierras.contains(&g) {
                    "0".to_string()
                } else {
                    contador += 1;
                    format!("n{contador}")
                }
            });
        }
        let nodos: HashMap<Extremo, String> = extremos
            .iter()
            .map(|&e| (e, nombres[&grupo[&e]].clone()))
            .collect();
        let texto = self.lineas(|e| nodos.get(&e).cloned().unwrap_or_else(|| "0".into()));
        Netlist { texto, nodos }
    }

    pub fn a_json(&self) -> serde_json::Value {
        let e = |x: &Extremo| serde_json::json!([x.id, x.pata]);
        serde_json::json!({
            "componentes": self.componentes.iter().map(|c| serde_json::json!({
                "id": c.id,
                "tipo": c.tipo.nombre(),
                "nombre": c.nombre,
                "valor": c.valor,
                "opcion": c.opcion,
                "pos": [c.pos.0, c.pos.1],
                "giro": c.giro,
            })).collect::<Vec<_>>(),
            "cables": self.cables.iter().map(|(a, b)| serde_json::json!([e(a), e(b)])).collect::<Vec<_>>(),
            "sonda": self.sonda.as_ref().map(e),
        })
    }

    pub fn de_archivo(v: &serde_json::Value) -> Result<Self, String> {
        match v["hojas"].as_array() {
            Some(hojas) => {
                let k = v["actual"].as_u64().unwrap_or(0) as usize;
                Self::de_json(&hojas.get(k).or(hojas.first()).ok_or("el cuaderno no tiene hojas")?["circuito"])
            }
            None => Self::de_json(v),
        }
    }

    pub fn de_json(v: &serde_json::Value) -> Result<Self, String> {
        let tipos: Vec<Tipo> = CATEGORIAS.iter().flat_map(|(_, t)| t.iter().copied()).chain([Tipo::Nodo]).collect();
        let extremo = |x: &serde_json::Value| -> Option<Extremo> {
            Some(Extremo { id: x.get(0)?.as_u64()? as u32, pata: x.get(1)?.as_u64()? as u8 })
        };
        let mut c = Circuito::default();
        for k in v["componentes"].as_array().ok_or("el archivo no tiene componentes")? {
            let nombre_tipo = k["tipo"].as_str().unwrap_or_default();
            let tipo = *tipos.iter().find(|t| t.nombre() == nombre_tipo).ok_or(format!("no conozco el componente «{nombre_tipo}»"))?;
            let id = k["id"].as_u64().ok_or("componente sin id")? as u32;
            c.componentes.push(Componente {
                id,
                tipo,
                nombre: k["nombre"].as_str().unwrap_or_default().to_string(),
                valor: k["valor"].as_str().unwrap_or_default().to_string(),
                opcion: k["opcion"].as_str().unwrap_or(tipo.opcion()).to_string(),
                pos: (k["pos"][0].as_i64().unwrap_or(0) as i32, k["pos"][1].as_i64().unwrap_or(0) as i32),
                giro: k["giro"].as_u64().unwrap_or(0) as u8 % 4,
            });
            c.siguiente = c.siguiente.max(id);
        }
        for par in v["cables"].as_array().into_iter().flatten() {
            if let (Some(a), Some(b)) = (extremo(&par[0]), extremo(&par[1]))
                && c.componente(a.id).is_some()
                && c.componente(b.id).is_some()
            {
                c.cables.push((a, b));
            }
        }
        c.sonda = extremo(&v["sonda"]).filter(|e| c.componente(e.id).is_some());
        Ok(c)
    }

    pub fn pieza(linea: &str) -> Result<Pieza, String> {
        let linea = linea.split(';').next().unwrap_or_default().trim();
        let p: Vec<&str> = linea.split_whitespace().collect();
        let Some(&nombre) = p.first() else { return Err("línea vacía".into()) };
        let grande = nombre.to_ascii_uppercase();
        let empieza = |x: &str| grande.starts_with(x) && grande[x.len()..].chars().next().is_none_or(|c| !c.is_ascii_alphabetic() || x.len() > 1);
        let modelo = p.get(3).map(|m| m.to_ascii_uppercase()).unwrap_or_default();
        let con_numero = |x: &str| grande.starts_with(x) && grande[x.len()..].starts_with(|c: char| c.is_ascii_digit());
        let senoidal = linea.to_ascii_uppercase().contains("SIN(");
        let tipo = if senoidal && grande.starts_with('V') {
            Tipo::Senoidal
        } else if empieza("IN") || con_numero("VIN") {
            Tipo::Logica
        } else if empieza("RSW") || empieza("SW") {
            Tipo::Interruptor
        } else if empieza("AM") {
            Tipo::Amperimetro
        } else if con_numero("VM") {
            Tipo::Voltimetro
        } else if empieza("LP") {
            Tipo::Foco
        } else if empieza("CE") {
            Tipo::Electrolitico
        } else if con_numero("RV") {
            Tipo::Potenciometro
        } else if empieza("NAND") {
            Tipo::Nand
        } else if empieza("AND") {
            Tipo::And
        } else if empieza("NOT") {
            Tipo::Not
        } else if empieza("OR") {
            Tipo::Or
        } else {
            match grande.chars().next() {
                Some('F') => Tipo::Fusible,
                Some('K') => Tipo::Rele,
                Some('T') => Tipo::Transformador,
                Some('U') => Tipo::OpAmp,
                Some('Q') if p.iter().skip(4).chain(p.get(4)).any(|m| m.eq_ignore_ascii_case("QPNP") || m.eq_ignore_ascii_case("2N3906") || m.eq_ignore_ascii_case("PNP")) => Tipo::Pnp,
                Some('Q') => Tipo::Transistor,
                Some('R') => Tipo::Resistencia,
                Some('C') => Tipo::Capacitor,
                Some('L') => Tipo::Inductor,
                Some('V') if linea.to_ascii_uppercase().contains("SIN(") => Tipo::Senoidal,
                Some('V') => Tipo::Fuente,
                Some('D') if modelo.starts_with("DZ") => Tipo::Zener,
                Some('D') if modelo.starts_with("LED") => Tipo::Led,
                Some('D') => Tipo::Diodo,
                _ => return Err(format!("no sé qué pieza es «{nombre}». Mira los prefijos en la ayuda del netlist")),
            }
        };
        let patas = tipo.patas() as usize;
        if p.len() < 1 + patas {
            return Err(format!("a «{linea}» le faltan nodos. {} lleva {patas}: {}", tipo.nombre(), Self::patas_de(tipo).join(", ")));
        }
        let mut nodos: Vec<String> = p[1..=patas].iter().map(|n| n.to_string()).collect();
        if matches!(tipo, Tipo::Transistor | Tipo::Pnp) {
            nodos = vec![p[2].to_string(), p[1].to_string(), p[3].to_string()];
        }
        let resto = p[1 + patas..].join(" ");
        let (valor, opcion) = match tipo {
            Tipo::Senoidal => {
                let dentro = &linea[linea.to_ascii_uppercase().find("SIN(").unwrap_or(0) + 4..];
                let datos: Vec<&str> = dentro.trim_end_matches(')').split(|ch: char| ch.is_whitespace() || ch == ')').filter(|x| !x.is_empty()).collect();
                (format!("{} {}", datos.get(1).unwrap_or(&"5"), datos.get(2).unwrap_or(&"1k")), None)
            }
            Tipo::Fuente => (p.iter().skip(3).find(|x| crate::circuito::spice::valor(x).is_some()).unwrap_or(&"5").to_string(), None),
            Tipo::Zener => (modelo.trim_start_matches("DZ").replace('_', "."), None),
            Tipo::Led => (String::new(), modelo.strip_prefix("LED_").map(str::to_lowercase)),
            Tipo::Diodo => (String::new(), Some(if modelo.contains("4007") { "1N4007" } else { "1N4148" }.to_string())),
            Tipo::Logica => (if matches!(resto.split_whitespace().last().unwrap_or("1"), "0" | "0V" | "bajo") { "0" } else { "1" }.to_string(), None),
            Tipo::Interruptor => {
                let cerrado = matches!(resto.to_lowercase().as_str(), "cerrado" | "on" | "1")
                    || crate::circuito::spice::valor(&resto).is_some_and(|ohm| ohm < 1.0);
                (if cerrado { "cerrado" } else { "abierto" }.to_string(), None)
            }
            Tipo::Transistor | Tipo::Pnp => (tipo.valor().to_string(), None),
            Tipo::Amperimetro | Tipo::Voltimetro => (String::new(), None),
            _ if resto.is_empty() => (tipo.valor().to_string(), None),
            _ => (resto, None),
        };
        let nombre = match tipo {
            Tipo::Interruptor => nombre.trim_start_matches(['R', 'r']).to_string(),
            Tipo::Logica => nombre.trim_start_matches(['V', 'v']).to_string(),
            _ => nombre.to_string(),
        };
        Ok(Pieza { nombre, tipo, valor, opcion, nodos })
    }

    pub fn autocompletar(&self, linea: &str, texto: &str) -> (usize, Vec<Sugerencia>) {
        const TIPOS: [(&str, Tipo, &str); 21] = [
            ("R", Tipo::Resistencia, "resistencia"),
            ("RV", Tipo::Potenciometro, "potenciómetro"),
            ("C", Tipo::Capacitor, "capacitor"),
            ("CE", Tipo::Electrolitico, "electrolítico"),
            ("L", Tipo::Inductor, "inductor"),
            ("V", Tipo::Fuente, "fuente o senoidal"),
            ("D", Tipo::Led, "LED, diodo o zener"),
            ("SW", Tipo::Interruptor, "interruptor"),
            ("F", Tipo::Fusible, "fusible"),
            ("LP", Tipo::Foco, "foco"),
            ("AM", Tipo::Amperimetro, "amperímetro"),
            ("VM", Tipo::Voltimetro, "voltímetro"),
            ("Q", Tipo::Transistor, "transistor"),
            ("U", Tipo::OpAmp, "amp. operacional"),
            ("AND", Tipo::And, "compuerta AND"),
            ("NAND", Tipo::Nand, "compuerta NAND"),
            ("OR", Tipo::Or, "compuerta OR"),
            ("NOT", Tipo::Not, "compuerta NOT"),
            ("IN", Tipo::Logica, "entrada lógica, 0 o 1"),
            ("K", Tipo::Rele, "relé"),
            ("T", Tipo::Transformador, "transformador"),
        ];
        let fichas: Vec<&str> = linea.split_whitespace().collect();
        let empezando = linea.is_empty() || linea.ends_with(char::is_whitespace);
        let parcial = if empezando { "" } else { fichas.last().copied().unwrap_or("") };
        let indice = if empezando { fichas.len() } else { fichas.len().saturating_sub(1) };
        let mas = |insertar: String, etiqueta: String| Sugerencia { insertar, etiqueta };
        let usados: Vec<String> = texto
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .map(|n| n.to_uppercase())
            .chain(self.componentes.iter().map(|c| c.nombre.to_uppercase()))
            .collect();
        if indice == 0 {
            let letras: String = parcial.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_uppercase();
            if letras.is_empty() && !parcial.is_empty() {
                return (0, Vec::new());
            }
            let lista: Vec<Sugerencia> = TIPOS
                .iter()
                .filter(|(p, _, _)| p.starts_with(&letras))
                .map(|(p, tipo, nombre)| {
                    let n = (1..).find(|k| !usados.contains(&format!("{p}{k}"))).unwrap_or(1);
                    let patas = Self::patas_de(*tipo).join(" ");
                    mas(format!("{p}{n} "), format!("{p}{n}  {nombre}: {patas}"))
                })
                .collect();
            return (parcial.len(), lista);
        }
        let Ok(pieza) = Self::pieza(&format!("{} _ _ _ _ _ _", fichas[0])) else { return (0, Vec::new()) };
        let patas = pieza.tipo.patas() as usize;
        let nombres_patas = Self::patas_de(pieza.tipo);
        if indice <= patas {
            let mut nodos: Vec<String> = self.netlist().nodos.into_values().collect();
            for l in texto.lines() {
                nodos.extend(l.split_whitespace().skip(1).take(4).filter(|t| t.starts_with('n') || *t == "0").map(String::from));
            }
            nodos.push("0".into());
            nodos.sort_by(|a, b| (a.len(), a).cmp(&(b.len(), b)));
            nodos.dedup();
            let pata = nombres_patas.get(indice - 1).copied().unwrap_or("");
            let ya: Vec<&str> = fichas[1..indice].to_vec();
            let lista = nodos
                .into_iter()
                .filter(|n| n.starts_with(parcial) && n.as_str() != parcial && !ya.contains(&n.as_str()))
                .map(|n| {
                    let etiqueta = if n == "0" { format!("0  tierra  ({pata})") } else { format!("{n}  ({pata})") };
                    mas(format!("{n} "), etiqueta)
                })
                .collect();
            return (parcial.len(), lista);
        }
        if indice == patas + 1 {
            let opciones: Vec<(&str, &str)> = match pieza.tipo {
                Tipo::Led | Tipo::Diodo | Tipo::Zener => vec![("LED_ROJO", "LED rojo"), ("LED_VERDE", "LED verde"), ("LED_AZUL", "LED azul"), ("DIODO", "diodo 1N4148"), ("DIODO_1N4007", "diodo 1N4007"), ("DZ5_1", "zener de 5.1 V")],
                Tipo::Transistor | Tipo::Pnp => vec![("QNPN", "NPN"), ("QPNP", "PNP")],
                Tipo::Interruptor => vec![("cerrado", "cerrado"), ("abierto", "abierto")],
                Tipo::Fuente => vec![("5", "fuente de 5 V"), ("SIN(0 5 1k)", "senoidal de 5 V a 1 kHz")],
                Tipo::Amperimetro | Tipo::Voltimetro => vec![],
                otro => vec![(otro.valor(), "valor de fábrica")],
            };
            let lista = opciones
                .into_iter()
                .filter(|(v, _)| v.to_lowercase().starts_with(&parcial.to_lowercase()) && *v != parcial)
                .map(|(v, e)| mas(v.to_string(), format!("{v}  {e}")))
                .collect();
            return (parcial.len(), lista);
        }
        (0, Vec::new())
    }

    pub fn spice_de_pieza(linea: &str) -> Result<String, String> {
        let pieza = Self::pieza(linea)?;
        let mut c = Circuito::default();
        let id = c.agregar(pieza.tipo, (0, 0), 0);
        if let Some(x) = c.componentes.iter_mut().find(|x| x.id == id) {
            x.nombre = pieza.nombre.clone();
            x.valor = pieza.valor.clone();
            if let Some(o) = pieza.opcion.clone().filter(|o| pieza.tipo.opciones().contains(&o.as_str())) {
                x.opcion = o;
            }
        }
        Ok(c.lineas(|e| pieza.nodos.get(e.pata as usize).cloned().unwrap_or_else(|| "0".into())))
    }

    pub fn patas_de(tipo: Tipo) -> &'static [&'static str] {
        match tipo {
            Tipo::Transistor | Tipo::Pnp => &["colector", "base", "emisor"],
            Tipo::OpAmp => &["entrada −", "entrada +", "salida"],
            Tipo::And | Tipo::Nand | Tipo::Or => &["entrada A", "entrada B", "salida"],
            Tipo::Not => &["entrada", "salida"],
            Tipo::Logica => &["salida"],
            Tipo::Rele => &["bobina +", "bobina −", "contacto", "contacto"],
            Tipo::Transformador => &["primario", "primario", "secundario", "secundario"],
            Tipo::Potenciometro => &["extremo", "extremo", "cursor"],
            Tipo::Led | Tipo::Diodo | Tipo::Zener => &["ánodo", "cátodo"],
            Tipo::Fuente | Tipo::Senoidal | Tipo::Electrolitico => &["+", "−"],
            _ => &["a", "b"],
        }
    }

    fn agregar_desde_linea(&mut self, linea: &str) -> bool {
        let Ok(pieza) = Self::pieza(linea) else { return false };
        let nodos = self.netlist().nodos;
        let pata_en = |nodo: &str| {
            let mut v: Vec<Extremo> = nodos.iter().filter(|(_, n)| n.as_str() == nodo).map(|(e, _)| *e).collect();
            v.sort_by_key(|e| (e.id, e.pata));
            v
        };
        let en: Vec<Vec<Extremo>> = pieza.nodos.iter().map(|n| pata_en(n)).collect();
        if en.iter().any(|v| v.is_empty()) {
            return false;
        }
        let real = |e: &Extremo| self.componente(e.id).is_some_and(|c| !matches!(c.tipo, Tipo::Nodo | Tipo::Tierra));
        let cuantos = |id: u32| en.iter().filter(|v| v.iter().any(|e| e.id == id)).count();
        let ancla = en.iter().flatten().filter(|e| real(e)).max_by_key(|e| cuantos(e.id)).or(en[0].first()).copied();
        let Some(vecino) = ancla.and_then(|a| self.componente(a.id).cloned()) else { return false };
        let elegidas: Vec<Extremo> = en.iter().map(|v| *v.iter().find(|e| e.id == vecino.id).unwrap_or(&v[0])).collect();
        let (dx, dy) = vecino.direccion();
        let base = vecino.pos;
        let caja = |c: &Componente| {
            let puntos: Vec<(i32, i32)> = (0..c.tipo.patas()).map(|k| c.pata(k)).chain([c.pos]).collect();
            let (x0, x1) = (puntos.iter().map(|p| p.0).min().unwrap_or(0), puntos.iter().map(|p| p.0).max().unwrap_or(0));
            let (y0, y1) = (puntos.iter().map(|p| p.1).min().unwrap_or(0), puntos.iter().map(|p| p.1).max().unwrap_or(0));
            (x0 - 2, y0 - 2, x1 + 2, y1 + 2)
        };
        let ocupadas: Vec<(i32, i32, i32, i32)> = self.componentes.iter().filter(|c| c.tipo != Tipo::Nodo).map(caja).collect();
        let tramos: Vec<((i32, i32), (i32, i32))> = self
            .cables
            .iter()
            .filter_map(|&(a, b)| Some((self.punto(a)?, self.punto(b)?)))
            .flat_map(|(a, b)| [(a, (b.0, a.1)), ((b.0, a.1), b), (a, (a.0, b.1)), ((a.0, b.1), b)])
            .collect();
        let libre = |pos: (i32, i32), giro: u8| {
            let (a0, b0, a1, b1) = caja(&Componente { tipo: pieza.tipo, pos, giro, ..Componente::vacio() });
            let cruza = |&((x1, y1), (x2, y2)): &((i32, i32), (i32, i32))| {
                x1.max(x2) > a0 && x1.min(x2) < a1 && y1.max(y2) > b0 && y1.min(y2) < b1
            };
            ocupadas.iter().all(|&(x0, y0, x1, y1)| a1 < x0 || x1 < a0 || b1 < y0 || y1 < b0) && !tramos.iter().any(cruza)
        };
        let reales: Vec<(i32, i32)> = self.componentes.iter().filter(|c| c.tipo != Tipo::Nodo).map(|c| c.pos).collect();
        let n = reales.len().max(1) as i32;
        let centro = (reales.iter().map(|p| p.0).sum::<i32>() / n, reales.iter().map(|p| p.1).sum::<i32>() / n);
        let afuera = |(x, y): (i32, i32)| (x - base.0) * (base.0 - centro.0) + (y - base.1) * (base.1 - centro.1) >= 0;
        let lugares: Vec<(i32, i32)> = (1..=10)
            .flat_map(|k| [3 * k, -3 * k])
            .flat_map(|k| [0, 2, -2, 4, -4].map(move |j| (k, j)))
            .map(|(k, j)| (base.0 - dy * k + dx * j, base.1 + dx * k + dy * j))
            .collect();
        let largo_de_cables = |pos: (i32, i32), giro: u8| {
            let prueba = Componente { tipo: pieza.tipo, pos, giro, ..Componente::vacio() };
            en.iter()
                .enumerate()
                .filter(|(k, _)| pieza.nodos[*k] != "0")
                .map(|(k, lista)| {
                    let (mx, my) = prueba.pata(k as u8);
                    let (sx, sy) = prueba.girar(pieza.tipo.salidas().get(k).copied().unwrap_or((0, 0)));
                    lista
                        .iter()
                        .filter_map(|e| self.punto(*e))
                        .map(|(x, y)| (x - mx).abs() + (y - my).abs() + if sx * (x - mx) + sy * (y - my) < 0 { 6 } else { 0 })
                        .min()
                        .unwrap_or(0)
                })
                .sum::<i32>()
        };
        let giros: Vec<u8> = if pieza.tipo.patas() > 2 { (0..4).map(|g| (vecino.giro + g) % 4).collect() } else { vec![vecino.giro] };
        let mut opciones: Vec<((i32, i32), u8)> = lugares.iter().flat_map(|&l| giros.iter().map(move |&g| (l, g))).collect();
        opciones.sort_by_key(|&((x, y), g)| largo_de_cables((x, y), g) + (x - base.0).abs() + (y - base.1).abs() + if afuera((x, y)) { 0 } else { 7 });
        let (pos, giro) = opciones.into_iter().find(|&(q, g)| libre(q, g)).unwrap_or(((base.0 - dy * 33, base.1 + dx * 33), vecino.giro));
        let id = self.agregar(pieza.tipo, pos, giro);
        let libre = self.nombre_libre(&pieza.nombre, id);
        if let Some(nuevo) = self.componentes.iter_mut().find(|x| x.id == id) {
            nuevo.nombre = libre;
            nuevo.valor = pieza.valor;
            if let Some(o) = pieza.opcion.filter(|o| pieza.tipo.opciones().contains(&o.as_str())) {
                nuevo.opcion = o;
            }
        }
        let a_tierra: Vec<bool> = pieza.nodos.iter().map(|n| n == "0").collect();
        for (k, (lista, elegida)) in en.iter().zip(elegidas).enumerate() {
            let mia = Extremo { id, pata: k as u8 };
            let (mx, my) = self.punto(mia).unwrap_or((0, 0));
            if a_tierra[k] {
                let t = self.agregar(Tipo::Tierra, (mx, my + 2), 1);
                self.conectar(mia, Extremo { id: t, pata: 0 });
                continue;
            }
            let cerca = lista
                .iter()
                .copied()
                .filter(|e| e.id != id)
                .min_by_key(|e| self.punto(*e).map_or(i32::MAX, |(x, y)| (x - mx).abs() + (y - my).abs()))
                .unwrap_or(elegida);
            self.conectar(mia, cerca);
        }
        true
    }

    fn columnas_de(piezas: &[(u32, Pieza)]) -> Vec<i32> {
        let papeles = |p: &Pieza| -> (Vec<String>, Option<String>) {
            let n = &p.nodos;
            if matches!(p.tipo, Tipo::Transistor | Tipo::Pnp) && n.len() == 3 {
                return (vec![n[0].clone()], Some(n[1].clone()));
            }
            if matches!(p.tipo, Tipo::Rele | Tipo::Transformador) && n.len() == 4 {
                return (n[..2].to_vec(), Some(n[2].clone()));
            }
            match n.len() {
                1 => (Vec::new(), Some(n[0].clone())),
                2 if n.contains(&"0".to_string()) => {
                    let otro = if n[0] == "0" { n[1].clone() } else { n[0].clone() };
                    if matches!(p.tipo, Tipo::Fuente | Tipo::Senoidal) { (Vec::new(), Some(otro)) } else { (vec![otro], None) }
                }
                2 => (vec![n[0].clone()], Some(n[1].clone())),
                _ => (n[..n.len() - 1].to_vec(), n.last().cloned()),
            }
        };
        let mut nivel: HashMap<String, i32> = HashMap::new();
        let mut columna = vec![0; piezas.len()];
        for _ in 0..=piezas.len() {
            for (i, (_, p)) in piezas.iter().enumerate() {
                let (entradas, salida) = papeles(p);
                let col = entradas.iter().map(|e| nivel.get(e).copied().unwrap_or(0) + 1).max().unwrap_or(0);
                columna[i] = col;
                if let Some(s) = salida.filter(|s| s != "0") {
                    let v = nivel.entry(s).or_insert(col);
                    *v = (*v).max(col);
                }
            }
        }
        columna
    }

    fn en_fila(c: &mut Circuito, piezas: &[(u32, Pieza)], nodos: &[(String, Extremo)]) {
        let columna = Self::columnas_de(piezas);
        let mut orden: Vec<usize> = (0..piezas.len()).collect();
        orden.sort_by_key(|&i| (columna[i], i));
        let mut abajo_de: HashMap<String, usize> = HashMap::new();
        let mut x = 0;
        for &i in &orden {
            let (id, p) = &piezas[i];
            let (pos, giro, ancho) = if p.nodos.len() == 2 {
                let (a, b) = (&p.nodos[0], &p.nodos[1]);
                let arriba_a = if b == "0" {
                    true
                } else if a == "0" {
                    false
                } else {
                    abajo_de.get(b).copied().unwrap_or(0) >= abajo_de.get(a).copied().unwrap_or(0)
                };
                let de_abajo = if arriba_a { b } else { a };
                if de_abajo != "0" {
                    *abajo_de.entry(de_abajo.clone()).or_insert(0) += 1;
                }
                if arriba_a { ((x, 0), 1, 1) } else { ((x, LARGO), 3, 1) }
            } else {
                let ancho = c.componentes.iter().find(|k| k.id == *id).map_or(4, |k| k.tipo.local().iter().map(|l| l.0).max().unwrap_or(4));
                ((x, 1), 0, ancho + 1)
            };
            if let Some(comp) = c.componentes.iter_mut().find(|k| k.id == *id) {
                comp.pos = pos;
                comp.giro = giro;
            }
            x += ancho + 4;
        }
        let ancho_total = x;
        let mut arriba: Vec<(String, Vec<Extremo>)> = Vec::new();
        let mut debajo: Vec<(String, Vec<Extremo>)> = Vec::new();
        for &(ref n, e) in nodos {
            let Some(comp) = c.componente(e.id).cloned() else { continue };
            let (px, py) = comp.pata(e.pata);
            let centro = comp.pos.1 as f32 + local_a_y(&comp);
            let sube = (py as f32) <= centro + 0.01;
            if n == "0" {
                let t = if sube { c.agregar(Tipo::Tierra, (px, py - 2), 3) } else { c.agregar(Tipo::Tierra, (px, py + 2), 1) };
                c.conectar(e, Extremo { id: t, pata: 0 });
                continue;
            }
            let lista = if sube { &mut arriba } else { &mut debajo };
            match lista.iter_mut().find(|(m, _)| m == n) {
                Some((_, v)) => v.push(e),
                None => lista.push((n.clone(), vec![e])),
            }
        }
        let mut sup: HashMap<String, Vec<Extremo>> = HashMap::new();
        let mut inf: HashMap<String, Vec<Extremo>> = HashMap::new();
        for (k, (n, patas)) in arriba.iter().enumerate() {
            sup.insert(n.clone(), Self::pista(c, patas, -3 - 2 * k as i32));
        }
        for (k, (n, patas)) in debajo.iter().enumerate() {
            inf.insert(n.clone(), Self::pista(c, patas, LARGO + 5 + 2 * k as i32));
        }
        let mut ambos: Vec<&String> = sup.keys().filter(|n| inf.contains_key(*n)).collect();
        ambos.sort();
        for (k, n) in ambos.into_iter().enumerate() {
            let (Some(&s_), Some(&i_)) = (sup[n].last(), inf[n].last()) else { continue };
            let xr = ancho_total + 2 * k as i32;
            let (ys, yi) = (c.punto(s_).map_or(0, |p| p.1), c.punto(i_).map_or(0, |p| p.1));
            let a = Extremo { id: c.agregar(Tipo::Nodo, (xr, ys), 0), pata: 0 };
            let b = Extremo { id: c.agregar(Tipo::Nodo, (xr, yi), 0), pata: 0 };
            c.conectar(s_, a);
            c.conectar(a, b);
            c.conectar(b, i_);
        }
    }

    pub fn uniones_falsas(&self) -> bool {
        let red = self.netlist().nodos;
        let mut patas: HashMap<(i32, i32), &String> = HashMap::new();
        for (e, n) in &red {
            if let Some(p) = self.punto(*e) {
                patas.insert(p, n);
            }
        }
        let mut usados: HashMap<(i32, i32), &String> = HashMap::new();
        for &(a, b) in &self.cables {
            let (Some(pa), Some(pb), Some(n)) = (self.punto(a), self.punto(b), red.get(&a)) else { continue };
            let esquina = (pb.0, pa.1);
            let mut puntos = Vec::new();
            for (de, a_) in [(pa, esquina), (esquina, pb)] {
                let pasos = (a_.0 - de.0).abs().max((a_.1 - de.1).abs());
                for k in 0..=pasos {
                    puntos.push((de.0 + (a_.0 - de.0).signum() * k, de.1 + (a_.1 - de.1).signum() * k));
                }
            }
            let mut previo_ajeno = false;
            for q in puntos {
                if patas.get(&q).is_some_and(|m| *m != n) {
                    return true;
                }
                let ajeno = usados.get(&q).is_some_and(|m| *m != n);
                if ajeno && previo_ajeno {
                    return true;
                }
                previo_ajeno = ajeno;
                usados.entry(q).or_insert(n);
            }
        }
        false
    }

    fn pista(c: &mut Circuito, patas: &[Extremo], y: i32) -> Vec<Extremo> {
        let mut puntos: Vec<Extremo> = patas
            .iter()
            .map(|&e| {
                let (px, _) = c.punto(e).unwrap_or((0, 0));
                let id = c.agregar(Tipo::Nodo, (px, y), 0);
                let punto = Extremo { id, pata: 0 };
                c.conectar(e, punto);
                punto
            })
            .collect();
        puntos.sort_by_key(|e| c.punto(*e).map_or(0, |p| p.0));
        puntos.windows(2).for_each(|par| c.conectar(par[0], par[1]));
        puntos
    }

    fn por_columnas(c: &mut Circuito, piezas: &[(u32, Pieza)], nodos: &[(String, Extremo)]) {
        const ALTO: i32 = 6;
        let columna = Self::columnas_de(piezas);
        let vertical = |p: &Pieza| p.nodos.len() == 2 && p.tipo != Tipo::Not && p.nodos.contains(&"0".to_string());
        let maximo = columna.iter().copied().max().unwrap_or(0);
        let mut inicio = 0;
        for col in 0..=maximo {
            let mut fila = 0;
            let mut lado = 0;
            let mut ancho = 0;
            let horizontales = piezas.iter().enumerate().any(|(i, (_, p))| columna[i] == col && !vertical(p));
            for (_, (id, p)) in piezas.iter().enumerate().filter(|(i, _)| columna[*i] == col) {
                let (pos, giro) = if vertical(p) {
                    let x = inicio + if horizontales { 7 } else { 0 } + lado * 4;
                    lado += 1;
                    ancho = ancho.max(x - inicio + 1);
                    if p.nodos[1] == "0" { ((x, 0), 1) } else { ((x, LARGO), 3) }
                } else {
                    let y = fila * ALTO;
                    fila += 1;
                    ancho = ancho.max(5);
                    match p.nodos.len() {
                        1 => ((inicio + 2, y), 0),
                        2 => ((inicio, y), 0),
                        _ => ((inicio, y + 1), 0),
                    }
                };
                if let Some(comp) = c.componentes.iter_mut().find(|k| k.id == *id) {
                    comp.pos = pos;
                    comp.giro = giro;
                }
            }
            inicio += ancho + 4;
        }
        let mut nombres: Vec<&String> = nodos.iter().map(|(n, _)| n).collect();
        nombres.sort();
        nombres.dedup();
        for n in nombres {
            let mut patas: Vec<(Extremo, (i32, i32))> = nodos
                .iter()
                .filter(|(x, _)| x == n)
                .map(|&(_, e)| (e, c.componente(e.id).map(|k| k.pata(e.pata)).unwrap_or((0, 0))))
                .collect();
            if n == "0" {
                for (e, (x, y)) in patas {
                    let t = c.agregar(Tipo::Tierra, (x, y + 2), 1);
                    c.conectar(e, Extremo { id: t, pata: 0 });
                }
                continue;
            }
            patas.sort_by_key(|&(_, (x, y))| (x, y));
            let lista: Vec<Extremo> = patas.iter().map(|p| p.0).collect();
            c.unir_cercanas(&lista);
        }
    }

    pub fn de_netlist(texto: &str) -> Result<Self, String> {
        let lista = texto
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('*') && !l.starts_with('.'))
            .map(Self::pieza)
            .collect::<Result<Vec<Pieza>, String>>()?;
        Self::armar(lista)
    }

    pub fn acomodado(&self) -> Option<Circuito> {
        let red = self.netlist().nodos;
        let reales: Vec<&Componente> = self.componentes.iter().filter(|c| !matches!(c.tipo, Tipo::Nodo | Tipo::Tierra)).collect();
        let lista: Vec<Pieza> = reales
            .iter()
            .map(|c| Pieza {
                nombre: c.nombre.clone(),
                tipo: c.tipo,
                valor: c.valor.clone(),
                opcion: Some(c.opcion.clone()),
                nodos: (0..c.tipo.patas()).map(|pata| red.get(&Extremo { id: c.id, pata }).cloned().unwrap_or_else(|| "0".into())).collect(),
            })
            .collect();
        let mut nuevo = Self::armar(lista).ok()?;
        let mut libre = self.componentes.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        let mut cambio: HashMap<u32, u32> = HashMap::new();
        for k in &nuevo.componentes {
            let viejo = reales.iter().find(|r| r.nombre == k.nombre && r.tipo == k.tipo && !matches!(k.tipo, Tipo::Nodo | Tipo::Tierra)).map(|r| r.id);
            let id = viejo.unwrap_or_else(|| {
                libre += 1;
                libre
            });
            cambio.insert(k.id, id);
        }
        for k in &mut nuevo.componentes {
            k.id = cambio[&k.id];
        }
        let mover = |e: Extremo| Extremo { id: cambio[&e.id], pata: e.pata };
        nuevo.cables = nuevo.cables.iter().map(|&(a, b)| (mover(a), mover(b))).collect();
        nuevo.siguiente = libre + 1;
        nuevo.sonda = self.sonda.filter(|e| nuevo.componentes.iter().any(|k| k.id == e.id));
        Some(nuevo)
    }

    fn armar(lista: Vec<Pieza>) -> Result<Self, String> {
        let mut c = Circuito::default();
        let mut nodos: Vec<(String, Extremo)> = Vec::new();
        let mut piezas: Vec<(u32, Pieza)> = Vec::new();
        for pieza in lista {
            let tipo = pieza.tipo;
            let id = c.agregar(tipo, (0, 0), u8::from(matches!(tipo, Tipo::Fuente | Tipo::Senoidal)));
            let libre = c.nombre_libre(&pieza.nombre, id);
            if let Some(componente) = c.componentes.iter_mut().find(|x| x.id == id) {
                componente.nombre = libre;
                componente.valor = pieza.valor.clone();
                if let Some(o) = pieza.opcion.clone().filter(|o| tipo.opciones().contains(&o.as_str())) {
                    componente.opcion = o;
                }
            }
            for (pata, nodo) in pieza.nodos.iter().enumerate() {
                nodos.push((nodo.clone(), Extremo { id, pata: pata as u8 }));
            }
            piezas.push((id, pieza));
        }
        if c.componentes.is_empty() {
            return Err("la netlist está vacía".into());
        }
        let logica = piezas.iter().any(|(_, p)| matches!(p.tipo, Tipo::And | Tipo::Nand | Tipo::Or | Tipo::Not | Tipo::Logica));
        if logica || piezas.iter().any(|(_, p)| p.nodos.len() != 2) {
            let base = c.clone();
            Self::por_columnas(&mut c, &piezas, &nodos);
            if !logica && c.uniones_falsas() {
                c = base;
                Self::en_fila(&mut c, &piezas, &nodos);
            }
            return Ok(c);
        }

        // Un riel por cada rama: el primer hijo sigue en su fila y los demás se bajan.
        const ALTO: i32 = 12;
        const PASO: i32 = LARGO + 2;
        let dos = |p: &Pieza| p.nodos.len() == 2;
        let shunt = |p: &Pieza| dos(p) && (p.nodos[0] == "0") != (p.nodos[1] == "0");
        let en_riel = |p: &Pieza| dos(p) && p.nodos[0] != "0" && p.nodos[1] != "0";
        let en_suelo = |p: &Pieza| dos(p) && p.nodos[0] == "0" && p.nodos[1] == "0";

        let serie: Vec<usize> = (0..piezas.len()).filter(|&i| en_riel(&piezas[i].1)).collect();
        let mut ady: HashMap<String, Vec<(usize, String)>> = HashMap::new();
        for &i in &serie {
            let p = &piezas[i].1;
            ady.entry(p.nodos[0].clone()).or_default().push((i, p.nodos[1].clone()));
            ady.entry(p.nodos[1].clone()).or_default().push((i, p.nodos[0].clone()));
        }
        let raiz = piezas
            .iter()
            .find(|(_, p)| matches!(p.tipo, Tipo::Fuente | Tipo::Senoidal))
            .map(|(_, p)| if p.nodos[0] != "0" { p.nodos[0].clone() } else { p.nodos[1].clone() })
            .filter(|n| n != "0")
            .or_else(|| serie.first().map(|&i| piezas[i].1.nodos[0].clone()))
            .or_else(|| nodos.first().map(|(n, _)| n.clone()));

        fn explora(
            u: &str,
            ady: &HashMap<String, Vec<(usize, String)>>,
            visitados: &mut HashSet<String>,
            arbol: &mut HashSet<usize>,
            hijos: &mut HashMap<String, Vec<usize>>,
            cola: &mut VecDeque<String>,
        ) {
            for &(ei, ref otra) in ady.get(u).into_iter().flatten() {
                if visitados.insert(otra.clone()) {
                    arbol.insert(ei);
                    hijos.entry(u.to_string()).or_default().push(ei);
                    cola.push_back(otra.clone());
                }
            }
        }

        let mut visitados: HashSet<String> = HashSet::new();
        let mut arbol: HashSet<usize> = HashSet::new();
        let mut hijos: HashMap<String, Vec<usize>> = HashMap::new();
        let mut islas: Vec<String> = Vec::new();
        let mut cola: VecDeque<String> = VecDeque::new();
        if let Some(r) = raiz {
            visitados.insert(r.clone());
            cola.push_back(r.clone());
            islas.push(r.clone());
        }
        while let Some(u) = cola.pop_front() {
            explora(&u, &ady, &mut visitados, &mut arbol, &mut hijos, &mut cola);
        }
        for &ei in &serie {
            for n in &piezas[ei].1.nodos {
                if !visitados.insert(n.clone()) {
                    continue;
                }
                islas.push(n.clone());
                let mut q = VecDeque::from([n.clone()]);
                while let Some(u) = q.pop_front() {
                    explora(&u, &ady, &mut visitados, &mut arbol, &mut hijos, &mut q);
                }
            }
        }
        for (n, _) in &nodos {
            if n != "0" && visitados.insert(n.clone()) {
                islas.push(n.clone());
            }
        }

        let mut shunts: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, (_, p)) in piezas.iter().enumerate() {
            if shunt(p) {
                let n = if p.nodos[1] == "0" { &p.nodos[0] } else { &p.nodos[1] };
                shunts.entry(n.clone()).or_default().push(i);
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn coloca(
            u: &str,
            cursor: &mut i32,
            fila: &mut HashMap<String, i32>,
            xpos: &mut HashMap<String, i32>,
            hijos: &HashMap<String, Vec<usize>>,
            shunts: &HashMap<String, Vec<usize>>,
            piezas: &[(u32, Pieza)],
            c: &mut Circuito,
        ) {
            const ALTO: i32 = 12;
            const ENTRE: i32 = LARGO;
            let f = fila.get(u).copied().unwrap_or(0);
            let x_u = xpos.get(u).copied().unwrap_or(*cursor);
            let lista = shunts.get(u).map(|v| v.as_slice()).unwrap_or(&[]);
            for (i, &si) in lista.iter().enumerate() {
                let p = &piezas[si].1;
                let x = x_u + i as i32 * ENTRE;
                let (pos, giro) = if p.nodos[1] == "0" {
                    ((x, f * ALTO), 1)
                } else {
                    ((x, f * ALTO + LARGO), 3)
                };
                if let Some(comp) = c.componentes.iter_mut().find(|k| k.id == piezas[si].0) {
                    comp.pos = pos;
                    comp.giro = giro;
                }
            }
            *cursor = (*cursor).max(x_u + ENTRE * lista.len() as i32);
            if let Some(hs) = hijos.get(u) {
                for (k, &ei) in hs.iter().enumerate() {
                    let p = &piezas[ei].1;
                    let hijo = if p.nodos[0] == u { p.nodos[1].as_str() } else { p.nodos[0].as_str() };
                    let fh = f + k as i32;
                    if let Some(comp) = c.componentes.iter_mut().find(|x| x.id == piezas[ei].0) {
                        comp.pos = (*cursor, fh * ALTO);
                        comp.giro = 0;
                    }
                    *cursor += LARGO + 2;
                    xpos.insert(hijo.to_string(), *cursor);
                    fila.insert(hijo.to_string(), fh);
                    coloca(hijo, cursor, fila, xpos, hijos, shunts, piezas, c);
                }
            }
        }

        let mut xpos: HashMap<String, i32> = HashMap::new();
        let mut fila: HashMap<String, i32> = HashMap::new();
        let mut cursor = 0i32;
        for raiz in islas {
            xpos.insert(raiz.clone(), cursor);
            fila.entry(raiz.clone()).or_insert(0);
            let antes = cursor;
            coloca(&raiz, &mut cursor, &mut fila, &mut xpos, &hijos, &shunts, &piezas, &mut c);
            if cursor > antes {
                cursor += PASO + 1;
            }
        }

        // Las aristas que no entraron al árbol (puentes, paralelos) vuelan sobre su riel.
        let mut tope: HashMap<String, i32> = HashMap::new();
        for &ei in &serie {
            if arbol.contains(&ei) {
                continue;
            }
            let p = &piezas[ei].1;
            let u = p.nodos[0].as_str();
            let k = tope.entry(u.to_string()).or_insert(0);
            let x = xpos.get(u).copied().unwrap_or(0) + *k * (LARGO + 2);
            *k += 1;
            let f = fila.get(u).copied().unwrap_or(0);
            if let Some(comp) = c.componentes.iter_mut().find(|q| q.id == piezas[ei].0) {
                comp.pos = (x, f * ALTO - 3);
                comp.giro = 0;
            }
        }
        for (id, p) in &piezas {
            if en_suelo(p) {
                if let Some(comp) = c.componentes.iter_mut().find(|k| k.id == *id) {
                    comp.pos = (cursor, LARGO);
                    comp.giro = 0;
                }
                cursor += PASO;
            }
        }
        for (id, p) in &piezas {
            if p.nodos.len() != 2 {
                if let Some(comp) = c.componentes.iter_mut().find(|k| k.id == *id) {
                    comp.pos = (cursor, 0);
                    comp.giro = 0;
                }
                cursor += PASO + 1;
            }
        }

        // Cables: cada nodo se encadena sobre su línea; el "0" por fila con su tierra.
        let pmap: HashMap<Extremo, (i32, i32)> = nodos
            .iter()
            .map(|&(_, e)| (e, c.componente(e.id).map(|x| x.pata(e.pata)).unwrap_or((0, 0))))
            .collect();
        let clave = |e: Extremo| {
            let (x, y) = pmap[&e];
            let enriel = y.rem_euclid(ALTO) == 0;
            ((y + 3) / ALTO, i32::from(!enriel), x)
        };
        let mut nombres: Vec<String> = nodos.iter().map(|(n, _)| n.clone()).collect();
        nombres.sort();
        nombres.dedup();
        for n in nombres {
            let mut pinas: Vec<Extremo> = nodos.iter().filter(|(x, _)| *x == n).map(|(_, e)| *e).collect();
            pinas.sort_by_key(|&e| clave(e));
            if n == "0" {
                let mut filas: Vec<i32> = pinas.iter().map(|&e| clave(e).0).collect();
                filas.dedup();
                for f in filas {
                    let de_fila: Vec<Extremo> = pinas.iter().copied().filter(|&e| clave(e).0 == f).collect();
                    de_fila.windows(2).for_each(|par| c.conectar(par[0], par[1]));
                    if let Some(&medio) = de_fila.get(de_fila.len() / 2) {
                        let (x, _) = pmap[&medio];
                        let t = c.agregar(Tipo::Tierra, (x, f * ALTO + LARGO + 3), 1);
                        c.conectar(medio, Extremo { id: t, pata: 0 });
                    }
                }
            } else {
                pinas.windows(2).for_each(|par| c.conectar(par[0], par[1]));
            }
        }
        Ok(c)
    }

    pub fn instrumentos_mal_puestos(&self) -> Vec<(String, &'static str)> {
        let mut avisos = Vec::new();
        let lineas = self.netlist().texto;
        let nodos_de = |nombre: &str| {
            lineas.lines().find_map(|l| {
                let p: Vec<&str> = l.split_whitespace().collect();
                (p.len() >= 3 && p[0].eq_ignore_ascii_case(nombre)).then(|| (p[1].to_string(), p[2].to_string()))
            })
        };
        for c in &self.componentes {
            match c.tipo {
                Tipo::Voltimetro => {
                    let red = self.netlist();
                    let vecinos = |pata: u8| {
                        let Some(nodo) = red.nodos.get(&Extremo { id: c.id, pata }) else { return 0 };
                        red.nodos
                            .iter()
                            .filter(|(e, n)| *n == nodo && e.id != c.id)
                            .filter(|(e, _)| self.componente(e.id).is_some_and(|x| !matches!(x.tipo, Tipo::Tierra | Tipo::Nodo)))
                            .count()
                    };
                    if vecinos(0) == 1 && vecinos(1) == 1 {
                        avisos.push((c.nombre.clone(), "va en paralelo"));
                    }
                }
                Tipo::Amperimetro => {
                    let Some((a, b)) = nodos_de(&format!("V{}", c.nombre)) else { continue };
                    let en_paralelo = lineas.lines().any(|l| {
                        let p: Vec<&str> = l.split_whitespace().collect();
                        p.len() >= 3
                            && !p[0].eq_ignore_ascii_case(&format!("V{}", c.nombre))
                            && ((p[1] == a && p[2] == b) || (p[1] == b && p[2] == a))
                    });
                    if en_paralelo || a == b {
                        avisos.push((c.nombre.clone(), "va en serie"));
                    }
                }
                _ => {}
            }
        }
        avisos
    }

    pub fn nombre_spice(c: &Componente) -> String {
        match c.tipo {
            Tipo::Interruptor | Tipo::Voltimetro | Tipo::Foco | Tipo::Fusible => format!("R{}", c.nombre),
            Tipo::Amperimetro | Tipo::Logica => format!("V{}", c.nombre),
            Tipo::OpAmp | Tipo::And | Tipo::Nand | Tipo::Or | Tipo::Not => format!("B{}", c.nombre),
            Tipo::Rele => format!("R{}B", c.nombre),
            Tipo::Transformador => format!("R{}P", c.nombre),
            _ => c.nombre.clone(),
        }
    }

    pub fn nodo_sobra(&self, id: u32) -> bool {
        let Some(nodo) = self.componente(id).filter(|c| c.tipo == Tipo::Nodo) else { return false };
        let vecinos: Vec<(i32, i32)> = self
            .cables
            .iter()
            .filter_map(|&(a, b)| if a.id == id { Some(b) } else if b.id == id { Some(a) } else { None })
            .filter_map(|e| self.componente(e.id).map(|c| c.pata(e.pata)))
            .collect();
        let [(ax, ay), (bx, by)] = vecinos[..] else { return false };
        let (x, y) = nodo.pos;
        (ax == bx && ax == x && (ay - y) * (by - y) <= 0) || (ay == by && ay == y && (ax - x) * (bx - x) <= 0)
    }

    pub fn quitar_y_unir(&mut self, id: u32) {
        let es_nodo = self.componente(id).is_some_and(|c| c.tipo == Tipo::Nodo);
        let vecinos: Vec<Extremo> = self
            .cables
            .iter()
            .filter_map(|&(a, b)| if a.id == id { Some(b) } else if b.id == id { Some(a) } else { None })
            .collect();
        self.quitar(id);
        if es_nodo && vecinos.len() == 2 && vecinos[0] != vecinos[1] {
            self.conectar(vecinos[0], vecinos[1]);
        }
    }

    pub fn partir_cable(&mut self, par: (Extremo, Extremo), pos: (i32, i32)) -> Extremo {
        let id = self.agregar(Tipo::Nodo, pos, 0);
        let punto = Extremo { id, pata: 0 };
        self.cables.retain(|c| *c != par);
        self.conectar(par.0, punto);
        self.conectar(punto, par.1);
        punto
    }

    pub fn limpiar_nodos(&mut self, menos: Option<u32>) -> bool {
        let usados: Vec<u32> = self.cables.iter().flat_map(|(a, b)| [a.id, b.id]).collect();
        let antes = self.componentes.len();
        self.componentes
            .retain(|c| c.tipo != Tipo::Nodo || usados.contains(&c.id) || Some(c.id) == menos);
        self.componentes.len() != antes
    }

    pub fn netlist_de_cables(&self) -> String {
        let base = self.netlist();
        let tierra: Vec<Extremo> = base
            .nodos
            .iter()
            .filter(|(_, n)| *n == "0")
            .map(|(e, _)| *e)
            .collect();
        let nodo = |e: Extremo| {
            if tierra.contains(&e)
                && self
                    .componente(e.id)
                    .is_some_and(|c| c.tipo == Tipo::Tierra)
            {
                "0".to_string()
            } else {
                format!("p{}_{}", e.id, e.pata)
            }
        };
        let mut texto = self.lineas(nodo);
        let grupo = self.grupos();
        let con_tierra: Vec<usize> = self
            .componentes
            .iter()
            .filter(|c| c.tipo == Tipo::Tierra)
            .map(|c| grupo[&Extremo { id: c.id, pata: 0 }])
            .collect();
        for (k, e) in self.tierras(&grupo).into_iter().enumerate() {
            if self
                .componente(e.id)
                .is_some_and(|c| c.tipo != Tipo::Tierra)
                && !con_tierra.contains(&grupo[&e])
            {
                texto.push_str(&format!("\nVTIERRA{k} p{}_{} 0 0", e.id, e.pata));
            }
        }
        for (i, &(a, b)) in self.cables.iter().enumerate() {
            texto.push_str(&format!("\nVCABLE{i} {} {} 0", nodo(a), nodo(b)));
        }
        texto
    }

    pub fn duracion_transitorio(&self) -> Option<f64> {
        let mayor = |tipos: &[Tipo], v: &dyn Fn(&Componente) -> Option<f64>| {
            self.componentes.iter().filter(|c| tipos.contains(&c.tipo)).filter_map(v).fold(0.0f64, f64::max)
        };
        let primero = |c: &Componente| c.valor.split_whitespace().next().and_then(crate::circuito::spice::valor);
        let foco = |c: &Componente| {
            let n: Vec<f64> = c.valor.split_whitespace().filter_map(crate::circuito::spice::valor).collect();
            Some(n.first().copied().unwrap_or(12.0).powi(2) / n.get(1).copied().unwrap_or(5.0).max(1e-3))
        };
        let (c, l) = (mayor(&[Tipo::Capacitor, Tipo::Electrolitico], &primero), mayor(&[Tipo::Inductor], &primero));
        let r = mayor(&[Tipo::Resistencia, Tipo::Potenciometro], &primero).max(mayor(&[Tipo::Foco], &foco)).max(1.0);
        let menor = self
            .componentes
            .iter()
            .filter(|x| matches!(x.tipo, Tipo::Resistencia | Tipo::Potenciometro | Tipo::Foco))
            .filter_map(|x| if x.tipo == Tipo::Foco { foco(x) } else { primero(x) })
            .filter(|v| *v > 0.0)
            .fold(f64::INFINITY, f64::min)
            .min(r)
            .max(1.0);
        let tau = (c * r).max(l / menor) * 3.0;
        let periodo = self
            .componentes
            .iter()
            .filter(|c| c.tipo == Tipo::Senoidal)
            .filter_map(|c| crate::circuito::spice::valor(c.valor.split_whitespace().nth(1)?))
            .filter(|f| *f > 0.0)
            .map(|f| 3.0 / f)
            .fold(0.0f64, f64::max);
        let duracion = tau.max(periodo);
        (duracion > 0.0).then(|| duracion.clamp(1e-6, 20.0))
    }

    pub fn nodo_de_cables(&self, e: Extremo) -> String {
        if self
            .componente(e.id)
            .is_some_and(|c| c.tipo == Tipo::Tierra)
        {
            "0".into()
        } else {
            format!("p{}_{}", e.id, e.pata)
        }
    }

    pub fn aplicar(&mut self, netlist: &str) {
        let internas: Vec<String> = netlist
            .lines()
            .filter_map(|l| l.strip_prefix("* pieza "))
            .filter_map(|l| Self::spice_de_pieza(l).ok())
            .flat_map(|t| t.lines().filter(|l| !l.starts_with('*')).filter_map(|l| l.split_whitespace().next().map(str::to_uppercase)).collect::<Vec<_>>())
            .collect();
        for linea in netlist.lines() {
            if let Some(resto) = linea.strip_prefix("* valor ")
                && let Some((nombre, valor)) = resto.trim().split_once(' ')
            {
                if let Some(c) = self.componentes.iter_mut().find(|c| c.nombre.eq_ignore_ascii_case(nombre)) {
                    c.valor = valor.trim().to_string();
                }
                continue;
            }
            if let Some(nombre) = linea.strip_prefix("* quitar ") {
                if let Some(id) = self.componentes.iter().find(|c| c.nombre.eq_ignore_ascii_case(nombre.trim())).map(|c| c.id) {
                    self.quitar(id);
                }
                continue;
            }
            if let Some(amable) = linea.strip_prefix("* pieza ") {
                if let Ok(p) = Self::pieza(amable)
                    && !self.componentes.iter().any(|c| c.nombre.eq_ignore_ascii_case(&p.nombre))
                {
                    self.agregar_desde_linea(amable);
                }
                continue;
            }
            if linea.split_whitespace().next().is_some_and(|n| internas.contains(&n.to_uppercase()))
                && !self.componentes.iter().any(|c| linea.split_whitespace().next().is_some_and(|n| c.nombre.eq_ignore_ascii_case(n)))
            {
                continue;
            }
            let partes: Vec<&str> = linea.split_whitespace().collect();
            if partes.len() == 4
                && partes[0] == "*"
                && partes[1] == "aguanta"
                && let Some(x) = partes[3].parse::<f64>().ok()
                && let Some(c) = self.componentes.iter_mut().find(|c| c.nombre.eq_ignore_ascii_case(partes[2]))
                && let Some(o) = Componente::opcion_que_aguanta(c.tipo, x)
            {
                c.opcion = o;
                continue;
            }
            if partes.len() < 3 || partes[0].starts_with(['*', '.']) {
                continue;
            }
            let pieza = Self::pieza(linea);
            if let Ok(p) = &pieza
                && let Some(c) = self.componentes.iter_mut().find(|c| c.nombre.eq_ignore_ascii_case(&p.nombre) && c.tipo == p.tipo)
            {
                if !matches!(c.tipo, Tipo::Led | Tipo::Diodo | Tipo::Transistor | Tipo::Pnp | Tipo::Amperimetro | Tipo::Voltimetro) {
                    c.valor = p.valor.clone();
                }
                if let Some(o) = p.opcion.clone().filter(|o| c.tipo.opciones().contains(&o.as_str())) {
                    c.opcion = o;
                }
                continue;
            }
            let conocida = self.componentes.iter().any(|c| c.nombre.eq_ignore_ascii_case(partes[0]))
                || self.netlist().texto.lines().any(|l| l.split_whitespace().next().is_some_and(|n| n.eq_ignore_ascii_case(partes[0])));
            if !conocida {
                self.agregar_desde_linea(linea);
            }
        }
    }

    pub fn nodo_sonda(&self) -> Option<String> {
        let s = self.sonda?;
        self.netlist().nodos.get(&s).cloned()
    }

    pub fn ejemplo_led() -> Self {
        let mut c = Self::default();
        let v = c.agregar(Tipo::Fuente, (4, 6), 1);
        let d = c.agregar(Tipo::Led, (7, 3), 0);
        let r = c.agregar(Tipo::Resistencia, (12, 3), 0);
        c.valor(v, "25");
        c.valor(r, "330");
        c.unir(v, 0, d, 0);
        c.unir(d, 1, r, 0);
        c.unir(r, 1, v, 1);
        c.sonda = Some(Extremo { id: r, pata: 0 });
        c
    }

    pub fn ejemplo_divisor() -> Self {
        let mut c = Self::default();
        let v = c.agregar(Tipo::Fuente, (4, 5), 1);
        let r1 = c.agregar(Tipo::Resistencia, (10, 3), 1);
        let r2 = c.agregar(Tipo::Resistencia, (10, 7), 1);
        c.valor(v, "10");
        c.valor(r1, "330");
        c.valor(r2, "1k");
        c.unir(v, 0, r1, 0);
        c.unir(r1, 1, r2, 0);
        c.unir(r2, 1, v, 1);
        c.sonda = Some(Extremo { id: r2, pata: 0 });
        c
    }

    pub fn ejemplo_filtro() -> Self {
        let mut c = Self::default();
        let v = c.agregar(Tipo::Fuente, (4, 6), 1);
        let r = c.agregar(Tipo::Resistencia, (7, 3), 0);
        let cap = c.agregar(Tipo::Capacitor, (13, 6), 1);
        c.valor(v, "1");
        c.valor(r, "1k");
        c.valor(cap, "159n");
        c.unir(v, 0, r, 0);
        c.unir(r, 1, cap, 0);
        c.unir(cap, 1, v, 1);
        c.sonda = Some(Extremo { id: cap, pata: 0 });
        c
    }

    pub fn ejemplo_potenciometro() -> Self {
        let mut c = Self::default();
        let v = c.agregar(Tipo::Fuente, (3, 3), 1);
        let p = c.agregar(Tipo::Potenciometro, (12, 2), 1);
        let r = c.agregar(Tipo::Resistencia, (16, 4), 0);
        let d = c.agregar(Tipo::Led, (21, 4), 1);
        c.valor(v, "9");
        c.valor(r, "470");
        c.unir(v, 0, p, 0);
        c.unir(p, 2, r, 0);
        c.unir(r, 1, d, 0);
        c.unir(d, 1, v, 1);
        c.unir(p, 1, v, 1);
        c.sonda = Some(Extremo { id: p, pata: 2 });
        c
    }

    pub fn ejemplo_transistor() -> Self {
        let mut c = Self::default();
        let v = c.agregar(Tipo::Fuente, (2, 4), 1);
        let s = c.agregar(Tipo::Interruptor, (5, 4), 0);
        let rb = c.agregar(Tipo::Resistencia, (9, 4), 0);
        let q = c.agregar(Tipo::Transistor, (13, 4), 0);
        let d = c.agregar(Tipo::Led, (15, -1), 1);
        let rc = c.agregar(Tipo::Resistencia, (15, -5), 1);
        c.valor(v, "9");
        c.valor(rb, "47k");
        c.valor(rc, "330");
        c.unir(v, 0, s, 0);
        c.unir(s, 1, rb, 0);
        c.unir(rb, 1, q, 0);
        c.unir(v, 0, rc, 0);
        c.unir(rc, 1, d, 0);
        c.unir(d, 1, q, 1);
        c.unir(q, 2, v, 1);
        c
    }

    pub fn ejemplo_amplificador() -> Self {
        let mut c = Self::default();
        let vin = c.agregar(Tipo::Senoidal, (1, 6), 1);
        let u = c.agregar(Tipo::OpAmp, (6, 5), 0);
        let rf = c.agregar(Tipo::Resistencia, (10, 1), 2);
        let rg = c.agregar(Tipo::Resistencia, (2, 0), 1);
        let g1 = c.agregar(Tipo::Tierra, (2, 0), 3);
        let g2 = c.agregar(Tipo::Tierra, (1, 10), 1);
        c.valor(vin, "0.5 1k");
        c.valor(rf, "10k");
        c.valor(rg, "1k");
        c.unir(vin, 0, u, 1);
        c.unir(u, 2, rf, 0);
        c.unir(rf, 1, u, 0);
        c.unir(rg, 1, u, 0);
        c.unir(rg, 0, g1, 0);
        c.unir(vin, 1, g2, 0);
        c.sonda = Some(Extremo { id: u, pata: 2 });
        c
    }

    fn valor(&mut self, id: u32, valor: &str) {
        if let Some(c) = self.componentes.iter_mut().find(|c| c.id == id) {
            c.valor = valor.to_string();
        }
    }

    fn unir(&mut self, a: u32, pa: u8, b: u32, pb: u8) {
        self.conectar(Extremo { id: a, pata: pa }, Extremo { id: b, pata: pb });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuito::spice;

    #[test]
    fn aplicar_una_netlist_no_rompe_los_valores() {
        let mut c = Circuito::default();
        let z = c.agregar(Tipo::Zener, (0, 0), 0);
        let d = c.agregar(Tipo::Led, (0, 4), 0);
        let q = c.agregar(Tipo::Transistor, (0, 8), 0);
        c.valor(z, "2.5");
        let antes: Vec<String> = c.componentes.iter().map(|k| k.valor.clone()).collect();
        let texto = c.netlist().texto;
        c.aplicar(&texto);
        let despues: Vec<String> = c.componentes.iter().map(|k| k.valor.clone()).collect();
        assert_eq!(antes, despues);
        c.aplicar(&texto.replace("DZ2_5", "DZ3_3"));
        assert_eq!(c.componente(z).unwrap().valor, "3.3");
        let _ = (d, q);
    }

    #[test]
    fn el_led_del_lienzo_da_la_misma_netlist() {
        let c = Circuito::ejemplo_led();
        let n = c.netlist();
        assert_eq!(n.texto, "V1 n1 0 25 AC 1\nD1 n1 n2 LED_ROJO\nR1 n2 0 330");
        assert_eq!(c.nodo_sonda().as_deref(), Some("n2"));
    }

    #[test]
    fn el_divisor_del_lienzo_da_7_52_volts() {
        let c = Circuito::ejemplo_divisor();
        let op = spice::operacion(&c.netlist().texto).unwrap();
        let sonda = c.nodo_sonda().unwrap();
        let v = op.voltajes.iter().find(|(n, _)| *n == sonda).unwrap().1;
        assert!((v - 7.519).abs() < 0.01, "{v}");
    }

    #[test]
    fn un_cable_con_puntos_intermedios_sigue_conectando() {
        for desviado in 0..3 {
            let mut c = Circuito::ejemplo_divisor();
            let (a, b) = c.cables.remove(desviado);
            let n1 = c.agregar(Tipo::Nodo, (20, 20), 0);
            let n2 = c.agregar(Tipo::Nodo, (25, 20), 0);
            let e = |id| Extremo { id, pata: 0 };
            c.conectar(a, e(n1));
            c.conectar(e(n1), e(n2));
            c.conectar(e(n2), b);
            assert!(!c.netlist().texto.contains('J'), "{}", c.netlist().texto);
            for texto in [c.netlist().texto, c.netlist_de_cables()] {
                let op = spice::operacion(&texto).unwrap();
                let v = op.voltajes.iter().map(|(_, v)| *v).fold(f64::NAN, |m, v| if (v - 7.519).abs() < 0.01 { v } else { m });
                assert!(!v.is_nan(), "cable {desviado}: {:?}\n{texto}", op.voltajes);
            }
            let suelto = c.agregar(Tipo::Nodo, (30, 30), 0);
            assert!(c.limpiar_nodos(None));
            assert!(c.componente(suelto).is_none() && c.componente(n1).is_some());
        }
    }

    #[test]
    fn cada_cable_lleva_su_corriente() {
        let c = Circuito::ejemplo_led();
        let op = spice::operacion(&c.netlist_de_cables()).unwrap();
        let cables: Vec<f64> = op
            .corrientes
            .iter()
            .filter(|(n, _)| n.starts_with("VCABLE"))
            .map(|(_, i)| *i)
            .collect();
        assert_eq!(cables.len(), 3);
        assert!(
            cables.iter().all(|i| (i - 0.0686).abs() < 0.001),
            "{cables:?}"
        );
    }

    #[test]
    fn dos_circuitos_separados_tienen_cada_uno_su_tierra() {
        let mut c = Circuito::ejemplo_divisor();
        let otro = Circuito::ejemplo_led();
        let base = c.componentes.iter().map(|x| x.id).max().unwrap_or(0) + 100;
        for k in &otro.componentes {
            let mut k = k.clone();
            k.id += base;
            k.nombre = format!("{}X", k.nombre);
            c.componentes.push(k);
        }
        for &(a, b) in &otro.cables {
            c.cables.push((
                Extremo {
                    id: a.id + base,
                    pata: a.pata,
                },
                Extremo {
                    id: b.id + base,
                    pata: b.pata,
                },
            ));
        }
        let op = spice::operacion(&c.netlist().texto).unwrap();
        assert!(
            op.voltajes.iter().all(|(_, v)| *v >= -1e-6),
            "{:?}",
            op.voltajes
        );
        let cables = spice::operacion(&c.netlist_de_cables()).unwrap();
        assert!(
            cables
                .corrientes
                .iter()
                .any(|(n, i)| n.starts_with("VCABLE") && i.abs() > 0.06)
        );
    }

    #[test]
    fn el_interruptor_prende_y_apaga_el_led() {
        let mut c = Circuito::ejemplo_led();
        let sw = c.agregar(Tipo::Interruptor, (20, 20), 0);
        let r = c
            .componentes
            .iter()
            .find(|x| x.tipo == Tipo::Resistencia)
            .unwrap()
            .id;
        let v = c
            .componentes
            .iter()
            .find(|x| x.tipo == Tipo::Fuente)
            .unwrap()
            .id;
        c.cables
            .retain(|(a, b)| !(a.id == r && b.id == v || a.id == v && b.id == r));
        c.conectar(Extremo { id: r, pata: 1 }, Extremo { id: sw, pata: 0 });
        c.conectar(Extremo { id: sw, pata: 1 }, Extremo { id: v, pata: 1 });
        let corriente = |c: &Circuito| {
            let op = spice::operacion(&c.netlist().texto).unwrap();
            op.corrientes
                .iter()
                .find(|(n, _)| n == "D1")
                .map(|(_, i)| i.abs())
                .unwrap()
        };
        assert!(corriente(&c) < 1e-6);
        c.componentes.iter_mut().find(|x| x.id == sw).unwrap().valor = "cerrado".into();
        assert!(corriente(&c) > 0.06);
    }

    #[test]
    fn diodo_e_inductor_simulan() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Fuente, (0, 0), 1);
        let d = c.agregar(Tipo::Diodo, (5, 0), 0);
        let l = c.agregar(Tipo::Inductor, (10, 0), 0);
        let r = c.agregar(Tipo::Resistencia, (15, 0), 0);
        c.unir(v, 0, d, 0);
        c.unir(d, 1, l, 0);
        c.unir(l, 1, r, 0);
        c.unir(r, 1, v, 1);
        let op = spice::operacion(&c.netlist().texto).unwrap();
        let i = op
            .corrientes
            .iter()
            .find(|(n, _)| n == "R1")
            .unwrap()
            .1
            .abs();
        assert!((i - 4.3e-3).abs() < 0.3e-3, "{i}");
    }

    #[test]
    fn la_tierra_y_el_menos_de_la_bateria_son_el_mismo_punto() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Fuente, (0, 0), 1);
        let r = c.agregar(Tipo::Resistencia, (5, 0), 0);
        let d = c.agregar(Tipo::Led, (10, 0), 0);
        let g = c.agregar(Tipo::Tierra, (15, 0), 1);
        c.valor(v, "10");
        c.valor(r, "330");
        c.unir(v, 0, r, 0);
        c.unir(r, 1, d, 0);
        c.unir(d, 1, g, 0);
        let op = spice::operacion(&c.netlist().texto).unwrap();
        let i = op
            .corrientes
            .iter()
            .find(|(n, _)| n == "D1")
            .unwrap()
            .1
            .abs();
        assert!(i > 0.02, "{i}");
    }

    #[test]
    fn el_zener_recorta_a_su_voltaje() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Fuente, (0, 0), 1);
        let r = c.agregar(Tipo::Resistencia, (5, 0), 0);
        let z = c.agregar(Tipo::Zener, (10, 0), 1);
        c.valor(v, "12");
        c.valor(r, "1k");
        c.unir(v, 0, r, 0);
        c.unir(r, 1, z, 1);
        c.unir(z, 0, v, 1);
        let n = c.netlist();
        let op = spice::operacion(&n.texto).unwrap();
        let nodo = &n.nodos[&Extremo { id: z, pata: 1 }];
        let vz = op.voltajes.iter().find(|(k, _)| k == nodo).unwrap().1;
        assert!((vz - 5.1).abs() < 0.3, "{vz}");
    }

    #[test]
    fn la_senoidal_oscila_en_el_tiempo() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Senoidal, (0, 0), 1);
        let r = c.agregar(Tipo::Resistencia, (5, 0), 0);
        c.unir(v, 0, r, 0);
        c.unir(r, 1, v, 1);
        let d = c.duracion_transitorio().unwrap();
        assert!((d - 3e-3).abs() < 1e-9);
        let s = spice::transitorio(&c.netlist().texto, d, &["v(n1)".to_string()]).unwrap();
        assert!((s.en(0, 0.25e-3) - 5.0).abs() < 0.2);
        assert!((s.en(0, 0.75e-3) + 5.0).abs() < 0.2);
    }

    #[test]
    fn el_amplificador_no_inversor_multiplica_por_once() {
        let mut c = Circuito::default();
        let vin = c.agregar(Tipo::Fuente, (0, 0), 1);
        let u = c.agregar(Tipo::OpAmp, (6, 0), 0);
        let rf = c.agregar(Tipo::Resistencia, (6, -5), 0);
        let rg = c.agregar(Tipo::Resistencia, (0, -5), 0);
        let g = c.agregar(Tipo::Tierra, (0, -10), 1);
        c.valor(vin, "0.5");
        c.valor(rf, "10k");
        c.valor(rg, "1k");
        c.unir(vin, 0, u, 1);
        c.unir(u, 2, rf, 1);
        c.unir(rf, 0, u, 0);
        c.unir(rg, 1, u, 0);
        c.unir(rg, 0, g, 0);
        c.unir(vin, 1, g, 0);
        let n = c.netlist();
        let op = spice::operacion(&n.texto).unwrap();
        let salida = &n.nodos[&Extremo { id: u, pata: 2 }];
        let v = op.voltajes.iter().find(|(k, _)| k == salida).unwrap().1;
        assert!((v - 5.5).abs() < 0.05, "{v}");
    }

    #[test]
    fn el_potenciometro_divide_segun_su_giro() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Fuente, (0, 0), 1);
        let p = c.agregar(Tipo::Potenciometro, (4, 0), 0);
        c.valor(v, "10");
        c.valor(p, "10k 25");
        c.unir(v, 0, p, 0);
        c.unir(p, 1, v, 1);
        let n = c.netlist();
        let op = spice::operacion(&n.texto).unwrap();
        let cursor = &n.nodos[&Extremo { id: p, pata: 2 }];
        let vc = op.voltajes.iter().find(|(k, _)| k == cursor).unwrap().1;
        assert!((vc - 2.5).abs() < 0.05, "{vc}");
    }

    #[test]
    fn el_transistor_prende_el_led() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Fuente, (0, 0), 1);
        let rb = c.agregar(Tipo::Resistencia, (3, 0), 0);
        let q = c.agregar(Tipo::Transistor, (8, 0), 0);
        let d = c.agregar(Tipo::Led, (10, -6), 1);
        let rc = c.agregar(Tipo::Resistencia, (10, -10), 1);
        c.valor(v, "9");
        c.valor(rb, "47k");
        c.valor(rc, "330");
        c.unir(v, 0, rb, 0);
        c.unir(rb, 1, q, 0);
        c.unir(v, 0, rc, 0);
        c.unir(rc, 1, d, 0);
        c.unir(d, 1, q, 1);
        c.unir(q, 2, v, 1);
        let op = spice::operacion(&c.netlist().texto).unwrap();
        let i = op
            .corrientes
            .iter()
            .find(|(n, _)| n == "D1")
            .unwrap()
            .1
            .abs();
        assert!(i > 0.015, "{i}");
    }

    #[test]
    fn los_ejemplos_nuevos_funcionan() {
        let corriente_led = |c: &Circuito| {
            let op = spice::operacion(&c.netlist().texto).unwrap();
            op.corrientes
                .iter()
                .find(|(n, _)| n == "D1")
                .map_or(0.0, |(_, i)| i.abs())
        };
        let mut t = Circuito::ejemplo_transistor();
        assert!(corriente_led(&t) < 1e-4);
        t.componentes
            .iter_mut()
            .find(|k| k.tipo == Tipo::Interruptor)
            .unwrap()
            .valor = "cerrado".into();
        assert!(corriente_led(&t) > 0.015);

        let mut p = Circuito::ejemplo_potenciometro();
        let medio = corriente_led(&p);
        p.componentes
            .iter_mut()
            .find(|k| k.tipo == Tipo::Potenciometro)
            .unwrap()
            .valor = "10k 100".into();
        assert!(corriente_led(&p) > medio * 3.0, "{medio}");

        let a = Circuito::ejemplo_amplificador();
        let salida = a.nodo_de_cables(a.sonda.unwrap());
        let d = a.duracion_transitorio().unwrap();
        let s = spice::transitorio(&a.netlist_de_cables(), d, &[format!("v({salida})")]).unwrap();
        let pico = s.valores[0].iter().cloned().fold(0.0f64, f64::max);
        assert!((pico - 5.5).abs() < 0.2, "{pico}");
    }

    #[test]
    fn quitar_un_componente_quita_sus_cables() {
        let mut c = Circuito::ejemplo_divisor();
        let r1 = c.componentes[1].id;
        c.quitar(r1);
        assert_eq!(c.cables.len(), 1);
        let nuevo = c.agregar(Tipo::Resistencia, (0, 0), 0);
        assert_eq!(c.componente(nuevo).unwrap().nombre, "R1");
    }

    #[test]
    fn qwen_cambia_valores_en_el_lienzo() {
        let mut c = Circuito::ejemplo_filtro();
        c.aplicar("V1 n1 0 1 AC 1\nR1 n1 n2 2k\nC1 n2 0 159n");
        assert_eq!(c.componentes[1].valor, "2k");
    }
}

#[cfg(test)]
mod piezas_nuevas {
    use super::*;
    use crate::circuito::spice;

    struct Banco {
        c: Circuito,
        ids: Vec<u32>,
    }

    impl Banco {
        fn nuevo(partes: &[(Tipo, &str)]) -> Self {
            let mut c = Circuito::default();
            let ids = partes
                .iter()
                .enumerate()
                .map(|(k, (tipo, valor))| {
                    let id = c.agregar(*tipo, (k as i32 * 6, 0), 0);
                    c.valor(id, valor);
                    id
                })
                .collect();
            Banco { c, ids }
        }
        fn e(&self, k: usize, pata: u8) -> Extremo {
            Extremo { id: self.ids[k], pata }
        }
        fn une(&mut self, a: (usize, u8), b: (usize, u8)) -> &mut Self {
            let (x, y) = (self.e(a.0, a.1), self.e(b.0, b.1));
            self.c.conectar(x, y);
            self
        }
        fn op(&self) -> spice::Operacion {
            spice::operacion(&self.c.netlist().texto).unwrap_or_else(|e| panic!("{e}\n{}", self.c.netlist().texto))
        }
        fn v(&self, op: &spice::Operacion, k: usize, pata: u8) -> f64 {
            let n = self.c.netlist().nodos[&self.e(k, pata)].clone();
            if n == "0" {
                return 0.0;
            }
            op.voltajes.iter().find(|(x, _)| *x == n).map_or(f64::NAN, |(_, v)| *v)
        }
        fn i(&self, op: &spice::Operacion, nombre: &str) -> f64 {
            op.corrientes.iter().find(|(n, _)| n.eq_ignore_ascii_case(nombre)).map_or(f64::NAN, |(_, i)| i.abs())
        }
    }

    #[test]
    fn cada_color_de_led_enciende_en_su_voltaje() {
        for (color, vf, _) in COLORES_LED {
            let mut b = Banco::nuevo(&[(Tipo::Fuente, &format!("{}", vf + 3.3)), (Tipo::Resistencia, "330"), (Tipo::Led, "")]);
            b.c.componentes[2].opcion = color.to_string();
            b.une((0, 0), (1, 0)).une((1, 1), (2, 0)).une((2, 1), (0, 1));
            let op = b.op();
            let caida = b.v(&op, 2, 0) - b.v(&op, 2, 1);
            assert!((caida - vf).abs() < 0.1, "{color}: {caida} vs {vf}");
            assert!((b.i(&op, "D1") - 0.01).abs() < 0.001, "{color}");
        }
    }

    #[test]
    fn el_amperimetro_lee_v_entre_r() {
        for r in ["1k", "2.2k", "470"] {
            let mut b = Banco::nuevo(&[(Tipo::Fuente, "10"), (Tipo::Amperimetro, ""), (Tipo::Resistencia, r)]);
            b.une((0, 0), (1, 0)).une((1, 1), (2, 0)).une((2, 1), (0, 1));
            let esperado = 10.0 / spice::valor(r).unwrap();
            assert!((b.i(&b.op(), "VAM1") - esperado).abs() / esperado < 1e-3, "{r}");
        }
    }

    #[test]
    fn el_voltimetro_lee_sin_cargar_el_circuito() {
        for (r1, r2) in [("1k", "1k"), ("330", "1k"), ("10k", "4.7k")] {
            let mut b = Banco::nuevo(&[(Tipo::Fuente, "9"), (Tipo::Resistencia, r1), (Tipo::Resistencia, r2), (Tipo::Voltimetro, "")]);
            b.une((0, 0), (1, 0)).une((1, 1), (2, 0)).une((2, 1), (0, 1)).une((3, 0), (2, 0)).une((3, 1), (2, 1));
            let op = b.op();
            let (a, c) = (spice::valor(r1).unwrap(), spice::valor(r2).unwrap());
            let lectura = b.v(&op, 3, 0) - b.v(&op, 3, 1);
            assert!((lectura - 9.0 * c / (a + c)).abs() < 1e-3, "{r1} {r2}: {lectura}");
        }
    }

    #[test]
    fn el_foco_da_su_potencia_y_al_doble_de_voltaje_cuadruplica() {
        for (v, w) in [(12.0, 5.0), (120.0, 60.0), (6.0, 1.0)] {
            for (fuente, veces) in [(v, 1.0), (2.0 * v, 4.0)] {
                let mut b = Banco::nuevo(&[(Tipo::Fuente, &format!("{fuente}")), (Tipo::Foco, &format!("{v} {w}"))]);
                b.une((0, 0), (1, 0)).une((1, 1), (0, 1));
                let i = b.i(&b.op(), "RLP1");
                let p = i * i * v * v / w;
                assert!((p - w * veces).abs() / (w * veces) < 1e-3, "{v} {w} {fuente}: {p}");
            }
        }
    }

    #[test]
    fn el_fusible_fundido_corta_el_circuito() {
        for valor in ["1", "1 fundido"] {
            let mut b = Banco::nuevo(&[(Tipo::Fuente, "10"), (Tipo::Fusible, valor), (Tipo::Resistencia, "10")]);
            b.une((0, 0), (1, 0)).une((1, 1), (2, 0)).une((2, 1), (0, 1));
            let i = b.i(&b.op(), "RF1");
            if valor.contains("fundido") {
                assert!(i < 1e-6, "{i}");
            } else {
                assert!((i - 10.0 / 10.05).abs() < 1e-3, "{i}");
            }
        }
    }

    #[test]
    fn el_pnp_prende_con_la_base_baja() {
        for (base, prende) in [("0", true), ("9", false)] {
            let mut b = Banco::nuevo(&[
                (Tipo::Fuente, "9"),
                (Tipo::Pnp, ""),
                (Tipo::Resistencia, "10k"),
                (Tipo::Fuente, base),
                (Tipo::Led, ""),
                (Tipo::Resistencia, "330"),
                (Tipo::Tierra, ""),
            ]);
            b.une((0, 1), (6, 0)).une((3, 1), (6, 0)).une((5, 1), (6, 0));
            b.une((0, 0), (1, 2)).une((1, 0), (2, 0)).une((2, 1), (3, 0)).une((1, 1), (4, 0)).une((4, 1), (5, 0));
            let i = b.i(&b.op(), "D1");
            assert_eq!(i > 5e-3, prende, "base {base}: {i}");
        }
    }

    #[test]
    fn las_compuertas_cumplen_su_tabla_de_verdad() {
        let tabla: [(Tipo, fn(bool, bool) -> bool); 4] = [
            (Tipo::And, |a, b| a && b),
            (Tipo::Nand, |a, b| !(a && b)),
            (Tipo::Or, |a, b| a || b),
            (Tipo::Not, |a, _| !a),
        ];
        for (tipo, regla) in tabla {
            for (a, bb) in [(false, false), (false, true), (true, false), (true, true)] {
                if tipo == Tipo::Not && bb {
                    continue;
                }
                let nivel = |x: bool| if x { "5" } else { "0" };
                let mut b = Banco::nuevo(&[(Tipo::Fuente, nivel(a)), (Tipo::Fuente, nivel(bb)), (tipo, "5"), (Tipo::Resistencia, "10k"), (Tipo::Tierra, "")]);
                b.une((0, 1), (4, 0)).une((1, 1), (4, 0)).une((3, 1), (4, 0));
                b.une((0, 0), (2, 0));
                let salida = if tipo == Tipo::Not { 1 } else { 2 };
                if tipo != Tipo::Not {
                    b.une((1, 0), (2, 1));
                }
                b.une((2, salida), (3, 0));
                let v = b.v(&b.op(), 3, 0);
                assert!((v - if regla(a, bb) { 5.0 } else { 0.0 }).abs() < 0.05, "{tipo:?} {a} {bb}: {v}");
            }
        }
    }

    #[test]
    fn el_rele_cierra_con_su_voltaje() {
        for (bobina, cierra) in [("5", true), ("2", false), ("12", true)] {
            let mut b = Banco::nuevo(&[(Tipo::Fuente, bobina), (Tipo::Rele, "5"), (Tipo::Fuente, "9"), (Tipo::Led, ""), (Tipo::Resistencia, "470"), (Tipo::Tierra, "")]);
            b.une((0, 0), (1, 0)).une((0, 1), (5, 0)).une((1, 1), (5, 0));
            b.une((2, 0), (1, 2)).une((1, 3), (3, 0)).une((3, 1), (4, 0)).une((4, 1), (5, 0)).une((2, 1), (5, 0));
            let i = b.i(&b.op(), "D1");
            assert_eq!(i > 5e-3, cierra, "bobina {bobina}: {i}");
        }
    }

    #[test]
    fn el_transformador_divide_entre_su_relacion() {
        for relacion in [1.0, 2.0, 4.0, 0.5] {
            let mut b = Banco::nuevo(&[(Tipo::Senoidal, "10 60"), (Tipo::Transformador, &format!("{relacion}")), (Tipo::Resistencia, "10k"), (Tipo::Tierra, "")]);
            b.une((0, 0), (1, 0)).une((0, 1), (3, 0)).une((1, 1), (3, 0));
            b.une((1, 2), (2, 0)).une((2, 1), (1, 3)).une((1, 3), (3, 0));
            let fasores = crate::circuito::dominio::fasores(&b.c, 60.0).unwrap();
            let salida = b.c.netlist().nodos[&b.e(2, 0)].clone();
            let (_, m, _) = fasores.iter().find(|(n, _, _)| *n == salida).unwrap();
            assert!((m - 10.0 / relacion).abs() / (10.0 / relacion) < 0.03, "{relacion}: {m}");
            assert!(b.v(&b.op(), 2, 0).abs() < 1e-3, "en DC no pasa nada");
        }
    }

    #[test]
    fn h_de_s_acepta_transformador_y_amperimetro() {
        let mut b = Banco::nuevo(&[(Tipo::Fuente, "5"), (Tipo::Amperimetro, ""), (Tipo::Transformador, "2"), (Tipo::Resistencia, "1k"), (Tipo::Tierra, "")]);
        b.une((0, 0), (1, 0)).une((1, 1), (2, 0)).une((0, 1), (4, 0)).une((2, 1), (4, 0));
        b.une((2, 2), (3, 0)).une((3, 1), (2, 3)).une((2, 3), (4, 0));
        let salida = b.c.netlist().nodos[&b.e(3, 0)].clone();
        let h = crate::circuito::dominio::transferencia(&b.c, &salida).unwrap();
        assert!(h.ganancia_dc.unwrap_or(0.0).abs() < 1e-6, "el transformador no deja pasar DC");
        assert!(!h.polos.is_empty());
    }

    #[test]
    fn el_electrolitico_tiene_su_polo_en_menos_uno_entre_rc() {
        for (r, cap) in [("1k", "100u"), ("10k", "10u"), ("470", "1m")] {
            let mut b = Banco::nuevo(&[(Tipo::Fuente, "5"), (Tipo::Resistencia, r), (Tipo::Electrolitico, cap)]);
            b.une((0, 0), (1, 0)).une((1, 1), (2, 0)).une((2, 1), (0, 1));
            let salida = b.c.netlist().nodos[&b.e(2, 0)].clone();
            let h = crate::circuito::dominio::transferencia(&b.c, &salida).unwrap();
            let esperado = -1.0 / (spice::valor(r).unwrap() * spice::valor(cap).unwrap());
            assert!((h.polos[0].0 / esperado - 1.0).abs() < 1e-6, "{r} {cap}: {:?}", h.polos);
        }
    }
}

#[cfg(test)]
mod guardar_y_escribir {
    use super::*;
    use crate::circuito::spice;

    #[test]
    fn guardar_y_cargar_deja_el_mismo_circuito() {
        for crear in [
            Circuito::ejemplo_led,
            Circuito::ejemplo_divisor,
            Circuito::ejemplo_filtro,
            Circuito::ejemplo_potenciometro,
            Circuito::ejemplo_transistor,
            Circuito::ejemplo_amplificador,
        ] {
            let original = crear();
            let texto = original.a_json().to_string();
            let copia = Circuito::de_json(&serde_json::from_str(&texto).unwrap()).unwrap();
            assert_eq!(copia.netlist().texto, original.netlist().texto);
            assert_eq!(copia.sonda, original.sonda);
            assert_eq!(copia.cables.len(), original.cables.len());
        }
    }

    #[test]
    fn una_netlist_escrita_se_arma_y_simula() {
        let casos: [(&str, &str, f64); 4] = [
            ("V1 a 0 10\nR1 a b 330\nR2 b 0 1k", "R2", 10.0 / 1330.0),
            ("V1 a 0 SIN(0 5 1k)\nR1 a b 1k\nC1 b 0 100n", "R1", 0.0),
            ("V1 a 0 9\nR1 a b 330\nD1 b 0 LED_AZUL", "D1", (9.0 - 3.0) / 330.0),
            ("V1 a 0 12\nR1 a b 1k\nD1 0 b DZ5_1", "R1", (12.0 - 5.1) / 1000.0),
        ];
        for (texto, medir, esperado) in casos {
            let c = Circuito::de_netlist(texto).unwrap();
            assert_eq!(c.componentes.iter().filter(|x| x.tipo != Tipo::Tierra).count(), texto.lines().count());
            let op = spice::operacion(&c.netlist().texto).unwrap();
            let i = op.corrientes.iter().find(|(n, _)| n.eq_ignore_ascii_case(medir)).map(|(_, i)| i.abs()).unwrap();
            if esperado > 0.0 {
                assert!((i - esperado).abs() / esperado < 0.08, "{texto}: {i} vs {esperado}");
            }
        }
        let azul = Circuito::de_netlist("V1 a 0 9\nR1 a b 330\nD1 b 0 LED_AZUL").unwrap();
        assert_eq!(azul.componentes.iter().find(|x| x.tipo == Tipo::Led).unwrap().opcion, "azul");
    }

    #[test]
    fn una_netlist_mal_escrita_da_un_error_claro() {
        assert!(Circuito::de_netlist("R1 a").unwrap_err().contains("faltan"));
        assert_eq!(Circuito::de_netlist("R1 a b").unwrap().componentes[0].valor, "1k");
        assert!(Circuito::de_netlist("X1 a b c").unwrap_err().contains("X1"));
        assert!(Circuito::de_netlist("  \n").unwrap_err().contains("vacía"));
    }

    #[test]
    fn el_arma_bonito_sin_encimones() {
        let casos = [
            "V1 a 0 9\nR1 a b 330\nRSW1 b c 1m\nD1 c 0 LED_ROJO",
            "V1 a 0 10\nR1 a b 1k\nR2 b c 470\nR3 c 0 330\nR4 b 0 2.2k",
            "V1 a 0 5\nR1 a b 1k\nR2 a b 2.2k\nR3 b 0 470\nC1 b 0 100n",
        ];
        for texto in casos {
            let c = Circuito::de_netlist(texto).unwrap();
            let grupos = c.grupos();
            let mut vistos: HashMap<(i32, i32), u32> = HashMap::new();
            for comp in &c.componentes {
                let otra = vistos.insert(comp.pos, comp.id);
                assert!(otra.is_none(), "{texto}: dos piezas encimadas en {:?}", comp.pos);
            }
            let mut patas: HashMap<(i32, i32), Extremo> = HashMap::new();
            for comp in &c.componentes {
                for pata in 0..comp.tipo.patas() {
                    if matches!(comp.tipo, Tipo::Nodo) {
                        continue;
                    }
                    let e = Extremo { id: comp.id, pata };
                    let pos = comp.pata(pata);
                    if let Some(otro) = patas.insert(pos, e) {
                        assert_eq!(
                            grupos.get(&e),
                            grupos.get(&otro),
                            "{texto}: pata de otro nodo en {pos:?}"
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod instrumentos {
    use super::*;

    fn serie(partes: &[(Tipo, &str)]) -> (Circuito, Vec<u32>) {
        let mut c = Circuito::default();
        let ids: Vec<u32> = partes
            .iter()
            .enumerate()
            .map(|(k, (t, v))| {
                let id = c.agregar(*t, (k as i32 * 6, 0), 0);
                c.valor(id, v);
                id
            })
            .collect();
        let e = |id, pata| Extremo { id, pata };
        for w in ids.windows(2) {
            c.conectar(e(w[0], if w[0] == ids[0] { 0 } else { 1 }), e(w[1], 0));
        }
        c.conectar(e(*ids.last().unwrap(), 1), e(ids[0], 1));
        (c, ids)
    }

    #[test]
    fn avisa_del_voltimetro_en_serie_y_del_amperimetro_en_paralelo() {
        for r in ["470", "1k", "10k"] {
            let (c, _) = serie(&[(Tipo::Fuente, "15"), (Tipo::Resistencia, r), (Tipo::Voltimetro, ""), (Tipo::Led, "")]);
            assert_eq!(c.instrumentos_mal_puestos().len(), 1, "voltímetro en serie con {r}");
            let (mut c, ids) = serie(&[(Tipo::Fuente, "15"), (Tipo::Resistencia, r), (Tipo::Led, "")]);
            let vm = c.agregar(Tipo::Voltimetro, (0, 8), 0);
            c.conectar(Extremo { id: vm, pata: 0 }, Extremo { id: ids[1], pata: 0 });
            c.conectar(Extremo { id: vm, pata: 1 }, Extremo { id: ids[1], pata: 1 });
            assert!(c.instrumentos_mal_puestos().is_empty(), "voltímetro en paralelo con {r}");
            let (c, _) = serie(&[(Tipo::Fuente, "15"), (Tipo::Amperimetro, ""), (Tipo::Resistencia, r)]);
            assert!(c.instrumentos_mal_puestos().is_empty(), "amperímetro en serie con {r}");
            let (mut c, ids) = serie(&[(Tipo::Fuente, "15"), (Tipo::Resistencia, r), (Tipo::Resistencia, "1k")]);
            let am = c.agregar(Tipo::Amperimetro, (0, 8), 0);
            c.conectar(Extremo { id: am, pata: 0 }, Extremo { id: ids[2], pata: 0 });
            c.conectar(Extremo { id: am, pata: 1 }, Extremo { id: ids[2], pata: 1 });
            assert_eq!(c.instrumentos_mal_puestos().len(), 1, "amperímetro en paralelo con {r}");
        }
    }
}

#[cfg(test)]
mod quitar_nodos {
    use super::*;

    #[test]
    fn un_punto_en_linea_recta_sobra() {
        let mut c = Circuito::default();
        let a = c.agregar(Tipo::Nodo, (0, 0), 0);
        let b = c.agregar(Tipo::Nodo, (10, 0), 0);
        let n = c.agregar(Tipo::Nodo, (4, 0), 0);
        c.conectar(Extremo { id: a, pata: 0 }, Extremo { id: n, pata: 0 });
        c.conectar(Extremo { id: n, pata: 0 }, Extremo { id: b, pata: 0 });
        assert!(c.nodo_sobra(n));
        c.componentes.iter_mut().find(|x| x.id == n).unwrap().pos = (4, 3);
        assert!(!c.nodo_sobra(n), "doblado no sobra");
        let d = c.agregar(Tipo::Nodo, (4, 9), 0);
        c.componentes.iter_mut().find(|x| x.id == n).unwrap().pos = (4, 0);
        c.conectar(Extremo { id: n, pata: 0 }, Extremo { id: d, pata: 0 });
        assert!(!c.nodo_sobra(n), "con tres cables es una unión de verdad");
    }

    #[test]
    fn las_compuertas_se_acomodan_por_columnas() {
        let c = Circuito::de_netlist("VIN1 a 0 1\nVIN2 b 0 0\nAND1 a b c\nNOT1 c d\nR1 d 0 1k").unwrap();
        let x = |n: &str| c.componentes.iter().find(|k| k.nombre == n).unwrap().pos.0;
        assert!(x("IN1") < x("AND1") && x("AND1") < x("NOT1") && x("NOT1") < x("R1"));
        let mut nodos: Vec<String> = c.netlist().nodos.into_values().collect();
        nodos.sort();
        nodos.dedup();
        assert_eq!(nodos.len(), 5, "{nodos:?}");
    }

    #[test]
    fn lo_agregado_no_se_amontona() {
        let mut c = Circuito::ejemplo_divisor();
        for k in 1..=5 {
            let mut t = c.netlist().texto;
            let r1 = t.lines().find(|l| l.starts_with("R1 ")).unwrap().split_whitespace().skip(1).take(2).collect::<Vec<_>>().join(" ");
            t.push_str(&format!("\n* pieza D{k} {r1} LED_ROJO\nD{k} {r1} LED_ROJO\n"));
            c.aplicar(&t);
        }
        let reales: Vec<&Componente> = c.componentes.iter().filter(|x| !matches!(x.tipo, Tipo::Nodo | Tipo::Tierra)).collect();
        assert_eq!(reales.iter().filter(|x| x.tipo == Tipo::Led).count(), 5);
        for (i, a) in reales.iter().enumerate() {
            for b in &reales[i + 1..] {
                let (pa, pb) = ((0..a.tipo.patas()).map(|k| a.pata(k)).collect::<Vec<_>>(), (0..b.tipo.patas()).map(|k| b.pata(k)).collect::<Vec<_>>());
                assert!(pa.iter().all(|p| !pb.contains(p)), "{} y {} se enciman", a.nombre, b.nombre);
            }
        }
    }

    #[test]
    fn juntar_pone_el_otro_circuito_a_un_lado() {
        let mut c = Circuito::ejemplo_divisor();
        let antes = c.componentes.len();
        let derecha = c.componentes.iter().flat_map(|k| (0..k.tipo.patas()).map(|p| k.pata(p).0)).max().unwrap();
        c.juntar(&Circuito::ejemplo_divisor());
        assert_eq!(c.componentes.len(), 2 * antes);
        let nuevos = &c.componentes[antes..];
        assert!(nuevos.iter().all(|k| k.pos.0 > derecha));
        let mut nombres: Vec<&str> = c.componentes.iter().filter(|k| k.tipo != Tipo::Nodo).map(|k| k.nombre.as_str()).collect();
        let total = nombres.len();
        nombres.sort();
        nombres.dedup();
        assert_eq!(nombres.len(), total, "nombres repetidos");
        assert!(c.netlist().texto.lines().filter(|l| l.starts_with('V')).count() == 2);
    }

    #[test]
    fn nombres_comunes_no_se_confunden_con_piezas_especiales() {
        let tipo = |l: &str| Circuito::pieza(l).map(|p| p.tipo);
        assert_eq!(tipo("VIN in 0 SIN(0 1 1k)"), Ok(Tipo::Senoidal));
        assert_eq!(tipo("VIN in 0 9"), Ok(Tipo::Fuente));
        assert_eq!(tipo("VMAIN n1 0 9"), Ok(Tipo::Fuente));
        assert_eq!(tipo("RVAR n1 n2 1k"), Ok(Tipo::Resistencia));
        assert_eq!(tipo("VIN1 a 0 1"), Ok(Tipo::Logica));
        assert_eq!(tipo("IN2 a 0"), Ok(Tipo::Logica));
        assert_eq!(tipo("VM1 a b"), Ok(Tipo::Voltimetro));
        assert_eq!(tipo("RV1 a 0 b 10k 50"), Ok(Tipo::Potenciometro));
    }

    #[test]
    fn nombres_propios_y_repetidos_se_numeran() {
        let c = Circuito::de_netlist("V1 n1 0 15\nSW1 n1 n2 1m ; cerrado\nRlimit n2 n3 1k ; limita\nRlimit n3 0 2k\nR1 n2 0 1k\nR1 n3 0 1k").unwrap();
        let nombres: Vec<&str> = c.componentes.iter().filter(|k| k.tipo != Tipo::Tierra).map(|k| k.nombre.as_str()).collect();
        assert_eq!(nombres, ["V1", "SW1", "Rlimit", "Rlimit2", "R1", "R2"]);
        assert_eq!(c.componentes.iter().find(|k| k.nombre == "SW1").unwrap().valor, "cerrado");
        assert_eq!(c.componentes.iter().find(|k| k.nombre == "Rlimit").unwrap().valor, "1k");
    }

    #[test]
    fn acomodar_no_cambia_el_circuito() {
        for texto in [
            "VCC n1 0 9\nCIN n2 n3 10u\nR1 n1 n3 47k\nR2 n3 0 10k\nRC n1 n4 1k\nRE n5 0 220\nCE n5 0 100u\nQ1 n4 n3 n5 2N2222\nRLED n4 n6 330\nD1 n6 0 LED_ROJO\nV1 n2 0 SIN(0 0.03 1k)",
            "V1 n0 0 9\nSW1 n0 n1 cerrado\nRV1 n1 0 n2 10k 50\nR1 n2 n3 470\nD1 n3 0 LED_ROJO\nC1 n3 0 100u",
            "VIN1 a 0 1\nVIN2 b 0 0\nAND1 a b c\nNOT1 c d\nR1 d 0 1k",
        ] {
            let mut c = Circuito::de_netlist(texto).unwrap();
            c.componentes.iter_mut().for_each(|k| k.pos = (k.pos.0 * 3 + 7, k.pos.1 - 5));
            let antes = spice::operacion(&c.netlist().texto).unwrap();
            let ids: Vec<(u32, String)> = c.componentes.iter().filter(|k| !matches!(k.tipo, Tipo::Nodo | Tipo::Tierra)).map(|k| (k.id, k.nombre.clone())).collect();
            let nuevo = c.acomodado().unwrap();
            let despues = spice::operacion(&nuevo.netlist().texto).unwrap();
            let mut v1: Vec<String> = antes.corrientes.iter().map(|(n, i)| format!("{n} {:.6}", i.abs())).collect();
            let mut v2: Vec<String> = despues.corrientes.iter().filter(|(n, _)| !n.starts_with("VCABLE")).map(|(n, i)| format!("{n} {:.6}", i.abs())).collect();
            v1.sort();
            v2.sort();
            assert_eq!(v1, v2, "{texto}");
            for (id, nombre) in ids {
                assert!(nuevo.componentes.iter().any(|k| k.id == id && k.nombre == nombre), "{nombre} cambió de id");
            }
            assert!(!nuevo.uniones_falsas() || texto.contains("AND1"), "{texto}");
        }
    }

    #[test]
    fn partir_un_cable_no_cambia_el_circuito() {
        let mut c = Circuito::ejemplo_divisor();
        let antes = c.netlist().texto;
        let par = c.cables[0];
        let punto = c.partir_cable(par, (30, 30));
        assert_eq!(c.netlist().texto, antes);
        assert_eq!(c.cables.iter().filter(|(a, b)| *a == punto || *b == punto).count(), 2);
        c.quitar_y_unir(punto.id);
        assert_eq!(c.netlist().texto, antes);
    }

    #[test]
    fn quitar_un_punto_de_union_endereza_el_cable() {
        let mut c = Circuito::ejemplo_divisor();
        let (a, b) = c.cables.remove(0);
        let n = c.agregar(Tipo::Nodo, (30, 30), 0);
        c.conectar(a, Extremo { id: n, pata: 0 });
        c.conectar(Extremo { id: n, pata: 0 }, b);
        let antes = c.netlist().texto;
        c.quitar_y_unir(n);
        assert!(c.componente(n).is_none());
        assert!(c.cables.contains(&(a, b)) || c.cables.contains(&(b, a)));
        assert_eq!(c.netlist().texto, antes);
    }
}

#[cfg(test)]
mod agregar_por_texto {
    use super::*;

    fn nodos_de(c: &Circuito, nombre: &str) -> (String, String) {
        let t = c.netlist().texto;
        let l = t.lines().find(|l| l.split_whitespace().next() == Some(nombre)).unwrap().to_string();
        let p: Vec<&str> = l.split_whitespace().collect();
        (p[1].to_string(), p[2].to_string())
    }

    #[test]
    fn una_linea_nueva_aparece_conectada_en_paralelo() {
        for (linea, tipo) in [("D2 {a} {b} LED_VERDE", Tipo::Led), ("R9 {a} {b} 2.2k", Tipo::Resistencia), ("C1 {a} {b} 10u", Tipo::Capacitor), ("D3 {a} {b} DZ5_1", Tipo::Zener)] {
            let mut c = Circuito::ejemplo_led();
            let antes = c.componentes.iter().filter(|x| x.tipo != Tipo::Tierra).count();
            let (a, b) = nodos_de(&c, "R1");
            let mut texto = c.netlist().texto;
            let nueva = linea.replace("{a}", &a).replace("{b}", &b);
            texto.push_str(&format!("\n{nueva}\n"));
            c.aplicar(&texto);
            assert_eq!(c.componentes.iter().filter(|x| x.tipo != Tipo::Tierra).count(), antes + 1, "{linea}");
            let nombre = nueva.split_whitespace().next().unwrap();
            let pieza = c.componentes.iter().find(|x| x.nombre == nombre).unwrap();
            assert_eq!(pieza.tipo, tipo);
            let (na, nb) = nodos_de(&c, nombre);
            let (ra, rb) = nodos_de(&c, "R1");
            assert_eq!((na, nb), (ra, rb), "{linea} quedó en paralelo con R1");
            assert!(c.componentes.iter().filter(|x| x.id != pieza.id).all(|x| x.pos != pieza.pos), "no se encima");
        }
        let mut c = Circuito::ejemplo_led();
        let antes = c.componentes.len();
        c.aplicar("R1 n1 n2 330\nR7 nada otro 1k\nD1 n1 n2 LED_VERDE");
        assert_eq!(c.componentes.iter().find(|x| x.nombre == "D1").unwrap().opcion, "verde");
        assert_eq!(c.componentes.len(), antes, "nodos que no existen no agregan nada");
        let (a, b) = nodos_de(&c, "R1");
        let mut texto = c.netlist().texto;
        texto.push_str(&format!("\nSW1 {a} {b} cerrado\n"));
        c.aplicar(&texto);
        let sw = c.componentes.iter().find(|x| x.nombre == "SW1").expect("se agrega el interruptor");
        assert_eq!((sw.tipo, sw.valor.as_str()), (Tipo::Interruptor, "cerrado"));
        assert!(c.netlist().texto.contains(&format!("RSW1 {a} {b} 1m")));
        c.aplicar(&format!("RSW1 {a} {b} 1G"));
        assert_eq!(c.componentes.iter().find(|x| x.nombre == "SW1").unwrap().valor, "abierto");
        let rehecho = Circuito::de_netlist("V1 n1 0 5\nRSW1 n1 n2 1m\nR1 n2 0 1k").unwrap();
        let sw = rehecho.componentes.iter().find(|x| x.tipo == Tipo::Interruptor).expect("RSW se lee como interruptor");
        assert_eq!((sw.nombre.as_str(), sw.valor.as_str()), ("SW1", "cerrado"));
        assert!(rehecho.netlist().texto.contains("RSW1"));
    }
}

#[cfg(test)]
mod transformador {
    #[test]
    fn el_foco_cuenta_para_la_duracion() {
        use super::*;
        let mut c = Circuito::default();
        let cap = c.agregar(Tipo::Capacitor, (0, 0), 0);
        let f = c.agregar(Tipo::Foco, (5, 0), 0);
        c.valor(cap, "100u");
        c.valor(f, "12 5");
        let d = c.duracion_transitorio().unwrap();
        assert!((d - 3.0 * 100e-6 * 28.8).abs() < 1e-5, "{d}");
    }

    #[test]
    fn el_rl_usa_la_resistencia_mas_chica() {
        use super::*;
        let mut c = Circuito::default();
        let l = c.agregar(Tipo::Inductor, (0, 0), 0);
        let r1 = c.agregar(Tipo::Resistencia, (5, 0), 0);
        let r2 = c.agregar(Tipo::Resistencia, (10, 0), 0);
        c.valor(l, "1");
        c.valor(r1, "10");
        c.valor(r2, "1meg");
        let d = c.duracion_transitorio().unwrap();
        assert!((d - 0.3).abs() < 1e-9, "{d}");
    }

    #[test]
    fn vueltas_primario_y_secundario() {
        use super::relacion_transformador as r;
        assert_eq!(r("200:100"), 2.0);
        assert_eq!(r("100 : 400"), 0.25);
        assert_eq!(r("1k:50"), 20.0);
        assert_eq!(r("3"), 3.0);
        assert_eq!(r(""), 2.0);
        assert_eq!(r("5:0"), 5.0);
    }
}

#[cfg(test)]
mod cualquier_pieza_por_texto {
    use super::*;

    fn nodos_de(c: &Circuito, id: u32) -> Vec<String> {
        let red = c.netlist().nodos;
        (0..c.componente(id).unwrap().tipo.patas()).map(|p| red.get(&Extremo { id, pata: p }).cloned().unwrap_or_default()).collect()
    }

    #[test]
    fn cada_tipo_se_agrega_conectado() {
        let casos: &[(&str, Tipo, &str, &[&str])] = &[
            ("LP1 n1 0 12 5", Tipo::Foco, "12 5", &["n1", "0"]),
            ("F1 n2 0 0.5", Tipo::Fusible, "0.5", &["n2", "0"]),
            ("AM1 n1 n2", Tipo::Amperimetro, "", &["n1", "n2"]),
            ("VM1 n2 0", Tipo::Voltimetro, "", &["n2", "0"]),
            ("CE1 n1 0 470u", Tipo::Electrolitico, "470u", &["n1", "0"]),
            ("SW1 n1 n2 cerrado", Tipo::Interruptor, "cerrado", &["n1", "n2"]),
            ("RV1 n1 0 n2 10k 30", Tipo::Potenciometro, "10k 30", &["n1", "0", "n2"]),
            ("Q1 n1 n2 0 QNPN", Tipo::Transistor, "2N2222", &["n2", "n1", "0"]),
            ("Q2 n1 n2 0 QPNP", Tipo::Pnp, "2N3906", &["n2", "n1", "0"]),
            ("U1 n2 0 n1 12", Tipo::OpAmp, "12", &["n2", "0", "n1"]),
            ("AND1 n1 n2 0", Tipo::And, "5", &["n1", "n2", "0"]),
            ("NAND1 n1 n2 0", Tipo::Nand, "5", &["n1", "n2", "0"]),
            ("OR1 n1 n2 0", Tipo::Or, "5", &["n1", "n2", "0"]),
            ("NOT1 n1 n2", Tipo::Not, "5", &["n1", "n2"]),
            ("K1 n1 0 n2 0 5", Tipo::Rele, "5", &["n1", "0", "n2", "0"]),
            ("T1 n1 0 n2 0 200:50", Tipo::Transformador, "200:50", &["n1", "0", "n2", "0"]),
            ("L1 n1 n2 10m", Tipo::Inductor, "10m", &["n1", "n2"]),
            ("V2 n2 0 SIN(0 3 50)", Tipo::Senoidal, "3 50", &["n2", "0"]),
        ];
        for (linea, tipo, valor, esperados) in casos {
            let mut c = Circuito::ejemplo_led();
            let antes = c.componentes.iter().filter(|x| x.tipo != Tipo::Tierra).count();
            let mut texto = c.netlist().texto;
            texto.push_str(&format!("\n{linea}\n"));
            c.aplicar(&texto);
            assert_eq!(c.componentes.iter().filter(|x| x.tipo != Tipo::Tierra).count(), antes + 1, "{linea}");
            let nombre = linea.split_whitespace().next().unwrap();
            let p = c.componentes.iter().find(|x| x.nombre == nombre).unwrap_or_else(|| panic!("{linea}"));
            assert_eq!((p.tipo, p.valor.as_str()), (*tipo, *valor), "{linea}");
            assert_eq!(nodos_de(&c, p.id), esperados.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "{linea}");
        }
    }

    #[test]
    fn cambiar_el_valor_de_una_pieza_especial_desde_texto() {
        let mut c = Circuito::ejemplo_led();
        let mut texto = c.netlist().texto;
        texto.push_str("\nLP1 n1 0 12 5\n");
        c.aplicar(&texto);
        c.aplicar("LP1 n1 0 24 10");
        assert_eq!(c.componentes.iter().find(|x| x.nombre == "LP1").unwrap().valor, "24 10");
        assert!(Circuito::pieza("ZZ1 a b").is_err());
        assert!(Circuito::pieza("T1 a b 2").unwrap_err().contains("primario"));
    }
}

#[cfg(test)]
mod autocompletado {
    use super::*;

    fn primera(c: &Circuito, linea: &str) -> Vec<String> {
        c.autocompletar(linea, &c.netlist().texto).1.into_iter().map(|s| s.insertar).collect()
    }

    #[test]
    fn sugiere_tipo_nodos_y_valor_segun_el_circuito() {
        let c = Circuito::ejemplo_led();
        assert_eq!(primera(&c, "T")[0], "T1 ");
        assert_eq!(primera(&c, "R")[0], "R2 ", "R1 ya existe");
        assert!(primera(&c, "").len() >= 20);
        assert_eq!(primera(&c, "T1 "), vec!["0 ", "n1 ", "n2 "]);
        assert_eq!(primera(&c, "T1 n"), vec!["n1 ", "n2 "]);
        assert!(c.autocompletar("T1 n1 0 n2 0 ", "").1[0].insertar.contains("200:100"));
        assert_eq!(primera(&c, "D2 n1 n2 LED_V"), vec!["LED_VERDE"]);
        assert!(c.autocompletar("T1 n", "").1[0].etiqueta.contains("primario"));
        assert_eq!(c.autocompletar("T1 n", "").0, 1, "reemplaza lo que ya escribiste");
        assert!(primera(&c, "R2 n1 n2 1k ").is_empty());
        assert!(!primera(&c, "R2 0 ").contains(&"0 ".to_string()), "no repite el nodo de la otra patita");
    }
}

#[cfg(test)]
mod potencia_por_texto {
    use super::*;

    #[test]
    fn la_potencia_viaja_en_el_netlist_y_se_lee_de_vuelta() {
        let mut c = Circuito::ejemplo_led();
        assert!(!c.netlist().texto.contains("aguanta"), "lo de fábrica no se escribe");
        c.componentes.iter_mut().find(|x| x.nombre == "R1").unwrap().opcion = "1 W".into();
        assert!(c.netlist().texto.contains("* aguanta R1 1"));
        c.aplicar("* aguanta R1 0.5");
        assert_eq!(c.componentes.iter().find(|x| x.nombre == "R1").unwrap().opcion, "½ W");
    }
}


#[cfg(test)]
mod varias_tierras {
    use super::*;

    #[test]
    fn cada_simbolo_de_tierra_es_el_mismo_nodo_0() {
        let mut c = Circuito::default();
        let v = c.agregar(Tipo::Fuente, (0, 0), 1);
        let r1 = c.agregar(Tipo::Resistencia, (3, 0), 0);
        let r2 = c.agregar(Tipo::Resistencia, (8, 0), 1);
        let t1 = c.agregar(Tipo::Tierra, (0, 6), 1);
        let t2 = c.agregar(Tipo::Tierra, (8, 6), 1);
        c.valor(v, "10");
        let e = |id, pata| Extremo { id, pata };
        c.conectar(e(v, 0), e(r1, 0));
        c.conectar(e(r1, 1), e(r2, 0));
        c.conectar(e(v, 1), e(t1, 0));
        c.conectar(e(r2, 1), e(t2, 0));
        let red = c.netlist().texto;
        assert!(red.lines().any(|l| l.starts_with("R2 ") && l.split_whitespace().nth(2) == Some("0")), "{red}");
        let op = crate::circuito::spice::operacion(&red).unwrap();
        let v2 = op.voltajes.iter().find(|(n, _)| n == "n2").map(|(_, v)| *v).unwrap();
        assert!((v2 - 5.0).abs() < 0.01, "{v2} {red}");
    }
}

#[cfg(test)]
mod entrada_logica {
    use super::*;

    #[test]
    fn la_entrada_logica_da_5_o_0_volts_y_maneja_una_compuerta() {
        for (valor, esperado) in [("1", 5.0), ("0", 0.0)] {
            let mut c = Circuito::default();
            let a = c.agregar(Tipo::Logica, (0, 0), 0);
            let b = c.agregar(Tipo::Logica, (0, 4), 0);
            let n = c.agregar(Tipo::Not, (4, 0), 0);
            let r = c.agregar(Tipo::Resistencia, (10, 0), 1);
            let t = c.agregar(Tipo::Tierra, (10, 6), 1);
            c.valor(a, valor);
            c.valor(b, "1");
            let e = |id, pata| Extremo { id, pata };
            c.conectar(e(a, 0), e(n, 0));
            c.conectar(e(n, 1), e(r, 0));
            c.conectar(e(r, 1), e(t, 0));
            let red = c.netlist().texto;
            assert!(red.contains(&format!("VIN1 n1 0 {}", esperado as i32)), "{red}");
            let op = spice::operacion(&red).unwrap();
            let nodo_salida = c.netlist().nodos[&e(n, 1)].clone();
            let salida = op.voltajes.iter().find(|(nodo, _)| *nodo == nodo_salida).map(|(_, v)| *v).unwrap();
            assert!((salida - (5.0 - esperado)).abs() < 0.1, "NOT de {valor} da {salida}");
        }
        assert_eq!(Circuito::pieza("VIN1 n1 0 0").unwrap().valor, "0");
        assert_eq!(Circuito::pieza("VIN1 n1 0 5").unwrap().valor, "1");
        let p = Circuito::pieza("IN2 n3 0").unwrap();
        assert_eq!((p.tipo, p.nombre.as_str(), p.valor.as_str(), p.nodos.len()), (Tipo::Logica, "IN2", "0", 1));
    }
}
