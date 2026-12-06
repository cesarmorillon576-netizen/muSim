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
        let limpio = if limpio.is_empty() { format!("circuito {}", reporte::marca_de_tiempo()) } else { limpio };
        let carpeta = Self::carpeta_circuitos();
        let ruta = carpeta.join(format!("{limpio}.json"));
        let resultado = std::fs::create_dir_all(&carpeta)
            .and_then(|_| std::fs::write(&ruta, serde_json::to_string_pretty(&self.circuito.a_json()).unwrap_or_default()));
        let aviso = match resultado {
            Ok(()) => format!("💾 Guardé «{limpio}» en {}", ruta.display()),
            Err(e) => format!("No pude guardar el circuito: {e}"),
        };
        self.chat.push((false, aviso, Vec::new()));
    }

    pub(super) fn abrir_circuito(&mut self, ruta: &std::path::Path) {
        let leido = std::fs::read_to_string(ruta)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string()))
            .and_then(|v| Circuito::de_json(&v));
        match leido {
            Ok(c) => {
                self.circuito = c;
                self.lienzo.reiniciar();
                self.sincronizar();
            }
            Err(e) => self.chat.push((false, format!("No pude abrir el circuito: {e}"), Vec::new())),
        }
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
