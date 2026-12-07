use std::path::PathBuf;

use crate::circuito::{Circuito, Extremo, Tipo};

fn etiqueta(c: &crate::circuito::Componente) -> String {
    let valor = match c.tipo {
        Tipo::Resistencia => format!("{} Ω", c.valor),
        Tipo::Capacitor => format!("{}F", c.valor),
        Tipo::Inductor => format!("{}H", c.valor),
        Tipo::Fuente => format!("{} V", c.valor),
        Tipo::Zener => format!("zener {} V", c.valor),
        Tipo::Senoidal => {
            let mut p = c.valor.split_whitespace();
            format!(
                "{} V, {}Hz",
                p.next().unwrap_or("?"),
                p.next().unwrap_or("?")
            )
        }
        Tipo::Interruptor => c.valor.clone(),
        Tipo::Led => "LED".into(),
        Tipo::Diodo => "diodo".into(),
        Tipo::Tierra | Tipo::Nodo => String::new(),
        Tipo::Amperimetro => "amperímetro".into(),
        Tipo::Voltimetro => "voltímetro".into(),
        Tipo::Foco => {
            let mut p = c.valor.split_whitespace();
            format!("foco {} V {} W", p.next().unwrap_or("?"), p.next().unwrap_or("?"))
        }
        Tipo::Fusible => format!("fusible {} A", c.valor),
        Tipo::Electrolitico => format!("{}F electrolítico", c.valor),
        Tipo::Pnp => "PNP".into(),
        Tipo::And => "AND".into(),
        Tipo::Nand => "NAND".into(),
        Tipo::Or => "OR".into(),
        Tipo::Not => "NOT".into(),
        Tipo::Logica => format!("entrada lógica en {}", c.valor),
        Tipo::Rele => format!("relé {} V", c.valor),
        Tipo::Transformador => format!("transformador {}", if c.valor.contains(':') { c.valor.clone() } else { format!("{}:1", c.valor) }),
        Tipo::Potenciometro => {
            let mut p = c.valor.split_whitespace();
            format!(
                "pot {} al {}%",
                p.next().unwrap_or("?"),
                p.next().unwrap_or("50")
            )
        }
        Tipo::Transistor => "NPN".into(),
        Tipo::OpAmp => format!("op-amp ±{} V", c.valor),
    };
    format!("{} {}", c.nombre, valor)
}

pub fn diagrama(circuito: &Circuito) -> String {
    let netlist = circuito.netlist();
    let nodo = |id: u32, pata: u8| netlist.nodos.get(&Extremo { id, pata }).cloned();
    let mut lineas = vec!["flowchart LR".to_string()];
    let mut vistos: Vec<String> = Vec::new();
    let mut declarar = |n: &str, lineas: &mut Vec<String>| {
        if !vistos.iter().any(|v| v == n) {
            vistos.push(n.to_string());
            let texto = if n == "0" {
                "⏚ tierra".to_string()
            } else {
                n.to_string()
            };
            lineas.push(format!("    N{n}((\"{texto}\"))"));
        }
    };
    for c in circuito.componentes.iter().filter(|c| c.tipo.patas() > 2) {
        lineas.push(format!(
            "    C{}[\"{}\"]",
            c.nombre,
            etiqueta(c).replace('"', "'")
        ));
        let nombres: &[&str] = match c.tipo {
            Tipo::Transistor | Tipo::Pnp => &["base", "colector", "emisor"],
            Tipo::OpAmp => &["−", "+", "salida"],
            Tipo::And | Tipo::Nand | Tipo::Or => &["entrada A", "entrada B", "salida"],
            Tipo::Rele => &["bobina +", "bobina −", "contacto", "contacto"],
            Tipo::Transformador => &["primario", "primario", "secundario", "secundario"],
            _ => &["a", "b", "cursor"],
        };
        for (p, texto) in nombres.iter().enumerate() {
            if let Some(n) = nodo(c.id, p as u8) {
                declarar(&n, &mut lineas);
                lineas.push(format!("    C{} ---|\"{texto}\"| N{n}", c.nombre));
            }
        }
    }
    for c in circuito
        .componentes
        .iter()
        .filter(|c| c.tipo != Tipo::Tierra && c.tipo.patas() == 2)
    {
        let (Some(a), Some(b)) = (nodo(c.id, 0), nodo(c.id, 1)) else {
            continue;
        };
        declarar(&a, &mut lineas);
        declarar(&b, &mut lineas);
        let flecha = if matches!(c.tipo, Tipo::Led | Tipo::Diodo | Tipo::Zener) {
            "-->"
        } else {
            "---"
        };
        lineas.push(format!(
            "    N{a} {flecha}|\"{}\"| N{b}",
            etiqueta(c).replace('"', "'")
        ));
    }
    lineas.join("\n")
}

pub fn generar(
    circuito: &Circuito,
    valores: &[String],
    chat: &[(bool, String, Vec<String>)],
) -> String {
    let mut md = String::from("# Reporte de µSim\n\n## Circuito\n\n```mermaid\n");
    md.push_str(&diagrama(circuito));
    md.push_str("\n```\n\n## Componentes\n\n| Componente | Tipo | Valor |\n|---|---|---|\n");
    for c in &circuito.componentes {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            c.nombre,
            c.tipo.nombre(),
            c.valor
        ));
    }
    md.push_str("\n## Netlist\n\n```spice\n");
    md.push_str(&circuito.netlist().texto);
    md.push_str("\n```\n\n## Simulación\n\n");
    if valores.is_empty() {
        md.push_str("Sin simular.\n");
    }
    for v in valores {
        md.push_str(&format!("- {v}\n"));
    }
    if !chat.is_empty() {
        md.push_str("\n## Conversación con Qwen\n\n");
        for (usuario, texto, pasos) in chat {
            let quien = if *usuario { "Tú" } else { "Qwen" };
            md.push_str(&format!("**{quien}:** {texto}\n\n"));
            for paso in pasos {
                md.push_str(&format!("- `{}`\n", paso.replace('`', "'")));
            }
            if !pasos.is_empty() {
                md.push('\n');
            }
        }
    }
    md
}

pub fn marca_de_tiempo() -> String {
    let segundos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 - 6 * 3600)
        .unwrap_or(0);
    let dias = segundos.div_euclid(86400);
    let z = dias + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let resto = segundos.rem_euclid(86400);
    format!(
        "{y}-{m:02}-{d:02}_{:02}{:02}",
        resto / 3600,
        resto % 3600 / 60
    )
}

pub fn guardar(texto: &str) -> Result<PathBuf, String> {
    let carpeta = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documentos/µSim");
    std::fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
    let ruta = carpeta.join(format!("reporte-{}.md", marca_de_tiempo()));
    std::fs::write(&ruta, texto).map_err(|e| e.to_string())?;
    let _ = std::process::Command::new("xdg-open").arg(&ruta).spawn();
    Ok(ruta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_reporte_trae_el_diagrama_del_divisor() {
        let c = Circuito::ejemplo_divisor();
        let d = diagrama(&c);
        assert!(d.starts_with("flowchart LR"));
        assert_eq!(d.matches("|\"").count(), 3);
        assert!(d.contains("R2 1k Ω"));
        assert!(d.contains("⏚ tierra"));
        let md = generar(&c, &["V(n2) = 7.52V".into()], &[]);
        assert!(md.contains("```mermaid") && md.contains("V(n2) = 7.52V"));
    }
}
