use std::f32::consts::PI;

use eframe::egui::{
    self, Color32, ColorImage, Mesh, Pos2, Rect, Shape, TextureHandle,
    TextureOptions, Vec2, epaint::Vertex,
};

use crate::estilo::{self, ruido};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vuelo {
    Arrugar,
    Avanzar,
    Regresar,
    Sobre,
}

pub struct Pagina {
    frente: TextureHandle,
    debajo: Option<TextureHandle>,
    rect: Rect,
    destino: Option<Pos2>,
    inicio: f64,
    vuelo: Vuelo,
    derecha: bool,
}

const COLUMNAS: usize = 18;
const FILAS: usize = 22;

#[derive(Clone, Copy)]
struct P3 {
    x: f32,
    y: f32,
    z: f32,
}

impl P3 {
    fn menos(self, o: P3) -> P3 {
        P3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    fn cruz(self, o: P3) -> P3 {
        P3 { x: self.y * o.z - self.z * o.y, y: self.z * o.x - self.x * o.z, z: self.x * o.y - self.y * o.x }
    }
    fn largo(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

fn girar_en_eje(p: P3, origen: P3, eje: P3, angulo: f32) -> P3 {
    let v = p.menos(origen);
    let (s, c) = angulo.sin_cos();
    let punto = eje.x * v.x + eje.y * v.y + eje.z * v.z;
    let cruz = eje.cruz(v);
    P3 {
        x: origen.x + v.x * c + cruz.x * s + eje.x * punto * (1.0 - c),
        y: origen.y + v.y * c + cruz.y * s + eje.y * punto * (1.0 - c),
        z: origen.z + v.z * c + cruz.z * s + eje.z * punto * (1.0 - c),
    }
}

impl Pagina {
    pub fn nueva(ctx: &egui::Context, imagen: &ColorImage, rect: Rect, vuelo: Vuelo, inicio: f64) -> Self {
        let rect = Self::recortable(ctx, imagen, rect);
        let frente = ctx.load_texture("pagina", imagen.region(&rect, Some(ctx.pixels_per_point())), TextureOptions::LINEAR);
        Pagina { frente, debajo: None, rect, destino: None, inicio, vuelo, derecha: false }
    }

    pub fn con_debajo(mut self, ctx: &egui::Context, imagen: &ColorImage) -> Self {
        self.debajo = Some(ctx.load_texture("debajo", imagen.region(&self.rect, Some(ctx.pixels_per_point())), TextureOptions::LINEAR));
        self
    }

    fn recortable(ctx: &egui::Context, imagen: &ColorImage, rect: Rect) -> Rect {
        let pantalla = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(imagen.width() as f32, imagen.height() as f32) / ctx.pixels_per_point(),
        );
        rect.intersect(pantalla)
    }

    pub fn con_destino(mut self, destino: Pos2) -> Self {
        self.destino = Some(destino);
        self
    }

    pub fn con_espiral_a_la_derecha(mut self, derecha: bool) -> Self {
        self.derecha = derecha;
        self
    }

    pub fn duracion(&self) -> f64 {
        match self.vuelo {
            Vuelo::Arrugar => 2.1,
            Vuelo::Avanzar | Vuelo::Regresar => 1.4,
            Vuelo::Sobre => 1.95,
        }
    }

    pub fn terminada(&self, ahora: f64) -> bool {
        ahora - self.inicio > self.duracion()
    }

    pub fn dibujar(&self, pintor: &egui::Painter, ahora: f64) {
        let s = (ahora - self.inicio) as f32;
        let ctx = pintor.ctx();
        let pintor = pintor.clone();
        match self.vuelo {
            Vuelo::Arrugar => self.arrugar(&pintor, s),
            Vuelo::Sobre => self.sobre(&pintor, s),
            Vuelo::Avanzar => self.voltear(&pintor, (s / 1.4).clamp(0.0, 1.0)),
            Vuelo::Regresar => {
                if let Some(debajo) = &self.debajo {
                    pintor.image(debajo.id(), self.rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                self.voltear(&pintor, 1.0 - (s / 1.4).clamp(0.0, 1.0));
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(15));
    }

    fn plano(&self) -> Vec<P3> {
        let r = self.rect;
        let mut puntos = Vec::with_capacity((COLUMNAS + 1) * (FILAS + 1));
        for j in 0..=FILAS {
            for i in 0..=COLUMNAS {
                puntos.push(P3 {
                    x: r.left() + r.width() * i as f32 / COLUMNAS as f32,
                    y: r.top() + r.height() * j as f32 / FILAS as f32,
                    z: 0.0,
                });
            }
        }
        puntos
    }

    fn pintar(&self, pintor: &egui::Painter, puntos: &[P3], centro: Pos2, luz: P3, focal: f32, sombra: Option<Vec2>) {
        if let Some(corrido) = sombra {
            let mut m = Mesh::default();
            for p in puntos {
                m.vertices.push(Vertex { pos: Pos2::new(p.x, p.y) + corrido * (0.3 + p.z / 120.0), uv: egui::epaint::WHITE_UV, color: Color32::from_black_alpha(30) });
            }
            for j in 0..FILAS {
                for i in 0..COLUMNAS {
                    let a = (j * (COLUMNAS + 1) + i) as u32;
                    let c = a + (COLUMNAS + 1) as u32;
                    m.add_triangle(a, a + 1, c + 1);
                    m.add_triangle(a, c + 1, c);
                }
            }
            pintor.add(Shape::mesh(m));
        }
        let proyectar = |p: P3| {
            let k = focal / (focal - p.z).max(focal * 0.3);
            Pos2::new(centro.x + (p.x - centro.x) * k, centro.y + (p.y - centro.y) * k)
        };
        let mut triangulos: Vec<(f32, [usize; 3], [Pos2; 3])> = Vec::with_capacity(COLUMNAS * FILAS * 2);
        let indice = |i: usize, j: usize| j * (COLUMNAS + 1) + i;
        let uv = |k: usize| Pos2::new((k % (COLUMNAS + 1)) as f32 / COLUMNAS as f32, (k / (COLUMNAS + 1)) as f32 / FILAS as f32);
        for j in 0..FILAS {
            for i in 0..COLUMNAS {
                let (a, b, c, d) = (indice(i, j), indice(i + 1, j), indice(i, j + 1), indice(i + 1, j + 1));
                for tri in [[a, b, d], [a, d, c]] {
                    let profundidad = (puntos[tri[0]].z + puntos[tri[1]].z + puntos[tri[2]].z) / 3.0;
                    triangulos.push((profundidad, tri, [uv(tri[0]), uv(tri[1]), uv(tri[2])]));
                }
            }
        }
        triangulos.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut lotes: Vec<(bool, Mesh)> = Vec::new();
        let luz_n = luz.largo().max(1e-6);
        let plano_n = (luz.z / luz_n).abs().max(0.2);
        for (_, tri, uvs) in triangulos {
            let (p0, p1, p2) = (puntos[tri[0]], puntos[tri[1]], puntos[tri[2]]);
            let normal = p1.menos(p0).cruz(p2.menos(p0));
            let n = normal.largo().max(1e-6);
            let de_frente = normal.z >= 0.0;
            let directa = ((normal.x * luz.x + normal.y * luz.y + normal.z * luz.z) / (n * luz_n)).abs();
            let brillo = (directa / plano_n).clamp(0.4, 1.0);
            let color = if de_frente {
                let b = (brillo * 255.0) as u8;
                Color32::from_rgb(b, b, b)
            } else {
                {
                    let f = 0.78 + 0.22 * brillo;
                    let [r, g, b, _] = estilo::PAPEL_CLARO.to_array();
                    Color32::from_rgb((r as f32 * f) as u8, (g as f32 * f) as u8, (b as f32 * f) as u8)
                }
            };
            if lotes.last().is_none_or(|(f, _)| *f != de_frente) {
                lotes.push((de_frente, if de_frente { Mesh::with_texture(self.frente.id()) } else { Mesh::default() }));
            }
            let Some((_, malla)) = lotes.last_mut() else { continue };
            let base = malla.vertices.len() as u32;
            for (p, uv) in [p0, p1, p2].into_iter().zip(uvs) {
                malla.vertices.push(Vertex { pos: proyectar(p), uv: if de_frente { uv } else { egui::epaint::WHITE_UV }, color });
            }
            malla.add_triangle(base, base + 1, base + 2);
        }
        for (_, m) in lotes {
            pintor.add(Shape::mesh(m));
        }
    }

    fn arrugar(&self, pintor: &egui::Painter, s: f32) {
        let r = self.rect;
        let mut puntos = self.plano();
        let agarre = estilo::escalon(s / 0.18);
        for p in puntos.iter_mut() {
            p.z += 40.0 * agarre;
        }
        let tamano = r.width().min(r.height());
        let mut centro = r.center();
        let pliegues = 4u32;
        for k in 0..pliegues {
            let inicio = 0.15 + k as f32 * 0.2;
            let avance = estilo::escalon((s - inicio) / 0.24);
            if avance <= 0.0 {
                break;
            }
            let (mut minimo, mut maximo) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
            for p in &puntos {
                minimo = minimo.min(Vec2::new(p.x, p.y));
                maximo = maximo.max(Vec2::new(p.x, p.y));
            }
            let caja = maximo - minimo;
            let angulo_linea = if caja.x > caja.y { PI / 2.0 } else { 0.0 } + ruido(k * 31 + 3) * 0.3;
            let eje = P3 { x: angulo_linea.cos(), y: angulo_linea.sin(), z: 0.0 };
            let por = P3 { x: centro.x + ruido(k * 31 + 5) * tamano * 0.06, y: centro.y + ruido(k * 31 + 6) * tamano * 0.06, z: 40.0 * agarre + k as f32 * 2.0 };
            let normal_linea = Vec2::new(-eje.y, eje.x);
            let lado = if ruido(k * 31 + 7) > 0.0 { 1.0 } else { -1.0 };
            for p in puntos.iter_mut() {
                let d = (Vec2::new(p.x - por.x, p.y - por.y)).dot(normal_linea) * lado;
                if d > 0.0 {
                    *p = girar_en_eje(*p, por, eje, lado * avance * PI * 0.97);
                    p.z += 1.5 * avance;
                }
            }
            let (mut sx, mut sy) = (0.0, 0.0);
            for p in &puntos {
                sx += p.x;
                sy += p.y;
            }
            let medio = Pos2::new(sx / puntos.len() as f32, sy / puntos.len() as f32);
            let regreso = (r.center() - medio) * avance;
            for p in puntos.iter_mut() {
                p.x += regreso.x;
                p.y += regreso.y;
            }
            centro = medio + regreso;
        }
        let apretar = estilo::escalon((s - 1.0) / 0.3);
        let radio = (tamano * 0.09).max(26.0);
        if apretar > 0.0 {
            for (k, p) in puntos.iter_mut().enumerate() {
                let k = k as u32;
                let d = Vec2::new(p.x - centro.x, p.y - centro.y);
                let meta = d.normalized() * radio * (0.55 + 0.45 * ruido(k * 3 + 1).abs());
                let bulto = radio * 0.7 * ruido(k * 3 + 2);
                p.x += (centro.x + meta.x - p.x) * apretar;
                p.y += (centro.y + meta.y - p.y) * apretar;
                p.z += (40.0 + bulto - p.z) * apretar;
            }
        }
        let vuelo = (s - 1.3).max(0.0);
        if vuelo > 0.0 {
            let salto = Vec2::new(320.0 * vuelo, -380.0 * vuelo + 0.5 * 2800.0 * vuelo * vuelo);
            let giro = vuelo * 10.0;
            let (sn, cs) = giro.sin_cos();
            for p in puntos.iter_mut() {
                let (dx, dy) = (p.x - centro.x, p.y - centro.y);
                p.x = centro.x + dx * cs - dy * sn + salto.x;
                p.y = centro.y + dx * sn + dy * cs + salto.y;
            }
            centro += salto;
        }
        let altura = (40.0 * agarre).max(if vuelo > 0.0 { 25.0 } else { 0.0 });
        self.pintar(pintor, &puntos, r.center(), P3 { x: -0.5, y: -0.7, z: 1.0 }, 6000.0, Some(Vec2::new(10.0, 14.0) * (altura / 40.0)));
    }

    fn sobre(&self, pintor: &egui::Painter, s: f32) {
        let r = self.rect;
        let mut puntos = self.plano();
        let columna = |k: usize| r.left() + r.width() * k as f32 / COLUMNAS as f32;
        let (xa, xb) = (columna(COLUMNAS / 3), columna(2 * COLUMNAS / 3));
        let ymedio = r.top() + r.height() * (FILAS / 2) as f32 / FILAS as f32;
        let agarre = estilo::escalon(s / 0.15) * 22.0;
        let derecha = estilo::escalon((s - 0.12) / 0.33);
        let izquierda = estilo::escalon((s - 0.42) / 0.33);
        let mitad = estilo::escalon((s - 0.72) / 0.36);
        let vertical = P3 { x: 0.0, y: 1.0, z: 0.0 };
        let horizontal = P3 { x: 1.0, y: 0.0, z: 0.0 };
        let originales: Vec<(f32, f32)> = puntos.iter().map(|p| (p.x, p.y)).collect();
        for (p, &(x, y)) in puntos.iter_mut().zip(&originales) {
            p.z += agarre;
            if x > xb + 0.01 {
                *p = girar_en_eje(*p, P3 { x: xb, y: 0.0, z: agarre }, vertical, -derecha * PI * 0.985);
                p.z += derecha;
            } else if x < xa - 0.01 {
                *p = girar_en_eje(*p, P3 { x: xa, y: 0.0, z: agarre }, vertical, izquierda * PI * 0.985);
                p.z += 2.5 * izquierda;
            }
            if y > ymedio + 0.01 {
                *p = girar_en_eje(*p, P3 { x: 0.0, y: ymedio, z: agarre }, horizontal, mitad * PI * 0.98);
                p.z += 4.0 * mitad;
            }
        }
        let medio_carta = Pos2::new((xa + xb) / 2.0, (r.top() + ymedio) / 2.0);
        let encoge = 1.0 - 0.45 * estilo::escalon((s - 0.05) / 0.9);
        let destino = self.destino.unwrap_or(Pos2::new(r.right() - 44.0, r.bottom() - 44.0));
        let vuelo = estilo::escalon((s - 1.15) / 0.75);
        let arco = Vec2::new(0.0, -90.0 * vuelo * (1.0 - vuelo) * 4.0);
        let inicio_vuelo = r.center() + (medio_carta - r.center()) * encoge;
        let centro = inicio_vuelo + (destino - inicio_vuelo) * vuelo + arco;
        let escala = encoge * (1.0 - 0.94 * vuelo);
        let (sn, cs) = (0.6 * vuelo).sin_cos();
        for p in puntos.iter_mut() {
            let (dx, dy) = ((p.x - medio_carta.x) * escala, (p.y - medio_carta.y) * escala);
            p.x = centro.x + dx * cs - dy * sn;
            p.y = centro.y + dx * sn + dy * cs;
            p.z *= escala;
        }
        let altura = (agarre / 22.0) * (1.0 - vuelo);
        self.pintar(pintor, &puntos, centro, P3 { x: -0.5, y: -0.7, z: 1.0 }, 6000.0, (altura > 0.01).then(|| Vec2::new(6.0, 8.0) * altura));
    }

    fn voltear(&self, pintor: &egui::Painter, avance: f32) {
        let r = self.rect;
        if avance >= 0.999 {
            return;
        }
        let mut puntos = self.plano();
        let (bisagra, sentido) = if self.derecha { (r.right(), -1.0) } else { (r.left(), 1.0) };
        for j in 0..=FILAS {
            let v = j as f32 / FILAS as f32;
            let (mut x, mut z) = (bisagra, 0.0f32);
            for paso_i in 1..=COLUMNAS {
                let i = if self.derecha { COLUMNAS - paso_i } else { paso_i };
                let u = paso_i as f32 / COLUMNAS as f32;
                let retraso = 0.42 * (1.0 - u) + 0.05 * (1.0 - v);
                let avance_local = ((avance - retraso) / 0.48).clamp(0.0, 1.0);
                let curva = PI * (0.62 * estilo::escalon(avance_local / 0.8) + 0.38 * estilo::escalon((avance_local - 0.8) / 0.2));
                let paso = r.width() / COLUMNAS as f32;
                x += sentido * paso * curva.cos();
                z += paso * curva.sin();
                let k = j * (COLUMNAS + 1) + i;
                puntos[k].x = x;
                puntos[k].z = z;
            }
        }
        self.pintar(pintor, &puntos, Pos2::new(bisagra, r.center().y), P3 { x: -0.6 * sentido, y: 0.0, z: 1.0 }, 1900.0, Some(Vec2::new(10.0 * sentido, 6.0)));
    }
}
