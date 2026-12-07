use super::*;

impl App {
    pub(super) fn panel_abajo(&mut self, ctx: &egui::Context) {
        let panel = egui::TopBottomPanel::bottom("abajo")
            .frame(egui::Frame::new().fill(estilo::PAPEL).inner_margin(egui::Margin { left: 22, right: 10, top: 6, bottom: 4 }))
            .resizable(true)
            .default_height(280.0)
            .min_height(240.0)
            .max_height((ctx.screen_rect().height() - 190.0).max(240.0))
            .show_animated(ctx, self.ver_abajo, |ui| {
                let hoja = ui.max_rect();
                let pintor = ui.painter();
                let mut y = hoja.top() + 34.0;
                while y < hoja.bottom() {
                    pintor.line_segment(
                        [Pos2::new(hoja.left() - 22.0, y), Pos2::new(hoja.right() + 10.0, y)],
                        egui::Stroke::new(1.0, estilo::CUADRICULA),
                    );
                    y += 22.0;
                }
                pintor.line_segment(
                    [
                        Pos2::new(hoja.left() - 9.0, hoja.top() - 6.0),
                        Pos2::new(hoja.left() - 9.0, hoja.bottom() + 4.0),
                    ],
                    egui::Stroke::new(1.5, estilo::MARGEN),
                );
                ui.horizontal(|ui| {
                    for (valor, texto) in [
                        (Abajo::Osciloscopio, "Osciloscopio"),
                        (Abajo::Netlist, "Netlist"),
                        (Abajo::Valores, "Valores"),
                        (Abajo::Formulas, "Fórmulas"),
                    ] {
                        if estilo::pestana(ui, self.abajo == valor, texto).clicked() {
                            self.abajo = valor;
                        }
                    }
                });
                ui.separator();
                match self.abajo {
                    Abajo::Osciloscopio => {
                        if self.osc_ventana {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("El osciloscopio está en su ventana").size(18.0).color(estilo::TINTA_SUAVE));
                                if estilo::pestana(ui, false, "traerlo aquí").clicked() {
                                    self.osc_ventana = false;
                                }
                            });
                        } else {
                            self.osciloscopio(ui, false);
                        }
                    }
                    Abajo::Formulas => self.formulas(ui),
                    Abajo::Netlist => {
                        let original = self.netlist.clone();
                        let mut aplicar = false;
                        let mut descartar = false;
                        ui.horizontal(|ui| {
                            ui.label(if self.nodo.is_empty() {
                                "Sin sonda. Clic derecho en una patita para medir".to_string()
                            } else {
                                format!("Sonda en el nodo {}", self.nodo)
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let editada = self.netlist_editada.as_ref().is_some_and(|t| *t != original);
                                if editada {
                                    descartar = estilo::pestana(ui, false, "descartar").clicked();
                                    aplicar = estilo::pestana(ui, true, "aplicar").clicked();
                                } else {
                                    ui.label(egui::RichText::new("Puedes escribir aquí y aplicar").color(estilo::TINTA_SUAVE).size(16.0)).on_hover_text(
                                        "Una pieza por línea: nombre, nodos y valor\n\nR resistencia, C capacitor, CE electrolítico, L inductor\nV fuente, V … SIN(0 amplitud frecuencia) senoidal\nD diodo, LED_VERDE, DZ5_1 zener\nSW interruptor (abierto o cerrado), F fusible, LP foco (volts watts)\nAM amperímetro, VM voltímetro\nRV potenciómetro (extremo extremo cursor)\nQ transistor (colector base emisor, QNPN o QPNP)\nU amp. operacional (− + salida)\nAND, NAND, OR (A B salida), NOT (entrada salida)\nK relé (bobina+ bobina− contacto contacto)\nT transformador (primario primario secundario secundario 200:100)",
                                    );
                                }
                            });
                        });
                        if !self.aviso_netlist.is_empty() {
                            ui.label(egui::RichText::new(&self.aviso_netlist).color(estilo::ROJO).size(16.0));
                        }
                        let texto = self.netlist_editada.get_or_insert_with(|| original.clone());
                        let alto = ui.available_height() - 6.0;
                        let id = ui.id().with("editor_netlist");
                        let ctx = ui.ctx().clone();
                        let enfocado = ctx.memory(|m| m.has_focus(id));
                        let byte_de = |texto: &str, ci: usize| texto.char_indices().nth(ci).map_or(texto.len(), |(b, _)| b);
                        let sugerir = |texto: &str, ci: usize| {
                            let byte = byte_de(texto, ci);
                            let inicio = texto[..byte].rfind('\n').map_or(0, |i| i + 1);
                            if texto[inicio..byte].trim().is_empty() {
                                return (0, Vec::new());
                            }
                            self.circuito.autocompletar(&texto[inicio..byte], texto)
                        };
                        let poner = |texto: &mut String, ci: usize, quitar: usize, nuevo: &str| {
                            let byte = byte_de(texto, ci);
                            let inicio = byte.saturating_sub(quitar);
                            texto.replace_range(inicio..byte, nuevo);
                            let cursor = texto[..inicio + nuevo.len()].chars().count();
                            if let Some(mut estado) = egui::TextEdit::load_state(&ctx, id) {
                                estado.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cursor))));
                                estado.store(&ctx, id);
                            }
                            ctx.memory_mut(|m| m.request_focus(id));
                        };
                        let antes = egui::TextEdit::load_state(&ctx, id).and_then(|e| e.cursor.char_range()).map(|r| r.primary.index);
                        if enfocado
                            && let Some(ci) = antes
                        {
                            let (quitar, lista) = sugerir(texto, ci);
                            if !lista.is_empty() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
                                poner(texto, ci, quitar, &lista[0].insertar);
                            }
                        }
                        let mut elegido = None;
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let salida = egui::TextEdit::multiline(texto)
                                .id(id)
                                .code_editor()
                                .font(FontId::monospace(16.0))
                                .desired_width(f32::INFINITY)
                                .min_size(Vec2::new(0.0, alto.max(60.0)))
                                .show(ui);
                            if let Some(rango) = salida.cursor_range.filter(|_| enfocado || salida.response.has_focus()) {
                                let ci = rango.primary.ccursor.index;
                                let (quitar, lista) = sugerir(texto, ci);
                                if !lista.is_empty() {
                                    let donde = salida.galley_pos + salida.galley.pos_from_cursor(&rango.primary).left_bottom().to_vec2() + Vec2::new(0.0, 4.0);
                                    egui::Area::new(id.with("sugerencias"))
                                        .order(egui::Order::Foreground)
                                        .fixed_pos(donde)
                                        .show(&ctx, |ui| {
                                            egui::Frame::new()
                                                .fill(estilo::NOTA)
                                                .stroke(egui::Stroke::new(1.5, estilo::TINTA))
                                                .shadow(egui::Shadow { offset: [3, 3], blur: 0, spread: 0, color: estilo::TINTA })
                                                .inner_margin(egui::Margin::symmetric(6, 4))
                                                .show(ui, |ui| {
                                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                                    for (k, s) in lista.iter().take(6).enumerate() {
                                                        let texto_fila = egui::RichText::new(&s.etiqueta).monospace().size(14.0).color(estilo::TINTA);
                                                        let fila = ui.add(egui::Button::new(if k == 0 { texto_fila.strong() } else { texto_fila }).frame(false));
                                                        if fila.hovered() && ui.input(|i| i.pointer.primary_pressed()) {
                                                            elegido = Some((ci, quitar, s.insertar.clone()));
                                                        }
                                                    }
                                                    ui.label(egui::RichText::new("Tab para la primera").size(12.0).color(estilo::TINTA_SUAVE));
                                                });
                                        });
                                }
                            }
                        });
                        if let Some((ci, quitar, nuevo)) = elegido {
                            poner(texto, ci, quitar, &nuevo);
                        }
                        if descartar {
                            self.netlist_editada = None;
                            self.aviso_netlist.clear();
                        }
                        if aplicar {
                            let texto = self.netlist_editada.clone().unwrap_or_default();
                            let estructura = |t: &str| -> Vec<String> {
                                t.lines()
                                    .map(|l| l.split_whitespace().enumerate().filter(|(k, _)| *k != 3).map(|(_, x)| x.to_string()).collect::<Vec<_>>().join(" "))
                                    .filter(|l| !l.is_empty())
                                    .collect()
                            };
                            let nueva = estructura(&texto);
                            let especiales: Vec<String> = texto
                                .lines()
                                .filter_map(|l| l.split_whitespace().next())
                                .filter(|n| {
                                    let n = n.to_uppercase();
                                    let interna = ["VAM", "RVM", "RLP", "RK", "SK", "RT", "LT", "KT", "B"].iter().any(|x| n.starts_with(x))
                                        || (n.starts_with("RF") && n[2..].starts_with(|c: char| c.is_ascii_digit()))
                                        || (n.starts_with("RV") && n.ends_with(['A', 'B']));
                                    !n.starts_with(['*', '.']) && interna
                                })
                                .map(String::from)
                                .collect();
                            if estructura(&original).iter().all(|l| nueva.contains(l)) {
                                self.circuito.aplicar(&texto);
                                self.sincronizar();
                                let limpia = |l: &str| l.split_whitespace().collect::<Vec<_>>().join(" ");
                                let quedo: Vec<String> = self.netlist.lines().map(limpia).collect();
                                let aplicada = |l: &str| {
                                    Circuito::pieza(l).is_ok_and(|p| self.circuito.componentes.iter().any(|c| c.nombre == p.nombre && c.tipo == p.tipo))
                                };
                                let mut nuevas = Vec::new();
                                let mut viejas = Vec::new();
                                for l in texto.lines().map(limpia).filter(|l| !l.is_empty() && !l.starts_with(['*', '.']) && !quedo.contains(l)) {
                                    let nombre = l.split_whitespace().next().unwrap_or_default().to_string();
                                    match Circuito::pieza(&l) {
                                        Err(e) => nuevas.push(e),
                                        Ok(_) if aplicada(&l) => {}
                                        Ok(_) if quedo.iter().any(|q| q.split_whitespace().next() == Some(nombre.as_str())) => viejas.push(nombre),
                                        Ok(_) => nuevas.push(format!("{nombre} no se conectó, revisa que sus nodos existan")),
                                    }
                                }
                                let mut avisos = nuevas;
                                if !viejas.is_empty() {
                                    avisos.push(format!("{} se cambia en el lienzo", viejas.join(", ")));
                                }
                                self.aviso_netlist = avisos.join(". ");
                                self.netlist_editada = None;
                            } else if !especiales.is_empty() {
                                self.aviso_netlist = format!("Con {} no puedo rehacer el circuito desde texto. Cambia solo valores o agrega líneas", especiales.join(", "));
                            } else {
                                match Circuito::de_netlist(&texto) {
                                    Ok(c) => {
                                        self.circuito = c;
                                        self.lienzo.reiniciar();
                                        self.aviso_netlist.clear();
                                        self.sincronizar();
                                    }
                                    Err(e) => self.aviso_netlist = e,
                                }
                            }
                        }
                    }
                    Abajo::Valores => {
                        let grupos: [(&str, Vec<&String>); 3] = [
                            ("Voltajes", self.valores.iter().filter(|v| v.starts_with("V(")).collect()),
                            ("Corrientes", self.valores.iter().filter(|v| v.starts_with("I(")).collect()),
                            (
                                "¿Se quema?",
                                self.valores
                                    .iter()
                                    .filter(|v| !v.starts_with("V(") && !v.starts_with("I("))
                                    .collect(),
                            ),
                        ];
                        let mut tocado: Option<String> = None;
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.columns(3, |columnas| {
                                for (ui, (titulo, lineas)) in columnas.iter_mut().zip(grupos) {
                                    ui.label(egui::RichText::new(titulo).size(22.0).color(estilo::PLUMA_AZUL));
                                    for v in lineas {
                                        let quema = v.starts_with('🔥') || v.starts_with('⚠');
                                        let r = ui.label(
                                            egui::RichText::new(v.as_str())
                                                .monospace()
                                                .size(15.0)
                                                .color(if quema { estilo::ROJO } else { estilo::TINTA }),
                                        );
                                        if r.hovered() {
                                            tocado = Some(v.to_string());
                                        }
                                    }
                                }
                            });
                        });
                        if let Some(v) = tocado {
                            self.senal = senal_de(&v, &self.circuito);
                        }
                    }
                }
            });
        self.alto_abajo = panel.map_or(0.0, |r| r.response.rect.height());
    }

    pub(super) fn osciloscopio(&mut self, ui: &mut egui::Ui, en_ventana: bool) {
        if self.ac_pendiente && self.simulando && !self.osc_tiempo {
            self.ac_pendiente = false;
            self.simular();
        }
        ui.horizontal(|ui| {
            for (valor, texto) in [(true, "En el tiempo"), (false, "En frecuencia")] {
                if estilo::pestana(ui, self.osc_tiempo == valor, texto).clicked() {
                    self.osc_tiempo = valor;
                }
            }
            ui.add_space(12.0);
            let nota = if self.osc_tiempo {
                match &self.tran {
                    Some(tr) if tr.sonda.is_some() => format!("Voltaje en la sonda, en vivo. t = {}", segundos(self.t_osc)),
                    Some(_) => "Pon la sonda con clic derecho en una patita".into(),
                    None if self.simulando => "Sin capacitores ni bobinas el voltaje se queda constante".into(),
                    None => "Dale a Simular para verlo".into(),
                }
            } else {
                self.mensaje.clone()
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !en_ventana && estilo::pestana(ui, false, "sacarlo a una ventana").on_hover_text("Una ventana que puedes mover y agrandar").clicked() {
                    self.osc_ventana = true;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(nota).size(17.0).color(estilo::TINTA_SUAVE)).truncate());
                });
            });
        });
        let alto = (ui.available_height() - 10.0).max(80.0);
        let tiempo = self.osc_tiempo;
        egui::Frame::new()
            .fill(estilo::PAPEL_CLARO)
            .stroke(egui::Stroke::new(2.0, estilo::TINTA))
            .shadow(egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: estilo::TINTA })
            .inner_margin(egui::Margin::same(6))
            .outer_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 6 })
            .show(ui, |ui| {
                if tiempo {
                    let Some(tr) = self.tran.as_ref().filter(|tr| tr.sonda.is_some()) else {
                        let constante = (self.simulando && self.tran.is_none() && !self.nodo.is_empty())
                            .then(|| self.estado_previo.iter().find(|(n, _)| *n == self.nodo).map_or(0.0, |(_, v)| *v));
                        match constante {
                            Some(v) => {
                                Plot::new(("constante", self.vista_osc))
                                    .height(alto - 14.0)
                                    .show_background(false)
                                    .x_axis_label("ms")
                                    .y_axis_label("volts")
                                    .include_y(0.0)
                                    .include_y(if v.abs() < 1e-3 { 1.0 } else { v * 1.2 })
                                    .include_x(0.0)
                                    .include_x(10.0)
                                    .grid_spacing(egui::Rangef::new(14.0, 160.0))
                                    .allow_scroll(false)
                                    .show(ui, |plot| {
                                        plot.line(Line::new(PlotPoints::from(vec![[0.0, v], [10.0, v]])).color(estilo::PLUMA_AZUL).width(2.5).name(format!("{} V", ia::formato(v))));
                                    });
                            }
                            None => {
                                ui.allocate_ui(Vec2::new(ui.available_width(), alto - 14.0), |ui| {
                                    ui.centered_and_justified(|ui| {
                                        ui.label(egui::RichText::new("Dale a Simular y pon la sonda para ver la gráfica").size(20.0).color(estilo::TINTA_SUAVE));
                                    });
                                });
                            }
                        }
                        return;
                    };
                    let fin = self.t_osc * 1e3;
                    let ancho = self.osc_ancho.unwrap_or(2.0 * tr.duracion * 1e3).max(1e-6);
                    let (x0, x1) = if fin < ancho { (0.0, ancho) } else { (fin - ancho, fin) };
                    let visibles: Vec<[f64; 2]> = self.historia.iter().copied().filter(|p| p[0] >= x0).collect();
                    let (bajo, alto_v) = visibles.iter().fold((0.0f64, 0.0f64), |(a, b), p| (a.min(p[1]), b.max(p[1])));
                    let alto_v = if alto_v - bajo < 1e-3 { bajo + 1.0 } else { alto_v };
                    let (centro, mitad) = ((alto_v + bajo) / 2.0, (alto_v - bajo) / 2.0 * 1.15 / self.osc_escala);
                    let en_segundos = ancho >= 2000.0;
                    let curva = Line::new(PlotPoints::from(visibles)).color(estilo::PLUMA_AZUL).width(2.5).name("V(sonda)");
                    let mut rueda = (0.0f32, false);
                    let mut reiniciar = false;
                    Plot::new("tiempo")
                        .height(alto - 14.0)
                        .show_background(false)
                        .x_axis_label(if en_segundos { "s" } else { "ms" })
                        .x_axis_formatter(move |marca, _| {
                            let v = if en_segundos { marca.value / 1e3 } else { marca.value };
                            let texto = format!("{v:.3}");
                            texto.trim_end_matches('0').trim_end_matches('.').to_string()
                        })
                        .y_axis_label("volts")
                        .grid_spacing(egui::Rangef::new(14.0, 160.0))
                        .allow_scroll(false)
                        .allow_zoom(false)
                        .allow_drag(false)
                        .allow_double_click_reset(false)
                        .show(ui, |plot| {
                            plot.set_plot_bounds(egui_plot::PlotBounds::from_min_max([x0, centro - mitad], [x1, centro + mitad]));
                            if plot.response().hovered() {
                                rueda = plot.ctx().input(|i| (i.smooth_scroll_delta.y + i.smooth_scroll_delta.x, i.modifiers.shift));
                            }
                            reiniciar = plot.response().double_clicked();
                            plot.line(curva);
                            plot.vline(VLine::new(fin).color(estilo::ROJO).width(2.0));
                        });
                    if rueda.0 != 0.0 {
                        let f = f64::from((rueda.0 * 0.004).exp());
                        if rueda.1 {
                            self.osc_escala = (self.osc_escala * f).clamp(0.05, 1000.0);
                        } else {
                            self.osc_ancho = Some((ancho / f).clamp(tr.duracion * 1e-3, 20.0 * tr.duracion * 1e3));
                        }
                    }
                    if reiniciar {
                        self.osc_ancho = None;
                        self.osc_escala = 1.0;
                    }
                    return;
                }
                if self.puntos.is_empty() {
                    ui.allocate_ui(Vec2::new(ui.available_width(), alto - 14.0), |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.label(egui::RichText::new("Dale a Simular y pon la sonda para ver la gráfica").size(20.0).color(estilo::TINTA_SUAVE));
                        });
                    });
                    return;
                }
                let curva = Line::new(PlotPoints::from(
                    self.puntos.iter().map(|[f, db]| [f.log10(), *db]).collect::<Vec<_>>(),
                ))
                .color(estilo::PLUMA_AZUL)
                .width(2.5)
                .name(format!("V({})", self.nodo));
                Plot::new(("bode", self.vista_osc))
                    .height(alto - 14.0)
                    .show_background(false)
                    .x_axis_label("Frecuencia")
                    .y_axis_label("dB")
                    .x_axis_formatter(|marca, _| hz(10f64.powf(marca.value)))
                    .grid_spacing(egui::Rangef::new(14.0, 160.0))
                    .allow_scroll(false)
                    .show(ui, |plot| {
                        acercar(plot);
                        plot.line(curva);
                        if let Some(f) = self.corte {
                            plot.vline(VLine::new(f.log10()).color(estilo::ROJO).width(2.0).name("−3 dB"));
                        }
                    });
            });
    }

    pub(super) fn formulas(&mut self, ui: &mut egui::Ui) {
        let d = self.lienzo.dominio;
        let titulo = |ui: &mut egui::Ui, t: &str| {
            ui.label(egui::RichText::new(t).size(22.0).color(estilo::PLUMA_AZUL));
        };
        let tocado = std::cell::RefCell::new(None::<String>);
        let linea = |ui: &mut egui::Ui, t: &str| {
            if ui.label(egui::RichText::new(t).monospace().size(15.0).color(estilo::TINTA)).hovered() {
                *tocado.borrow_mut() = Some(t.to_string());
            }
        };
        if d == dominio::Dominio::Fasor {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Frecuencia:").size(19.0));
                let antes = self.lienzo.frecuencia;
                let campo = ui.add(
                    egui::DragValue::new(&mut self.lienzo.frecuencia)
                        .range(0.01..=1e9)
                        .speed(antes.max(1.0) * 0.01)
                        .custom_formatter(|v, _| format!("{}Hz", ia::formato(v)))
                        .custom_parser(|t| spice::valor(t.trim().trim_end_matches(['H', 'z', 'h']))),
                );
                let cambio = self.lienzo.frecuencia != antes;
                if cambio {
                    self.fasor_pendiente = true;
                }
                if self.fasor_pendiente && (!campo.dragged() || self.reloj - self.ultimo_fasor > 0.15) {
                    self.fasor_pendiente = false;
                    self.ultimo_fasor = self.reloj;
                    self.recalcular_dominio();
                } else if self.fasor_pendiente {
                    ui.ctx().request_repaint_after(Duration::from_millis(150));
                }
            });
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.columns(2, |col| {
                titulo(&mut col[0], match d {
                    dominio::Dominio::Tiempo => "Cada componente en el tiempo",
                    dominio::Dominio::S => "Impedancias en s",
                    dominio::Dominio::Fasor => "Impedancias en jω",
                });
                for f in dominio::formulas(&self.circuito, d, self.lienzo.frecuencia) {
                    linea(&mut col[0], &f);
                }
                if d == dominio::Dominio::Tiempo {
                    col[0].label(egui::RichText::new("Cambia a s o jω arriba a la derecha para ver el circuito en frecuencia.").size(16.0).color(estilo::TINTA_SUAVE));
                }
                let ui = &mut col[1];
                match d {
                    dominio::Dominio::S => {
                        titulo(ui, &format!("H(s) = V({}) / entrada", if self.nodo.is_empty() { "sonda" } else { &self.nodo }));
                        match (&self.calculando_h, &self.transferencia) {
                            (Some(_), _) => linea(ui, "calculando con Lcapy…"),
                            (None, Some(Ok(h))) => {
                                linea(ui, &h.h_simbolica);
                                linea(ui, "");
                                linea(ui, &h.h_numerica);
                                let lista = |v: &[(f64, f64)]| if v.is_empty() { "ninguno".to_string() } else { v.iter().map(|(a, b)| dominio::complejo(*a, *b)).collect::<Vec<_>>().join(",  ") };
                                linea(ui, &format!("polos: {}", lista(&h.polos)));
                                linea(ui, &format!("ceros: {}", lista(&h.ceros)));
                                if let Some(g) = h.ganancia_dc {
                                    linea(ui, &format!("ganancia en DC (s = 0): {}", ia::formato(g)));
                                }
                            }
                            (None, Some(Err(e))) => linea(ui, e),
                            (None, None) => {}
                        }
                    }
                    dominio::Dominio::Fasor => {
                        titulo(ui, "Voltaje de cada nodo (fasor)");
                        match &self.fasores {
                            Ok(lista) => {
                                for (n, m, g) in lista {
                                    linea(ui, &format!("V({n}) = {} V", dominio::polar(*m, *g)));
                                }
                            }
                            Err(e) => linea(ui, e),
                        }
                    }
                    dominio::Dominio::Tiempo => {}
                }
            });
        });
        if let Some(v) = tocado.into_inner() {
            self.senal = senal_de(&v, &self.circuito);
        }
    }
}

pub(super) fn senal_de(texto: &str, circuito: &Circuito) -> Option<(bool, String)> {
    let dentro = |abre: &str| texto.split_once(abre).and_then(|(_, r)| r.split_once(')')).map(|(n, _)| n.trim().to_string());
    if texto.trim_start().starts_with("V(")
        && let Some(n) = dentro("V(")
    {
        return Some((true, n));
    }
    texto
        .split(|c: char| !c.is_alphanumeric())
        .find(|t| circuito.componentes.iter().any(|c| c.nombre == *t && !matches!(c.tipo, Tipo::Nodo | Tipo::Tierra)))
        .map(|n| (false, n.to_string()))
}

fn acercar(plot: &mut egui_plot::PlotUi) {
    if !plot.response().hovered() {
        return;
    }
    let (rueda, mayus) = plot.ctx().input(|i| (i.smooth_scroll_delta.y + i.smooth_scroll_delta.x, i.modifiers.shift));
    if rueda != 0.0 {
        let f = (rueda * 0.004).exp();
        plot.zoom_bounds_around_hovered(if mayus { Vec2::new(1.0, f) } else { Vec2::new(f, 1.0) });
    }
}
