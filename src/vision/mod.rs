pub mod camara;

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::circuito::{Circuito, Componente, Extremo, LARGO, Tipo};

pub fn carpeta() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vision")
}

pub fn python() -> PathBuf {
    let propio = carpeta().join(".venv/bin/python");
    if propio.exists() {
        propio
    } else {
        PathBuf::from("python3")
    }
}

pub fn leer_foto(ruta: &Path) -> Result<Circuito, String> {
    let salida = Command::new(python())
        .arg("-I")
        .arg(carpeta().join("leer_circuito.py"))
        .arg(ruta)
        .output()
        .map_err(|_| "No encuentro Python para leer la foto".to_string())?;
    let texto = String::from_utf8_lossy(&salida.stdout);
    let datos: Value = serde_json::from_str(texto.trim()).map_err(|_| {
        let error = String::from_utf8_lossy(&salida.stderr);
        if error.contains("No module named") {
            "Falta OpenCV: corre «python3 -m venv vision/.venv && vision/.venv/bin/pip install -r vision/requirements.txt»".to_string()
        } else {
            format!("No pude leer la foto: {}", error.lines().last().unwrap_or("sin detalles"))
        }
    })?;
    if let Some(e) = datos["error"].as_str() {
        return Err(format!("No pude leer la foto: {e}"));
    }
    circuito_de(&datos)
}

fn punto(v: &Value) -> Option<(f32, f32)> {
    Some((v[0].as_f64()? as f32, v[1].as_f64()? as f32))
}

pub fn circuito_de(datos: &Value) -> Result<Circuito, String> {
    let lista = datos["componentes"].as_array().cloned().unwrap_or_default();
    let mut piezas = Vec::new();
    let mut sondas: Vec<u64> = Vec::new();
    for c in &lista {
        if c["tipo"] == "sonda" {
            sondas.extend(c["a"].as_u64());
            continue;
        }
        let tipo = match c["tipo"].as_str() {
            Some("and") => Tipo::And,
            Some("nand") => Tipo::Nand,
            Some("or") => Tipo::Or,
            Some("not") => Tipo::Not,
            Some("entrada") => Tipo::Logica,
            Some("fusible") => Tipo::Fusible,
            Some("foco") => Tipo::Foco,
            Some("electrolitico") => Tipo::Electrolitico,
            Some("senoidal") => Tipo::Senoidal,
            Some("inductor") | Some("bobina") => Tipo::Inductor,
            Some("resistencia") => Tipo::Resistencia,
            Some("led") => Tipo::Led,
            Some("fuente") => Tipo::Fuente,
            Some("capacitor") => Tipo::Capacitor,
            Some("tierra") => Tipo::Tierra,
            Some("diodo") => Tipo::Diodo,
            Some("zener") => Tipo::Zener,
            Some("interruptor") => Tipo::Interruptor,
            Some("potenciometro") => Tipo::Potenciometro,
            Some("transistor") => Tipo::Transistor,
            _ => continue,
        };
        let (Some(pa), Some(pb), Some(a), Some(b)) = (
            punto(&c["pa"]),
            punto(&c["pb"]),
            c["a"].as_u64(),
            c["b"].as_u64(),
        ) else {
            continue;
        };
        let tercera = punto(&c["pc"]).zip(c["c"].as_u64());
        if tipo.patas() == 3 && tercera.is_none() {
            continue;
        }
        piezas.push((tipo, pa, pb, a, b, tercera, c["valor"].as_str().unwrap_or("").to_string()));
    }
    if piezas.is_empty() {
        return Err(
            "No encontré componentes en la foto. Dibuja con pluma y toma la foto de frente.".into(),
        );
    }
    let mut largos: Vec<f32> = piezas
        .iter()
        .filter(|p| !matches!(p.0, Tipo::Fuente | Tipo::Tierra))
        .filter(|p| p.0.patas() == 2)
        .map(|(_, pa, pb, _, _, _, _)| ((pb.0 - pa.0).powi(2) + (pb.1 - pa.1).powi(2)).sqrt())
        .collect();
    largos.sort_by(f32::total_cmp);
    let celda = (largos.get(largos.len() / 2).copied().unwrap_or(90.0) / 3.5).max(8.0);

    let giro_de = |(dx, dy): (f32, f32)| -> u8 {
        if dx.abs() >= dy.abs() {
            if dx >= 0.0 { 0 } else { 2 }
        } else if dy >= 0.0 {
            1
        } else {
            3
        }
    };
    let celdas = |p: (f32, f32)| ((p.0 / celda).round() as i32, (p.1 / celda).round() as i32);
    let mut colocadas: Vec<(Componente, Vec<u64>)> = Vec::new();
    for (tipo, pa, pb, a, b, tercera, valor) in &piezas {
        let (mut pa, mut pb, mut a, mut b) = (*pa, *pb, *a, *b);
        let (pos, giro, nodos) = match (tipo, tercera) {
            (Tipo::Tierra, _) => (celdas(pa), 1, vec![a]),
            (Tipo::Logica, _) => (celdas(pa), 0, vec![a]),
            (Tipo::And | Tipo::Nand | Tipo::Or, Some((_, c))) => {
                let (x, y) = celdas(pa);
                ((x, y + 1), 0, vec![a, b, *c])
            }
            (Tipo::Potenciometro, Some((pc, c))) => {
                let lado = (pb.0 - pa.0) * (pc.1 - pa.1) - (pb.1 - pa.1) * (pc.0 - pa.0);
                if lado > 0.0 {
                    std::mem::swap(&mut pa, &mut pb);
                    std::mem::swap(&mut a, &mut b);
                }
                (celdas(pa), giro_de((pb.0 - pa.0, pb.1 - pa.1)), vec![a, b, *c])
            }
            (Tipo::Transistor, Some((pc, c))) => {
                let medio = ((pb.0 + pc.0) / 2.0, (pb.1 + pc.1) / 2.0);
                (celdas(pa), giro_de((medio.0 - pa.0, medio.1 - pa.1)), vec![a, b, *c])
            }
            _ => {
                let giro = giro_de((pb.0 - pa.0, pb.1 - pa.1));
                let dir = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][giro as usize];
                let centro = ((pa.0 + pb.0) / 2.0 / celda, (pa.1 + pb.1) / 2.0 / celda);
                let mitad = LARGO as f32 / 2.0;
                let pos = (
                    (centro.0 - dir.0 * mitad).round() as i32,
                    (centro.1 - dir.1 * mitad).round() as i32,
                );
                (pos, giro, vec![a, b])
            }
        };
        let pieza = Componente {
            id: 0,
            tipo: *tipo,
            nombre: String::new(),
            valor: valor.clone(),
            opcion: String::new(),
            pos,
            giro,
        };
        colocadas.push((pieza, nodos));
    }
    let minimo = colocadas.iter().fold((i32::MAX, i32::MAX), |m, (pieza, _)| {
        (0..pieza.tipo.patas())
            .map(|k| pieza.pata(k))
            .fold(m, |m, p| (m.0.min(p.0), m.1.min(p.1)))
    });

    let mut circuito = Circuito::default();
    let mut patas: Vec<(u64, Extremo)> = Vec::new();
    for (pieza, nodos) in colocadas {
        let pos = (pieza.pos.0 - minimo.0 + 4, pieza.pos.1 - minimo.1 + 3);
        let id = circuito.agregar(pieza.tipo, pos, pieza.giro);
        if !pieza.valor.is_empty()
            && let Some(nuevo) = circuito.componentes.iter_mut().find(|x| x.id == id)
        {
            nuevo.valor = pieza.valor.clone();
        }
        for (k, n) in nodos.into_iter().enumerate() {
            patas.push((n, Extremo { id, pata: k as u8 }));
        }
    }
    let mut nodos: Vec<u64> = patas.iter().map(|(n, _)| *n).collect();
    nodos.sort_unstable();
    nodos.dedup();
    for n in nodos {
        let del_nodo: Vec<Extremo> = patas
            .iter()
            .filter(|(k, _)| *k == n)
            .map(|(_, e)| *e)
            .collect();
        for par in del_nodo.windows(2) {
            circuito.conectar(par[0], par[1]);
        }
    }
    if let Some(e) = sondas.iter().find_map(|n| patas.iter().find(|(k, _)| k == n).map(|(_, e)| *e)) {
        circuito.sonda = Some(e);
    }
    Ok(circuito)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuito::spice;

    #[test]
    fn la_foto_de_ejemplo_da_los_dos_circuitos() {
        let datos: Value = serde_json::from_str(include_str!("pruebas/vision_ejemplo.json")).unwrap();
        let c = circuito_de(&datos).unwrap();
        let cuenta = |t: Tipo| c.componentes.iter().filter(|x| x.tipo == t).count();
        assert_eq!(cuenta(Tipo::Resistencia), 3);
        assert_eq!(cuenta(Tipo::Led), 1);
        assert_eq!(cuenta(Tipo::Fuente), 2);
        assert_eq!(c.cables.len(), 6);
        let mut c = c;
        for k in &mut c.componentes {
            k.valor = match k.tipo {
                Tipo::Fuente => "25".into(),
                Tipo::Resistencia => "330".into(),
                _ => k.valor.clone(),
            };
        }
        let quemados = spice::revisar(&c.netlist().texto).unwrap();
        assert!(
            quemados
                .iter()
                .any(|r| r.componente.starts_with('D') && r.se_quema)
        );
    }

    #[test]
    fn el_transistor_y_el_pot_dibujados_se_simulan() {
        for (json, esperado) in [
            (include_str!("pruebas/vision_npn1.json"), "QNPN"),
            (include_str!("pruebas/vision_pot.json"), "RV1B"),
        ] {
            let datos: Value = serde_json::from_str(json).unwrap();
            let c = circuito_de(&datos).unwrap();
            let texto = c.netlist_de_cables();
            assert!(texto.contains(esperado), "{texto}");
            assert!(spice::operacion(&texto).is_ok(), "{texto}");
        }
    }
}
