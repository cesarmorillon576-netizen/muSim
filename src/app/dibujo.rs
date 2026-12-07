use super::*;

impl App {
    pub(super) fn lienzo(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let corrido_visible = if self.ver_izquierda { self.ancho_biblioteca + 18.0 } else { 0.0 };
        let ahora = ui.input(|i| i.time);
        let mut reloj = None;
        let mut en_vivo: Option<(Vec<f64>, HashMap<String, f64>)> = None;
        let periodo = self.periodo_senoidal();
        if let Some(tr) = &mut self.tran {
            tr.inicio.get_or_insert(ahora);
            if let Some((t, primera)) = tr.momento(ahora, periodo) {
                let cables = (0..tr.ncables).map(|k| tr.serie.en(k, t)).collect();
                let mut corrientes = self.corrientes.clone();
                for (k, nombre) in tr.comps.iter().enumerate() {
                    corrientes.insert(nombre.clone(), tr.serie.en(tr.ncables + k, t));
                }
                en_vivo = Some((cables, corrientes));
                if primera {
                    reloj = Some((t, t / tr.duracion));
                }
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            }
        }
        let electrico = match &en_vivo {
            Some((cables, corrientes)) => lienzo::Electrico {
                cables,
                corrientes,
                quemados: &self.quemados,
                lecturas: &self.lecturas,
            },
            None => lienzo::Electrico {
                cables: &self.cables,
                corrientes: &self.corrientes,
                quemados: &self.quemados,
                lecturas: &self.lecturas,
            },
        };
        self.lienzo.margen = if self.ver_izquierda { self.ancho_biblioteca + 18.0 } else { 0.0 };
        let tapado = self.rect_taller.map_or(0.0, |t| (rect.right() - t.left() + 10.0).max(0.0).round());
        self.lienzo.margen_derecho = if rect.width() - self.lienzo.margen - tapado > 320.0 { tapado } else { 0.0 };
        if self.lienzo.mostrar(ui, &mut self.circuito, &electrico) {
            self.sincronizar();
        }
        if let Some(p) = &self.pagina {
            p.dibujar(ui.painter(), self.reloj);
        }
        if let Some(sobre) = &self.sobre {
            if sobre.terminada(self.reloj) {
                self.sobre = None;
            } else {
                sobre.dibujar(&ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("sobre"))), self.reloj);
            }
        }
        if let Some(t0) = self.lienzo.rueda_pot {
            if self.reloj - t0 > 0.25 {
                self.lienzo.rueda_pot = None;
                self.sincronizar();
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(80));
            }
        }
        if let Some(id) = self.lienzo.pendiente_conectar.take() {
            self.lienzo.conectar_al_soltar(&mut self.circuito, id);
            self.sincronizar();
        }
        let pintor = ui.painter_at(rect);
        if let Some((t, avance)) = reloj {
            let izquierda = rect.left() + aparicion_biblioteca(ui.ctx(), self.ver_izquierda) * (self.ancho_biblioteca + 18.0);
            let caja = Rect::from_min_size(
                Pos2::new(izquierda + if self.lienzo.espiral_derecha { 14.0 } else { 38.0 }, rect.top() + 12.0),
                Vec2::new(200.0, 52.0),
            );
            pintor.rect_filled(caja.translate(Vec2::splat(5.0)), 0.0, estilo::TINTA);
            pintor.rect_filled(caja, 0.0, estilo::PAPEL_CLARO);
            pintor.rect_stroke(
                caja,
                0.0,
                egui::Stroke::new(2.5, estilo::TINTA),
                egui::StrokeKind::Inside,
            );
            pintor.text(
                caja.left_top() + Vec2::new(12.0, 6.0),
                Align2::LEFT_TOP,
                format!("t = {}", segundos(t)),
                estilo::mano(24.0),
                estilo::TINTA,
            );
            let barra = Rect::from_min_size(
                caja.left_bottom() + Vec2::new(12.0, -14.0),
                Vec2::new(176.0 * avance as f32, 6.0),
            );
            pintor.rect_filled(barra, 0.0, estilo::ROJO);
        }
        if self.mcp_vivo.is_some() {
            let corrido = if self.ver_izquierda { self.ancho_biblioteca + 18.0 } else { 0.0 };
            let x = rect.left() + corrido + if self.lienzo.espiral_derecha { 16.0 } else { 40.0 };
            let base = Pos2::new(x, rect.bottom() - 22.0);
            let marca = pintor.layout_no_wrap("🔌 MCP activo".into(), estilo::mano(15.0), estilo::PLUMA_AZUL);
            let caja = Rect::from_min_size(base - Vec2::new(0.0, marca.size().y), marca.size()).expand2(Vec2::new(7.0, 3.0));
            pintor.rect_filled(caja.translate(Vec2::splat(3.0)), 0.0, estilo::TINTA);
            pintor.rect(caja, 0.0, estilo::PAPEL_CLARO, egui::Stroke::new(1.5, estilo::TINTA), egui::StrokeKind::Inside);
            pintor.galley(caja.min + Vec2::new(7.0, 3.0), marca, estilo::PLUMA_AZUL);
            if let Some((texto, t0)) = &self.aviso_mcp {
                let edad = (self.reloj - t0) as f32;
                let alfa = (1.0 - ((edad - 3.0) / 0.8).clamp(0.0, 1.0)) * estilo::salida(edad / 0.25);
                if alfa > 0.0 {
                    let nota = pintor.layout_no_wrap(texto.clone(), estilo::mano(15.0), estilo::TINTA.gamma_multiply(alfa));
                    let subir = 6.0 * (1.0 - estilo::salida(edad / 0.25));
                    let caja_nota = Rect::from_min_size(Pos2::new(caja.left(), caja.top() - 10.0 - nota.size().y - subir), nota.size()).expand2(Vec2::new(7.0, 3.0));
                    pintor.rect_filled(caja_nota.translate(Vec2::splat(3.0)), 0.0, estilo::TINTA.gamma_multiply(alfa));
                    pintor.rect(caja_nota, 0.0, estilo::NOTA.gamma_multiply(alfa), egui::Stroke::new(1.5, estilo::TINTA.gamma_multiply(alfa)), egui::StrokeKind::Inside);
                    pintor.galley(caja_nota.min + Vec2::new(7.0, 3.0), nota, estilo::TINTA);
                    ui.ctx().request_repaint_after(Duration::from_millis(30));
                }
            }
        }
        let ayuda_x = rect.right() - if self.lienzo.espiral_derecha { 128.0 } else { 104.0 };
        for (k, linea) in ["Patita y otra patita: cable      Supr: borrar", "Clic derecho en patita: sonda      R: girar"].iter().enumerate() {
            pintor.text(
                Pos2::new(ayuda_x, rect.bottom() - 34.0 + k as f32 * 15.0),
                Align2::RIGHT_CENTER,
                *linea,
                FontId::proportional(12.0),
                estilo::TINTA_SUAVE,
            );
        }
        let seleccion = self.lienzo.seleccion.and_then(|id| {
            self.circuito
                .componentes
                .iter()
                .position(|c| c.id == id && !matches!(c.tipo, Tipo::Tierra | Tipo::Nodo))
        });
        let seleccion = seleccion.filter(|&k| {
            let id = self.circuito.componentes[k].id;
            self.lienzo.ancla(id, &self.circuito).is_none_or(|p| rect.shrink2(Vec2::new(0.0, 40.0)).contains(p))
        });
        if let Some(k) = seleccion {
            let mut cambio = false;
            let id = self.circuito.componentes[k].id;
            let ancla = self
                .lienzo
                .ancla(id, &self.circuito)
                .unwrap_or(rect.left_top() + Vec2::new(36.0, 12.0));
            egui::Area::new(ui.id().with("editor"))
                .order(egui::Order::Foreground)
                .pivot(Align2::CENTER_TOP)
                .fixed_pos(ancla)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(estilo::NOTA)
                        .stroke(egui::Stroke::new(2.0, estilo::TINTA))
                        .shadow(egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: estilo::TINTA })
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            let c = &mut self.circuito.componentes[k];
                            let (unidad, ayuda) = match c.tipo {
                                Tipo::Resistencia => ("Ω", ""),
                                Tipo::Capacitor => ("F", ""),
                                Tipo::Electrolitico => ("F", "+ a la izquierda"),
                                Tipo::Inductor => ("H", ""),
                                Tipo::Fuente => ("V", ""),
                                Tipo::Zener => ("V", ""),
                                Tipo::OpAmp => ("V", "rieles ±"),
                                Tipo::Potenciometro => ("Ω  %", "rueda del mouse: cursor"),
                                Tipo::Senoidal => ("V  Hz", ""),
                                Tipo::Foco => ("V  W", ""),
                                Tipo::Fusible => ("A", ""),
                                Tipo::Rele => ("V", ""),
                                Tipo::Transformador => ("vueltas", "primario : secundario"),
                                Tipo::Interruptor => ("", "clic para abrir o cerrar"),
                                Tipo::Logica => ("", "clic para cambiar entre 0 V y 5 V"),
                                Tipo::Amperimetro => ("", "va en serie"),
                                Tipo::Voltimetro => ("", "va en paralelo"),
                                _ => ("", ""),
                            };
                            let editable = !matches!(
                                c.tipo,
                                Tipo::Led | Tipo::Diodo | Tipo::Interruptor | Tipo::Logica | Tipo::Transistor | Tipo::Pnp
                                    | Tipo::Amperimetro | Tipo::Voltimetro | Tipo::And | Tipo::Nand | Tipo::Or | Tipo::Not
                            );
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&c.nombre).font(estilo::mano(19.0)).color(estilo::TINTA));
                                if editable {
                                    let campo = ui.add(
                                        egui::TextEdit::singleline(&mut c.valor)
                                            .font(estilo::mano(19.0))
                                            .desired_width(70.0),
                                    );
                                    ui.label(egui::RichText::new(unidad).font(estilo::mano(17.0)).color(estilo::TINTA_SUAVE));
                                    cambio |= campo.lost_focus();
                                }
                                if c.tipo == Tipo::Logica {
                                    let texto = if c.valor == "0" { "poner en 1" } else { "poner en 0" };
                                    if estilo::pestana(ui, false, texto).clicked() {
                                        c.valor = if c.valor == "0" { "1" } else { "0" }.into();
                                        cambio = true;
                                    }
                                }
                                if c.tipo == Tipo::Interruptor {
                                    let texto = if c.valor == "cerrado" { "abrir" } else { "cerrar" };
                                    if estilo::pestana(ui, false, texto).clicked() {
                                        c.valor = if c.valor == "cerrado" { "abierto" } else { "cerrado" }.into();
                                        cambio = true;
                                    }
                                }
                                if c.tipo == Tipo::Fusible && c.valor.contains("fundido") && estilo::pestana(ui, false, "reponer").clicked() {
                                    c.valor = c.valor.replace("fundido", "").trim().to_string();
                                    cambio = true;
                                }
                            });
                            let opciones = c.tipo.opciones();
                            if !opciones.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    for o in opciones {
                                        let activo = c.opcion == *o;
                                        let muestra = circuito::COLORES_LED.iter().find(|(n, _, _)| n == o).map(|(_, _, rgb)| *rgb);
                                        let resp = estilo::pestana(ui, activo, o);
                                        if let Some((r, g, b)) = muestra {
                                            let punto = resp.rect.left_center() + Vec2::new(2.0, 0.0);
                                            ui.painter().circle(punto, 4.0, Color32::from_rgb(r, g, b), egui::Stroke::new(1.0, estilo::TINTA));
                                        }
                                        if resp.clicked() && !activo {
                                            c.opcion = o.to_string();
                                            cambio = true;
                                        }
                                    }
                                });
                            }
                            if !ayuda.is_empty() {
                                ui.label(egui::RichText::new(ayuda).font(estilo::mano(14.0)).color(estilo::TINTA_SUAVE));
                            }
                        });
                });
            if cambio {
                self.sincronizar();
            }
        }

        self.zona_lienzo = rect;
        let derecha_libre = ui.ctx().animate_value_with_time(
            egui::Id::new("derecha_libre"),
            self.rect_taller.map_or(rect.right(), |r| r.left().min(rect.right()) - 10.0),
            0.35,
        );
        let centro_visible = (rect.left() + corrido_visible + derecha_libre) / 2.0;
        self.flotantes = vec![
            Rect::from_min_size(Pos2::new(rect.left() + 26.0 + corrido_visible, rect.center().y - 28.0), Vec2::new(42.0, 64.0)),
            Rect::from_min_size(Pos2::new(centro_visible - 94.0, rect.top() + 6.0), Vec2::new(198.0, 54.0)),
            Rect::from_min_size(Pos2::new(centro_visible - (self.hojas.len() + 1) as f32 * 25.0 - 8.0, rect.bottom() - 64.0), Vec2::new((self.hojas.len() + 1) as f32 * 52.0 + 16.0, 52.0)),
            Rect::from_center_size(Pos2::new(rect.center().x, rect.bottom() - 12.0), Vec2::new(56.0, 26.0)),
            Rect::from_min_max(rect.right_bottom() - Vec2::new(440.0, 96.0), rect.right_bottom()),
            Rect::from_min_size(rect.left_top() + Vec2::new(corrido_visible, 0.0), Vec2::new(262.0, 80.0)),
        ];
        let abierto = self.ver_izquierda;
        let mut plegar = false;
        let corrido = aparicion_biblioteca(ui.ctx(), abierto) * (self.ancho_biblioteca + 18.0);
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(
                Pos2::new(rect.left() + 30.0 + corrido, rect.center().y - 24.0),
                Vec2::new(30.0, 52.0),
            )),
            |ui| {
                plegar = estilo::boton(
                    ui,
                    Vec2::new(22.0, 44.0),
                    estilo::PAPEL_CLARO,
                    |p, r, tinta| {
                        let (a, b) = if abierto { (4.0, -4.0) } else { (-4.0, 4.0) };
                        let c = r.center();
                        let trazo = egui::Stroke::new(2.5, tinta);
                        p.line_segment([c + Vec2::new(a, -7.0), c + Vec2::new(b, 0.0)], trazo);
                        p.line_segment([c + Vec2::new(b, 0.0), c + Vec2::new(a, 7.0)], trazo);
                    },
                )
                .clicked();
            },
        );
        if plegar {
            self.ver_izquierda = !self.ver_izquierda;
        }
        let mut ir_a = None;
        let mut borrar = None;
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(
                Pos2::new((rect.left() + corrido + derecha_libre) / 2.0 - (self.hojas.len() + 1) as f32 * 18.5, rect.bottom() - 58.0),
                Vec2::new(400.0, 44.0),
            )),
            |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for k in 0..=self.hojas.len() {
                        let nueva = k == self.hojas.len();
                        let activa = k == self.hoja_actual;
                        let texto = if nueva { "+".to_string() } else { format!("{}", k + 1) };
                        let marcada = !nueva && self.hojas_marcadas.contains(&k);
                        let su_dominio = if activa { self.lienzo.dominio } else { self.hojas.get(k).map(|h| h.dominio).unwrap_or_default() };
                        let marca = match su_dominio {
                            dominio::Dominio::Tiempo => "",
                            dominio::Dominio::S => "s",
                            dominio::Dominio::Fasor => "jω",
                        };
                        let fondo = if activa { estilo::RESALTADOR } else if marcada { estilo::RESALTADOR_VERDE } else { estilo::PAPEL_CLARO };
                        let boton = estilo::boton(ui, Vec2::new(if marca.is_empty() || nueva { 32.0 } else { 44.0 }, 30.0), fondo, |p, r, t| {
                            if marca.is_empty() || nueva {
                                p.text(r.center(), Align2::CENTER_CENTER, &texto, estilo::mano(19.0), t);
                            } else {
                                p.text(r.center() - Vec2::new(6.0, 0.0), Align2::CENTER_CENTER, &texto, estilo::mano(19.0), t);
                                p.text(r.right_bottom() - Vec2::new(5.0, 4.0), Align2::RIGHT_BOTTOM, marca, estilo::mano(12.0), estilo::PLUMA_AZUL);
                            }
                        })
                        .on_hover_text(if nueva { "Hoja nueva".to_string() } else { format!("Hoja {}. Con Ctrl+clic la marcas para que cambie de dominio junto con la actual. Clic derecho para borrarla", k + 1) });
                        let con_ctrl = ui.input(|i| i.modifiers.command);
                        if boton.clicked() && con_ctrl && !nueva {
                            if let Some(pos) = self.hojas_marcadas.iter().position(|x| *x == k) {
                                self.hojas_marcadas.remove(pos);
                            } else {
                                self.hojas_marcadas.push(k);
                            }
                        } else if boton.clicked() && !activa {
                            ir_a = Some(k);
                        }
                        if !nueva {
                            boton.context_menu(|ui| {
                                if ui.button(format!("Borrar hoja {}", k + 1)).clicked() {
                                    borrar = Some(k);
                                    ui.close_menu();
                                }
                            });
                        }
                    }
                });
            },
        );
        if let Some(k) = ir_a {
            self.pedir_pagina(ui.ctx(), Accion::IrA(k));
        }
        if let Some(k) = borrar {
            let ctx = ui.ctx().clone();
            self.borrar_hoja(&ctx, k);
        }
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(
                Pos2::new((rect.left() + corrido + derecha_libre) / 2.0 - 88.0, rect.top() + 12.0),
                Vec2::new(180.0, 44.0),
            )),
            |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for modo in 0..3u8 {
                        let actual = if self.lienzo.modo_borrar { 2 } else if self.lienzo.modo_seleccion { 1 } else { 0 };
                        let activo = actual == modo;
                        let boton = estilo::boton(ui, Vec2::new(36.0, 34.0), if activo { estilo::RESALTADOR } else { estilo::PAPEL_CLARO }, |p, r, tinta| {
                            let c = r.center();
                            let trazo = egui::Stroke::new(2.0, tinta);
                            match modo {
                                1 => {
                                    let caja = Rect::from_center_size(c - Vec2::new(2.0, 2.0), Vec2::splat(15.0));
                                    let esquinas = vec![caja.left_top(), caja.right_top(), caja.right_bottom(), caja.left_bottom(), caja.left_top()];
                                    p.add(egui::Shape::dashed_line(&esquinas, trazo, 3.0, 2.5));
                                    p.add(egui::Shape::convex_polygon(
                                        vec![c + Vec2::new(3.0, 3.0), c + Vec2::new(11.0, 7.0), c + Vec2::new(7.0, 8.0), c + Vec2::new(6.0, 12.0)],
                                        tinta,
                                        egui::Stroke::NONE,
                                    ));
                                }
                                2 => {
                                    let u = Vec2::angled(-0.5);
                                    let v = u.rot90();
                                    let caja = |a: f32, b: f32| vec![c + u * -8.0 + v * a, c + u * 8.0 + v * a, c + u * 8.0 + v * b, c + u * -8.0 + v * b];
                                    p.add(egui::Shape::convex_polygon(caja(-1.0, 5.0), Color32::from_rgb(238, 150, 160), trazo));
                                    p.add(egui::Shape::convex_polygon(caja(-7.0, -1.0), Color32::from_rgb(70, 110, 190), trazo));
                                }
                                _ => {
                                    for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                                        p.line_segment([c, c + d * 9.0], trazo);
                                        p.line_segment([c + d * 9.0, c + d * 5.5 + d.rot90() * 3.5], trazo);
                                        p.line_segment([c + d * 9.0, c + d * 5.5 - d.rot90() * 3.5], trazo);
                                    }
                                }
                            }
                        })
                        .on_hover_text(match modo {
                            1 => "Seleccionar: arrastra para encerrar piezas y cables (la vista se mueve con el botón de en medio)",
                            2 => "Borrador: clic o arrastra sobre lo que quieras borrar",
                            _ => "Mover: arrastra la hoja, las piezas o la mitad de un cable para doblarlo",
                        });
                        if boton.clicked() {
                            self.lienzo.modo_seleccion = modo == 1;
                            self.lienzo.modo_borrar = modo == 2;
                        }
                    }
                    ui.add_space(6.0);
                    let acomodar = estilo::boton(ui, Vec2::new(36.0, 34.0), estilo::PAPEL_CLARO, |p, r, tinta| {
                        let c = r.center();
                        let trazo = egui::Stroke::new(2.0, tinta);
                        for (k, largo) in [(-6.0, 14.0), (0.0, 9.0), (6.0, 12.0)] {
                            let y = c.y + k;
                            p.line_segment([Pos2::new(c.x - 8.0, y), Pos2::new(c.x - 8.0 + largo, y)], trazo);
                        }
                        p.line_segment([Pos2::new(c.x - 10.0, c.y - 10.0), Pos2::new(c.x - 10.0, c.y + 10.0)], egui::Stroke::new(1.5, tinta));
                        let chispa = c + Vec2::new(8.0, -7.0);
                        for d in [Vec2::X, Vec2::Y] {
                            p.line_segment([chispa - d * 3.5, chispa + d * 3.5], egui::Stroke::new(1.6, estilo::PLUMA_AZUL));
                        }
                    })
                    .on_hover_text("Acomodar: reacomoda las piezas y los cables de esta hoja");
                    if acomodar.clicked()
                        && let Some(nuevo) = self.circuito.acomodado()
                    {
                        self.circuito = nuevo;
                        self.lienzo.encuadrar_todo();
                        self.sincronizar();
                    }
                });
            },
        );
        let zona = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 12.0),
            Vec2::new(48.0, 20.0),
        );
        let boton = ui.interact(zona, ui.id().with("abajo"), Sense::click());
        let color = if boton.hovered() {
            estilo::PLUMA_AZUL
        } else {
            estilo::TINTA
        };
        let (arriba, abajo) = (zona.center().y - 4.0, zona.center().y + 4.0);
        let (punta, base) = if self.ver_abajo {
            (abajo, arriba)
        } else {
            (arriba, abajo)
        };
        pintor.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(zona.center().x - 8.0, base),
                Pos2::new(zona.center().x + 8.0, base),
                Pos2::new(zona.center().x, punta),
            ],
            color,
            egui::Stroke::NONE,
        ));
        if boton.clicked() {
            self.ver_abajo = !self.ver_abajo;
        }
        let centro = rect.right_bottom() - Vec2::new(if self.lienzo.espiral_derecha { 68.0 } else { 44.0 }, 44.0);
        let base = Rect::from_center_size(centro, Vec2::splat(50.0));
        let respuesta = ui.interact(base.expand(4.0), ui.id().with("mu"), Sense::click());
        let ctx = ui.ctx();
        let encima = ctx.animate_bool_with_time(respuesta.id.with("h"), respuesta.hovered(), 0.12);
        let presion = ctx.animate_bool_with_time(
            respuesta.id.with("p"),
            respuesta.is_pointer_button_down_on(),
            0.06,
        );
        let abierto = ctx.animate_bool_with_time(respuesta.id.with("a"), self.ver_mu, 0.2);
        let hundido = 6.0 * presion - 2.0 * encima;
        let recibiendo = self.reloj > self.mu_recibe.0 && self.reloj < self.mu_recibe.1;
        if recibiendo || self.reloj < self.mu_recibe.0 {
            ui.ctx().request_repaint_after(Duration::from_millis(30));
        }
        let pensando = self.pidiendo.is_some() || recibiendo;
        let tiempo = ui.input(|i| i.time) as f32;
        let sacude = if pensando {
            let f = estilo::cuadro(tiempo * 1.5);
            Vec2::new(estilo::ruido(f * 3), estilo::ruido(f * 3 + 1)) * 2.0
        } else {
            Vec2::ZERO
        };
        pintor.rect_filled(base.translate(Vec2::splat(6.0)), 0.0, estilo::TINTA);
        let cara = base.translate(Vec2::splat(hundido) + sacude);
        pintor.rect_filled(
            cara,
            0.0,
            estilo::mezcla(estilo::MU, estilo::RESALTADOR, abierto),
        );
        pintor.rect_stroke(
            cara,
            0.0,
            egui::Stroke::new(3.0, estilo::TINTA),
            egui::StrokeKind::Inside,
        );
        pintor.text(
            cara.center() + Vec2::new(0.0, -1.0),
            Align2::CENTER_CENTER,
            "µ",
            FontId::proportional(32.0),
            estilo::mezcla(Color32::WHITE, estilo::TINTA, abierto),
        );
        let respuesta = respuesta.on_hover_cursor(egui::CursorIcon::PointingHand);
        if respuesta.clicked() {
            self.ver_mu = !self.ver_mu;
        }
    }
}

pub(super) fn capturando(ui: &egui::Ui, r: Rect, t: f32) {
    let p = ui.painter_at(r);
    let flash = (1.0 - t / 0.25).clamp(0.0, 1.0);
    p.rect_filled(r, 0.0, Color32::from_black_alpha(90));
    if flash > 0.0 {
        p.rect_filled(r, 0.0, Color32::from_white_alpha((flash * 255.0) as u8));
    }
    let vaiven = ((t / 0.9).fract() * 2.0 - 1.0).abs();
    let y = r.top() + 8.0 + (r.height() - 16.0) * vaiven;
    let barra = Rect::from_center_size(Pos2::new(r.center().x, y), Vec2::new(r.width(), 10.0));
    p.rect_filled(barra, 0.0, estilo::RESALTADOR.gamma_multiply(0.85));
    p.rect_stroke(
        barra,
        0.0,
        egui::Stroke::new(2.0, estilo::TINTA),
        egui::StrokeKind::Inside,
    );
    let f = estilo::cuadro(t);
    let temblor = Vec2::new(estilo::ruido(f * 5), estilo::ruido(f * 5 + 1)) * 2.5;
    let puntos = ".".repeat(1 + (f % 3) as usize);
    let sello = Rect::from_center_size(r.center() + temblor, Vec2::new(250.0, 58.0));
    p.rect_filled(sello.translate(Vec2::splat(6.0)), 0.0, estilo::TINTA);
    p.rect_filled(sello, 0.0, estilo::RESALTADOR);
    p.rect_stroke(
        sello,
        0.0,
        egui::Stroke::new(4.0, estilo::TINTA),
        egui::StrokeKind::Inside,
    );
    p.text(
        sello.left_center() + Vec2::new(22.0, 0.0),
        Align2::LEFT_CENTER,
        format!("CAPTURANDO{puntos}"),
        estilo::mano(32.0),
        estilo::TINTA,
    );
    ui.ctx().request_repaint_after(Duration::from_millis(33));
}
