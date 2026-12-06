use super::*;

impl App {
    pub(super) fn recalcular_dominio(&mut self) {
        match self.lienzo.dominio {
            dominio::Dominio::S => {
                let clave = format!("{}|{}", self.netlist, self.nodo);
                if clave == self.clave_h || self.calculando_h.is_some() {
                    return;
                }
                self.clave_h = clave;
                let (tx, rx) = mpsc::channel();
                let circuito = self.circuito.clone();
                let nodo = self.nodo.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(dominio::transferencia(&circuito, &nodo));
                });
                self.calculando_h = Some(rx);
            }
            dominio::Dominio::Fasor => {
                self.fasores = dominio::fasores(&self.circuito, self.lienzo.frecuencia);
            }
            dominio::Dominio::Tiempo => {}
        }
    }

    pub(super) fn cargar_dominio(&mut self, d: dominio::Dominio, frecuencia: f64) {
        self.lienzo.poner_dominio(d);
        self.lienzo.frecuencia = if frecuencia > 0.0 { frecuencia } else { dominio::frecuencia_sugerida(&self.circuito) };
        self.clave_h.clear();
    }

    pub(super) fn elegir_dominio(&mut self, d: dominio::Dominio, ahora: f32) {
        for k in self.hojas_marcadas.clone() {
            if k != self.hoja_actual
                && let Some(h) = self.hojas.get_mut(k)
            {
                h.dominio = d;
                if d == dominio::Dominio::Fasor && h.frecuencia <= 0.0 {
                    h.frecuencia = dominio::frecuencia_sugerida(&h.circuito);
                }
            }
        }
        if d == dominio::Dominio::Fasor && self.lienzo.dominio != d {
            self.lienzo.frecuencia = dominio::frecuencia_sugerida(&self.circuito);
        }
        self.lienzo.cambiar_dominio(d, ahora);
        if self.ver_abajo && self.abajo == Abajo::Osciloscopio {
            self.osc_tiempo = d == dominio::Dominio::Tiempo;
        } else if d != dominio::Dominio::Tiempo {
            self.abajo = Abajo::Formulas;
            self.ver_abajo = true;
        }
        self.recalcular_dominio();
    }

    pub(super) fn analizar(&mut self) {
        let clave = if self.simulando { format!("{}|{}|{:?}", self.netlist, self.nodo, self.circuito.cables) } else { String::new() };
        if self.simulando && clave == self.clave_analisis {
            return;
        }
        self.clave_analisis = clave;
        if !self.simulando {
            self.cables.clear();
            self.lecturas.clear();
            self.tran = None;
            self.estado_previo.clear();
            self.corrientes.clear();
            self.quemados.clear();
            self.puntos.clear();
            self.corte = None;
            let vacia = self.circuito.componentes.iter().all(|c| matches!(c.tipo, Tipo::Nodo | Tipo::Tierra));
            self.mensaje = if vacia { "La hoja está vacía." } else { "La simulación está detenida." }.into();
            self.valores = vec![if vacia {
                "La hoja está vacía. Arrastra una pieza desde la biblioteca o tómale foto a tu circuito con µ.".into()
            } else {
                "La simulación está detenida. Dale a Simular arriba a la derecha.".into()
            }];
            return;
        }
        self.ac_pendiente = true;
        if self.necesita_frecuencia() {
            self.ac_pendiente = false;
            self.simular();
        }
        self.medir();
    }

    pub(super) fn necesita_frecuencia(&self) -> bool {
        !self.osc_tiempo && (self.osc_ventana || (self.ver_abajo && self.abajo == Abajo::Osciloscopio))
    }

    pub(super) fn simular(&mut self) {
        if self.nodo.is_empty() || self.nodo == "0" {
            self.mensaje = "Pon la sonda: clic derecho en una patita del circuito".into();
            self.puntos.clear();
            self.corte = None;
            return;
        }
        match spice::simular(&self.netlist, &self.nodo) {
            Ok(puntos) => {
                self.corte = spice::corte(&puntos);
                let medido = self
                    .corte
                    .map_or("sin caída de −3 dB entre 1 Hz y 1 MHz".to_string(), hz);
                let calculado = spice::corte_rc(&self.netlist).map_or("—".to_string(), hz);
                self.mensaje = format!("Corte medido: {medido}    calculado con 1/2πRC: {calculado}");
                self.puntos = puntos;
            }
            Err(error) => {
                self.mensaje = error;
                self.puntos.clear();
                self.corte = None;
            }
        }
    }

    pub(super) fn preparar_transitorio(&mut self) {
        self.tran = None;
        let Some(duracion) = self.circuito.duracion_transitorio() else {
            return;
        };
        let mut vectores: Vec<String> = (0..self.circuito.cables.len())
            .map(|k| format!("i(vcable{k})"))
            .collect();
        let comps: Vec<String> = self
            .circuito
            .componentes
            .iter()
            .filter(|c| matches!(c.tipo, Tipo::Led | Tipo::Diodo | Tipo::Resistencia))
            .map(|c| c.nombre.clone())
            .collect();
        for nombre in &comps {
            vectores.push(if nombre.starts_with('D') { format!("i(vs_{})", nombre.to_lowercase()) } else { format!("@{}[i]", nombre.to_lowercase()) });
        }
        let sonda = self.circuito.sonda.map(|s| self.circuito.nodo_de_cables(s)).filter(|n| n != "0").map(|n| {
            vectores.push(format!("v({n})"));
            vectores.len() - 1
        });
        let mut netlist = self.circuito.netlist_de_cables();
        let iniciales: Vec<String> = self
            .circuito
            .componentes
            .iter()
            .filter(|c| c.tipo == Tipo::Capacitor)
            .flat_map(|c| {
                [0, 1].map(|pata| {
                    self.circuito
                        .nodo_de_cables(circuito::Extremo { id: c.id, pata })
                })
            })
            .filter(|n| n != "0")
            .filter_map(|n| {
                let v = self.estado_previo.iter().find(|(k, _)| *k == n)?.1;
                Some(format!("v({n})={v}"))
            })
            .collect();
        if !iniciales.is_empty() {
            netlist.push_str(&format!("\n.ic {}", iniciales.join(" ")));
        }
        if let Ok(serie) = spice::transitorio(&netlist, duracion, &vectores) {
            self.tran = Some(Tran {
                serie,
                ncables: self.circuito.cables.len(),
                comps,
                sonda,
                duracion,
                inicio: None,
            });
        }
    }

    pub(super) fn medir(&mut self) {
        self.preparar_transitorio();
        let op = match spice::operacion(&self.circuito.netlist_de_cables()) {
            Ok(op) => op,
            Err(e) => {
                self.cables.clear();
                self.corrientes.clear();
                self.quemados.clear();
                self.valores = vec![e];
                return;
            }
        };
        self.estado_previo = op.voltajes.clone();
        let mut cables = vec![0.0; self.circuito.cables.len()];
        for (n, i) in &op.corrientes {
            if let Some(x) = n
                .strip_prefix("VCABLE")
                .and_then(|k| k.parse::<usize>().ok())
                .and_then(|k| cables.get_mut(k))
            {
                *x = *i;
            }
        }
        self.cables = cables;
        let propias: Vec<(String, f64)> = op
            .corrientes
            .iter()
            .filter(|(n, _)| !n.starts_with("VCABLE") && !n.starts_with("VTIERRA"))
            .cloned()
            .collect();
        self.corrientes = propias.iter().cloned().collect();
        let corriente_de = |nombre: &str| {
            propias.iter().find(|(n, _)| n.eq_ignore_ascii_case(nombre)).map(|(_, i)| *i)
        };
        let voltaje_en = |e: circuito::Extremo| {
            let n = self.circuito.nodo_de_cables(e);
            op.voltajes.iter().find(|(x, _)| *x == n).map_or(0.0, |(_, v)| *v)
        };
        self.lecturas.clear();
        let mut fundir = Vec::new();
        let mut focos_quemados = Vec::new();
        let mut al_reves = Vec::new();
        for (k, c) in self.circuito.componentes.iter().enumerate() {
            let alias = Circuito::nombre_spice(c);
            let i = corriente_de(&alias);
            if let Some(i) = i
                && alias != c.nombre
            {
                self.corrientes.insert(c.nombre.clone(), i);
            }
            let numeros: Vec<f64> = c.valor.split_whitespace().filter_map(spice::valor).collect();
            match c.tipo {
                Tipo::Amperimetro => {
                    self.lecturas.insert(c.nombre.clone(), format!("{}A", ia::formato(i.unwrap_or(0.0).abs())));
                }
                Tipo::Voltimetro => {
                    let v = voltaje_en(circuito::Extremo { id: c.id, pata: 0 }) - voltaje_en(circuito::Extremo { id: c.id, pata: 1 });
                    self.lecturas.insert(c.nombre.clone(), format!("{}V", ia::formato(v)));
                }
                Tipo::Fusible
                    if !c.valor.contains("fundido")
                        && i.unwrap_or(0.0).abs() > numeros.first().copied().unwrap_or(1.0) =>
                {
                    fundir.push(k);
                }
                Tipo::Electrolitico
                    if voltaje_en(circuito::Extremo { id: c.id, pata: 0 }) - voltaje_en(circuito::Extremo { id: c.id, pata: 1 }) < -1.0 =>
                {
                    focos_quemados.push(c.nombre.clone());
                    al_reves.push((c.nombre.clone(), "está al revés y se infla"));
                }
                Tipo::Foco => {
                    let (v, w) = (numeros.first().copied().unwrap_or(12.0), numeros.get(1).copied().unwrap_or(5.0).max(1e-3));
                    let p = i.unwrap_or(0.0).powi(2) * v * v / w;
                    self.lecturas.insert(c.nombre.clone(), format!("{}W", ia::formato(p)));
                    if p > 2.0 * w {
                        focos_quemados.push(c.nombre.clone());
                    }
                }
                _ => {}
            }
        }
        if !fundir.is_empty() {
            for k in fundir {
                let c = &mut self.circuito.componentes[k];
                c.valor = format!("{} fundido", c.valor.trim());
            }
            self.netlist = self.circuito.netlist().texto;
            self.medir();
            return;
        }
        let mut voltajes: Vec<(String, f64)> = Vec::new();
        for (e, nombre) in self.circuito.netlist().nodos {
            if nombre == "0" || voltajes.iter().any(|(n, _)| *n == nombre) {
                continue;
            }
            let cable = self.circuito.nodo_de_cables(e);
            let v = op
                .voltajes
                .iter()
                .find(|(n, _)| *n == cable)
                .map_or(0.0, |(_, v)| *v);
            voltajes.push((nombre, v));
        }
        voltajes.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then(a.0.cmp(&b.0)));
        let revisiones = spice::revisar(&self.netlist).unwrap_or_else(|_| {
            spice::revisar_con(&self.netlist, &spice::Operacion { voltajes: Vec::new(), corrientes: propias.clone() })
        });
        self.quemados = revisiones
            .iter()
            .filter(|r| r.se_quema)
            .map(|r| r.componente.clone())
            .chain(focos_quemados)
            .collect();
        let mut avisos = self.circuito.instrumentos_mal_puestos();
        avisos.extend(al_reves);
        for (nombre, problema) in &avisos {
            if let Some(l) = self.lecturas.get_mut(nombre) {
                l.push_str(&format!("  ¡{problema}!"));
            }
        }
        self.valores = voltajes
            .iter()
            .map(|(n, v)| format!("V({n}) = {}V", ia::formato(*v)))
            .chain(
                propias
                    .iter()
                    .map(|(n, i)| format!("I({n}) = {}A", ia::formato(i.abs()))),
            )
            .chain(revisiones.iter().map(|r| {
                format!(
                    "{} {}: {} (límite {})",
                    if r.se_quema { "🔥" } else { "✅" },
                    r.componente,
                    r.medida,
                    r.limite
                )
            }))
            .chain(avisos.iter().map(|(n, problema)| format!("⚠ {n} {problema}")))
            .collect();
    }
}
