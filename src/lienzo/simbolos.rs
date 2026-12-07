use super::*;

pub(super) fn fuente_independiente(pintor: &egui::Painter, base: Pos2, escala: f32, angulo: f32, color: Color32) {
    let punto = |x: f32, y: f32| base + local_a_mundo(angulo, (x, y)) * escala;
    let trazo = Stroke::new((escala / 13.0).max(1.1), color);
    pintor.line_segment([punto(0.0, 0.0), punto(0.85, 0.0)], trazo);
    pintor.line_segment([punto(2.15, 0.0), punto(3.0, 0.0)], trazo);
    pintor.circle_stroke(punto(1.5, 0.0), escala * 0.65, trazo);
    let mas = punto(1.15, 0.0);
    let menos = punto(1.85, 0.0);
    let corto = escala * 0.14;
    pintor.line_segment([mas - Vec2::X * corto, mas + Vec2::X * corto], trazo);
    pintor.line_segment([mas - Vec2::Y * corto, mas + Vec2::Y * corto], trazo);
    let eje = local_a_mundo(angulo, (0.0, 1.0)) * corto;
    pintor.line_segment([menos - eje, menos + eje], trazo);
}

pub(super) fn circulo_a_mano(pintor: &egui::Painter, centro: Pos2, radio: Vec2, avance: f32, semilla: u32, ahora: f32, color: Color32) {
    let f = cuadro(ahora);
    let inicio = -2.2 + ruido(semilla) * 0.6;
    let vuelta = TAU + 0.45;
    let pasos = 64;
    let hasta = (pasos as f32 * estilo::salida(avance)) as usize;
    let puntos: Vec<Pos2> = (0..=hasta)
        .map(|k| {
            let t = k as f32 / pasos as f32;
            let a = inicio + vuelta * t;
            let temblor = 1.0 + 0.035 * ruido(f.wrapping_mul(31).wrapping_add(k as u32 / 6 + semilla * 7));
            let espiral = 1.0 + 0.09 * t;
            centro + Vec2::new(a.cos() * radio.x, a.sin() * radio.y) * temblor * espiral
        })
        .collect();
    if puntos.len() > 1 {
        pintor.add(Shape::line(puntos, Stroke::new((radio.min_elem() / 18.0).clamp(1.4, 4.0), color)));
    }
}

pub(super) fn borrador(pintor: &egui::Painter, punta: Pos2, escala: f32, ladeo: f32) {
    let giro = -0.45f32 + ladeo;
    let (u, v) = (Vec2::angled(giro), Vec2::angled(giro + FRAC_PI_2));
    let ancho = escala * 0.5;
    let alto = escala * 1.55;
    let grosor = Vec2::new(escala * 0.12, -escala * 0.08);
    let borde = Stroke::new((escala / 28.0).clamp(1.5, 3.2), TINTA);
    let redondo = |x0: f32, x1: f32, y0: f32, y1: f32, r: f32| -> Vec<Pos2> {
        let mut puntos = Vec::new();
        for (cx, cy, a0) in [(x1 - r, y0 + r, -FRAC_PI_2), (x1 - r, y1 - r, 0.0), (x0 + r, y1 - r, FRAC_PI_2), (x0 + r, y0 + r, PI)] {
            for k in 0..=4 {
                let a = a0 + FRAC_PI_2 * k as f32 / 4.0;
                puntos.push(punta + u * (cx + a.cos() * r) + v * (cy + a.sin() * r));
            }
        }
        puntos
    };
    let cuerpo = redondo(-ancho, ancho, -alto, 0.0, escala * 0.12);
    let sombra: Vec<Pos2> = cuerpo.iter().map(|q| *q + Vec2::splat(escala * 0.08 + 2.0)).collect();
    pintor.add(Shape::convex_polygon(sombra, TINTA, Stroke::NONE));
    let lado: Vec<Pos2> = cuerpo.iter().map(|q| *q + grosor).collect();
    pintor.add(Shape::convex_polygon(lado, Color32::from_rgb(196, 105, 118), borde));
    pintor.add(Shape::convex_polygon(cuerpo, Color32::from_rgb(240, 156, 166), borde));
    let mugre = redondo(-ancho * 0.92, ancho * 0.92, -alto * 0.1, -escala * 0.02, escala * 0.08);
    pintor.add(Shape::convex_polygon(mugre, Color32::from_rgba_unmultiplied(110, 105, 115, 120), Stroke::NONE));
    pintor.line_segment(
        [punta + u * (-ancho * 0.7) + v * (-alto * 0.28), punta + u * (ancho * 0.25) + v * (-alto * 0.28)],
        Stroke::new(borde.width, Color32::from_rgb(252, 205, 210)),
    );
    let funda = redondo(-ancho * 1.04, ancho * 1.04, -alto * 1.02, -alto * 0.36, escala * 0.04);
    let funda_lado: Vec<Pos2> = funda.iter().map(|q| *q + grosor).collect();
    pintor.add(Shape::convex_polygon(funda_lado, Color32::from_rgb(45, 78, 150), borde));
    pintor.add(Shape::convex_polygon(funda, Color32::from_rgb(70, 112, 196), borde));
    let filete = redondo(-ancho * 0.86, ancho * 0.86, -alto * 0.95, -alto * 0.43, escala * 0.03);
    let mut cerrado = filete;
    cerrado.push(cerrado[0]);
    pintor.add(Shape::line(cerrado, Stroke::new(borde.width * 0.6, Color32::from_rgb(225, 232, 250))));
    if escala > 30.0 {
        let galeria = pintor.layout_no_wrap("µSim".into(), estilo::mano(escala * 0.24), Color32::from_rgb(248, 248, 255));
        let centro = punta + v * (-alto * 0.69);
        let origen = centro - u * galeria.size().x / 2.0 - v * galeria.size().y / 2.0;
        pintor.add(egui::epaint::TextShape::new(origen, galeria, Color32::WHITE).with_angle(giro));
    }
}

pub(super) fn pluma(pintor: &egui::Painter, punta: Pos2, escala: f32) {
    let dir = Vec2::angled(-0.95);
    let lado = Vec2::angled(-0.95 + FRAC_PI_2);
    let largo = escala * 2.4;
    let ancho = escala * 0.22;
    let inicio = punta + dir * escala * 0.55;
    let cuerpo = vec![
        inicio + lado * ancho,
        inicio + dir * largo + lado * ancho,
        inicio + dir * largo - lado * ancho,
        inicio - lado * ancho,
    ];
    let sombra: Vec<Pos2> = cuerpo.iter().map(|q| *q + Vec2::splat(4.0)).collect();
    pintor.add(Shape::convex_polygon(sombra, TINTA, Stroke::NONE));
    pintor.add(Shape::convex_polygon(cuerpo, PLUMA_AZUL, Stroke::new(2.0, TINTA)));
    pintor.add(Shape::convex_polygon(
        vec![punta, inicio + lado * ancho, inicio - lado * ancho],
        estilo::PAPEL_CLARO,
        Stroke::new(2.0, TINTA),
    ));
    pintor.circle_filled(punta, 2.0, TINTA);
}

pub(super) fn tramo(pintor: &egui::Painter, base: Pos2, escala: f32, angulo: f32, desde: f32, hasta: f32) -> egui::Painter {
    let a = base + local_a_mundo(angulo, (desde, -2.5)) * escala;
    let b = base + local_a_mundo(angulo, (hasta, 2.5)) * escala;
    pintor.with_clip_rect(Rect::from_two_pos(a, b).intersect(pintor.clip_rect()))
}

pub(super) fn impedancia(pintor: &egui::Painter, base: Pos2, escala: f32, angulo: f32, color: Color32, tam: f32) {
    let punto = |x: f32, y: f32| base + local_a_mundo(angulo, (x, y)) * escala;
    let trazo = Stroke::new((escala / 13.0).max(1.1), color);
    let (a, b) = (1.5 - 0.7 * tam, 1.5 + 0.7 * tam);
    pintor.line_segment([punto(0.0, 0.0), punto(a, 0.0)], trazo);
    pintor.line_segment([punto(b, 0.0), punto(3.0, 0.0)], trazo);
    let esquinas = vec![punto(a, -0.4 * tam), punto(b, -0.4 * tam), punto(b, 0.4 * tam), punto(a, 0.4 * tam)];
    pintor.add(Shape::convex_polygon(esquinas, estilo::PAPEL_CLARO.gamma_multiply(color.a() as f32 / 255.0), trazo));
    if tam > 0.5 {
        pintor.text(punto(1.5, 0.0), Align2::CENTER_CENTER, "Z", estilo::mano(escala * 0.55 * tam), color);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn simbolo(
    pintor: &egui::Painter,
    base: Pos2,
    escala: f32,
    tipo: Tipo,
    angulo: f32,
    color: Color32,
    corriente: f64,
    quemado: bool,
    tiempo: f32,
    abierto: f32,
    detalle: &str,
) {
    let eje = Vec2::angled(angulo) * escala;
    let normal = Vec2::angled(angulo + FRAC_PI_2) * escala;
    let p = |t: f32, s: f32| base + eje * t + normal * s;
    let trazo = Stroke::new((escala / 12.0).max(1.1), color);
    let boil = (tiempo * 6.0) as u32;
    let amp = (escala * 0.042).clamp(0.45, 2.4);
    let semilla_de = |a: Pos2, b: Pos2| {
        ((a.x * 0.5) as i32 as u32).wrapping_mul(2_654_435_761)
            ^ ((b.y * 0.5) as i32 as u32).wrapping_mul(40_503)
            ^ ((a.y + b.x) as i32 as u32)
    };
    let temblar = |puntos: &[Pos2]| -> Vec<Pos2> {
        let mut camino = Vec::new();
        let suelto = puntos.len() == 2;
        for (k, w) in puntos.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let d = b - a;
            let largo = d.length();
            if largo < 0.01 {
                continue;
            }
            let u = d / largo;
            let n = u.rot90();
            let s = semilla_de(a, b).wrapping_add(boil.wrapping_mul(977)).wrapping_add(k as u32 * 31);
            let pasos = ((largo / (escala * 0.55)).ceil() as usize).clamp(1, 6);
            for j in 0..=pasos {
                if j == 0 && !camino.is_empty() {
                    continue;
                }
                let t = j as f32 / pasos as f32;
                let borde = j == 0 || j == pasos;
                let mut q = a + d * t + n * ruido(s.wrapping_add(j as u32)) * amp * if borde { 0.35 } else { 1.0 };
                if suelto && j == 0 {
                    q -= u * amp * 0.9 * ruido(s.wrapping_add(50)).abs();
                }
                if suelto && j == pasos {
                    q += u * amp * 1.4 * ruido(s.wrapping_add(51)).abs();
                }
                camino.push(q);
            }
        }
        camino
    };
    let tinta = |puntos: &[Pos2]| {
        let camino = temblar(puntos);
        if camino.len() < 2 {
            return;
        }
        let eco: Vec<Pos2> = camino.iter().map(|q| *q + Vec2::new(0.7, 0.6)).collect();
        pintor.add(Shape::line(eco, Stroke::new(trazo.width * 0.55, color.gamma_multiply(0.3))));
        pintor.add(Shape::line(camino, trazo));
    };
    let linea = |a: Pos2, b: Pos2| tinta(&[a, b]);
    let circulo = |c: Pos2, r: f32| {
        let s = semilla_de(c, c).wrapping_add(boil.wrapping_mul(613));
        let inicio = ruido(s) * 1.5;
        let puntos: Vec<Pos2> = (0..=26)
            .map(|k| {
                let a = inicio + k as f32 / 24.0 * TAU;
                c + Vec2::angled(a) * (r + ruido(s.wrapping_add(k / 3 + 7)) * amp * 0.9)
            })
            .collect();
        tinta(&puntos);
    };
    let poligono = |puntos: Vec<Pos2>, relleno: Color32| {
        if relleno != Color32::TRANSPARENT {
            pintor.add(Shape::convex_polygon(puntos.clone(), relleno, Stroke::NONE));
        }
        let mut cerrado = puntos;
        cerrado.push(cerrado[0]);
        tinta(&cerrado);
    };
    match tipo {
        Tipo::Resistencia => {
            linea(p(0.0, 0.0), p(0.8, 0.0));
            let mut puntos = vec![p(0.8, 0.0)];
            for k in 0..6 {
                let s = if k % 2 == 0 { 0.35 } else { -0.35 };
                puntos.push(p(0.8 + (k as f32 + 0.5) * 0.233, s));
            }
            puntos.push(p(2.2, 0.0));
            tinta(&puntos);
            linea(p(2.2, 0.0), p(3.0, 0.0));
        }
        Tipo::Capacitor => {
            linea(p(0.0, 0.0), p(1.35, 0.0));
            linea(p(1.35, -0.6), p(1.35, 0.6));
            linea(p(1.65, -0.6), p(1.65, 0.6));
            linea(p(1.65, 0.0), p(3.0, 0.0));
        }
        Tipo::Led => {
            linea(p(0.0, 0.0), p(1.0, 0.0));
            let brillo = ((corriente / 0.02).min(1.0) * 255.0) as u8;
            let relleno = if quemado {
                if cuadro(tiempo).is_multiple_of(2) {
                    Color32::from_rgb(255, 120, 40)
                } else {
                    Color32::from_rgb(255, 175, 60)
                }
            } else if corriente > 1e-4 {
                let (r, g, b) = crate::circuito::COLORES_LED
                    .iter()
                    .find(|(c, _, _)| *c == detalle)
                    .map_or((255, 50, 50), |(_, _, rgb)| *rgb);
                Color32::from_rgba_unmultiplied(r, g, b, brillo.max(60))
            } else {
                Color32::TRANSPARENT
            };
            if relleno != Color32::TRANSPARENT {
                let f = cuadro(tiempo);
                let centro = p(1.5, 0.0);
                let rayos = if quemado {
                    9
                } else {
                    3 + (corriente / 0.004).min(4.0) as u32
                };
                let tinta = if quemado {
                    PLUMA_ROJA
                } else {
                    Color32::from_rgb(relleno.r(), relleno.g(), relleno.b())
                };
                for k in 0..rayos {
                    let semilla = f * 13 + k * 101;
                    let angulo = k as f32 / rayos as f32 * TAU + ruido(semilla) * 0.25;
                    let dir = Vec2::angled(angulo);
                    let r0 = escala * (0.75 + 0.08 * ruido(semilla + 1));
                    let r1 = escala
                        * (1.05 + 0.15 * ruido(semilla + 2) + if quemado { 0.2 } else { 0.0 });
                    pintor.line_segment(
                        [centro + dir * r0, centro + dir * r1],
                        Stroke::new(1.6, tinta),
                    );
                }
            }
            poligono(vec![p(1.0, -0.5), p(1.0, 0.5), p(2.0, 0.0)], relleno);
            linea(p(2.0, -0.5), p(2.0, 0.5));
            linea(p(2.0, 0.0), p(3.0, 0.0));
            for k in [0.0, 0.35] {
                let a = p(1.4 + k, -0.6);
                let b = p(1.8 + k, -1.0);
                pintor.arrow(
                    a,
                    b - a,
                    Stroke::new((escala / 20.0).clamp(1.0, 1.6), color),
                );
            }
        }
        Tipo::Fuente => {
            linea(p(0.0, 0.0), p(1.3, 0.0));
            linea(p(1.3, -0.7), p(1.3, 0.7));
            linea(p(1.7, -0.35), p(1.7, 0.35));
            linea(p(1.7, 0.0), p(3.0, 0.0));
            pintor.text(
                p(0.9, 0.6),
                Align2::CENTER_CENTER,
                "+",
                FontId::proportional(escala * 0.55),
                color,
            );
        }
        Tipo::Diodo => {
            linea(p(0.0, 0.0), p(1.0, 0.0));
            poligono(vec![p(1.0, -0.5), p(1.0, 0.5), p(2.0, 0.0)], Color32::TRANSPARENT);
            linea(p(2.0, -0.5), p(2.0, 0.5));
            linea(p(2.0, 0.0), p(3.0, 0.0));
        }
        Tipo::Inductor => {
            linea(p(0.0, 0.0), p(0.6, 0.0));
            let mut puntos = Vec::new();
            for k in 0..4 {
                let inicio = 0.6 + k as f32 * 0.45;
                for j in 0..=10 {
                    let a = j as f32 / 10.0 * std::f32::consts::PI;
                    puntos.push(p(inicio + 0.225 - 0.225 * a.cos(), -0.35 * a.sin()));
                }
            }
            tinta(&puntos);
            linea(p(2.4, 0.0), p(3.0, 0.0));
        }
        Tipo::Zener => {
            linea(p(0.0, 0.0), p(1.0, 0.0));
            poligono(vec![p(1.0, -0.5), p(1.0, 0.5), p(2.0, 0.0)], Color32::TRANSPARENT);
            tinta(&[p(1.8, -0.6), p(2.0, -0.5), p(2.0, 0.5), p(2.2, 0.6)]);
            linea(p(2.0, 0.0), p(3.0, 0.0));
        }
        Tipo::Senoidal => {
            linea(p(0.0, 0.0), p(0.85, 0.0));
            linea(p(2.15, 0.0), p(3.0, 0.0));
            circulo(p(1.5, 0.0), escala * 0.65);
            let onda: Vec<Pos2> = (0..=20)
                .map(|k| {
                    let x = k as f32 / 20.0;
                    p(
                        1.5 + (x - 0.5) * 0.8,
                        -(x * std::f32::consts::TAU).sin() * 0.25,
                    )
                })
                .collect();
            tinta(&onda);
            pintor.text(
                p(0.55, 0.55),
                Align2::CENTER_CENTER,
                "+",
                FontId::proportional(escala * 0.55),
                color,
            );
        }
        Tipo::Potenciometro => {
            linea(p(0.0, 0.0), p(0.9, 0.0));
            let mut puntos = vec![p(0.9, 0.0)];
            for k in 0..6 {
                let s = if k % 2 == 0 { 0.35 } else { -0.35 };
                puntos.push(p(0.9 + (k as f32 + 0.5) * 0.37, s));
            }
            puntos.push(p(3.1, 0.0));
            tinta(&puntos);
            linea(p(3.1, 0.0), p(4.0, 0.0));
            let giro = detalle
                .split_whitespace()
                .nth(1)
                .and_then(|g| g.trim_end_matches('%').parse::<f32>().ok())
                .unwrap_or(50.0)
                .clamp(0.0, 100.0)
                / 100.0;
            let x = 3.0 - 2.0 * giro;
            linea(p(2.0, -2.0), p(2.0, -1.35));
            linea(p(2.0, -1.35), p(x, -1.35));
            linea(p(x, -1.35), p(x, -0.95));
            pintor.add(Shape::convex_polygon(
                vec![p(x - 0.25, -0.95), p(x + 0.25, -0.95), p(x, -0.5)],
                color,
                Stroke::NONE,
            ));
            if escala >= 16.0 {
                let lapiz = color.gamma_multiply(0.55);
                let letra = estilo::mano(escala * 0.34);
                pintor.text(p(0.55, 0.55), Align2::CENTER_CENTER, "100", letra.clone(), lapiz);
                pintor.text(p(3.45, 0.55), Align2::CENTER_CENTER, "0", letra, lapiz);
            }
        }
        Tipo::Transistor => {
            circulo(p(1.3, 0.0), escala * 1.1);
            linea(p(0.0, 0.0), p(0.85, 0.0));
            linea(p(0.85, -0.65), p(0.85, 0.65));
            linea(p(0.85, -0.3), p(2.0, -1.1));
            linea(p(2.0, -1.1), p(2.0, -2.0));
            linea(p(0.85, 0.3), p(2.0, 1.1));
            linea(p(2.0, 1.1), p(2.0, 2.0));
            let punta = p(1.75, 0.93);
            let atras = p(1.35, 0.65);
            pintor.arrow(atras, punta - atras, Stroke::new(trazo.width, color));
        }
        Tipo::OpAmp => {
            poligono(vec![p(0.6, -1.7), p(0.6, 1.7), p(3.5, 0.0)], Color32::TRANSPARENT);
            linea(p(0.0, -1.0), p(0.6, -1.0));
            linea(p(0.0, 1.0), p(0.6, 1.0));
            linea(p(3.5, 0.0), p(4.0, 0.0));
            linea(p(0.85, -1.0), p(1.25, -1.0));
            linea(p(0.85, 1.0), p(1.25, 1.0));
            linea(p(1.05, 0.8), p(1.05, 1.2));
        }
        Tipo::Interruptor => {
            linea(p(0.0, 0.0), p(0.9, 0.0));
            linea(p(2.1, 0.0), p(3.0, 0.0));
            let giro = 0.55 * abierto;
            let largo = 1.2;
            let punta = p(0.9, 0.0) + (eje * giro.cos() - normal * giro.sin()) * largo;
            pintor.line_segment([p(0.9, 0.0), punta], Stroke::new(trazo.width * 1.2, color));
            pintor.circle_filled(p(0.9, 0.0), escala * 0.1, color);
            circulo(p(2.1, 0.0), escala * 0.1);
        }
        Tipo::Logica => {
            let alto = detalle.trim() != "0";
            linea(p(-0.75, 0.0), p(0.0, 0.0));
            let caja = vec![p(-2.3, -0.7), p(-0.75, -0.7), p(-0.75, 0.7), p(-2.3, 0.7)];
            pintor.add(Shape::convex_polygon(caja.iter().map(|q| *q + Vec2::splat(escala * 0.12)).collect(), color, Stroke::NONE));
            poligono(caja, if alto { estilo::RESALTADOR } else { estilo::PAPEL_CLARO });
            pintor.text(p(-1.52, 0.0), Align2::CENTER_CENTER, if alto { "1" } else { "0" }, estilo::mano(escala * 1.0), color);
        }
        Tipo::Nodo => {
            pintor.circle_filled(base, (escala * 0.16).max(3.5), color);
        }
        Tipo::Amperimetro | Tipo::Voltimetro => {
            linea(p(0.0, 0.0), p(0.75, 0.0));
            linea(p(2.25, 0.0), p(3.0, 0.0));
            let caja = vec![p(0.75, -0.5), p(2.25, -0.5), p(2.25, 0.5), p(0.75, 0.5)];
            pintor.add(Shape::convex_polygon(caja.iter().map(|q| *q + Vec2::splat(escala * 0.1)).collect(), color, Stroke::NONE));
            poligono(caja, estilo::PAPEL_CLARO);
            let letra = if tipo == Tipo::Amperimetro { "A" } else { "V" };
            pintor.text(p(1.5, 0.0), Align2::CENTER_CENTER, letra, estilo::mano(escala * 0.75), color);
        }
        Tipo::Foco => {
            linea(p(0.0, 0.0), p(0.85, 0.0));
            linea(p(2.15, 0.0), p(3.0, 0.0));
            let mut partes = detalle.split_whitespace().filter_map(crate::circuito::spice::valor);
            let (v, w) = (partes.next().unwrap_or(12.0), partes.next().unwrap_or(5.0).max(1e-3));
            let potencia = corriente * corriente * v * v / w;
            let luz = ((potencia / w).sqrt() as f32).clamp(0.0, 1.3);
            let centro = p(1.5, 0.0);
            if luz > 0.02 && !quemado {
                for (k, alfa) in [(1.6, 0.18), (1.2, 0.3), (0.85, 0.5)] {
                    pintor.circle_filled(centro, escala * k * luz.clamp(0.4, 1.0), Color32::from_rgba_unmultiplied(255, 225, 90, (alfa * 255.0 * luz.min(1.0)) as u8));
                }
                let f = cuadro(tiempo);
                for k in 0..8 {
                    let dir = Vec2::angled(k as f32 / 8.0 * TAU + ruido(f * 3 + k) * 0.1);
                    let largo = escala * (0.85 + 0.45 * luz);
                    pintor.line_segment([centro + dir * escala * 0.75, centro + dir * largo], Stroke::new(trazo.width * 0.8, Color32::from_rgb(230, 170, 30)));
                }
            }
            circulo(centro, escala * 0.65);
            let d = escala * 0.46;
            { let [a, b] = [centro + Vec2::new(-d, -d), centro + Vec2::new(d, d)]; linea(a, b); }
            { let [a, b] = [centro + Vec2::new(-d, d), centro + Vec2::new(d, -d)]; linea(a, b); }
        }
        Tipo::Fusible => {
            linea(p(0.0, 0.0), p(0.7, 0.0));
            linea(p(2.3, 0.0), p(3.0, 0.0));
            poligono(vec![p(0.7, -0.35), p(2.3, -0.35), p(2.3, 0.35), p(0.7, 0.35)], Color32::TRANSPARENT);
            if detalle.contains("fundido") {
                linea(p(0.7, 0.0), p(1.3, 0.12));
                linea(p(1.75, -0.15), p(2.3, 0.0));
            } else {
                linea(p(0.7, 0.0), p(2.3, 0.0));
            }
        }
        Tipo::Electrolitico => {
            linea(p(0.0, 0.0), p(1.35, 0.0));
            linea(p(1.35, -0.6), p(1.35, 0.6));
            let curva: Vec<Pos2> = (0..=12).map(|k| {
                let t = -0.6 + 1.2 * k as f32 / 12.0;
                p(1.75 - 0.25 * (1.0 - (t / 0.6).powi(2)), t)
            }).collect();
            tinta(&curva);
            linea(p(1.5, 0.0), p(3.0, 0.0));
            pintor.text(p(0.95, -0.55), Align2::CENTER_CENTER, "+", FontId::proportional(escala * 0.5), color);
        }
        Tipo::Pnp => {
            circulo(p(1.3, 0.0), escala * 1.1);
            linea(p(0.0, 0.0), p(0.85, 0.0));
            linea(p(0.85, -0.65), p(0.85, 0.65));
            linea(p(0.85, -0.3), p(2.0, -1.1));
            linea(p(2.0, -1.1), p(2.0, -2.0));
            linea(p(0.85, 0.3), p(2.0, 1.1));
            linea(p(2.0, 1.1), p(2.0, 2.0));
            let punta = p(1.05, 0.44);
            let atras = p(1.5, 0.76);
            pintor.arrow(atras, punta - atras, Stroke::new(trazo.width, color));
        }
        Tipo::And | Tipo::Nand | Tipo::Or => {
            linea(p(0.0, -1.0), p(0.8, -1.0));
            linea(p(0.0, 1.0), p(0.8, 1.0));
            let salida = if tipo == Tipo::Nand { 3.25 } else { 3.0 };
            linea(p(salida + if tipo == Tipo::Nand { 0.25 } else { 0.0 }, 0.0), p(4.0, 0.0));
            if tipo == Tipo::Or {
                let mut borde = vec![p(0.6, -1.4)];
                borde.extend((0..=12).map(|k| { let t = k as f32 / 12.0; p(0.6 + 1.2 * t + 1.2 * t * t, -1.4 * (1.0 - t * t)) }));
                borde.extend((0..=12).map(|k| { let t = 1.0 - k as f32 / 12.0; p(0.6 + 1.2 * t + 1.2 * t * t, 1.4 * (1.0 - t * t)) }));
                borde.extend((0..=8).map(|k| { let t = k as f32 / 8.0; p(0.6 + 0.35 * (t * PI).sin(), 1.4 - 2.8 * t) }));
                tinta(&borde);
            } else {
                let mut borde = vec![p(1.8, 1.4), p(0.8, 1.4), p(0.8, -1.4), p(1.8, -1.4)];
                borde.extend((0..=14).map(|k| { let a = -FRAC_PI_2 + PI * k as f32 / 14.0; p(1.8 + 1.2 * a.cos(), 1.4 * a.sin()) }));
                tinta(&borde);
                if tipo == Tipo::Nand {
                    circulo(p(3.12, 0.0), escala * 0.13);
                }
            }
        }
        Tipo::Not => {
            linea(p(0.0, 0.0), p(0.7, 0.0));
            poligono(vec![p(0.7, -0.75), p(0.7, 0.75), p(2.2, 0.0)], Color32::TRANSPARENT);
            circulo(p(2.35, 0.0), escala * 0.15);
            linea(p(2.5, 0.0), p(3.0, 0.0));
        }
        Tipo::Rele | Tipo::Transformador => {
            let bobina = |x: f32, lado: f32| {
                let puntos: Vec<Pos2> = (0..=48).map(|k| {
                    let t = k as f32 / 48.0;
                    let a = t * 4.0 * TAU;
                    p(x + lado * 0.28 * (1.0 - a.cos()) * 0.5 + lado * 0.05, 0.4 + 2.2 * t - 0.12 * a.sin())
                }).collect();
                tinta(&puntos);
            };
            linea(p(0.0, 0.0), p(1.0, 0.0));
            linea(p(1.0, 0.0), p(1.0, 0.4));
            linea(p(0.0, 3.0), p(1.0, 3.0));
            linea(p(1.0, 2.6), p(1.0, 3.0));
            bobina(1.0, 1.0);
            if tipo == Tipo::Transformador {
                bobina(3.0, -1.0);
                linea(p(1.85, 0.3), p(1.85, 2.7));
                linea(p(2.15, 0.3), p(2.15, 2.7));
                linea(p(3.0, 0.0), p(4.0, 0.0));
                linea(p(3.0, 0.0), p(3.0, 0.4));
                linea(p(3.0, 3.0), p(4.0, 3.0));
                linea(p(3.0, 2.6), p(3.0, 3.0));
            } else {
                linea(p(4.0, 0.0), p(3.0, 0.0));
                linea(p(3.0, 0.0), p(3.0, 0.9));
                linea(p(4.0, 3.0), p(3.0, 3.0));
                linea(p(3.0, 3.0), p(3.0, 2.1));
                let giro = 0.45 * abierto;
                let palanca = p(3.0, 2.1) + (normal * -1.0 * giro.cos() + eje * giro.sin()) * 1.2;
                pintor.line_segment([p(3.0, 2.1), palanca], Stroke::new(trazo.width * 1.2, color));
                pintor.circle_filled(p(3.0, 2.1), escala * 0.08, color);
                let marco = vec![p(0.6, -0.3), p(3.6, -0.3), p(3.6, 3.3), p(0.6, 3.3), p(0.6, -0.3)];
                pintor.add(Shape::dashed_line(&marco, Stroke::new(trazo.width * 0.7, color.gamma_multiply(0.6)), escala * 0.18, escala * 0.14));
            }
        }
        Tipo::Tierra => {
            linea(p(0.0, 0.0), p(0.7, 0.0));
            linea(p(0.7, -0.55), p(0.7, 0.55));
            linea(p(0.95, -0.35), p(0.95, 0.35));
            linea(p(1.2, -0.15), p(1.2, 0.15));
        }
    }
}

pub(super) fn humo(pintor: &egui::Painter, centro: Pos2, tiempo: f32, id: u32, z: f32) {
    let f = cuadro(tiempo);
    for k in 0..3u32 {
        let x0 = centro.x + (k as f32 - 1.0) * 9.0 * z;
        let fase = ((f + k * 3) % 6) as f32;
        let puntos: Vec<Pos2> = (0..6)
            .map(|j| {
                let y = centro.y - (46.0 + j as f32 * 5.0 + fase * 1.5) * z;
                let x = x0
                    + (((j as f32 + fase) * 1.3).sin() * 3.0
                    + ruido(id * 53 + f * 11 + k * 7 + j) * 0.8) * z;
                Pos2::new(x, y)
            })
            .collect();
        pintor.add(Shape::line(
            puntos,
            Stroke::new(1.4 * z.max(0.6), Color32::from_rgba_unmultiplied(110, 110, 120, 170)),
        ));
    }
}
