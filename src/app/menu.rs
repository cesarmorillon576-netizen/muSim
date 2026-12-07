use super::*;

impl App {
    pub(super) fn menu(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                egui::Frame::new()
                    .fill(estilo::MU)
                    .stroke(egui::Stroke::new(2.5, estilo::TINTA))
                    .shadow(egui::Shadow {
                        offset: [4, 4],
                        blur: 0,
                        spread: 0,
                        color: estilo::TINTA,
                    })
                    .inner_margin(egui::Margin::symmetric(12, 0))
                    .outer_margin(egui::Margin {
                        left: 2,
                        right: 6,
                        top: 2,
                        bottom: 6,
                    })
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("µSim").size(26.0).color(Color32::WHITE));
                    });
                ui.add_space(8.0);
                ui.menu_button("Archivo", |ui| {
                    if ui.button("Nuevo").clicked() {
                        self.circuito = Circuito::default();
                        self.lienzo.reiniciar();
                        self.sincronizar();
                        ui.close_menu();
                    }
                    if ui.button("Guardar cuaderno…").clicked() {
                        self.elegir_archivo(true);
                        ui.close_menu();
                    }
                    ui.menu_button("Abrir", |ui| {
                        if ui.button("Buscar en otra carpeta…").clicked() {
                            self.elegir_archivo(false);
                            ui.close_menu();
                        }
                        ui.separator();
                        let lista = Self::guardados();
                        if lista.is_empty() {
                            ui.label(egui::RichText::new("Todavía no guardas ninguno").color(estilo::TINTA_SUAVE));
                        }
                        for ruta in lista.into_iter().take(20) {
                            let nombre = ruta.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                            if ui.button(nombre).clicked() {
                                self.abrir_circuito(&ruta);
                                ui.close_menu();
                            }
                        }
                    });
                    ui.separator();
                    ui.menu_button("Ejemplos", |ui| {
                        for (nombre, crear) in EJEMPLOS {
                            if ui.button(nombre).clicked() {
                                self.circuito = crear();
                                self.lienzo.reiniciar();
                                self.sincronizar();
                                ui.close_menu();
                            }
                        }
                    });
                });
                ui.menu_button("Exportar", |ui| {
                    if ui
                        .button("Reporte con diagrama (Markdown + Mermaid)")
                        .clicked()
                    {
                        let texto = reporte::generar(&self.circuito, &self.valores, &self.chat);
                        let aviso = match reporte::guardar(&texto) {
                            Ok(ruta) => format!("📄 Guardé el reporte en {}", ruta.display()),
                            Err(e) => format!("No pude guardar el reporte: {e}"),
                        };
                        self.chat.push((false, aviso, Vec::new()));
                        ui.close_menu();
                    }
                });
                ui.menu_button("Ver", |ui| {
                    ui.checkbox(&mut self.ver_izquierda, "Biblioteca");
                    ui.checkbox(&mut self.ver_abajo, "Osciloscopio y valores");
                    ui.checkbox(&mut self.ver_mu, "Menú µSim");
                    ui.checkbox(&mut self.lienzo.espiral_derecha, "Espiral a la derecha");
                });
                ui.menu_button("Herramientas", |ui| {
                    if ui.add_enabled(!self.historial.is_empty(), egui::Button::new("Deshacer   Ctrl+Z")).clicked() {
                        self.deshacer();
                        ui.close_menu();
                    }
                    if ui.add_enabled(!self.futuro.is_empty(), egui::Button::new("Rehacer   Ctrl+Y")).clicked() {
                        self.rehacer();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Tomar snapshot").clicked() {
                        ui.close_menu();
                        let ctx = ui.ctx().clone();
                        self.pedir_pagina(&ctx, Accion::Snapshot);
                    }
                    ui.menu_button("Regresar a…", |ui| {
                        if self.snapshots.is_empty() {
                            ui.label(egui::RichText::new("Todavía no tomas ninguno").color(estilo::TINTA_SUAVE));
                        }
                        let mut elegido = None;
                        for (k, (nombre, _)) in self.snapshots.iter().enumerate().rev() {
                            if ui.button(nombre).clicked() {
                                elegido = Some(k);
                            }
                        }
                        if let Some(k) = elegido {
                            let antes = std::mem::replace(&mut self.circuito, self.snapshots[k].1.clone());
                            self.lienzo.anunciar(&antes, &self.circuito, "Regresar", false, self.reloj as f32);
                            self.lienzo.seleccion = None;
                            self.sincronizar();
                            ui.close_menu();
                        }
                    });
                    ui.separator();
                    let texto_vivo = if self.mcp_vivo.is_some() { "Servidor MCP en vivo: copiar configuración" } else { "Iniciar servidor MCP en vivo" };
                    if ui.button(texto_vivo).on_hover_text("OpenCode u otro cliente usa el circuito que tienes en pantalla").clicked() {
                        ui.close_menu();
                        let ctx = ui.ctx().clone();
                        self.iniciar_mcp_vivo(&ctx);
                    }
                    if ui.button("Copiar configuración MCP").on_hover_text("Para usar las herramientas de µSim desde Claude Desktop, OpenCode u otro cliente MCP").clicked() {
                        let programa = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "musim".into());
                        let config = serde_json::json!({ "mcpServers": { "musim": { "command": programa, "args": ["--mcp"] } } });
                        ui.ctx().copy_text(serde_json::to_string_pretty(&config).unwrap_or_default());
                        self.chat.push((false, "📋 Copié la configuración MCP. Pégala en tu cliente".into(), Vec::new()));
                        ui.close_menu();
                    }
                });
                let angosto = ui.available_width() < 560.0;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    let tam = if angosto { Vec2::new(38.0, 32.0) } else { Vec2::new(122.0, 32.0) };
                    let texto = |pintor: &egui::Painter, r: Rect, tinta: Color32, t: &str| {
                        if angosto {
                            return;
                        }
                        pintor.text(
                            r.left_center() + Vec2::new(36.0, 0.0),
                            Align2::LEFT_CENTER,
                            t,
                            estilo::mano(20.0),
                            tinta,
                        );
                    };
                    if estilo::boton(ui, tam, estilo::PAPEL_CLARO, |p, r, tinta| {
                        let c = r.left_center() + Vec2::new(18.0, 0.0);
                        p.circle_stroke(c, 8.0, egui::Stroke::new(2.2, tinta));
                        p.rect_filled(
                            Rect::from_center_size(c + Vec2::new(4.0, -7.0), Vec2::splat(6.0)),
                            0.0,
                            estilo::PAPEL_CLARO,
                        );
                        p.add(egui::Shape::convex_polygon(
                            vec![
                                c + Vec2::new(2.0, -11.0),
                                c + Vec2::new(9.0, -8.0),
                                c + Vec2::new(3.0, -4.0),
                            ],
                            tinta,
                            egui::Stroke::NONE,
                        ));
                        texto(p, r, tinta, "Reiniciar");
                    })
                    .clicked()
                    {
                        self.confirmar_borrado = true;
                    }
                    ui.add_space(6.0);
                    if estilo::boton(
                        ui,
                        tam,
                        if self.simulando {
                            estilo::PAPEL_CLARO
                        } else {
                            estilo::RESALTADOR
                        },
                        |p, r, tinta| {
                            p.rect_filled(
                                Rect::from_center_size(
                                    r.left_center() + Vec2::new(18.0, 0.0),
                                    Vec2::splat(13.0),
                                ),
                                0.0,
                                tinta,
                            );
                            texto(p, r, tinta, "Detener");
                        },
                    )
                    .clicked()
                    {
                        self.simulando = false;
                        self.analizar();
                    }
                    ui.add_space(6.0);
                    if estilo::boton(
                        ui,
                        tam,
                        if self.simulando {
                            estilo::RESALTADOR_VERDE
                        } else {
                            estilo::PAPEL_CLARO
                        },
                        |p, r, tinta| {
                            let c = r.left_center() + Vec2::new(18.0, 0.0);
                            p.add(egui::Shape::convex_polygon(
                                vec![
                                    c + Vec2::new(-6.0, -8.0),
                                    c + Vec2::new(8.0, 0.0),
                                    c + Vec2::new(-6.0, 8.0),
                                ],
                                tinta,
                                egui::Stroke::NONE,
                            ));
                            texto(p, r, tinta, "Simular");
                        },
                    )
                    .clicked()
                    {
                        self.simulando = true;
                        self.estado_previo.clear();
                        self.analizar();
                    }
                    ui.add_space(14.0);
                    let ahora = ui.input(|i| i.time) as f32;
                    for (d, nombre) in [
                        (dominio::Dominio::Fasor, "jω"),
                        (dominio::Dominio::S, "s"),
                        (dominio::Dominio::Tiempo, "t"),
                    ] {
                        let activo = self.lienzo.dominio == d;
                        if estilo::boton(ui, Vec2::new(40.0, 32.0), if activo { estilo::RESALTADOR } else { estilo::PAPEL_CLARO }, |p, r, tinta| {
                            p.text(r.center(), Align2::CENTER_CENTER, nombre, estilo::mano(22.0), tinta);
                        })
                        .on_hover_text(match d {
                            dominio::Dominio::Tiempo => "Dominio del tiempo",
                            dominio::Dominio::S => "Frecuencia compleja: impedancias en s y H(s)",
                            dominio::Dominio::Fasor => "Fasores: impedancias en jω a una frecuencia",
                        })
                        .clicked()
                        {
                            self.elegir_dominio(d, ahora);
                        }
                        ui.add_space(2.0);
                    }
                });
            });
        });
    }

    pub(super) fn biblioteca(&mut self, ctx: &egui::Context) {
        let k = aparicion_biblioteca(ctx, self.ver_izquierda);
        if k <= 0.0 {
            return;
        }
        let zona = self.zona_lienzo;
        let sombra = (5.0 * k).round() as i8;
        let ancho = self.ancho_biblioteca;
        let area = egui::Area::new(egui::Id::new("biblioteca_flotante"))
            .order(egui::Order::Middle)
            .fade_in(false)
            .constrain(false)
            .fixed_pos(Pos2::new(zona.left() - (ancho + 16.0) * (1.0 - k), zona.top() + 4.0))
            .show(ctx, |ui| {
              ui.multiply_opacity(0.35 + 0.65 * k);
              egui::Frame::new()
                .fill(estilo::PAPEL)
                .stroke(egui::Stroke::new(2.5, estilo::TINTA))
                .shadow(egui::Shadow { offset: [sombra, sombra], blur: 0, spread: 0, color: estilo::TINTA })
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                ui.set_width(ANCHO_BIBLIOTECA - 16.0);
                ui.set_height((zona.height() - 34.0).max(120.0));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for (valor, texto) in [
                        (Izquierda::Componentes, "Componentes"),
                        (Izquierda::Circuitos, "Circuitos"),
                    ] {
                        if estilo::pestana(ui, self.izquierda == valor, texto).clicked() {
                            self.izquierda = valor;
                        }
                    }
                });
                ui.separator();
                if self.izquierda == Izquierda::Componentes {
                    ui.add(egui::TextEdit::singleline(&mut self.filtro).hint_text("Filtrar…").desired_width(f32::INFINITY));
                    ui.add_space(2.0);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.izquierda {
                            Izquierda::Componentes => {
                                let filtro = self.filtro.to_lowercase();
                                for (categoria, tipos) in circuito::CATEGORIAS {
                                let visibles: Vec<Tipo> = tipos
                                    .iter()
                                    .copied()
                                    .filter(|t| t.nombre().to_lowercase().contains(&filtro) || categoria.to_lowercase().contains(&filtro))
                                    .collect();
                                if visibles.is_empty() {
                                    continue;
                                }
                                ui.add_space(6.0);
                                let (titulo, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
                                ui.painter().text(titulo.left_center() + Vec2::new(4.0, 0.0), Align2::LEFT_CENTER, categoria, estilo::mano(17.0), estilo::PLUMA_AZUL);
                                ui.painter().line_segment(
                                    [titulo.left_bottom() + Vec2::new(4.0, -2.0), titulo.right_bottom() - Vec2::new(8.0, 2.0)],
                                    egui::Stroke::new(1.2, estilo::PLUMA_AZUL.gamma_multiply(0.5)),
                                );
                                for tipo in visibles {
                                    let activo = self.lienzo.herramienta.is_some_and(|(t, _)| t == tipo);
                                    let (fila, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 40.0),
                                        Sense::click(),
                                    );
                                    let pintor = ui.painter();
                                    let encendido =
                                        ui.ctx()
                                            .animate_bool_with_time(resp.id.with("a"), activo, 0.28);
                                    let encima =
                                        ui.ctx()
                                            .animate_bool_with_time(resp.id, resp.hovered(), 0.2);
                                    estilo::marcatextos(
                                        pintor,
                                        fila,
                                        encendido.max(encima),
                                        estilo::mezcla(
                                            estilo::RESALTADOR.gamma_multiply(0.45),
                                            estilo::RESALTADOR,
                                            encendido,
                                        ),
                                    );
                                    let inicio =
                                        Pos2::new(fila.left() + 8.0 + 4.0 * encima, fila.center().y);
                                    let (base, escala) = if tipo == Tipo::Tierra {
                                        (inicio + Vec2::new(18.0, -8.0), 13.0)
                                    } else if tipo == Tipo::Logica {
                                        (inicio + Vec2::new(27.0, 0.0), 11.0)
                                    } else if tipo.patas() > 2 {
                                        (inicio - Vec2::new(0.0, tipo.centro().1 * 8.0), 8.0)
                                    } else {
                                        (inicio, 12.0)
                                    };
                                    let giro = if tipo == Tipo::Tierra {
                                        std::f32::consts::FRAC_PI_2
                                    } else {
                                        0.0
                                    };
                                    lienzo::simbolo(
                                        pintor,
                                        base,
                                        escala,
                                        tipo,
                                        giro,
                                        estilo::TINTA,
                                        0.0,
                                        false,
                                        0.0,
                                        1.0,
                                        tipo.opcion(),
                                    );
                                    pintor.text(
                                        Pos2::new(fila.left() + 56.0 + 4.0 * encima, fila.center().y),
                                        Align2::LEFT_CENTER,
                                        tipo.nombre(),
                                        estilo::mano(21.0),
                                        estilo::TINTA,
                                    );
                                    if resp
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        self.lienzo.herramienta = Some((tipo, 0));
                                    }
                                }
                                }
                                ui.add_space(16.0);
                                ui.label(
                                    egui::RichText::new(
                                        "Elige uno y haz clic en la hoja para ponerlo. Con R lo giras.",
                                    )
                                    .size(18.0)
                                    .color(estilo::TINTA_SUAVE),
                                );
                            }
                            Izquierda::Circuitos => {
                                for (nombre, crear) in EJEMPLOS {
                                    if estilo::pestana(ui, false, nombre).clicked() {
                                        self.circuito = crear();
                                        self.lienzo.reiniciar();
                                        self.sincronizar();
                                    }
                                }
                            }
                        }
                    });
                });
            });
        self.ancho_biblioteca = area.response.rect.width();
    }

    pub(super) fn confirmar(&mut self, ctx: &egui::Context) {
        if !self.confirmar_borrado {
            return;
        }
        let modal = egui::Modal::new(egui::Id::new("borrar"))
            .frame(
                egui::Frame::new()
                    .fill(estilo::PAPEL_CLARO)
                    .stroke(egui::Stroke::new(3.0, estilo::TINTA))
                    .shadow(egui::Shadow {
                        offset: [8, 8],
                        blur: 0,
                        spread: 0,
                        color: estilo::TINTA,
                    })
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(egui::RichText::new("¿Borrar todo?").size(30.0));
                ui.label(
                    egui::RichText::new(
                        "Se va a limpiar la hoja completa. Si te arrepientes, Ctrl+Z la regresa.",
                    )
                    .color(estilo::TINTA_SUAVE),
                );
                ui.add_space(14.0);
                let mut decision = None;
                ui.horizontal(|ui| {
                    let tam = Vec2::new(150.0, 36.0);
                    if estilo::boton(ui, tam, estilo::MARGEN, |p, r, t| {
                        p.text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            "Sí, borrar",
                            estilo::mano(21.0),
                            t,
                        );
                    })
                    .clicked()
                    {
                        decision = Some(true);
                    }
                    ui.add_space(10.0);
                    if estilo::boton(ui, tam, estilo::PAPEL_CLARO, |p, r, t| {
                        p.text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            "Cancelar",
                            estilo::mano(21.0),
                            t,
                        );
                    })
                    .clicked()
                    {
                        decision = Some(false);
                    }
                });
                decision
            });
        match modal.inner {
            Some(true) => {
                self.pedir_pagina(ctx, Accion::Reiniciar);
                self.confirmar_borrado = false;
            }
            Some(false) => self.confirmar_borrado = false,
            None if modal.should_close() => self.confirmar_borrado = false,
            None => {}
        }
    }

    pub(super) fn menu_mu(&mut self, ctx: &egui::Context) {
        if !self.ver_mu {
            self.rect_taller = None;
            return;
        }
        let libre = self.pidiendo.is_none();
        let sombra = |d: i8| egui::Shadow {
            offset: [d, d],
            blur: 0,
            spread: 0,
            color: estilo::TINTA,
        };
        let taller = egui::Window::new("µSim")
            .title_bar(false)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(estilo::NOTA)
                    .stroke(egui::Stroke::new(3.0, estilo::TINTA))
                    .shadow(sombra(9))
                    .inner_margin(egui::Margin::same(16)),
            )
            .default_width(470.0)
            .max_width(470.0)
            .anchor(
                Align2::RIGHT_TOP,
                [-16.0, 64.0],
            )
            .show(ctx, |ui| {
                ui.set_width(470.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("TALLER").size(34.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let cerrar = estilo::boton(ui, Vec2::splat(30.0), estilo::PAPEL_CLARO, |p, r, t| {
                            let s = egui::Stroke::new(3.0, t);
                            let c = r.center();
                            p.line_segment([c + Vec2::new(-7.0, -7.0), c + Vec2::new(7.0, 7.0)], s);
                            p.line_segment([c + Vec2::new(7.0, -7.0), c + Vec2::new(-7.0, 7.0)], s);
                        })
                        .clicked();
                        if cerrar {
                            self.ver_mu = false;
                        }
                        ui.add_space(6.0);
                        let activa = self.voz_activa;
                        let fondo = if activa { estilo::RESALTADOR } else { estilo::PAPEL_CLARO };
                        if estilo::boton(ui, Vec2::splat(30.0), fondo, |p, r, t| {
                            let c = r.center() + Vec2::new(-4.0, 0.0);
                            p.add(egui::Shape::convex_polygon(
                                vec![
                                    c + Vec2::new(-6.0, -3.0),
                                    c + Vec2::new(-2.0, -3.0),
                                    c + Vec2::new(3.0, -8.0),
                                    c + Vec2::new(3.0, 8.0),
                                    c + Vec2::new(-2.0, 3.0),
                                    c + Vec2::new(-6.0, 3.0),
                                ],
                                t,
                                egui::Stroke::NONE,
                            ));
                            let s = egui::Stroke::new(2.0, t);
                            if activa {
                                p.line_segment([c + Vec2::new(7.0, -4.0), c + Vec2::new(9.0, 0.0)], s);
                                p.line_segment([c + Vec2::new(9.0, 0.0), c + Vec2::new(7.0, 4.0)], s);
                            } else {
                                p.line_segment([c + Vec2::new(6.0, -4.0), c + Vec2::new(12.0, 4.0)], s);
                                p.line_segment([c + Vec2::new(12.0, -4.0), c + Vec2::new(6.0, 4.0)], s);
                            }
                        })
                        .on_hover_text(if activa { "Qwen te contesta en voz alta" } else { "Voz apagada" })
                        .clicked()
                        {
                            self.voz_activa = !activa;
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for (valor, texto) in [
                        (Mu::Chat, "Chat con Qwen"),
                        (Mu::Camara, "Cámara"),
                        (Mu::Rapidas, "Rápidas"),
                    ] {
                        if estilo::pestana(ui, self.mu == valor, texto).clicked() {
                            self.mu = valor;
                        }
                    }
                });
                let (linea, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
                ui.painter().line_segment([linea.left_center(), linea.right_center()], egui::Stroke::new(3.0, estilo::TINTA));
                ui.add_space(6.0);
                match self.mu {
                    Mu::Chat => {
                        let alto_chat = (ctx.screen_rect().height() * 0.38).clamp(140.0, 320.0);
                        egui::ScrollArea::vertical()
                            .max_height(alto_chat)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if self.chat.is_empty() && self.pidiendo.is_none() {
                                    ui.label(
                                        egui::RichText::new("Pregúntale algo sobre tu circuito: si algo se quema, cuánto voltaje sale o cómo cambiarlo.")
                                            .color(estilo::TINTA_SUAVE),
                                    );
                                }
                                for (usuario, texto, pasos) in &self.chat {
                                    let (fondo, alineado) = if *usuario {
                                        (estilo::MU, egui::Layout::top_down(egui::Align::Max))
                                    } else {
                                        (estilo::PAPEL_CLARO, egui::Layout::top_down(egui::Align::Min))
                                    };
                                    ui.with_layout(alineado, |ui| {
                                        egui::Frame::new()
                                            .fill(fondo)
                                            .stroke(egui::Stroke::new(2.5, estilo::TINTA))
                                            .shadow(sombra(4))
                                            .inner_margin(egui::Margin::symmetric(10, 6))
                                            .outer_margin(egui::Margin { left: 0, right: 5, top: 0, bottom: 5 })
                                            .show(ui, |ui| {
                                                ui.set_max_width(360.0);
                                                let color = if *usuario { Color32::WHITE } else { estilo::TINTA };
                                                ui.label(egui::RichText::new(texto).color(color));
                                                if !pasos.is_empty() {
                                                    ui.add_space(2.0);
                                                    egui::CollapsingHeader::new(
                                                        egui::RichText::new(format!("ver pasos ({})", pasos.len()))
                                                            .size(15.0)
                                                            .color(estilo::TINTA_SUAVE),
                                                    )
                                                    .id_salt(pasos.as_ptr())
                                                    .show(ui, |ui| {
                                                        for paso in pasos {
                                                            let corto: String = paso.chars().take(140).collect();
                                                            let corto = if corto.len() < paso.len() { corto + "…" } else { corto };
                                                            ui.label(
                                                                egui::RichText::new(format!("› {corto}"))
                                                                    .monospace()
                                                                    .size(13.0)
                                                                    .color(estilo::TINTA_SUAVE),
                                                            );
                                                        }
                                                    });
                                                }
                                            });
                                    });
                                    ui.add_space(6.0);
                                }
                                if let Some((_, inicio)) = &self.pidiendo {
                                    let tiempo = ui.input(|i| i.time) as f32;
                                    let f = estilo::cuadro(tiempo);
                                    egui::Frame::new()
                                        .fill(estilo::PAPEL_CLARO)
                                        .stroke(egui::Stroke::new(2.5, estilo::TINTA))
                                        .shadow(sombra(4))
                                        .inner_margin(egui::Margin::symmetric(10, 8))
                                        .outer_margin(egui::Margin { left: 0, right: 5, top: 0, bottom: 5 })
                                        .show(ui, |ui| {
                                            let (r, _) = ui.allocate_exact_size(Vec2::new(200.0, 26.0), Sense::hover());
                                            let p = ui.painter();
                                            let ciclo = (tiempo / 1.6).fract();
                                            let largo = r.width() * (ciclo * 1.25).min(1.0);
                                            let mut puntos = Vec::new();
                                            let mut x = 0.0;
                                            while x <= largo {
                                                let y = (x * 0.35).sin() * 5.0 + (x * 0.11).sin() * 3.0 + estilo::ruido(f * 97 + x as u32) * 0.8;
                                                puntos.push(Pos2::new(r.left() + x, r.center().y + y));
                                                x += 3.0;
                                            }
                                            if puntos.len() > 1 {
                                                let fin = *puntos.last().unwrap_or(&r.left_center());
                                                p.add(egui::Shape::line(puntos, egui::Stroke::new(2.0, estilo::TINTA_SUAVE)));
                                                let punta = fin + Vec2::new(4.0, -14.0);
                                                p.line_segment([fin, punta], egui::Stroke::new(4.0, estilo::TINTA));
                                                p.line_segment([punta, punta + Vec2::new(4.0, -12.0)], egui::Stroke::new(6.0, estilo::RESALTADOR));
                                            }
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!("Qwen está escribiendo, van {} s", inicio.elapsed().as_secs()))
                                                        .color(estilo::TINTA),
                                                );
                                                let (r, _) = ui.allocate_exact_size(Vec2::new(36.0, 18.0), Sense::hover());
                                                for k in 0..3u32 {
                                                    let salto = if (f + 3 - k).is_multiple_of(3) { -5.0 } else { 0.0 };
                                                    ui.painter().rect_filled(
                                                        Rect::from_center_size(
                                                            Pos2::new(r.left() + 6.0 + k as f32 * 12.0, r.center().y + salto),
                                                            Vec2::splat(7.0),
                                                        ),
                                                        0.0,
                                                        estilo::TINTA,
                                                    );
                                                }
                                            });
                                        });
                                    ui.ctx().request_repaint_after(Duration::from_millis(33));
                                }
                            });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let campo = egui::Frame::new()
                                .fill(estilo::PAPEL_CLARO)
                                .stroke(egui::Stroke::new(2.5, estilo::TINTA))
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| {
                                    ui.add_enabled(
                                        libre,
                                        egui::TextEdit::singleline(&mut self.peticion)
                                            .frame(false)
                                            .hint_text("¿Este LED se quema?")
                                            .desired_width(250.0),
                                    )
                                })
                                .inner;
                            let enter = campo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let puede = libre && !self.peticion.trim().is_empty();
                            let fondo = if puede { estilo::RESALTADOR } else { estilo::PAPEL };
                            let pedir = estilo::boton(ui, Vec2::new(80.0, 34.0), fondo, |p, r, t| {
                                p.text(r.center(), Align2::CENTER_CENTER, "Pedir", estilo::mano(21.0), if puede { t } else { estilo::TINTA_SUAVE });
                            })
                            .clicked();
                            if (pedir || enter) && puede {
                                self.pedir();
                            }
                        });
                    }
                    Mu::Camara => {
                        let ancho = ui.available_width() - 6.0;
                        egui::Frame::new()
                            .fill(estilo::TINTA)
                            .stroke(egui::Stroke::new(3.0, estilo::TINTA))
                            .shadow(sombra(5))
                            .outer_margin(egui::Margin { left: 0, right: 6, top: 0, bottom: 6 })
                            .show(ui, |ui| {
                                let alto = ancho * 9.0 / 16.0;
                                match &self.camara.textura {
                                    Some(t) if self.camara.error.is_none() => {
                                        let r = ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::new(ancho, alto))).rect;
                                        if let Some(inicio) = self.capturando {
                                            capturando(ui, r, (ui.input(|i| i.time) - inicio) as f32);
                                        }
                                    }
                                    _ => {
                                        let (r, _) = ui.allocate_exact_size(Vec2::new(ancho, alto), Sense::hover());
                                        let texto = self.camara.error.clone().unwrap_or_else(|| "Conectando con el celular…".into());
                                        let galeria = ui.painter().layout(
                                            texto,
                                            estilo::mano(19.0),
                                            estilo::PAPEL_CLARO,
                                            r.width() - 40.0,
                                        );
                                        let esquina = r.center() - galeria.size() / 2.0;
                                        ui.painter().galley(esquina, galeria, estilo::PAPEL_CLARO);
                                    }
                                }
                            });
                        ui.add_space(6.0);
                        let lista = self.camara.textura.is_some() && self.camara.error.is_none();
                        let mut capturar = false;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            capturar = estilo::boton(ui, Vec2::new(ancho - 50.0, 38.0), if lista { estilo::RESALTADOR } else { estilo::PAPEL }, |p, r, t| {
                                let c = r.left_center() + Vec2::new(22.0, 0.0);
                                p.rect_stroke(egui::Rect::from_center_size(c, Vec2::new(20.0, 14.0)), 0.0, egui::Stroke::new(2.2, t), egui::StrokeKind::Inside);
                                p.circle_stroke(c, 4.0, egui::Stroke::new(2.0, t));
                                p.text(r.left_center() + Vec2::new(44.0, 0.0), Align2::LEFT_CENTER, "Capturar circuito", estilo::mano(21.0), if lista { t } else { estilo::TINTA_SUAVE });
                            })
                            .clicked();
                            let prendida = self.camara.linterna;
                            let linterna = estilo::boton(ui, Vec2::new(44.0, 38.0), if prendida { estilo::RESALTADOR } else { estilo::PAPEL_CLARO }, |p, r, t| {
                                let c = r.center();
                                p.circle_stroke(c, 6.0, egui::Stroke::new(2.2, t));
                                if prendida {
                                    for k in 0..8 {
                                        let a = k as f32 * std::f32::consts::TAU / 8.0;
                                        let d = Vec2::angled(a);
                                        p.line_segment([c + d * 9.0, c + d * 13.0], egui::Stroke::new(2.0, t));
                                    }
                                }
                            })
                            .on_hover_text(if prendida { "Apagar la linterna del celular" } else { "Prender la linterna del celular" });
                            if linterna.clicked() && lista {
                                self.camara.alternar_linterna();
                            }
                        });
                        if capturar && lista && self.leyendo.is_none() {
                            let ruta = std::env::temp_dir().join("musim-captura.jpg");
                            if std::fs::write(&ruta, &self.camara.foto).is_ok() {
                                let (tx, rx) = mpsc::channel();
                                let leer = ruta.clone();
                                std::thread::spawn(move || {
                                    let _ = tx.send(vision::leer_foto(&leer));
                                });
                                self.leyendo = Some(rx);
                                self.captura = Some(ruta);
                                self.aviso_foto.clear();
                                self.capturando = Some(ui.input(|i| i.time));
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Lo leído").size(16.0).color(estilo::TINTA_SUAVE));
                            if estilo::pestana(ui, !self.foto_al_lado, "reemplaza la hoja").clicked() {
                                self.foto_al_lado = false;
                            }
                            if estilo::pestana(ui, self.foto_al_lado, "va a un lado").clicked() {
                                self.foto_al_lado = true;
                            }
                        });
                        if !self.aviso_foto.is_empty() {
                            ui.label(egui::RichText::new(&self.aviso_foto).size(16.0).color(estilo::TINTA));
                        }
                        ui.label(
                            egui::RichText::new("Dibuja con pluma, con líneas rectas y los símbolos separados de los cables. El botón de al lado prende la linterna.")
                                .size(15.0)
                                .color(estilo::TINTA_SUAVE),
                        );
                    }
                    Mu::Rapidas => {
                        let ancho = ui.available_width() - 6.0;
                        ui.label(egui::RichText::new("Las mismas herramientas de Qwen, al instante").font(estilo::mano(16.0)).color(estilo::TINTA_SUAVE));
                        ui.add_space(4.0);
                        let mut acciones: Vec<(String, u8)> = vec![("¿Qué se quema?".into(), 0)];
                        acciones.push(("Verlo en fasores a 1 kHz".into(), 2));
                        acciones.push(("Ver H(s), polos y ceros".into(), 3));
                        acciones.push(("Tomar snapshot".into(), 4));
                        if !self.snapshots.is_empty() {
                            acciones.push(("¿Qué cambió desde el último snapshot?".into(), 5));
                        }
                        let mut elegida = None;
                        for (texto, accion) in &acciones {
                            let clic = estilo::boton(ui, Vec2::new(ancho, 34.0), estilo::PAPEL_CLARO, |p, r, t| {
                                p.text(r.left_center() + Vec2::new(12.0, 0.0), Align2::LEFT_CENTER, texto, estilo::mano(19.0), t);
                            })
                            .clicked();
                            ui.add_space(4.0);
                            if clic && libre {
                                elegida = Some((*accion, texto.clone()));
                            }
                        }
                        if let Some((accion, texto)) = elegida {
                            self.rapida(ctx, accion, texto);
                        }
                    }
                }
            });
        self.rect_taller = taller.map(|r| r.response.rect);
    }

    fn rapida(&mut self, ctx: &egui::Context, accion: u8, texto: String) {
        let quemados = |red: &str| -> String {
            match spice::revisar(red) {
                Ok(lista) => {
                    let malas: Vec<String> = lista.iter().filter(|r| r.se_quema).map(|r| format!("{} lleva {} y aguanta {}", r.componente, r.medida, r.limite)).collect();
                    if malas.is_empty() { "Nada se quema.".to_string() } else { format!("Se quema {}.", malas.join(", ")) }
                }
                Err(e) => e,
            }
        };
        let respuesta = match accion {
            0 => Some(quemados(&self.netlist)),
            2 => {
                self.lienzo.frecuencia = 1000.0;
                self.elegir_dominio(dominio::Dominio::Fasor, self.reloj as f32);
                None
            }
            3 => {
                self.elegir_dominio(dominio::Dominio::S, self.reloj as f32);
                None
            }
            4 => {
                self.pedir_pagina(ctx, Accion::Snapshot);
                None
            }
            _ => {
                let snaps: Vec<(String, String)> = self.snapshots.iter().map(|(n, c)| (n.clone(), c.netlist().texto)).collect();
                let ultimo = snaps.len().to_string();
                Some(match ia::comparar_con_snapshot(&self.netlist, &snaps, &ultimo).ok().and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok()) {
                    Some(v) => {
                        let lista = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                        let medidas = lista("medidas_que_cambiaron");
                        let ahora = lista("se_queman_ahora");
                        format!(
                            "Cambios: {}.{}{}",
                            lista("cambios_en_el_circuito"),
                            if medidas.is_empty() { String::new() } else { format!(" Cambió {medidas}.") },
                            if ahora.is_empty() { " Nada se quema.".to_string() } else { format!(" Ahora se quema {ahora}.") }
                        )
                    }
                    None => "No pude comparar con el snapshot.".into(),
                })
            }
        };
        if let Some(r) = respuesta {
            self.chat.push((true, texto, Vec::new()));
            self.chat.push((false, r, Vec::new()));
            self.mu = Mu::Chat;
        }
    }
}
