pub mod servidor;

use std::io::{BufRead, Write};
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::circuito::Circuito;
use crate::ia;

fn carpeta() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documentos/µSim/circuitos")
}

fn propias() -> Vec<Value> {
    let herramienta = |nombre: &str, descripcion: &str, propiedades: Value, requeridos: &[&str]| {
        json!({
            "name": nombre,
            "description": descripcion,
            "inputSchema": { "type": "object", "properties": propiedades, "required": requeridos }
        })
    };
    vec![
        herramienta("lista_de_circuitos", "Lista los circuitos guardados desde µSim.", json!({}), &[]),
        herramienta(
            "abrir_circuito",
            "Abre un circuito guardado desde µSim para trabajar con él.",
            json!({ "nombre": { "type": "string", "description": "Nombre sin .json" } }),
            &["nombre"],
        ),
        herramienta(
            "escribir_netlist",
            "Reemplaza el circuito por uno nuevo y lo acomoda solo. Una línea por pieza como NOMBRE nodos valor, por ejemplo V1 n1 0 9, R1 n1 n2 1k, SW1 n1 n2 cerrado, RV1 n1 0 n2 10k 50 (extremo, extremo, cursor y porcentaje), C1 n2 0 100u, D1 n2 0 LED_ROJO, Q1 c b e 2N2222, AND1 a b s, VIN1 a 0 1. Úsala para armar o rehacer un circuito.",
            json!({ "netlist": { "type": "string" } }),
            &["netlist"],
        ),
        herramienta("ver_circuito", "Regresa el mapa del circuito en JSON y su netlist SPICE.", json!({}), &[]),
        herramienta("ver_hojas", "Dice cuántas hojas tiene el cuaderno de µSim, en cuál estás y qué piezas tiene cada una.", json!({}), &[]),
        herramienta(
            "cambiar_hoja",
            "Pasa a otra hoja del cuaderno. Con un número mayor al total crea una hoja nueva en blanco. Úsala para armar cada circuito en su propia hoja.",
            json!({ "hoja": { "type": "integer", "description": "Número de hoja, empezando en 1" } }),
            &["hoja"],
        ),
        herramienta("acomodar_circuito", "Reacomoda las piezas y los cables del lienzo para que se lea mejor, sin cambiar el circuito. Úsala después de agregar varias piezas.", json!({}), &[]),
        herramienta("tomar_snapshot", "Guarda el circuito actual como snapshot para compararlo después con comparar_con_snapshot.", json!({}), &[]),
        herramienta(
            "guardar_circuito",
            "Guarda el circuito para abrirlo en µSim con Archivo, Abrir circuito.",
            json!({ "nombre": { "type": "string" } }),
            &["nombre"],
        ),
    ]
}

fn lista_de_herramientas() -> Value {
    let compartidas = ia::herramientas("C1 n1 0 1", true)
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|h| json!({ "name": h["function"]["name"], "description": h["function"]["description"], "inputSchema": h["function"]["parameters"] }));
    json!({ "tools": propias().into_iter().chain(compartidas).collect::<Vec<_>>() })
}

#[derive(Default)]
pub struct Mesa {
    pub circuito: Circuito,
    pub snapshots: Option<Vec<(String, String)>>,
    pub dominio: Option<(String, f64)>,
    pub snapshot_nuevo: bool,
    pub hojas: Option<(usize, Vec<String>)>,
    pub ir_a_hoja: Option<usize>,
}

impl Mesa {
    pub fn llamar(&mut self, nombre: &str, args: &Value) -> Result<String, String> {
        let texto = |k: &str| args[k].as_str().map(str::trim).unwrap_or("").to_string();
        match nombre {
            "lista_de_circuitos" => {
                let mut nombres: Vec<String> = std::fs::read_dir(carpeta())
                    .map(|d| d.flatten().filter_map(|e| e.path().file_stem().map(|n| n.to_string_lossy().to_string())).collect())
                    .unwrap_or_default();
                nombres.sort();
                Ok(if nombres.is_empty() { "No hay circuitos guardados".into() } else { nombres.join("\n") })
            }
            "abrir_circuito" => {
                let nombre = texto("nombre");
                if nombre.is_empty() || nombre.contains(['/', '\\']) || nombre.contains("..") {
                    return Err("el nombre no puede llevar carpetas. Usa lista_de_circuitos".into());
                }
                let ruta = carpeta().join(format!("{nombre}.json"));
                let leido = std::fs::read_to_string(&ruta)
                    .map_err(|_| format!("no encuentro {}. Usa lista_de_circuitos", ruta.display()))?;
                let valor: Value = serde_json::from_str(&leido).map_err(|e| e.to_string())?;
                self.circuito = Circuito::de_archivo(&valor)?;
                Ok(format!("Abrí {}. {}", texto("nombre"), ia::mapa(&self.circuito.netlist().texto)))
            }
            "escribir_netlist" => {
                self.circuito = Circuito::de_netlist(&texto("netlist"))?;
                Ok(ia::mapa(&self.circuito.netlist().texto))
            }
            "ver_hojas" => {
                let (actual, hojas) = self.hojas.as_ref().ok_or("las hojas solo existen con µSim abierto y el servidor MCP activo")?;
                Ok(hojas.iter().enumerate().map(|(k, h)| format!("Hoja {}{}: {h}", k + 1, if k == *actual { " (actual)" } else { "" })).collect::<Vec<_>>().join("\n"))
            }
            "cambiar_hoja" => {
                let (_, hojas) = self.hojas.as_ref().ok_or("las hojas solo existen con µSim abierto y el servidor MCP activo")?;
                let n = args["hoja"].as_u64().or_else(|| texto("hoja").parse().ok()).filter(|n| *n >= 1).ok_or("falta el número de hoja, empezando en 1")? as usize;
                let k = (n - 1).min(hojas.len());
                self.ir_a_hoja = Some(k);
                Ok(if k == hojas.len() { format!("Abrí la hoja {} en blanco", k + 1) } else { format!("Pasé a la hoja {}", k + 1) })
            }
            "acomodar_circuito" => {
                self.circuito = self.circuito.acomodado().ok_or("no pude acomodar este circuito")?;
                Ok("Listo, el circuito quedó reacomodado".into())
            }
            "tomar_snapshot" => {
                let netlist = self.circuito.netlist().texto;
                let lista = self.snapshots.get_or_insert_with(Vec::new);
                lista.push((format!("Snapshot {}", lista.len() + 1), netlist));
                self.snapshot_nuevo = true;
                Ok(format!("Guardé el snapshot {}", lista.len()))
            }
            "ver_circuito" => {
                let netlist = self.circuito.netlist().texto;
                Ok(format!("mapa: {}\n\nnetlist:\n{netlist}", ia::mapa(&netlist)))
            }
            "guardar_circuito" => {
                let limpio: String = texto("nombre").chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
                if limpio.is_empty() {
                    return Err("falta el nombre".into());
                }
                let ruta = carpeta().join(format!("{limpio}.json"));
                std::fs::create_dir_all(carpeta())
                    .and_then(|_| std::fs::write(&ruta, serde_json::to_string_pretty(&self.circuito.a_json()).unwrap_or_default()))
                    .map_err(|e| e.to_string())?;
                Ok(format!("Guardé {}", ruta.display()))
            }
            otro => {
                if self.circuito.componentes.is_empty() {
                    return Err("no hay circuito. Usa abrir_circuito o escribir_netlist primero".into());
                }
                let mut actual = self.circuito.netlist().texto;
                let antes = actual.clone();
                let mut dominio = None;
                let guardados: Vec<(String, String)> = if let Some(s) = &self.snapshots {
                    s.clone()
                } else {
                    std::fs::read_dir(carpeta())
                    .map(|d| {
                        d.flatten()
                            .filter_map(|e| {
                                let nombre = e.path().file_stem()?.to_string_lossy().to_string();
                                let valor: Value = serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok()?;
                                Some((nombre, Circuito::de_archivo(&valor).ok()?.netlist().texto))
                            })
                            .collect()
                    })
                    .unwrap_or_default()
                };
                let resultado = ia::usar_herramienta(&mut actual, &mut dominio, &guardados, otro, args);
                if actual != antes {
                    self.circuito.aplicar(&actual);
                }
                if dominio.is_some() {
                    self.dominio = dominio;
                }
                match resultado.strip_prefix("error: ") {
                    Some(e) => Err(e.to_string()),
                    None => Ok(resultado),
                }
            }
        }
    }
}

pub fn responder(mesa: &mut Mesa, pedido: &Value) -> Option<Value> {
    let id = pedido.get("id")?.clone();
    let resultado = match pedido["method"].as_str().unwrap_or("") {
        "initialize" => json!({
            "protocolVersion": pedido["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "musim", "version": env!("CARGO_PKG_VERSION") },
            "instructions": "µSim simula circuitos con ngspice y los dibuja en un lienzo. Para armar o rehacer un circuito escribe la netlist completa con escribir_netlist y µSim la acomoda sola. Para quitar una pieza usa quitar_componente, nunca le pongas un valor enorme para desconectarla. agregar_componente es solo para sumar una pieza a un circuito que ya está bien. Los números salen de las herramientas, no los calcules tú."
        }),
        "ping" => json!({}),
        "tools/list" => lista_de_herramientas(),
        "tools/call" => {
            let nombre = pedido["params"]["name"].as_str().unwrap_or("");
            let args = pedido["params"].get("arguments").cloned().unwrap_or(json!({}));
            let (texto, error) = match mesa.llamar(nombre, &args) {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            };
            json!({ "content": [{ "type": "text", "text": texto }], "isError": error })
        }
        otro => {
            return Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("método desconocido: {otro}") } }));
        }
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": resultado }))
}

pub fn servir() {
    let mut mesa = Mesa::default();
    let mut salida = std::io::stdout().lock();
    for linea in std::io::stdin().lock().lines().map_while(Result::ok) {
        let respuesta = match serde_json::from_str::<Value>(&linea) {
            Ok(pedido) => responder(&mut mesa, &pedido),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": e.to_string() } })),
        };
        if let Some(r) = respuesta {
            let _ = writeln!(salida, "{r}");
            let _ = salida.flush();
        }
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn hojas_solo_en_vivo_y_crear_una_nueva() {
        let mut aparte = super::Mesa::default();
        assert!(aparte.llamar("ver_hojas", &serde_json::json!({})).is_err());
        let mut vivo = super::Mesa { hojas: Some((0, vec!["V1, R1".into()])), ..Default::default() };
        assert!(vivo.llamar("ver_hojas", &serde_json::json!({})).unwrap().contains("Hoja 1 (actual): V1, R1"));
        assert!(vivo.llamar("cambiar_hoja", &serde_json::json!({ "hoja": 5 })).unwrap().contains("hoja 2 en blanco"));
        assert_eq!(vivo.ir_a_hoja, Some(1));
    }

    #[test]
    fn tomar_snapshot_y_comparar() {
        let mut mesa = super::Mesa { circuito: crate::circuito::Circuito::ejemplo_divisor(), ..Default::default() };
        assert!(mesa.llamar("tomar_snapshot", &serde_json::json!({})).unwrap().contains("1"));
        assert!(mesa.snapshot_nuevo);
        assert_eq!(mesa.snapshots.as_ref().unwrap().len(), 1);
    }

    use super::*;

    fn pedir(mesa: &mut Mesa, metodo: &str, params: Value) -> Value {
        responder(mesa, &json!({ "jsonrpc": "2.0", "id": 1, "method": metodo, "params": params })).unwrap()
    }

    #[test]
    fn un_cliente_mcp_puede_simular_y_cambiar_el_circuito() {
        let mut mesa = Mesa::default();
        let inicio = pedir(&mut mesa, "initialize", json!({ "protocolVersion": "2025-06-18" }));
        assert_eq!(inicio["result"]["serverInfo"]["name"], "musim");
        let lista = pedir(&mut mesa, "tools/list", json!({}));
        let nombres: Vec<&str> = lista["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        for n in ["escribir_netlist", "punto_de_operacion", "evitar_que_se_queme", "agregar_componente", "cambiar_dominio"] {
            assert!(nombres.contains(&n), "{n} en {nombres:?}");
        }
        let sin = pedir(&mut mesa, "tools/call", json!({ "name": "revisar_limites", "arguments": {} }));
        assert_eq!(sin["result"]["isError"], true);
        pedir(&mut mesa, "tools/call", json!({ "name": "escribir_netlist", "arguments": { "netlist": "V1 n1 0 25\nD1 n1 n2 LED_ROJO\nR1 n2 0 330" } }));
        let limites = pedir(&mut mesa, "tools/call", json!({ "name": "revisar_limites", "arguments": {} }));
        assert!(limites["result"]["content"][0]["text"].as_str().unwrap().contains("\"se_quema\":true"));
        let arreglo = pedir(&mut mesa, "tools/call", json!({ "name": "evitar_que_se_queme", "arguments": { "cambiar": "R1", "proteger": "D1" } }));
        assert_eq!(arreglo["result"]["isError"], false, "{arreglo}");
        let despues = pedir(&mut mesa, "tools/call", json!({ "name": "revisar_limites", "arguments": {} }));
        assert!(!despues["result"]["content"][0]["text"].as_str().unwrap().contains("\"se_quema\":true"), "{despues}");
        assert!(responder(&mut mesa, &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
        let raro = pedir(&mut mesa, "volar", json!({}));
        assert_eq!(raro["error"]["code"], -32601);
    }
}
