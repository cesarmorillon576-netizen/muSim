use super::*;

const PUERTO_MCP: u16 = 8770;

impl App {
    pub(super) fn apagar_mcp(&mut self) {
        if let Some(bandera) = self.mcp_apagar.take() {
            servidor::detener(PUERTO_MCP, &bandera);
        }
        self.mcp_vivo = None;
        self.aviso_mcp = None;
    }

    pub(super) fn iniciar_mcp_vivo(&mut self, ctx: &egui::Context) {
        const PUERTO: u16 = PUERTO_MCP;
        if self.mcp_vivo.is_none() {
            let (tx, rx) = mpsc::channel::<(String, mpsc::Sender<Option<String>>)>();
            let despertar = ctx.clone();
            let arranco = servidor::escuchar(PUERTO, move |cuerpo| {
                let (tx_respuesta, rx_respuesta) = mpsc::channel();
                tx.send((cuerpo.to_string(), tx_respuesta)).ok()?;
                despertar.request_repaint();
                rx_respuesta
                    .recv_timeout(Duration::from_secs(120))
                    .unwrap_or_else(|_| Some(r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32000,"message":"µSim no contestó"}}"#.to_string()))
            });
            match arranco {
                Ok(bandera) => self.mcp_apagar = Some(bandera),
                Err(e) => {
                    self.chat.push((false, format!("No pude abrir el puerto {PUERTO}: {e}"), Vec::new()));
                    return;
                }
            }
            self.mcp_vivo = Some(rx);
        }
        let config = serde_json::json!({ "mcp": { "musim": { "type": "remote", "url": format!("http://127.0.0.1:{PUERTO}/mcp"), "enabled": true } } });
        ctx.copy_text(serde_json::to_string_pretty(&config).unwrap_or_default());
        self.aviso_mcp = Some(("Configuración copiada".into(), self.reloj));
    }

    fn resumen_de_hoja(&self, k: usize) -> String {
        let circuito = if k == self.hoja_actual { &self.circuito } else { &self.hojas[k].circuito };
        let nombres: Vec<&str> = circuito.componentes.iter().filter(|c| !matches!(c.tipo, Tipo::Nodo | Tipo::Tierra)).map(|c| c.nombre.as_str()).collect();
        if nombres.is_empty() { "vacía".into() } else { nombres.join(", ") }
    }

    pub(super) fn atender_mcp(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.mcp_vivo else { return };
        let pendientes: Vec<_> = rx.try_iter().collect();
        for (cuerpo, tx) in pendientes {
            let pedido: serde_json::Value = match serde_json::from_str(&cuerpo) {
                Ok(v) => v,
                Err(e) => {
                    let _ = tx.send(Some(serde_json::json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": e.to_string() } }).to_string()));
                    continue;
                }
            };
            let herramienta = (pedido["method"] == "tools/call").then(|| pedido["params"]["name"].as_str().unwrap_or("").to_string());
            let antes = self.netlist.clone();
            let hojas = (self.hoja_actual, (0..self.hojas.len()).map(|k| self.resumen_de_hoja(k)).collect());
            let mut mesa = mcp::Mesa {
                circuito: std::mem::take(&mut self.circuito),
                snapshots: Some(self.snapshots.iter().map(|(n, c)| (n.clone(), c.netlist().texto)).collect()),
                dominio: None,
                snapshot_nuevo: false,
                hojas: Some(hojas),
                ir_a_hoja: None,
            };
            let respuesta = mcp::responder(&mut mesa, &pedido);
            self.circuito = mesa.circuito;
            if let Some(k) = mesa.ir_a_hoja {
                self.cambiar_hoja(k);
            }
            if mesa.snapshot_nuevo {
                if self.accion_pendiente.is_none() && self.pagina.is_none() {
                    self.pedir_pagina(ctx, Accion::Snapshot);
                } else {
                    self.hacer(Accion::Snapshot);
                }
            }
            if let Some(nombre) = &herramienta {
                if matches!(nombre.as_str(), "abrir_circuito" | "escribir_netlist") {
                    self.lienzo.reiniciar();
                }
                if nombre == "acomodar_circuito" {
                    self.lienzo.encuadrar_todo();
                }
                self.sincronizar();
                let cambio_dominio = mesa.dominio.is_some();
                if let Some((d, f)) = mesa.dominio {
                    let d = match d.as_str() {
                        "s" => dominio::Dominio::S,
                        "fasores" => dominio::Dominio::Fasor,
                        _ => dominio::Dominio::Tiempo,
                    };
                    if f > 0.0 {
                        self.lienzo.frecuencia = f;
                    }
                    self.elegir_dominio(d, self.reloj as f32);
                }
                let marca = if mesa.ir_a_hoja.is_some() { "Hoja" } else if self.netlist != antes { "Edición" } else if cambio_dominio { "Dominio" } else { "Consulta" };
                self.aviso_mcp = Some((marca.into(), self.reloj));
            }
            let _ = tx.send(respuesta.map(|v| v.to_string()));
        }
    }

    pub(super) fn pedir(&mut self) {
        let (tx, rx) = mpsc::channel();
        let (netlist, peticion) = (self.netlist.clone(), self.peticion.trim().to_string());
        let snapshots: Vec<(String, String)> = self.snapshots.iter().map(|(n, c)| (n.clone(), c.netlist().texto)).collect();
        self.chat.push((true, peticion.clone(), Vec::new()));
        std::thread::spawn(move || {
            let _ = tx.send(ia::pedir(&netlist, &peticion, &snapshots));
        });
        self.pidiendo = Some((rx, Instant::now()));
        self.pedido_en = (self.hoja_actual, self.netlist.clone());
        self.peticion.clear();
        self.voz = self.voz_activa.then(voz::preparar);
    }

    pub(super) fn revisar_ia(&mut self, ctx: &egui::Context) {
        let Some(estado) = self.pidiendo.as_ref().map(|(rx, _)| rx.try_recv()) else {
            return;
        };
        let respuesta = match estado {
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => (
                String::from("La consulta a Qwen se cerró sin respuesta"),
                Vec::new(),
            ),
            Ok(Err(error)) => (error, Vec::new()),
            Ok(Ok(r)) if r.netlist != self.netlist && self.pedido_en != (self.hoja_actual, self.netlist.clone()) => {
                ("Cambiaste el circuito mientras Qwen pensaba, así que no apliqué su respuesta. Pídelo otra vez".to_string(), r.pasos)
            }
            Ok(Ok(r)) => {
                self.circuito.aplicar(&r.netlist);
                self.sincronizar();
                if let Some((d, f)) = &r.dominio {
                    let d = match d.as_str() {
                        "s" => dominio::Dominio::S,
                        "fasores" => dominio::Dominio::Fasor,
                        _ => dominio::Dominio::Tiempo,
                    };
                    if *f > 0.0 {
                        self.lienzo.frecuencia = *f;
                    }
                    self.elegir_dominio(d, self.reloj as f32);
                }
                let texto = if r.explicacion.is_empty() {
                    "Listo".to_string()
                } else {
                    r.explicacion
                };
                if let Some(tx) = self.voz.take() {
                    let piezas: Vec<(String, &str)> = self.circuito.componentes.iter().map(|c| (c.nombre.clone(), c.tipo.nombre())).collect();
                    let _ = tx.send(voz::para_hablar(&texto, &piezas));
                }
                (texto, r.pasos)
            }
        };
        self.pidiendo = None;
        self.voz = None;
        self.chat.push((false, respuesta.0, respuesta.1));
    }

    pub(super) fn revisar_foto(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.leyendo else {
            return;
        };
        if let Some(inicio) = self.capturando
            && ctx.input(|i| i.time) - inicio < 1.4
        {
            ctx.request_repaint_after(Duration::from_millis(33));
            return;
        }
        match rx.try_recv() {
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(150)),
            Err(TryRecvError::Disconnected) => {
                self.leyendo = None;
                self.aviso_foto = "La lectura de la foto se cerró sin respuesta".into();
            }
            Ok(Err(e)) => {
                self.leyendo = None;
                self.aviso_foto = e;
            }
            Ok(Ok(circuito)) => {
                self.leyendo = None;
                let mut tipos: Vec<Tipo> = Vec::new();
                for c in &circuito.componentes {
                    if !matches!(c.tipo, Tipo::Tierra | Tipo::Nodo) && !tipos.contains(&c.tipo) {
                        tipos.push(c.tipo);
                    }
                }
                let partes: Vec<String> = tipos
                    .into_iter()
                    .filter_map(|t| {
                        let n = circuito.componentes.iter().filter(|c| c.tipo == t).count();
                        (n > 0).then(|| format!("{n} {}", t.nombre().to_lowercase()))
                    })
                    .collect();
                self.aviso_foto = format!(
                    "Leí: {}. Revisa los valores: haz clic en cada componente.",
                    partes.join(", ")
                );
                self.chat
                    .push((false, format!("📷 {}", self.aviso_foto), Vec::new()));
                if self.foto_al_lado {
                    self.circuito.juntar(&circuito);
                    self.lienzo.encuadrar_todo();
                } else {
                    self.circuito = circuito;
                    self.lienzo.reiniciar();
                }
                self.sincronizar();
                self.ver_mu = false;
            }
        }
    }
}
