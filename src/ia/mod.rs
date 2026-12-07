mod herramientas;
pub mod voz;

pub use herramientas::*;

use std::f64::consts::PI;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::circuito::spice;

const MODELO: &str = "qwen3.5:2b-q4_K_M";

fn modelo() -> String {
    std::env::var("MUSIM_MODELO").unwrap_or_else(|_| MODELO.to_string())
}
const URL: &str = "http://127.0.0.1:11434";
const VUELTAS: usize = 6;

const SISTEMA: &str = "Eres el asistente de µSim, un simulador de circuitos. Recibes un mapa del \
circuito en JSON: cada componente trae su nombre, qué es, su valor, entre qué nodos está, cuánto aguanta \
y si su valor se puede cambiar. Cuando uses una herramienta, nombra los componentes exactamente como \
en el campo nombre del mapa. No calcules valores de memoria: usa las herramientas. Para voltajes y \
corrientes usa punto_de_operacion. Para saber si algo se quema usa revisar_limites. Si preguntan qué \
valor debe tener un componente para que otro no se queme, usa evitar_que_se_queme. Si piden que un \
voltaje o corriente llegue a un número, usa ajustar_valor. Si piden ver el circuito en s, en Laplace o en \
fasores, usa cambiar_dominio. Si preguntan qué cambió respecto a un snapshot, usa \
comparar_con_snapshot. Para cambiar el corte de un filtro usa \
ajustar_pasa_bajos. No cambies nada que no te pidan. Para agregar un componente usa \
agregar_componente y para quitarlo quitar_componente. Para abrir o cerrar un interruptor usa \
cambiar_valor con abierto o cerrado. No puedes mover componentes ni cables. Si te piden eso, no uses \
herramientas y responde que eso se hace a mano en el lienzo. Cuando termines, responde en una o dos frases en \
español con los números que te dieron las herramientas.";

pub fn mapa(netlist: &str) -> String {
    let mut vistos: Vec<String> = Vec::new();
    let partes: Vec<Vec<&str>> = netlist.lines().map(|l| l.split_whitespace().collect()).collect();
    let linea_de = |n: String| partes.iter().find(|p| p.first().is_some_and(|x| x.eq_ignore_ascii_case(&n)) && p.len() >= 4).cloned();
    let componentes: Vec<Value> = netlist
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 4 {
                return None;
            }
            let nombre = p[0];
            let propio = herramientas::amable(nombre);
            if vistos.contains(&propio.to_uppercase()) {
                return None;
            }
            vistos.push(propio.to_uppercase());
            let nt = |x: &str| if x == "0" { "tierra".to_string() } else { x.to_string() };
            let grande_propio = propio.to_uppercase();
            if grande_propio.starts_with("RV") && nombre.to_uppercase().ends_with(['A', 'B']) {
                let (a, b) = (linea_de(format!("{propio}A"))?, linea_de(format!("{propio}B"))?);
                let (va, vb) = (spice::valor(a[3]).unwrap_or(0.0), spice::valor(b[3]).unwrap_or(0.0));
                let total = va + vb;
                let giro = if total > 0.0 { (vb / total * 100.0).round() } else { 50.0 };
                return Some(json!({ "nombre": propio, "es": "potenciómetro", "valor": format!("{} Ω al {giro}%", formato(total)), "nodos": { "extremo": nt(a[1]), "otro extremo": nt(b[2]), "cursor": nt(a[2]) }, "se_puede_cambiar": true }));
            }
            if grande_propio.starts_with('K') && nombre.to_uppercase().starts_with("RK") {
                let s_ = linea_de(format!("S{propio}"))?;
                let activa = s_.get(5).map(|m| m.trim_start_matches(|c: char| c.is_ascii_alphabetic()).replace('_', ".")).unwrap_or_default();
                return Some(json!({ "nombre": propio, "es": "relé", "valor": format!("se activa con {activa} V"), "nodos": { "bobina +": nt(p[1]), "bobina -": nt(p[2]), "contacto": [nt(s_[1]), nt(s_[2])] }, "se_puede_cambiar": true }));
            }
            if grande_propio.starts_with('T') && nombre.to_uppercase().starts_with("RT") {
                let (lp, rs, ls) = (linea_de(format!("L{propio}P"))?, linea_de(format!("R{propio}S"))?, linea_de(format!("L{propio}S"))?);
                let relacion = spice::valor(ls[3]).filter(|l| *l > 0.0).map(|l| 1.0 / l.sqrt()).unwrap_or(1.0);
                return Some(json!({ "nombre": propio, "es": "transformador", "valor": format!("{}:1", formato(relacion)), "nodos": { "primario": [nt(p[1]), nt(lp[2])], "secundario": [nt(rs[1]), nt(ls[2])] }, "se_puede_cambiar": true }));
            }
            let n = |k: usize| if p[k] == "0" { "tierra".to_string() } else { p[k].to_string() };
            let grande = nombre.to_ascii_uppercase();
            let modelo = p[3].to_ascii_uppercase();
            let (que, valor, limite, nodos) = match grande.chars().next()? {
                'V' if grande.starts_with("VAM") => ("amperímetro", "mide corriente".into(), None, json!([n(1), n(2)])),
                'V' if grande.starts_with("VIN") => ("entrada lógica", if p[3] == "0" { "0 (0 V)".into() } else { "1 (5 V)".into() }, None, json!({ "salida": n(1) })),
                'V' if l.contains("SIN(") => ("fuente senoidal", l[l.find("SIN(")?..].split(')').next()?.to_string() + ")", None, json!({ "+": n(1), "-": n(2) })),
                'V' => ("fuente de voltaje DC", format!("{} V", p[3]), None, json!({ "+": n(1), "-": n(2) })),
                'R' if grande.starts_with("RVM") => ("voltímetro", "mide voltaje".into(), None, json!([n(1), n(2)])),
                'R' if grande.starts_with("RLP") => ("foco", format!("{} Ω", p[3]), None, json!([n(1), n(2)])),
                'R' if grande.starts_with("RF") => ("fusible", if p[3] == "1G" { "fundido".into() } else { "entero".into() }, None, json!([n(1), n(2)])),
                'R' if grande.starts_with("RK") || grande.starts_with("RT") => ("devanado", format!("{} Ω", p[3]), None, json!([n(1), n(2)])),
                'L' if grande.starts_with("LT") => ("devanado de transformador", format!("{}H", p[3]), None, json!([n(1), n(2)])),
                'K' => ("acoplamiento magnético", p[3].to_string(), None, json!([p[1], p[2]])),
                'S' => ("contacto de relé", "lo controla la bobina".into(), None, json!([n(1), n(2)])),
                'R' if grande.starts_with("RSW") => ("interruptor", if p[3] == "1m" { "cerrado".into() } else { "abierto".into() }, None, json!([n(1), n(2)])),
                'R' if grande.starts_with("RV") => ("mitad de un potenciómetro", format!("{} Ω", p[3]), None, json!([n(1), n(2)])),
                'R' => ("resistencia", format!("{} Ω", p[3]), Some(format!("{} W", spice::aguante_de(netlist, nombre).unwrap_or(spice::LIMITE_RESISTENCIA))), json!([n(1), n(2)])),
                'C' => (
                    if grande.starts_with("CE") { "capacitor electrolítico" } else { "capacitor" },
                    format!("{}F", p[3]),
                    Some(format!("{} V", spice::aguante_de(netlist, nombre).unwrap_or(if grande.starts_with("CE") { spice::LIMITE_ELECTROLITICO } else { spice::LIMITE_CAPACITOR }))),
                    json!([n(1), n(2)]),
                ),
                'L' => ("inductor", format!("{}H", p[3]), None, json!([n(1), n(2)])),
                'D' if modelo.starts_with("LED") => ("LED", "sin valor".into(), Some(format!("{} mA", spice::LIMITE_LED * 1e3)), json!({ "ánodo": n(1), "cátodo": n(2) })),
                'D' if modelo.starts_with("DIODO") => ("diodo", "sin valor".into(), Some(format!("{} mA", spice::LIMITE_DIODO * 1e3)), json!({ "ánodo": n(1), "cátodo": n(2) })),
                'D' if modelo.starts_with("DZ") => ("diodo zener", format!("{} V", modelo[2..].replace('_', ".")), None, json!({ "ánodo": n(1), "cátodo": n(2) })),
                'Q' if modelo == "QPNP" || p.get(4).is_some_and(|m| m.eq_ignore_ascii_case("QPNP")) => ("transistor PNP", "sin valor".into(), None, json!({ "colector": n(1), "base": n(2), "emisor": n(3) })),
                'Q' => ("transistor NPN", "sin valor".into(), None, json!({ "colector": n(1), "base": n(2), "emisor": n(3) })),
                'B' if !l.contains("max(min(") => ("compuerta lógica", "de 5 V".into(), None, {
                    let entradas: Vec<&str> = l.split("V(").skip(1).filter_map(|x| x.split(')').next()).collect();
                    json!({ "salida": n(1), "entradas": entradas })
                }),
                'B' => ("amplificador operacional", "ideal".into(), None, {
                    let entradas: Vec<&str> = l.split("V(").skip(1).filter_map(|x| x.split(')').next()).collect();
                    json!({ "salida": n(1), "entrada +": entradas.first(), "entrada -": entradas.get(1) })
                }),
                _ => return None,
            };
            let especial = herramientas::cambiar_especial(netlist, &propio, "1").is_some();
            let mut c = json!({ "nombre": propio, "es": que, "valor": valor, "nodos": nodos, "se_puede_cambiar": especial || valor_actual(netlist, nombre).is_some() });
            if let Some(limite) = limite {
                c["aguanta"] = json!(limite);
            }
            Some(c)
        })
        .collect();
    Value::Array(componentes).to_string()
}

pub struct Respuesta {
    pub netlist: String,
    pub explicacion: String,
    pub pasos: Vec<String>,
    pub dominio: Option<(String, f64)>,
}

#[cfg(test)]
pub fn conversar(netlist: &str, peticion: &str, chat: impl FnMut(&[Value]) -> Result<Value, String>) -> Result<Respuesta, String> {
    conversar_con(netlist, peticion, &[], chat)
}

pub fn conversar_con(
    netlist: &str,
    peticion: &str,
    snapshots: &[(String, String)],
    mut chat: impl FnMut(&[Value]) -> Result<Value, String>,
) -> Result<Respuesta, String> {
    let mut actual = netlist.to_string();
    let mut pasos = Vec::new();
    let mut recordado = false;
    let mut vistas: Vec<String> = Vec::new();
    let mut dominio = None;
    let mut mensajes = vec![
        json!({ "role": "system", "content": SISTEMA }),
        json!({ "role": "user", "content": format!("Mapa del circuito:\n{}\n\nPetición: {peticion}", mapa(netlist)) }),
    ];
    for _ in 0..VUELTAS {
        let mensaje = chat(&mensajes)?;
        let llamadas = mensaje["tool_calls"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        mensajes.push(mensaje.clone());
        let calculo_sin_aplicar = pasos
            .iter()
            .any(|p: &String| p.starts_with("calcular_rc_pasa_bajos"))
            && actual == netlist;
        if llamadas.is_empty() && calculo_sin_aplicar && !recordado {
            recordado = true;
            mensajes.push(json!({
                "role": "user",
                "content": "Calculaste un valor pero el circuito no cambió. Aplica el cambio con cambiar_valor y luego responde."
            }));
            continue;
        }
        if llamadas.is_empty() {
            return Ok(Respuesta {
                netlist: actual,
                explicacion: mensaje["content"].as_str().unwrap_or("").trim().to_string(),
                pasos,
                dominio,
            });
        }
        let firmas: Vec<String> = llamadas.iter().map(|l| l["function"].to_string()).collect();
        if firmas.iter().all(|f| vistas.contains(f)) {
            break;
        }
        vistas.extend(firmas);
        for llamada in llamadas {
            let nombre = llamada["function"]["name"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let args = &llamada["function"]["arguments"];
            let texto = usar_herramienta(&mut actual, &mut dominio, snapshots, &nombre, args);
            pasos.push(format!("{nombre}({args}) → {texto}"));
            mensajes.push(json!({ "role": "tool", "tool_name": nombre, "content": texto }));
        }
    }
    if actual == netlist && dominio.is_none() {
        return Err("Qwen no supo cómo hacerlo. Prueba pedirlo de otra forma o hazlo a mano en el lienzo".into());
    }
    Ok(Respuesta {
        netlist: actual,
        explicacion: "Hice los cambios pero no alcancé a explicarlos. Revisa los pasos".into(),
        pasos,
        dominio,
    })
}

struct Servidor(Option<Child>);

impl Servidor {
    fn responde() -> bool {
        ureq::get(&format!("{URL}/api/version"))
            .timeout(Duration::from_secs(2))
            .call()
            .is_ok()
    }

    fn asegurar() -> Result<Self, String> {
        if Self::responde() {
            return Ok(Self(None));
        }
        let hijo = Command::new("ollama")
            .arg("serve")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "No encuentro Ollama. Instálalo desde ollama.com".to_string())?;
        crate::app::anotar_hijo(hijo.id().to_string(), true);
        let servidor = Self(Some(hijo));
        let limite = Instant::now() + Duration::from_secs(15);
        while Instant::now() < limite {
            if Self::responde() {
                return Ok(servidor);
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err("Ollama no arrancó a tiempo".into())
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        if let Some(hijo) = &mut self.0 {
            let _ = Command::new("kill").arg(hijo.id().to_string()).status();
            crate::app::anotar_hijo(hijo.id().to_string(), false);
            let _ = hijo.wait();
        }
    }
}

pub fn pedir(netlist: &str, peticion: &str, snapshots: &[(String, String)]) -> Result<Respuesta, String> {
    {
        static SERVIDOR: std::sync::Mutex<Option<Servidor>> = std::sync::Mutex::new(None);
        let mut guardado = SERVIDOR.lock().map_err(|_| "no pude revisar Ollama".to_string())?;
        if guardado.is_none() || !Servidor::responde() {
            *guardado = Some(Servidor::asegurar()?);
        }
    }
    let agente = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(600))
        .build();
    conversar_con(netlist, peticion, snapshots, |mensajes| {
        let cuerpo = json!({
            "model": modelo(),
            "messages": mensajes,
            "tools": herramientas(netlist, !snapshots.is_empty()),
            "stream": false,
            "think": false,
            "keep_alive": "10m",
            "options": { "num_ctx": 4096, "num_thread": 3, "temperature": 0.2 }
        });
        let v: Value = agente
            .post(&format!("{URL}/api/chat"))
            .send_json(cuerpo)
            .map_err(|e| format!("Ollama: {e}"))?
            .into_json()
            .map_err(|e| format!("respuesta de Ollama ilegible: {e}"))?;
        Ok(v["message"].clone())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formato_en_notacion_spice() {
        assert_eq!(formato(3183.1), "3.18k");
        assert_eq!(formato(1000.0), "1k");
        assert_eq!(formato(159e-9), "159n");
        assert_eq!(formato(2.2e-6), "2.2u");
        assert_eq!(formato(47.0), "47");
        assert_eq!(formato(999.9), "1k");
        assert_eq!(formato(1.5e6), "1.5meg");
        assert_eq!(formato(1e-14), "0");
    }

    #[test]
    fn calcula_r_conservando_el_capacitor() {
        let r: Value = serde_json::from_str(&calcular_rc(spice::EJEMPLO, 500.0).unwrap()).unwrap();
        assert_eq!(r["c"], "159n");
        assert_eq!(r["r"], "2k");
        assert!(calcular_rc(spice::EJEMPLO, 0.0).is_err());
    }

    #[test]
    fn cambia_solo_el_componente_pedido() {
        let nueva = cambiar_valor(spice::EJEMPLO, "r1", "2k").unwrap();
        assert!(nueva.contains("R1 entrada salida 2k"));
        assert!(nueva.contains("C1 salida 0 159n"));
        assert!(cambiar_valor(spice::EJEMPLO, "R9", "2k").is_err());
        assert!(cambiar_valor(spice::EJEMPLO, "R1", "mucho").is_err());
    }

    #[test]
    fn el_ciclo_ejecuta_las_herramientas_que_pide_el_modelo() {
        let guion = [
            json!({ "role": "assistant", "content": "", "tool_calls": [
                { "function": { "name": "calcular_rc_pasa_bajos", "arguments": { "frecuencia_hz": 500 } } }
            ]}),
            json!({ "role": "assistant", "content": "", "tool_calls": [
                { "function": { "name": "cambiar_valor", "arguments": { "componente": "R1", "valor": "2k" } } }
            ]}),
            json!({ "role": "assistant", "content": "Cambié R1 a 2k para cortar en 500 Hz." }),
        ];
        let mut vistos = Vec::new();
        let mut turno = guion.iter();
        let r = conversar(spice::EJEMPLO, "corte en 500 Hz", |m| {
            vistos.push(m.len());
            Ok(turno.next().unwrap().clone())
        })
        .unwrap();
        assert!(r.netlist.contains("R1 entrada salida 2k"));
        assert_eq!(r.pasos.len(), 2);
        assert_eq!(r.explicacion, "Cambié R1 a 2k para cortar en 500 Hz.");
        assert_eq!(vistos, [2, 4, 6]);
    }

    #[test]
    fn si_calcula_y_no_aplica_el_codigo_se_lo_recuerda() {
        let guion = [
            json!({ "role": "assistant", "content": "", "tool_calls": [
                { "function": { "name": "calcular_rc_pasa_bajos", "arguments": { "frecuencia_hz": 500 } } }
            ]}),
            json!({ "role": "assistant", "content": "Listo, R1 es 2k." }),
            json!({ "role": "assistant", "content": "", "tool_calls": [
                { "function": { "name": "cambiar_valor", "arguments": { "componente": "R1", "valor": "2k" } } }
            ]}),
            json!({ "role": "assistant", "content": "Ahora sí, R1 vale 2k." }),
        ];
        let mut turno = guion.iter();
        let mut recordatorio = false;
        let r = conversar(spice::EJEMPLO, "corte en 500 Hz", |m| {
            recordatorio |= m.iter().any(|x| {
                x["content"]
                    .as_str()
                    .is_some_and(|c| c.contains("no cambió"))
            });
            Ok(turno.next().unwrap().clone())
        })
        .unwrap();
        assert!(recordatorio);
        assert!(r.netlist.contains("R1 entrada salida 2k"));
        assert_eq!(r.explicacion, "Ahora sí, R1 vale 2k.");
    }

    #[test]
    fn el_zener_se_cambia_por_voltaje_y_el_led_no_tiene_valor() {
        let netlist = "V1 a 0 17 AC 1\nR1 a b 330\nD1 b 0 LED\nD2 0 b DZ2_5";
        let nueva = cambiar_valor(netlist, "D2", "3.3V").unwrap();
        assert!(nueva.contains("D2 0 b DZ3_3"));
        assert!(cambiar_valor(netlist, "D1", "2").is_err());
        assert_eq!(resolver(netlist, "DZ2_5"), "D2");
        assert_eq!(resolver(netlist, "LED"), "D1");
    }

    #[test]
    fn el_mapa_explica_cada_componente() {
        let m: Value = serde_json::from_str(&mapa("V1 n1 0 17 AC 1\nR1 n1 n2 330\nD1 n2 0 LED\nD2 0 n2 DZ2_5\nQ1 c b 0 QNPN")).unwrap();
        assert_eq!(m[0]["es"], "fuente de voltaje DC");
        assert_eq!(m[0]["valor"], "17 V");
        assert_eq!(m[2]["es"], "LED");
        assert_eq!(m[2]["se_puede_cambiar"], false);
        assert_eq!(m[2]["aguanta"], "20 mA");
        assert_eq!(m[3]["es"], "diodo zener");
        assert_eq!(m[3]["valor"], "2.5 V");
        assert_eq!(m[3]["nodos"]["ánodo"], "tierra");
        assert_eq!(m[3]["se_puede_cambiar"], true);
        assert_eq!(m[4]["nodos"]["emisor"], "tierra");
        assert_eq!(m[4]["se_puede_cambiar"], false);
    }

    #[test]
    fn ajustar_valor_resuelve_casos_distintos() {
        let led = "V1 a 0 17 AC 1\nR1 a b 330\nD1 b 0 LED\nD2 0 b DZ2_5";
        for componente in ["D2", "R1"] {
            let (nueva, texto) = ajustar_valor(led, componente, "I(D1)", 15e-3).unwrap();
            let i = medir(&nueva, "I(D1)").unwrap();
            assert!((i - 15e-3).abs() < 0.2e-3, "{componente}: {texto}");
        }
        for cambiar in ["D2", "R1", "V1"] {
            let (nueva, texto) = evitar_que_se_queme(led, cambiar, "D1").unwrap();
            assert!(medir(&nueva, "I(D1)").unwrap() < 0.02, "{texto}");
        }
        let divisor = "V1 a 0 10 AC 1\nR1 a b 330\nR2 b 0 1k";
        assert!(evitar_que_se_queme(divisor, "R1", "R2").is_err());
        let (nueva, _) = evitar_que_se_queme(led, "D1", "D2").unwrap();
        assert!(medir(&nueva, "I(D1)").unwrap() < 0.02);
        let (nueva, _) = ajustar_valor(divisor, "R2", "V(b)", 5.0).unwrap();
        assert!((medir(&nueva, "V(b)").unwrap() - 5.0).abs() < 0.01);
        let r2 = valor_actual(&nueva, "R2").unwrap();
        assert!((r2 - 330.0).abs() < 0.05, "{r2}");
        let negativo = "V1 0 a 10 AC 1\nR1 a b 330\nR2 b 0 1k";
        let (nueva, _) = ajustar_valor(negativo, "R2", "V(b)", -5.0).unwrap();
        assert!((medir(&nueva, "V(b)").unwrap() + 5.0).abs() < 0.01);
        let interruptor = "V1 a 0 5 AC 1\nRSW1 a b 1G\nRV1A b c 5k\nRV1B c 0 5k\nBU1 d 0 V=max(min(100k*(V(b)-V(c)),12),-12)";
        assert!(cambiar_valor(interruptor, "RSW1", "1m").is_err());
        assert!(cambiar_valor(interruptor, "RV1A", "1k").is_err());
        let m: Value = serde_json::from_str(&mapa(interruptor)).unwrap();
        assert_eq!(m[1]["nombre"], "SW1");
        assert_eq!(m[1]["se_puede_cambiar"], true);
        assert_eq!(m[2]["nombre"], "RV1");
        assert_eq!(m[2]["es"], "potenciómetro");
        assert_eq!(m[2]["valor"], "10k Ω al 50%");
        assert_eq!(m[3]["nombre"], "U1");
        assert_eq!(m[3]["nodos"]["entrada +"], "b");
        assert_eq!(m.as_array().unwrap().len(), 4);
        assert!(ajustar_valor(divisor, "R2", "V(b)", 50.0).is_err());
        assert!(calcular_rc(divisor, 500.0).is_err());
        assert!(!herramientas(divisor, false).to_string().contains("pasa_bajos"));
        assert!(!herramientas(divisor, false).to_string().contains("snapshot"));
        assert!(herramientas(divisor, true).to_string().contains("comparar_con_snapshot"));
    }

    #[test]
    fn agregar_componente_en_paralelo_y_entre_nodos() {
        let red = "V1 n1 0 5\nR1 n1 n2 330\nD1 n2 0 LED_ROJO\nR2 n2 0 1k";
        let (n, t) = agregar_componente(red, &json!({ "tipo": "led", "valor": "verde", "en_paralelo_a": "R2" })).unwrap();
        assert!(n.ends_with("D2 n2 0 LED_VERDE\n"), "{n}");
        assert!(t.contains("D2"));
        let (n, _) = agregar_componente(red, &json!({ "tipo": "resistencia", "valor": "2.2k", "nodo_a": "n1", "nodo_b": "tierra" })).unwrap();
        assert!(n.contains("R3 n1 0 2.2k"), "{n}");
        let (n, _) = agregar_componente(red, &json!({ "tipo": "capacitor", "en_paralelo_a": "r1" })).unwrap();
        assert!(n.contains("C1 n1 n2 100n"), "{n}");
        let (n, _) = agregar_componente(red, &json!({ "tipo": "zener", "valor": "5.1V", "en_paralelo_a": "D1" })).unwrap();
        assert!(n.contains("D2 n2 0 DZ5_1"), "{n}");
        assert!(agregar_componente(red, &json!({ "tipo": "led", "en_paralelo_a": "R9" })).is_err());
        assert!(agregar_componente(red, &json!({ "tipo": "transistor", "en_paralelo_a": "R1" })).is_err());
        assert!(agregar_componente(red, &json!({ "tipo": "led", "nodo_a": "n7", "nodo_b": "0" })).is_err());
        let r = conversar(red, "agrega un led en paralelo a R2", {
            let mut guion = vec![
                json!({ "role": "assistant", "content": "Listo, agregué D2." }),
                json!({ "role": "assistant", "content": "", "tool_calls": [
                    { "function": { "name": "agregar_componente", "arguments": { "tipo": "led", "en_paralelo_a": "R2" } } }
                ]}),
            ];
            move |_| Ok(guion.pop().unwrap())
        })
        .unwrap();
        assert!(r.netlist.contains("D2 n2 0 LED_ROJO"), "{}", r.netlist);
        let op = punto_de_operacion(&r.netlist).unwrap();
        assert!(op.contains("D2"), "ngspice ve el LED nuevo: {op}");
        let r = conversar(red, "R2 a 10k", {
            let mut guion = vec![
                json!({ "role": "assistant", "content": "Listo." }),
                json!({ "role": "assistant", "content": "", "tool_calls": [
                    { "function": { "name": "cambiar_valor", "arguments": { "componente": "R2", "valor": "10k Ω" } } }
                ]}),
            ];
            move |_| Ok(guion.pop().unwrap())
        })
        .unwrap();
        assert!(r.netlist.contains("R2 n2 0 10k\n") || r.netlist.ends_with("R2 n2 0 10k"), "{}", r.netlist);
    }

    #[test]
    fn proteger_el_led_no_quema_la_resistencia() {
        let red = "V1 n1 0 25\nD1 n1 n2 LED_ROJO\nR1 n2 0 330";
        let (nueva, _) = evitar_que_se_queme(red, "R1", "D1").unwrap();
        let quemados: Vec<String> = spice::revisar(&nueva).unwrap().into_iter().filter(|r| r.se_quema).map(|r| r.componente).collect();
        assert!(quemados.is_empty(), "{quemados:?} en {nueva}");
        let r = conversar(red, "que pasen 15 mA por D1", {
            let mut guion = vec![
                json!({ "role": "assistant", "content": "Listo." }),
                json!({ "role": "assistant", "content": "", "tool_calls": [
                    { "function": { "name": "ajustar_valor", "arguments": { "componente": "R1", "medida": "I(D1)", "objetivo": "15m" } } }
                ]}),
            ];
            move |_| Ok(guion.pop().unwrap())
        })
        .unwrap();
        assert!(r.pasos[0].contains("se quema: R1"), "{:?}", r.pasos);
    }

    #[test]
    fn comparar_con_un_snapshot_dice_que_cambio_y_que_se_quema() {
        let antes = "V1 n1 0 25\nD1 n1 n2 LED_ROJO\nR1 n2 0 3.3k".to_string();
        let ahora = "V1 n1 0 25\nD1 n1 n2 LED_ROJO\nR1 n2 0 330\nC1 n2 0 1u";
        let snaps = vec![("Snapshot 1 de las 10:00, 3 piezas".to_string(), antes)];
        let t = comparar_con_snapshot(ahora, &snaps, "1").unwrap();
        let v: Value = serde_json::from_str(&t).unwrap();
        let cambios = v["cambios_en_el_circuito"].to_string();
        assert!(cambios.contains("R1 cambió de «n2 0 3.3k» a «n2 0 330»") && cambios.contains("C1 es nueva"), "{cambios}");
        assert!(v["medidas_que_cambiaron"].to_string().contains("I(D1)"), "{t}");
        assert_eq!(v["se_quemaban_antes"].as_array().unwrap().len(), 0, "{t}");
        assert!(v["se_queman_ahora"].to_string().contains("D1"), "{t}");
        assert!(comparar_con_snapshot(ahora, &snaps, "").unwrap().contains("1: Snapshot 1"));
        assert!(comparar_con_snapshot(ahora, &snaps, "10:00").is_ok());
        assert!(comparar_con_snapshot(ahora, &[], "1").is_err());
    }

    #[test]
    fn agregar_cualquier_pieza_y_que_aparezca_de_verdad() {
        use crate::circuito::{Circuito, Tipo};
        let mut c = Circuito::ejemplo_led();
        let red = c.netlist().texto;
        let (red, _) = agregar_componente(&red, &json!({ "tipo": "transformador", "nodos": ["n1", "0", "n2", "0"] })).unwrap();
        let (red, _) = agregar_componente(&red, &json!({ "tipo": "foco", "valor": "24 10", "en_paralelo_a": "R1" })).unwrap();
        let (red, _) = agregar_componente(&red, &json!({ "tipo": "and", "nodos": ["n1", "n2", "n2"] })).unwrap();
        assert!(spice::operacion(&red).is_ok(), "{red}");
        let antes = c.componentes.len();
        c.aplicar(&red);
        let tipos: Vec<Tipo> = c.componentes.iter().skip(antes).map(|x| x.tipo).filter(|t| *t != Tipo::Tierra).collect();
        assert_eq!(tipos, vec![Tipo::Transformador, Tipo::Foco, Tipo::And], "{red}");
        assert_eq!(c.componentes.iter().find(|x| x.tipo == Tipo::Foco).unwrap().valor, "24 10");
        assert!(agregar_componente(&red, &json!({ "tipo": "transformador", "nodos": ["n1", "0"] })).is_err());
        assert!(agregar_componente(&red, &json!({ "tipo": "foco", "nodos": ["n1", "n9"] })).is_err());
    }

    #[test]
    fn si_repite_la_misma_llamada_se_corta_rapido() {
        let mut vueltas = 0;
        let r = conversar(spice::EJEMPLO, "agrega un led", |_| {
            vueltas += 1;
            Ok(json!({ "role": "assistant", "content": "", "tool_calls": [
                { "function": { "name": "punto_de_operacion", "arguments": {} } }
            ]}))
        });
        assert_eq!(vueltas, 2);
        assert!(r.is_err());
    }

    #[test]
    fn herramienta_desconocida_se_le_reporta_al_modelo() {
        let guion = [
            json!({ "role": "assistant", "content": "", "tool_calls": [
                { "function": { "name": "volar", "arguments": {} } }
            ]}),
            json!({ "role": "assistant", "content": "No pude." }),
        ];
        let mut turno = guion.iter();
        let r = conversar(spice::EJEMPLO, "algo", |_| {
            Ok(turno.next().unwrap().clone())
        })
        .unwrap();
        assert!(r.pasos[0].contains("error: no existe la herramienta volar"));
        assert_eq!(r.netlist, spice::EJEMPLO);
    }

    #[test]
    fn ajustar_aplica_el_cambio_en_un_paso() {
        let (nueva, texto) = ajustar_pasa_bajos(spice::EJEMPLO, 500.0).unwrap();
        assert!(nueva.contains("R1 entrada salida 2k"), "{nueva}");
        assert!(texto.starts_with("R1 ahora vale 2k"));
    }

    #[test]
    fn herramientas_de_dc_responden_en_json() {
        let led = "V1 a 0 25\nD1 a b LED\nR1 b 0 330";
        let op: Value = serde_json::from_str(&punto_de_operacion(led).unwrap()).unwrap();
        assert_eq!(op["voltajes"]["a"], "25V");
        assert_eq!(op["corrientes"]["D1"], "69.8mA");
        let lim: Value = serde_json::from_str(&revisar_limites(led).unwrap()).unwrap();
        assert!(
            lim.as_array()
                .unwrap()
                .iter()
                .all(|r| r["se_quema"] == true)
        );
    }

    #[test]
    #[ignore]
    fn qwen_elige_el_zener() {
        let zener = "V1 n1 0 17 AC 1\nR1 n1 n2 330\nD1 n2 0 LED\nD2 0 n2 DZ2_5";
        let divisor = "V1 n1 0 10 AC 1\nR1 n1 n2 330\nR2 n2 0 1k";
        for (netlist, pregunta) in [
            (zener, "que valor deberia tener el diodo zenner para que no se queme el led?"),
            (divisor, "que valor necesita R2 para que el nodo n2 tenga 5 volts?"),
        ] {
            let r = pedir(netlist, pregunta, &[]).unwrap();
            println!("PREGUNTA: {pregunta}\nPASOS: {:#?}\nRESPUESTA: {}\nNETLIST: {}", r.pasos, r.explicacion, r.netlist);
        }
    }

    #[test]
    #[ignore]
    fn qwen_dice_si_el_led_se_quema() {
        let r = pedir("V1 a 0 25\nD1 a b LED\nR1 b 0 330", "¿Este LED se quema?", &[]).unwrap();
        println!("{}\n{:#?}", r.explicacion, r.pasos);
        assert!(r.pasos.iter().any(|p| p.starts_with("revisar_limites")));
    }

    #[test]
    #[ignore]
    fn qwen_ajusta_el_corte_de_verdad() {
        let r = pedir(spice::EJEMPLO, "Hazlo pasa bajos con corte en 500 Hz", &[]).unwrap();
        println!("{}\n{}\n{:#?}", r.netlist, r.explicacion, r.pasos);
        let puntos = spice::simular(&r.netlist, "salida").unwrap();
        let corte = spice::corte(&puntos).unwrap();
        assert!((corte / 500.0 - 1.0).abs() < 0.05, "corte {corte}");
    }
}
