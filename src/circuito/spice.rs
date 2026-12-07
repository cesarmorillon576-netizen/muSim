use std::f64::consts::PI;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static SIMULACIONES: AtomicUsize = AtomicUsize::new(0);

#[cfg(test)]
pub const EJEMPLO: &str = "V1 entrada 0 AC 1\nR1 entrada salida 1k\nC1 salida 0 159n";

pub fn valor(texto: &str) -> Option<f64> {
    let t = texto.trim().to_lowercase();
    let (numero, resto) = t
        .char_indices()
        .map(|(i, _)| i)
        .chain([t.len()])
        .rev()
        .find_map(|i| t[..i].parse::<f64>().ok().map(|n| (n, &t[i..])))?;
    let escala = if resto.starts_with("meg") {
        1e6
    } else {
        match resto.chars().next() {
            Some('f') => 1e-15,
            Some('p') => 1e-12,
            Some('n') => 1e-9,
            Some('u' | 'µ') => 1e-6,
            Some('m') => 1e-3,
            Some('k') => 1e3,
            Some('g') => 1e9,
            Some('t') => 1e12,
            _ => 1.0,
        }
    };
    Some(numero * escala)
}

pub fn corte(puntos: &[[f64; 2]]) -> Option<f64> {
    let objetivo = puntos.first()?[1] - 10.0 * 2f64.log10();
    puntos
        .windows(2)
        .find(|w| w[0][1] >= objetivo && w[1][1] < objetivo)
        .map(|w| {
            let t = (w[0][1] - objetivo) / (w[0][1] - w[1][1]);
            w[0][0] * (w[1][0] / w[0][0]).powf(t)
        })
}

pub fn corte_rc(netlist: &str) -> Option<f64> {
    let (mut r, mut c) = (Vec::new(), Vec::new());
    for linea in netlist.lines() {
        let partes: Vec<&str> = linea.split_whitespace().collect();
        if partes.len() < 4 {
            continue;
        }
        match partes[0].chars().next()?.to_ascii_lowercase() {
            'r' if crate::ia::cambiable(partes[0]) => r.push(valor(partes[3])?),
            'c' => c.push(valor(partes[3])?),
            _ => {}
        }
    }
    (r.len() == 1 && c.len() == 1).then(|| 1.0 / (2.0 * PI * r[0] * c[0]))
}

const MODELO_LED: &str =
    ".model LED D(Is=93.2p Rs=42m N=3.73 Bv=4 Ibv=10u Cjo=2.97p Vj=.75 M=.333 Tt=4.32u)";
pub const LIMITE_LED: f64 = 0.02;
const MODELO_DIODO: &str =
    ".model DIODO D(Is=2.52n Rs=0.568 N=1.752 Cjo=4p M=0.4 Tt=20n Bv=100 Ibv=100u)";
pub const LIMITE_DIODO: f64 = 0.3;
const MODELO_NPN: &str = ".model QNPN NPN(Is=14.34f Xti=3 Eg=1.11 Vaf=74.03 Bf=255.9 Ne=1.307 Ise=14.34f Ikf=.2847 Xtb=1.5 Br=6.092 Nc=2 Isc=0 Ikr=0 Rc=1 Cjc=7.306p Mjc=.3416 Vjc=.75 Fc=.5 Cje=22.01p Mje=.377 Vje=.75 Tr=46.91n Tf=411.1p Itf=.6 Vtf=1.7 Xtf=3 Rb=10)";
pub const LIMITE_CAPACITOR: f64 = 50.0;
pub const LIMITE_ELECTROLITICO: f64 = 25.0;
pub const LIMITE_RESISTENCIA: f64 = 0.25;
const MODELO_PNP: &str = ".model QPNP PNP(Is=1.41f Xti=3 Eg=1.11 Vaf=18.7 Bf=180.7 Ne=1.5 Ise=0 Ikf=80m Xtb=1.5 Br=4.977 Nc=2 Isc=0 Ikr=0 Rc=2.5 Cjc=9.728p Mjc=.5776 Vjc=.75 Fc=.5 Cje=8.063p Mje=.3677 Vje=.75 Tr=33.42n Tf=179.3p Itf=.4 Vtf=4 Xtf=6 Rb=10)";
const MODELO_1N4007: &str = ".model DIODO_1N4007 D(Is=7.02767n Rs=0.0341512 N=1.80803 Cjo=1e-11 M=0.3 Tt=1e-7 Bv=1000 Ibv=5e-8)";
pub const LIMITE_1N4007: f64 = 1.0;

pub fn modelo_led(color: &str) -> Option<String> {
    let (_, vf, _) = crate::circuito::COLORES_LED.iter().find(|(c, _, _)| c.eq_ignore_ascii_case(color))?;
    let (n, rs, i) = (2.0, 8.0, 0.01);
    let is = i / ((vf - i * rs) / (n * 0.025_85)).exp();
    Some(format!(".model LED_{} D(Is={is:e} N={n} Rs={rs} Bv=5 Ibv=10u Cjo=3p)", color.to_uppercase()))
}

pub struct Operacion {
    pub voltajes: Vec<(String, f64)>,
    pub corrientes: Vec<(String, f64)>,
}

pub struct Revision {
    pub componente: String,
    pub medida: String,
    pub limite: String,
    pub se_quema: bool,
}

fn ejecutar(
    netlist: &str,
    control: impl FnOnce(&std::path::Path) -> String,
) -> Result<(String, String), String> {
    let dir = std::env::temp_dir().join(format!(
        "musim-{}-{}",
        std::process::id(),
        SIMULACIONES.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let circuito = dir.join("circuito.cir");
    let mut cuerpo: String = netlist
        .lines()
        .filter(|l| !l.trim().eq_ignore_ascii_case(".end"))
        .map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() >= 4 && p[0].starts_with(['D', 'd']) {
                let n = p[0].to_lowercase();
                format!("vs_{n} {} ds_{n} 0\n{} ds_{n} {}\n", p[1], p[0], p[2..].join(" "))
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let lower = netlist.to_lowercase();
    if lower
        .lines()
        .any(|l| l.starts_with('d') && l.split_whitespace().nth(3) == Some("led"))
        && !lower.contains(".model led")
    {
        cuerpo.push_str(MODELO_LED);
        cuerpo.push('\n');
    }
    if lower
        .lines()
        .any(|l| l.starts_with('d') && l.split_whitespace().nth(3) == Some("diodo"))
        && !lower.contains(".model diodo")
    {
        cuerpo.push_str(MODELO_DIODO);
        cuerpo.push('\n');
    }
    if lower
        .lines()
        .any(|l| l.starts_with('q') && l.contains("qnpn"))
        && !lower.contains(".model qnpn")
    {
        cuerpo.push_str(MODELO_NPN);
        cuerpo.push('\n');
    }
    let mut leds: Vec<&str> = lower
        .lines()
        .filter(|l| l.starts_with('d'))
        .filter_map(|l| l.split_whitespace().nth(3))
        .filter_map(|m| m.strip_prefix("led_"))
        .collect();
    leds.sort_unstable();
    leds.dedup();
    for color in leds {
        if let Some(m) = modelo_led(color) {
            cuerpo.push_str(&m);
            cuerpo.push('\n');
        }
    }
    if lower.contains("diodo_1n4007") && !lower.contains(".model diodo_1n4007") {
        cuerpo.push_str(MODELO_1N4007);
        cuerpo.push('\n');
    }
    if lower.lines().any(|l| l.starts_with('q') && l.contains("qpnp")) && !lower.contains(".model qpnp") {
        cuerpo.push_str(MODELO_PNP);
        cuerpo.push('\n');
    }
    let mut reles: Vec<&str> = lower
        .lines()
        .filter(|l| l.starts_with('s'))
        .filter_map(|l| l.split_whitespace().nth(5))
        .filter(|m| m.starts_with("rele"))
        .collect();
    reles.sort_unstable();
    reles.dedup();
    for modelo in reles {
        let v = valor(&modelo[4..].replace('_', ".")).unwrap_or(5.0).abs().max(0.1);
        cuerpo.push_str(&format!(".model {modelo} SW(VT={} VH={} RON=50m ROFF=1G)\n", 0.69 * v, 0.01 * v));
    }
    let mut zeners: Vec<&str> = lower
        .lines()
        .filter(|l| l.starts_with('d'))
        .filter_map(|l| l.split_whitespace().nth(3))
        .filter(|m| m.starts_with("dz"))
        .collect();
    zeners.sort_unstable();
    zeners.dedup();
    for modelo in zeners {
        if let Some(bv) = valor(&modelo[2..].replace('_', ".")) {
            cuerpo.push_str(&format!(".model {modelo} D(Is=1n Rs=1 BV={bv} IBV=5m)\n"));
        }
    }
    let texto = format!(
        "musim\n{cuerpo}.options savecurrents rshunt=1e12\n.control\n{}\n.endc\n.end\n",
        control(&dir)
    );
    std::fs::write(&circuito, texto).map_err(|e| e.to_string())?;
    let salida = Command::new("ngspice")
        .arg("-b")
        .arg(&circuito)
        .output()
        .map_err(|_| "No encuentro ngspice. Instálalo con: sudo apt install ngspice".to_string())?;
    let datos = std::fs::read_to_string(dir.join("datos.txt")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let log = String::from_utf8_lossy(&salida.stdout).into_owned()
        + &String::from_utf8_lossy(&salida.stderr);
    Ok((log, datos))
}

fn error_de(log: &str, sin_datos: &str) -> String {
    let errores: Vec<&str> = log
        .lines()
        .filter(|l| l.to_lowercase().contains("error"))
        .collect();
    if errores.is_empty() {
        sin_datos.to_string()
    } else {
        errores.join("\n")
    }
}

pub fn simular(netlist: &str, nodo: &str) -> Result<Vec<[f64; 2]>, String> {
    if nodo.is_empty() || !nodo.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("El nodo de salida solo puede tener letras, números y guion bajo".into());
    }
    let (log, datos) = ejecutar(netlist, |dir| {
        format!(
            "ac dec 100 1 1meg\nwrdata {} vm({nodo})",
            dir.join("datos.txt").display()
        )
    })?;
    let puntos: Vec<[f64; 2]> = datos
        .lines()
        .filter_map(|l| {
            let mut columnas = l.split_whitespace().map(|x| x.parse::<f64>());
            let f = columnas.next()?.ok()?;
            let magnitud: f64 = columnas.next()?.ok()?;
            Some([f, 20.0 * magnitud.abs().max(1e-12).log10()])
        })
        .collect();
    if puntos.is_empty() {
        return Err(error_de(
            &log,
            "ngspice no devolvió datos. Revisa la netlist y el nodo de salida",
        ));
    }
    Ok(puntos)
}

pub fn fasores(netlist: &str, f: f64, nodos: &[String]) -> Result<Vec<(String, f64, f64)>, String> {
    if nodos.is_empty() || f.is_nan() || f <= 0.0 {
        return Err("no hay nodos o la frecuencia no es válida".into());
    }
    let vectores: Vec<String> = nodos.iter().map(|n| format!("vm({n}) vp({n})")).collect();
    let (log, datos) = ejecutar(netlist, |dir| {
        format!(
            "ac lin 1 {f} {f}\nwrdata {} {}",
            dir.join("datos.txt").display(),
            vectores.join(" ")
        )
    })?;
    let numeros: Vec<f64> = datos
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    if numeros.len() < nodos.len() * 4 {
        return Err(error_de(&log, "ngspice no devolvió los fasores"));
    }
    Ok(nodos
        .iter()
        .enumerate()
        .map(|(k, n)| (n.clone(), numeros[k * 4 + 1], numeros[k * 4 + 3].to_degrees()))
        .collect())
}

pub struct Serie {
    pub tiempo: Vec<f64>,
    pub valores: Vec<Vec<f64>>,
}

pub fn transitorio(netlist: &str, duracion: f64, vectores: &[String]) -> Result<Serie, String> {
    if vectores.is_empty() || duracion.is_nan() || duracion <= 0.0 {
        return Err("no hay nada que medir en el tiempo".into());
    }
    let (log, datos) = ejecutar(netlist, |dir| {
        format!(
            "tran {} {} uic\nwrdata {} {}",
            duracion / 500.0,
            duracion,
            dir.join("datos.txt").display(),
            vectores.join(" ")
        )
    })?;
    let mut serie = Serie {
        tiempo: Vec::new(),
        valores: vec![Vec::new(); vectores.len()],
    };
    for linea in datos.lines() {
        let numeros: Vec<f64> = linea
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if numeros.len() < vectores.len() * 2 {
            continue;
        }
        serie.tiempo.push(numeros[0]);
        for (k, v) in serie.valores.iter_mut().enumerate() {
            v.push(numeros[k * 2 + 1]);
        }
    }
    if serie.tiempo.is_empty() {
        return Err(error_de(
            &log,
            "ngspice no devolvió la simulación en el tiempo",
        ));
    }
    let salto = serie.tiempo.len().div_ceil(1000);
    if salto > 1 {
        let ultimo = serie.tiempo.len() - 1;
        let quedan = |v: &[f64]| v.iter().enumerate().filter(|(i, _)| i % salto == 0 || *i == ultimo).map(|(_, x)| *x).collect::<Vec<f64>>();
        serie.tiempo = quedan(&serie.tiempo);
        serie.valores = serie.valores.iter().map(|v| quedan(v)).collect();
    }
    Ok(serie)
}

impl Serie {
    pub fn en(&self, k: usize, t: f64) -> f64 {
        let i = self
            .tiempo
            .partition_point(|x| *x < t)
            .min(self.tiempo.len() - 1);
        if i == 0 {
            return self.valores[k][0];
        }
        let (t0, t1) = (self.tiempo[i - 1], self.tiempo[i]);
        let f = if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 };
        self.valores[k][i - 1] + (self.valores[k][i] - self.valores[k][i - 1]) * f.clamp(0.0, 1.0)
    }
}

pub fn operacion(netlist: &str) -> Result<Operacion, String> {
    let (log, _) = ejecutar(netlist, |_| "op\nprint all".to_string())?;
    let mut op = Operacion {
        voltajes: Vec::new(),
        corrientes: Vec::new(),
    };
    for linea in log.lines() {
        let Some((nombre, valor)) = linea.split_once(" = ") else {
            continue;
        };
        let Ok(valor) = valor.trim().parse::<f64>() else {
            continue;
        };
        let nombre = nombre.trim();
        if let Some(fuente) = nombre.strip_suffix("#branch") {
            let n = fuente.strip_prefix("vs_").unwrap_or(fuente).to_uppercase();
            if !op.corrientes.iter().any(|(x, _)| *x == n) {
                op.corrientes.push((n, valor));
            }
        } else if let Some(resto) = nombre.strip_prefix('@') {
            if let Some((componente, campo)) = resto.split_once('[')
                && matches!(campo, "i]" | "ic]")
                && !op.corrientes.iter().any(|(x, _)| x.eq_ignore_ascii_case(componente))
            {
                op.corrientes.push((componente.to_uppercase(), valor));
            }
        } else if !nombre.starts_with("ds_") {
            op.voltajes.push((nombre.to_string(), valor));
        }
    }
    if op.voltajes.is_empty() {
        return Err(error_de(
            &log,
            "ngspice no devolvió el punto de operación. Revisa la netlist",
        ));
    }
    Ok(op)
}

pub fn revisar(netlist: &str) -> Result<Vec<Revision>, String> {
    let rms = equivalente_rms(netlist);
    Ok(revisar_con(&rms, &operacion(&rms)?))
}

pub fn equivalente_rms(netlist: &str) -> String {
    netlist
        .lines()
        .map(|l| {
            let Some(inicio) = l.to_ascii_uppercase().find("SIN(") else { return l.to_string() };
            let datos: Vec<f64> = l[inicio + 4..].split(|c: char| c.is_whitespace() || c == ')').filter_map(valor).collect();
            let (offset, amplitud) = (datos.first().copied().unwrap_or(0.0), datos.get(1).copied().unwrap_or(0.0));
            let p: Vec<&str> = l.split_whitespace().collect();
            format!("{} {} {} {}", p[0], p[1], p[2], offset + amplitud / std::f64::consts::SQRT_2)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn aguante_de(netlist: &str, nombre: &str) -> Option<f64> {
    netlist.lines().find_map(|l| {
        let p: Vec<&str> = l.split_whitespace().collect();
        (p.len() == 4 && p[0] == "*" && p[1] == "aguanta" && p[2].eq_ignore_ascii_case(nombre)).then(|| p[3].parse::<f64>().ok()).flatten()
    })
}

pub fn revisar_con(netlist: &str, op: &Operacion) -> Vec<Revision> {
    let corriente = |nombre: &str| {
        op.corrientes
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(nombre))
            .map(|(_, i)| i.abs())
    };
    let mut revisiones = Vec::new();
    let aguanta = |nombre: &str| aguante_de(netlist, nombre);
    let voltaje = |nodo: &str| if nodo == "0" { Some(0.0) } else { op.voltajes.iter().find(|(n, _)| n.eq_ignore_ascii_case(nodo)).map(|(_, v)| *v) };
    for linea in netlist.lines() {
        let partes: Vec<&str> = linea.split_whitespace().collect();
        if partes.len() < 4 {
            continue;
        }
        let nombre = partes[0];
        if nombre.starts_with(['C', 'c'])
            && let (Some(a), Some(b)) = (voltaje(partes[1]), voltaje(partes[2]))
        {
            let maximo = aguanta(nombre).unwrap_or(if nombre.to_ascii_uppercase().starts_with("CE") { LIMITE_ELECTROLITICO } else { LIMITE_CAPACITOR });
            let v = (a - b).abs();
            revisiones.push(Revision {
                componente: nombre.to_string(),
                medida: format!("{v:.2} V"),
                limite: format!("{maximo} V"),
                se_quema: v > maximo,
            });
            continue;
        }
        let Some(i) = corriente(nombre) else {
            continue;
        };
        match nombre.chars().next().map(|c| c.to_ascii_lowercase()) {
            Some('r') if nombre.to_ascii_uppercase().starts_with("RLP") || nombre.to_ascii_uppercase().starts_with("RF") => {
                let Some(maximo) = aguanta(nombre) else { continue };
                let foco = nombre.to_ascii_uppercase().starts_with("RLP");
                let medida = if foco { i * i * valor(partes[3]).unwrap_or(0.0) } else { i };
                revisiones.push(Revision {
                    componente: nombre[1..].to_string(),
                    medida: if foco { format!("{medida:.2} W") } else { format!("{medida:.3} A") },
                    limite: if foco { format!("{maximo} W") } else { format!("{maximo} A") },
                    se_quema: medida > maximo,
                });
            }
            Some('r') if ["RSW", "RVM", "RK", "RT"].iter().any(|x| nombre.to_ascii_uppercase().starts_with(x)) => {}
            Some('r') => {
                let Some(r) = valor(partes[3]) else { continue };
                let p = i * i * r;
                let maximo = aguanta(nombre).unwrap_or(LIMITE_RESISTENCIA);
                revisiones.push(Revision {
                    componente: nombre.to_string(),
                    medida: format!("{:.3} W", p),
                    limite: format!("{maximo} W"),
                    se_quema: p > maximo,
                });
            }
            Some('d') if partes[3].to_ascii_lowercase().starts_with("led") => {
                revisiones.push(Revision {
                    componente: nombre.to_string(),
                    medida: format!("{:.1} mA", i * 1e3),
                    limite: format!("{:.0} mA", LIMITE_LED * 1e3),
                    se_quema: i > LIMITE_LED,
                });
            }
            Some('d') if partes[3].eq_ignore_ascii_case("diodo_1n4007") => {
                revisiones.push(Revision {
                    componente: nombre.to_string(),
                    medida: format!("{:.1} mA", i * 1e3),
                    limite: format!("{:.0} mA", LIMITE_1N4007 * 1e3),
                    se_quema: i > LIMITE_1N4007,
                });
            }
            Some('d') if partes[3].eq_ignore_ascii_case("diodo") => {
                revisiones.push(Revision {
                    componente: nombre.to_string(),
                    medida: format!("{:.1} mA", i * 1e3),
                    limite: format!("{:.0} mA", LIMITE_DIODO * 1e3),
                    se_quema: i > LIMITE_DIODO,
                });
            }
            _ => {}
        }
    }
    revisiones
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_sufijos_de_spice() {
        let casos = [
            ("1k", 1e3),
            ("159n", 159e-9),
            ("2.2u", 2.2e-6),
            ("2.2µF", 2.2e-6),
            ("1meg", 1e6),
            ("4m7", 4e-3),
            ("100nF", 100e-9),
            ("1e3", 1e3),
            ("47", 47.0),
        ];
        for (texto, esperado) in casos {
            let v = valor(texto).unwrap();
            assert!(
                (v - esperado).abs() <= esperado.abs() * 1e-9,
                "{texto}: {v}"
            );
        }
        assert!(valor("abc").is_none());
    }

    #[test]
    fn corte_interpola_en_escala_logaritmica() {
        let puntos = [[100.0, 0.0], [1000.0, -2.0], [10000.0, -4.0]];
        let f = corte(&puntos).unwrap();
        assert!((f - 1000.0 * 10f64.powf(0.50515)).abs() < 1.0, "{f}");
        assert!(corte(&[[1.0, 0.0], [2.0, -1.0]]).is_none());
    }

    #[test]
    fn calcula_el_corte_de_un_rc() {
        let f = corte_rc(EJEMPLO).unwrap();
        assert!((f - 1000.97).abs() < 0.1, "{f}");
        assert!(corte_rc("V1 a 0 AC 1\nR1 a b 1k").is_none());
    }

    #[test]
    fn ngspice_coincide_con_la_formula() {
        let puntos = simular(EJEMPLO, "salida").unwrap();
        let medido = corte(&puntos).unwrap();
        let calculado = corte_rc(EJEMPLO).unwrap();
        assert!(
            (medido / calculado - 1.0).abs() < 0.01,
            "{medido} vs {calculado}"
        );
    }

    #[test]
    fn el_led_con_25v_se_quema() {
        let led = "V1 a 0 25\nD1 a b LED\nR1 b 0 330";
        let r = revisar(led).unwrap();
        let d1 = r.iter().find(|x| x.componente == "D1").unwrap();
        let r1 = r.iter().find(|x| x.componente == "R1").unwrap();
        assert!(d1.se_quema && r1.se_quema, "{} {}", d1.medida, r1.medida);
        assert!(
            !revisar("V1 a 0 5\nD1 a b LED\nR1 b 0 330")
                .unwrap()
                .iter()
                .any(|x| x.se_quema)
        );
    }

    #[test]
    fn el_divisor_da_7_52_volts() {
        let op = operacion("V1 entrada 0 10\nR1 entrada salida 330\nR2 salida 0 1k").unwrap();
        let v = op.voltajes.iter().find(|(n, _)| n == "salida").unwrap().1;
        assert!((v - 7.519).abs() < 0.01, "{v}");
    }

    #[test]
    fn el_capacitor_se_carga_en_el_tiempo() {
        let s = transitorio(
            "V1 a 0 10\nR1 a b 1k\nC1 b 0 1u",
            5e-3,
            &["v(b)".to_string()],
        )
        .unwrap();
        assert!(s.en(0, 1e-6) < 0.5);
        assert!((s.en(0, 1e-3) - 6.32).abs() < 0.2, "{}", s.en(0, 1e-3));
        assert!(s.en(0, 5e-3) > 9.9);
    }

    #[test]
    fn componentes_sueltos_no_tumban_la_simulacion() {
        let op = operacion("V1 a 0 25\nD1 a b LED\nR1 b 0 330\nL1 x y 10m\nD2 p q DIODO").unwrap();
        let i = op.corrientes.iter().find(|(n, _)| n == "D1").unwrap().1;
        assert!((i - 0.0698).abs() < 0.001, "{i}");
    }

    #[test]
    fn nodo_inexistente_da_error_legible() {
        assert!(simular(EJEMPLO, "nada").is_err());
        assert!(simular(EJEMPLO, "salida\nquit").is_err());
    }
}

#[cfg(test)]
mod corriente_del_diodo {
    #[test]
    fn en_serie_el_led_y_la_resistencia_llevan_la_misma_corriente() {
        let op = super::operacion("V1 n1 0 25\nD1 n1 n2 LED_ROJO\nR1 n2 0 2k").unwrap();
        let i = |n: &str| op.corrientes.iter().find(|(m, _)| m == n).map(|(_, v)| v.abs()).unwrap();
        assert!((i("D1") - i("R1")).abs() < 1e-6, "D1 {} R1 {}", i("D1"), i("R1"));
        assert!(!op.voltajes.iter().any(|(n, _)| n.starts_with("ds_")));
    }
}

#[cfg(test)]
mod aguante {
    fn se_quema(red: &str, nombre: &str) -> bool {
        super::revisar(red).unwrap().into_iter().find(|r| r.componente == nombre).unwrap().se_quema
    }

    #[test]
    fn cada_pieza_usa_su_potencia_y_su_voltaje() {
        assert!(se_quema("V1 n1 0 25\nR1 n1 0 1k", "R1"), "0.625 W con ¼ W de fábrica");
        assert!(!se_quema("V1 n1 0 25\nR1 n1 0 1k\n* aguanta R1 1", "R1"), "con 1 W aguanta");
        assert!(!se_quema("V1 n1 0 25\nR1 n1 n2 1k\nC1 n2 0 1u", "C1"), "50 V de fábrica");
        assert!(se_quema("V1 n1 0 25\nR1 n1 n2 1k\nC1 n2 0 1u\n* aguanta C1 16", "C1"));
        assert!(!se_quema("V1 n1 0 20\nR1 n1 n2 1k\nCE1 n2 0 100u", "CE1"));
        assert!(se_quema("V1 n1 0 30\nR1 n1 n2 1k\nCE1 n2 0 100u", "CE1"), "25 V de fábrica");
        assert!(se_quema("V1 n1 0 SIN(0 120 60) AC 1\nR1 n1 0 100", "R1"), "en alterna también se quema: 72 W promedio");
        assert!(!se_quema("V1 n1 0 SIN(0 5 60) AC 1\nR1 n1 0 1k", "R1"), "12.5 mW no quema");
        assert!(se_quema("V1 n1 0 12\nRF1 n1 n2 50m\nR1 n2 0 1\n* aguanta RF1 1", "F1"), "12 A en un fusible de 1 A");
        assert!(se_quema("V1 n1 0 120\nRLP1 n1 0 28.8\n* aguanta RLP1 10", "LP1"), "foco de 12 V en 120 V");
        assert!(!se_quema("V1 n1 0 12\nRLP1 n1 0 28.8\n* aguanta RLP1 10", "LP1"), "foco a su voltaje");
    }
}
