use super::*;

impl App {
    pub(super) fn carpeta_circuitos() -> std::path::PathBuf {
        std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documentos/µSim/circuitos")
    }

    pub(super) fn guardar_circuito(&mut self, nombre: &str) {
        let limpio: String = nombre
            .trim()
            .chars()
            .map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' })
            .collect();
        let limpio = if limpio.is_empty() { format!("cuaderno {}", reporte::marca_de_tiempo()) } else { limpio };
        self.guardar_en(Self::carpeta_circuitos().join(format!("{limpio}.json")));
    }

    fn guardar_en(&mut self, ruta: std::path::PathBuf) {
        let ruta = if ruta.extension().is_some_and(|x| x == "json") { ruta } else { ruta.with_extension("json") };
        let resultado = ruta
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&ruta, serde_json::to_string_pretty(&self.cuaderno()).unwrap_or_default()));
        let nombre = ruta.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let aviso = match resultado {
            Ok(()) => format!("💾 Guardé el cuaderno «{nombre}» con {} hojas en {}", self.hojas.len(), ruta.display()),
            Err(e) => format!("No pude guardar: {e}"),
        };
        self.chat.push((false, aviso, Vec::new()));
    }

    pub(super) fn elegir_archivo(&mut self, guardar: bool) {
        if self.dialogo.is_some() {
            return;
        }
        let carpeta = Self::carpeta_circuitos();
        let _ = std::fs::create_dir_all(&carpeta);
        let mut orden = std::process::Command::new("zenity");
        orden.args(["--file-selection", "--file-filter=Cuadernos de µSim | *.json", "--file-filter=Todos | *"]);
        if guardar {
            orden.args(["--save", "--title=Guardar cuaderno"]).arg(format!("--filename={}/cuaderno.json", carpeta.display()));
        } else {
            orden.arg("--title=Abrir cuaderno").arg(format!("--filename={}/", carpeta.display()));
        }
        let (tx, rx) = mpsc::channel();
        match orden.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn() {
            Ok(hijo) => {
                std::thread::spawn(move || {
                    let ruta = hijo
                        .wait_with_output()
                        .ok()
                        .filter(|s| s.status.success())
                        .map(|s| String::from_utf8_lossy(&s.stdout).trim().to_string())
                        .filter(|s| !s.is_empty())
                        .map(std::path::PathBuf::from);
                    let _ = tx.send(ruta);
                });
                self.dialogo = Some((guardar, rx));
            }
            Err(_) if guardar => self.guardando = Some(String::new()),
            Err(_) => self.chat.push((false, "No encontré zenity para elegir el archivo. Usa la lista de Abrir".into(), Vec::new())),
        }
    }

    pub(super) fn atender_dialogo(&mut self, ctx: &egui::Context) {
        let Some((guardar, rx)) = &self.dialogo else { return };
        let guardar = *guardar;
        match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(200)),
            Err(mpsc::TryRecvError::Disconnected) | Ok(None) => self.dialogo = None,
            Ok(Some(ruta)) => {
                self.dialogo = None;
                if guardar {
                    self.guardar_en(ruta);
                } else {
                    self.abrir_circuito(&ruta);
                }
            }
        }
    }

    pub(super) fn cuaderno(&self) -> serde_json::Value {
        let hojas: Vec<serde_json::Value> = (0..self.hojas.len())
            .map(|k| {
                let (circuito, d, f) = if k == self.hoja_actual {
                    (&self.circuito, self.lienzo.dominio, self.lienzo.frecuencia)
                } else {
                    (&self.hojas[k].circuito, self.hojas[k].dominio, self.hojas[k].frecuencia)
                };
                serde_json::json!({ "circuito": circuito.a_json(), "dominio": nombre_dominio(d), "frecuencia": f })
            })
            .collect();
        let snapshots: Vec<serde_json::Value> = self.snapshots.iter().map(|(n, c)| serde_json::json!({ "nombre": n, "circuito": c.a_json() })).collect();
        serde_json::json!({ "cuaderno": 2, "actual": self.hoja_actual, "hojas": hojas, "snapshots": snapshots, "espiral_derecha": self.lienzo.espiral_derecha })
    }

    pub(super) fn abrir_circuito(&mut self, ruta: &std::path::Path) {
        let leido = std::fs::read_to_string(ruta)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string()));
        let resultado = leido.and_then(|v| if v["hojas"].is_array() { self.abrir_cuaderno(&v) } else { Circuito::de_json(&v).map(|c| self.poner_circuito(c)) });
        if let Err(e) = resultado {
            self.chat.push((false, format!("No pude abrirlo: {e}"), Vec::new()));
        }
    }

    fn poner_circuito(&mut self, c: Circuito) {
        self.circuito = c;
        self.lienzo.reiniciar();
        self.sincronizar();
    }

    pub(super) fn abrir_cuaderno(&mut self, v: &serde_json::Value) -> Result<(), String> {
        let mut hojas = Vec::new();
        for h in v["hojas"].as_array().into_iter().flatten() {
            hojas.push(Hoja {
                circuito: Circuito::de_json(&h["circuito"])?,
                historial: Vec::new(),
                futuro: Vec::new(),
                dominio: dominio_de_nombre(h["dominio"].as_str().unwrap_or("tiempo")),
                frecuencia: h["frecuencia"].as_f64().unwrap_or(0.0),
                vista: Vista::default(),
                medidas: None,
            });
        }
        if hojas.is_empty() {
            return Err("el cuaderno no tiene hojas".into());
        }
        let mut snapshots = Vec::new();
        for s in v["snapshots"].as_array().into_iter().flatten() {
            snapshots.push((s["nombre"].as_str().unwrap_or("Snapshot").to_string(), Circuito::de_json(&s["circuito"])?));
        }
        let actual = (v["actual"].as_u64().unwrap_or(0) as usize).min(hojas.len() - 1);
        let hoja = std::mem::take(&mut hojas[actual]);
        self.hojas = hojas;
        self.hoja_actual = actual;
        self.hojas_marcadas.clear();
        self.fotos.clear();
        self.snapshots = snapshots;
        self.lienzo.espiral_derecha = v["espiral_derecha"].as_bool().unwrap_or(self.lienzo.espiral_derecha);
        self.historial.clear();
        self.futuro.clear();
        self.cargar_dominio(hoja.dominio, hoja.frecuencia);
        self.restaurando = true;
        self.poner_circuito(hoja.circuito);
        self.restaurando = false;
        Ok(())
    }

    pub(super) fn guardados() -> Vec<std::path::PathBuf> {
        let mut lista: Vec<(std::time::SystemTime, std::path::PathBuf)> = std::fs::read_dir(Self::carpeta_circuitos())
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
            .collect();
        lista.sort_by_key(|x| std::cmp::Reverse(x.0));
        lista.into_iter().map(|(_, p)| p).collect()
    }

    pub(super) fn ventana_guardar(&mut self, ctx: &egui::Context) {
        let Some(nombre) = &mut self.guardando else {
            return;
        };
        let mut decision = None;
        egui::Modal::new(egui::Id::new("guardar"))
            .frame(
                egui::Frame::new()
                    .fill(estilo::NOTA)
                    .stroke(egui::Stroke::new(3.0, estilo::TINTA))
                    .shadow(egui::Shadow { offset: [8, 8], blur: 0, spread: 0, color: estilo::TINTA })
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(egui::RichText::new("Guardar circuito").size(28.0));
                ui.label(egui::RichText::new("¿Cómo se llama?").color(estilo::TINTA_SUAVE));
                let campo = ui.add(egui::TextEdit::singleline(nombre).hint_text("divisor de la práctica 3").desired_width(f32::INFINITY));
                campo.request_focus();
                if campo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    decision = Some(true);
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if estilo::boton(ui, Vec2::new(130.0, 34.0), estilo::RESALTADOR, |p, r, t| {
                        p.text(r.center(), Align2::CENTER_CENTER, "Guardar", estilo::mano(20.0), t);
                    })
                    .clicked()
                    {
                        decision = Some(true);
                    }
                    if estilo::boton(ui, Vec2::new(130.0, 34.0), estilo::PAPEL_CLARO, |p, r, t| {
                        p.text(r.center(), Align2::CENTER_CENTER, "Cancelar", estilo::mano(20.0), t);
                    })
                    .clicked()
                    {
                        decision = Some(false);
                    }
                });
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            decision = Some(false);
        }
        match decision {
            Some(true) => {
                let nombre = self.guardando.take().unwrap_or_default();
                self.guardar_circuito(&nombre);
            }
            Some(false) => self.guardando = None,
            None => {}
        }
    }
}

fn nombre_dominio(d: dominio::Dominio) -> &'static str {
    match d {
        dominio::Dominio::Tiempo => "tiempo",
        dominio::Dominio::S => "s",
        dominio::Dominio::Fasor => "fasores",
    }
}

fn dominio_de_nombre(n: &str) -> dominio::Dominio {
    match n {
        "s" => dominio::Dominio::S,
        "fasores" => dominio::Dominio::Fasor,
        _ => dominio::Dominio::Tiempo,
    }
}
