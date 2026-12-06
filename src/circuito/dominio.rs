use std::f64::consts::PI;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::circuito::{Circuito, Componente, Tipo};
use crate::ia::formato;
use crate::circuito::spice;

#[derive(PartialEq, Clone, Copy, Default, Debug)]
pub enum Dominio {
    #[default]
    Tiempo,
    S,
    Fasor,
}

#[derive(Debug)]
pub struct Transferencia {
    pub h_simbolica: String,
    pub h_numerica: String,
    pub polos: Vec<(f64, f64)>,
    pub ceros: Vec<(f64, f64)>,
    pub ganancia_dc: Option<f64>,
}

fn senoidal(c: &Componente) -> (String, String) {
    let mut p = c.valor.split_whitespace();
    (
        p.next().unwrap_or("5").to_string(),
        p.next().unwrap_or("1k").to_string(),
    )
}

fn hay_senoidal(circuito: &Circuito) -> bool {
    circuito.componentes.iter().any(|c| c.tipo == Tipo::Senoidal)
}

pub fn complejo(re: f64, im: f64) -> String {
    if im.abs() < 1e-9 * re.abs().max(1e-12) {
        return formato(re);
    }
    let signo = if im < 0.0 { "−" } else { "+" };
    format!("{} {signo} j{}", formato(re), formato(im.abs()))
}

pub fn polar(magnitud: f64, grados: f64) -> String {
    format!("{}∠{:.1}°", formato(magnitud), grados)
}

pub fn resistencia_de(c: &Componente) -> Option<f64> {
    let numeros: Vec<f64> = c.valor.split_whitespace().filter_map(spice::valor).collect();
    match c.tipo {
        Tipo::Foco => {
            let (v, w) = (numeros.first().copied().unwrap_or(12.0), numeros.get(1).copied().unwrap_or(5.0).max(1e-3));
            Some(v * v / w)
        }
        Tipo::Fusible => Some(if c.valor.contains("fundido") { 1e9 } else { 0.05 }),
        _ => None,
    }
}

pub fn reactancia(c: &Componente, f: f64) -> Option<f64> {
    let v = spice::valor(&c.valor)?;
    let w = 2.0 * PI * f;
    match c.tipo {
        Tipo::Capacitor | Tipo::Electrolitico => Some(-1.0 / (w * v)),
        Tipo::Inductor => Some(w * v),
        _ => None,
    }
}

pub fn etiqueta(c: &Componente, d: Dominio, f: f64, con_senoidal: bool) -> Option<String> {
    let n = &c.nombre;
    let v = &c.valor;
    match (d, c.tipo) {
        (Dominio::Tiempo, _) => None,
        (Dominio::S, Tipo::Capacitor | Tipo::Electrolitico) => Some(format!("{n}  1/({v}·s)")),
        (Dominio::S | Dominio::Fasor, Tipo::Foco | Tipo::Fusible) => Some(format!("{n}  {}Ω", formato(resistencia_de(c)?))),
        (Dominio::S, Tipo::Inductor) => Some(format!("{n}  {v}·s")),
        (Dominio::S, Tipo::Fuente) => Some(format!("{n}  {v}/s")),
        (Dominio::S, Tipo::Senoidal) => {
            let (a, fs) = senoidal(c);
            let w = spice::valor(&fs).map(|x| formato(2.0 * PI * x)).unwrap_or(fs);
            Some(format!("{n}  {a}·ω/(s²+ω²)  ω={w}"))
        }
        (Dominio::Fasor, Tipo::Capacitor | Tipo::Electrolitico | Tipo::Inductor) => {
            let x = reactancia(c, f)?;
            let signo = if x < 0.0 { "−" } else { "+" };
            Some(format!("{n}  {signo}j{}Ω", formato(x.abs())))
        }
        (Dominio::Fasor, Tipo::Fuente) if con_senoidal => Some(format!("{n}  DC: 0 en jω")),
        (Dominio::Fasor, Tipo::Fuente) => Some(format!("{n}  {v}∠0° V")),
        (Dominio::Fasor, Tipo::Senoidal) => Some(format!("{n}  {}∠0° V", senoidal(c).0)),
        _ => None,
    }
}

pub fn formulas(circuito: &Circuito, d: Dominio, f: f64) -> Vec<String> {
    let w = 2.0 * PI * f;
    let con_senoidal = hay_senoidal(circuito);
    circuito
        .componentes
        .iter()
        .filter_map(|c| {
            let n = &c.nombre;
            let v = &c.valor;
            let linea = match (d, c.tipo) {
                (Dominio::Tiempo, Tipo::Resistencia) => format!("{n}:  v = {n}·i = {v}Ω · i"),
                (Dominio::Tiempo, Tipo::Capacitor | Tipo::Electrolitico) => format!("{n}:  i = {n}·dv/dt = {v}F · dv/dt"),
                (Dominio::Tiempo, Tipo::Foco | Tipo::Fusible) => format!("{n}:  v = R·i,  R = {}Ω", formato(resistencia_de(c)?)),
                (Dominio::Tiempo, Tipo::Transformador) => {
                    let r = formato(crate::circuito::relacion_transformador(v));
                    format!("{n}:  v₂ = v₁ / {r},  i₂ = {r} · i₁  (solo con corriente alterna)")
                }
                (Dominio::Tiempo, Tipo::Rele) => format!("{n}:  cierra el contacto si la bobina pasa de {} V", formato(spice::valor(v).unwrap_or(5.0) * 0.7)),
                (Dominio::Tiempo, Tipo::And) => format!("{n}:  salida = A · B"),
                (Dominio::Tiempo, Tipo::Nand) => format!("{n}:  salida = ¬(A · B)"),
                (Dominio::Tiempo, Tipo::Or) => format!("{n}:  salida = A + B"),
                (Dominio::Tiempo, Tipo::Not) => format!("{n}:  salida = ¬A"),
                (Dominio::S | Dominio::Fasor, Tipo::Foco | Tipo::Fusible) => format!("Z_{n} = R = {}Ω", formato(resistencia_de(c)?)),
                (Dominio::S, Tipo::Transformador) => format!("{n}:  Z₁ = s·L₁,  Z₂ = s·L₂,  M = k·√(L₁L₂),  k = 0.999"),
                (Dominio::Tiempo, Tipo::Inductor) => format!("{n}:  v = {n}·di/dt = {v}H · di/dt"),
                (Dominio::Tiempo, Tipo::Fuente) => format!("{n}:  v(t) = {v} V"),
                (Dominio::Tiempo, Tipo::Senoidal) => {
                    let (a, fs) = senoidal(c);
                    format!("{n}:  v(t) = {a}·sen(2π·{fs}Hz·t)")
                }
                (Dominio::S, Tipo::Resistencia) => format!("Z_{n}(s) = {n} = {v}Ω"),
                (Dominio::S, Tipo::Capacitor | Tipo::Electrolitico) => format!("Z_{n}(s) = 1/(s·{n}) = 1/(s·{v}F)"),
                (Dominio::S, Tipo::Inductor) => format!("Z_{n}(s) = s·{n} = s·{v}H"),
                (Dominio::S, Tipo::Fuente) => format!("{n}(s) = {v}/s"),
                (Dominio::S, Tipo::Senoidal) => {
                    let (a, fs) = senoidal(c);
                    format!("{n}(s) = {a}·ω/(s² + ω²),  ω = 2π·{fs}Hz")
                }
                (Dominio::Fasor, Tipo::Resistencia) => format!("Z_{n} = {v}Ω = {}", polar(spice::valor(v)?, 0.0)),
                (Dominio::Fasor, Tipo::Capacitor | Tipo::Electrolitico) => {
                    let x = reactancia(c, f)?;
                    format!("Z_{n} = 1/(jω·{n}) = −j{}Ω = {}Ω", formato(x.abs()), polar(x.abs(), -90.0))
                }
                (Dominio::Fasor, Tipo::Inductor) => {
                    let x = reactancia(c, f)?;
                    format!("Z_{n} = jω·{n} = +j{}Ω = {}Ω", formato(x), polar(x, 90.0))
                }
                (Dominio::Fasor, Tipo::Fuente) if con_senoidal => format!("{n} = {v} V de DC: en jω vale 0"),
                (Dominio::Fasor, Tipo::Fuente) => format!("{n} = {v}∠0° V (como si fuera senoidal de {v} V)"),
                (Dominio::Fasor, Tipo::Senoidal) => format!("{n} = {}∠0° V", senoidal(c).0),
                _ => return None,
            };
            Some(linea)
        })
        .chain((d == Dominio::Fasor).then(|| format!("ω = 2π·f = 2π·{}Hz = {} rad/s", formato(f), formato(w))))
        .collect()
}

pub fn frecuencia_sugerida(circuito: &Circuito) -> f64 {
    circuito
        .componentes
        .iter()
        .find(|c| c.tipo == Tipo::Senoidal)
        .and_then(|c| spice::valor(&senoidal(c).1))
        .or_else(|| spice::corte_rc(&circuito.netlist().texto))
        .unwrap_or(1000.0)
}

fn netlist_fasorial(texto: &str) -> String {
    let con_senoidal = texto.contains("SIN(");
    texto
        .lines()
        .map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if !l.starts_with('V') || p.len() < 4 {
                return l.to_string();
            }
            if let Some(inicio) = l.find("SIN(") {
                let amplitud = l[inicio + 4..].split_whitespace().nth(1).unwrap_or("1");
                return l.replace(" AC 1", &format!(" AC {amplitud}"));
            }
            let ac = if con_senoidal { "0" } else { p[3] };
            l.replace(" AC 1", &format!(" AC {ac}"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn fasores(circuito: &Circuito, f: f64) -> Result<Vec<(String, f64, f64)>, String> {
    fasores_de_texto(&circuito.netlist().texto, f)
}

pub fn fasores_de_texto(texto: &str, f: f64) -> Result<Vec<(String, f64, f64)>, String> {
    let es_nodo = |t: &&str| t.len() > 1 && t.starts_with('n') && t[1..].chars().all(|c| c.is_ascii_digit());
    let mut nodos: Vec<String> = texto
        .lines()
        .filter(|l| !l.starts_with(['*', '.']))
        .flat_map(|l| l.split_whitespace().skip(1).take(4).filter(es_nodo).map(String::from).collect::<Vec<_>>())
        .collect();
    nodos.sort_by_key(|n| (n.len(), n.clone()));
    nodos.dedup();
    spice::fasores(&netlist_fasorial(texto), f, &nodos)
}

pub fn transferencia(circuito: &Circuito, salida: &str) -> Result<Transferencia, String> {
    if salida.is_empty() || salida == "0" {
        return Err("Pon la sonda (clic derecho en una patita) para saber dónde medir H(s)".into());
    }
    let mut componentes = Vec::new();
    let mut entrada = None;
    for l in circuito.netlist().texto.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        if p.len() < 4 {
            continue;
        }
        let nombre = p[0];
        let grande = nombre.to_ascii_uppercase();
        if grande.starts_with("RVM") {
            continue;
        }
        if grande.starts_with('B') && l.contains("max(min(") {
            let entradas: Vec<&str> = l.split("V(").skip(1).filter_map(|x| x.split(')').next()).collect();
            if let [mas, menos, ..] = entradas[..] {
                componentes.push(json!({ "nombre": nombre, "tipo": "E", "a": p[1], "b": "0", "c": mas, "d": menos, "valor": 0.0, "simbolico": true }));
                continue;
            }
        }
        let tipo = match grande.chars().next() {
            Some('V') if grande.starts_with("VAM") => "W",
            Some('K') => "K",
            Some('V') => "V",
            Some('R') => "R",
            Some('C') => "C",
            Some('L') => "L",
            _ => {
                return Err(format!(
                    "{} no es lineal, y H(s) solo sale con resistencias, capacitores, bobinas, fuentes y amplificadores operacionales",
                    nombre.strip_prefix('B').unwrap_or(nombre)
                ));
            }
        };
        if tipo == "K" {
            componentes.push(json!({ "nombre": nombre, "tipo": "K", "a": p[1], "b": p[2], "valor": spice::valor(p[3]).unwrap_or(0.999), "simbolico": false }));
            continue;
        }
        if tipo == "W" {
            componentes.push(json!({ "nombre": nombre, "tipo": "W", "a": p[1], "b": p[2], "valor": 0.0, "simbolico": false }));
            continue;
        }
        if tipo == "V" && entrada.is_none() {
            entrada = Some(nombre.to_string());
        }
        let valor = if tipo == "V" { 1.0 } else { spice::valor(p[3]).ok_or(format!("{nombre} no tiene un valor válido"))? };
        let simbolico = !["RSW", "RV", "RLP", "RF", "RT", "LT"].iter().any(|x| grande.starts_with(x));
        componentes.push(json!({ "nombre": nombre, "tipo": tipo, "a": p[1], "b": p[2], "valor": valor, "simbolico": simbolico }));
    }
    let entrada = entrada.ok_or("El circuito no tiene fuente de voltaje")?;
    let pedido = json!({ "componentes": componentes, "entrada": entrada, "salida": salida });
    let mut hijo = Command::new(crate::vision::python())
        .arg("-I")
        .arg(crate::vision::carpeta().join("dominios.py"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "No encuentro Python para calcular H(s)".to_string())?;
    hijo.stdin
        .take()
        .ok_or("sin entrada")?
        .write_all(pedido.to_string().as_bytes())
        .map_err(|e| e.to_string())?;
    let salida = hijo.wait_with_output().map_err(|e| e.to_string())?;
    let datos: Value = serde_json::from_slice(&salida.stdout).map_err(|_| {
        let error = String::from_utf8_lossy(&salida.stderr);
        if error.contains("No module named") {
            "Falta Lcapy: corre «vision/.venv/bin/pip install -r vision/requirements.txt»".to_string()
        } else {
            format!("No pude calcular H(s): {}", error.lines().last().unwrap_or("sin detalles"))
        }
    })?;
    if let Some(e) = datos["error"].as_str() {
        return Err(format!("No pude calcular H(s): {e}"));
    }
    let raices = |v: &Value| -> Vec<(f64, f64)> {
        v.as_array()
            .map(|l| l.iter().filter_map(|z| Some((z[0].as_f64()?, z[1].as_f64()?))).collect())
            .unwrap_or_default()
    };
    Ok(Transferencia {
        h_simbolica: datos["h_simbolica"].as_str().unwrap_or_default().to_string(),
        h_numerica: datos["h_numerica"].as_str().unwrap_or_default().to_string(),
        polos: raices(&datos["polos"]),
        ceros: raices(&datos["ceros"]),
        ganancia_dc: datos["ganancia_dc"].as_f64(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serie(partes: &[(Tipo, &str)]) -> (Circuito, String) {
        let mut c = Circuito::default();
        let mut ids = Vec::new();
        for (k, (tipo, valor)) in partes.iter().enumerate() {
            let id = c.agregar(*tipo, (k as i32 * 5, 0), 0);
            c.componentes.iter_mut().find(|x| x.id == id).unwrap().valor = valor.to_string();
            ids.push(id);
        }
        let e = |id: u32, pata: u8| crate::circuito::Extremo { id, pata };
        c.conectar(e(ids[0], 0), e(ids[1], 0));
        for w in ids[1..].windows(2) {
            c.conectar(e(w[0], 1), e(w[1], 0));
        }
        c.conectar(e(*ids.last().unwrap(), 1), e(ids[0], 1));
        let antes_del_ultimo = crate::circuito::Extremo { id: *ids.last().unwrap(), pata: 0 };
        let nodo = c.netlist().nodos[&antes_del_ultimo].clone();
        (c, nodo)
    }

    #[test]
    fn el_polo_del_rc_esta_en_menos_uno_entre_rc() {
        for (r, cap) in [("1k", "100n"), ("4.7k", "10n"), ("220", "1u"), ("100k", "47p")] {
            let (c, salida) = serie(&[(Tipo::Fuente, "5"), (Tipo::Resistencia, r), (Tipo::Capacitor, cap)]);
            let h = transferencia(&c, &salida).unwrap();
            let esperado = -1.0 / (spice::valor(r).unwrap() * spice::valor(cap).unwrap());
            assert_eq!(h.polos.len(), 1, "{r} {cap}");
            assert!((h.polos[0].0 / esperado - 1.0).abs() < 1e-6, "{r} {cap}: {:?} vs {esperado}", h.polos);
            assert!((h.ganancia_dc.unwrap() - 1.0).abs() < 1e-9);
            assert!(h.h_simbolica.contains('s'), "{}", h.h_simbolica);
        }
    }

    #[test]
    fn el_rlc_tiene_las_raices_de_su_polinomio() {
        for (r, l, cap) in [("1k", "10m", "100n"), ("10", "10m", "100n"), ("100", "1m", "1u"), ("50", "100u", "10n")] {
            let (c, salida) = serie(&[(Tipo::Fuente, "5"), (Tipo::Resistencia, r), (Tipo::Inductor, l), (Tipo::Capacitor, cap)]);
            let h = transferencia(&c, &salida).unwrap();
            let (r, l, cap) = (spice::valor(r).unwrap(), spice::valor(l).unwrap(), spice::valor(cap).unwrap());
            let (b, k) = (r / l, 1.0 / (l * cap));
            let disc = b * b - 4.0 * k;
            let mut esperados = if disc >= 0.0 {
                vec![((-b + disc.sqrt()) / 2.0, 0.0), ((-b - disc.sqrt()) / 2.0, 0.0)]
            } else {
                vec![(-b / 2.0, (-disc).sqrt() / 2.0), (-b / 2.0, -(-disc).sqrt() / 2.0)]
            };
            let mut polos = h.polos.clone();
            let orden = |v: &mut Vec<(f64, f64)>| v.sort_by(|x, y| (x.0, x.1).partial_cmp(&(y.0, y.1)).unwrap());
            orden(&mut polos);
            orden(&mut esperados);
            assert_eq!(polos.len(), 2);
            for (p, e) in polos.iter().zip(&esperados) {
                let escala = e.0.hypot(e.1);
                assert!((p.0 - e.0).abs() / escala < 1e-6 && (p.1 - e.1).abs() / escala < 1e-6, "{polos:?} vs {esperados:?}");
            }
        }
    }

    #[test]
    fn el_divisor_da_r2_entre_la_suma() {
        for (r1, r2) in [("330", "1k"), ("1k", "1k"), ("10k", "2.2k"), ("47", "100k")] {
            let (c, salida) = serie(&[(Tipo::Fuente, "10"), (Tipo::Resistencia, r1), (Tipo::Resistencia, r2)]);
            let h = transferencia(&c, &salida).unwrap();
            let (a, b) = (spice::valor(r1).unwrap(), spice::valor(r2).unwrap());
            assert!(h.polos.is_empty());
            assert!((h.ganancia_dc.unwrap() - b / (a + b)).abs() < 1e-9, "{r1} {r2}");
        }
    }

    #[test]
    fn los_fasores_del_rc_en_el_corte_dan_45_grados() {
        for (r, cap, amplitud) in [("1k", "100n", "5"), ("4.7k", "10n", "12"), ("220", "1u", "1")] {
            let (c, salida) = serie(&[(Tipo::Fuente, amplitud), (Tipo::Resistencia, r), (Tipo::Capacitor, cap)]);
            let fc = 1.0 / (2.0 * PI * spice::valor(r).unwrap() * spice::valor(cap).unwrap());
            let fasor = fasores(&c, fc).unwrap();
            let (_, m, g) = fasor.iter().find(|(n, _, _)| *n == salida).unwrap();
            let a = spice::valor(amplitud).unwrap();
            assert!((m - a / 2f64.sqrt()).abs() / a < 1e-3, "{r} {cap}: {m}");
            assert!((g + 45.0).abs() < 0.1, "{r} {cap}: {g}");
            for f in [fc / 10.0, fc * 10.0] {
                let (_, m, g) = fasores(&c, f).unwrap().into_iter().find(|(n, _, _)| *n == salida).unwrap();
                let wrc = f / fc;
                assert!((m - a / (1.0 + wrc * wrc).sqrt()).abs() / a < 1e-3);
                assert!((g + wrc.atan().to_degrees()).abs() < 0.1);
            }
        }
    }

    #[test]
    fn el_rl_adelanta_el_voltaje_en_la_bobina() {
        for (r, l, f) in [("100", "10m", 1591.55), ("1k", "1m", 50_000.0), ("10", "100u", 2_000.0)] {
            let (c, salida) = serie(&[(Tipo::Fuente, "1"), (Tipo::Resistencia, r), (Tipo::Inductor, l)]);
            let (r, l) = (spice::valor(r).unwrap(), spice::valor(l).unwrap());
            let xl = 2.0 * PI * f * l;
            let (_, m, g) = fasores(&c, f).unwrap().into_iter().find(|(n, _, _)| *n == salida).unwrap();
            assert!((m - xl / r.hypot(xl)).abs() < 1e-3, "{m}");
            assert!((g - (r / xl).atan().to_degrees()).abs() < 0.1, "{g}");
        }
    }

    #[test]
    fn las_etiquetas_cambian_de_dominio() {
        let mut c = Circuito::default();
        let id = c.agregar(Tipo::Capacitor, (0, 0), 0);
        c.componentes.iter_mut().find(|x| x.id == id).unwrap().valor = "100n".into();
        let cap = c.componente(id).unwrap();
        assert_eq!(etiqueta(cap, Dominio::Tiempo, 1e3, false), None);
        assert_eq!(etiqueta(cap, Dominio::S, 1e3, false).unwrap(), "C1  1/(100n·s)");
        assert_eq!(etiqueta(cap, Dominio::Fasor, 1e3, false).unwrap(), "C1  −j1.59kΩ");
        assert!((reactancia(cap, 1e3).unwrap() + 1591.549).abs() < 0.01);
    }

    #[test]
    fn lo_no_lineal_y_sin_sonda_da_error_claro() {
        let c = Circuito::ejemplo_led();
        assert!(transferencia(&c, "n2").unwrap_err().contains("no es lineal"));
        let (c, _) = serie(&[(Tipo::Fuente, "5"), (Tipo::Resistencia, "1k")]);
        assert!(transferencia(&c, "").unwrap_err().contains("sonda"));
    }
}

#[cfg(test)]
mod amplificador {
    use super::*;

    #[test]
    fn el_no_inversor_da_uno_mas_r1_entre_r2() {
        let h = transferencia(&Circuito::ejemplo_amplificador(), &Circuito::ejemplo_amplificador().nodo_sonda().unwrap()).unwrap();
        let g = h.ganancia_dc.unwrap();
        assert!((g - 11.0).abs() < 1e-6, "{g} {}", h.h_numerica);
        assert!(h.polos.is_empty());
    }
}
