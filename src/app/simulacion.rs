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
        let con_ac = self.necesita_frecuencia();
        self.ac_pendiente = !con_ac;
        let (circuito, netlist, nodo, previo, clave) =
            (self.circuito.clone(), self.netlist.clone(), self.nodo.clone(), self.estado_previo.clone(), self.clave_analisis.clone());
        let trabajo = move || calcular(circuito, netlist, nodo, previo, con_ac, clave);
        if cfg!(test) {
            let c = trabajo();
            self.aplicar_calculo(c);
        } else {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(trabajo());
            });
            self.calculando = Some(rx);
        }
    }

    pub(super) fn aplicar_calculo(&mut self, c: Calculo) {
        if c.clave != self.clave_analisis {
            return;
        }
        if let Some(ac) = c.ac {
            self.aplicar_ac(ac);
        }
        self.aplicar_medicion(c.tran, c.op, c.revisiones);
    }

    pub(super) fn avanzar_osc(&mut self, ahora: f64) {
        if !self.simulando || self.nodo != self.nodo_osc {
            self.historia.clear();
            self.t_local = None;
            self.nodo_osc = self.nodo.clone();
            if !self.simulando {
                self.t_osc = 0.0;
            }
        }
        let periodo = self.periodo_senoidal();
        let Some(tr) = &self.tran else { return };
        let (Some(k), Some(inicio)) = (tr.sonda, tr.inicio) else { return };
        let actual = ((ahora - inicio) / REPRODUCCION * tr.duracion).max(0.0);
        let previo = self.t_local.unwrap_or(0.0).min(actual);
        let valor = |t: f64| tr.serie.en(k, tr.plegar(t, periodo));
        if self.t_local.is_none() {
            self.historia.push([self.t_osc * 1e3, valor(0.0)]);
        }
        let n = (((actual - previo) / (tr.duracion / 500.0)).ceil() as usize).clamp(1, 400);
        for j in 1..=n {
            let t = previo + (actual - previo) * j as f64 / n as f64;
            self.historia.push([(self.t_osc + t - previo) * 1e3, valor(t)]);
        }
        self.t_osc += actual - previo;
        self.t_local = Some(actual);
        let corte = (self.t_osc - 3.0 * tr.duracion) * 1e3;
        if self.historia.first().is_some_and(|p| p[0] < corte) {
            self.historia.retain(|p| p[0] >= corte);
        }
    }

    pub(super) fn necesita_frecuencia(&self) -> bool {
        !self.osc_tiempo && (self.osc_ventana || (self.ver_abajo && self.abajo == Abajo::Osciloscopio))
    }

    pub(super) fn simular(&mut self) {
        let ac = ac_de(&self.netlist, &self.nodo);
        self.aplicar_ac(ac);
    }

    fn aplicar_ac(&mut self, ac: Option<Result<Vec<[f64; 2]>, String>>) {
        let Some(ac) = ac else {
            self.mensaje = "Pon la sonda: clic derecho en una patita del circuito".into();
            self.puntos.clear();
            self.corte = None;
            return;
        };
        match ac {
            Ok(puntos) => {
                self.corte = spice::corte(&puntos);
                let calculado = spice::corte_rc(&self.netlist);
                self.mensaje = match (self.corte, calculado) {
                    (Some(f), Some(c)) => format!("Corta en {} y con 1/2πRC da {}", hz(f), hz(c)),
                    (Some(f), None) => format!("Corta en {}", hz(f)),
                    (None, _) => "No baja 3 dB entre 1 Hz y 1 MHz".into(),
                };
                self.puntos = puntos;
            }
            Err(error) => {
                self.mensaje = error;
                self.puntos.clear();
                self.corte = None;
            }
        }
    }


    fn aplicar_medicion(&mut self, tran: Option<Tran>, op: Result<spice::Operacion, String>, revisiones: Result<Vec<spice::Revision>, String>) {
        self.tran = tran;
        self.t_local = None;
        self.vista_osc = self.vista_osc.wrapping_add(1);
        let op = match op {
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
            self.clave_analisis.clear();
            self.analizar();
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
        let revisiones = revisiones.unwrap_or_else(|_| {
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

pub(super) struct Calculo {
    clave: String,
    tran: Option<Tran>,
    op: Result<spice::Operacion, String>,
    revisiones: Result<Vec<spice::Revision>, String>,
    ac: Option<Option<Result<Vec<[f64; 2]>, String>>>,
}

fn ac_de(netlist: &str, nodo: &str) -> Option<Result<Vec<[f64; 2]>, String>> {
    (!nodo.is_empty() && nodo != "0").then(|| spice::simular(netlist, nodo))
}

fn calcular(circuito: Circuito, netlist: String, nodo: String, previo: Vec<(String, f64)>, con_ac: bool, clave: String) -> Calculo {
    Calculo {
        tran: transitorio_de(&circuito, &previo),
        op: spice::operacion(&circuito.netlist_de_cables()),
        revisiones: spice::revisar(&netlist),
        ac: con_ac.then(|| ac_de(&netlist, &nodo)),
        clave,
    }
}

fn transitorio_de(circuito: &Circuito, previo: &[(String, f64)]) -> Option<Tran> {
    let duracion = circuito.duracion_transitorio()?;
    let mut vectores: Vec<String> = (0..circuito.cables.len())
        .map(|k| format!("i(vcable{k})"))
        .collect();
    let comps: Vec<String> = circuito
        .componentes
        .iter()
        .filter(|c| matches!(c.tipo, Tipo::Led | Tipo::Diodo | Tipo::Resistencia))
        .map(|c| c.nombre.clone())
        .collect();
    for nombre in &comps {
        vectores.push(if nombre.starts_with('D') { format!("i(vs_{})", nombre.to_lowercase()) } else { format!("@{}[i]", nombre.to_lowercase()) });
    }
    let sonda = circuito.sonda.map(|s| circuito.nodo_de_cables(s)).filter(|n| n != "0").map(|n| {
        vectores.push(format!("v({n})"));
        vectores.len() - 1
    });
    let mut netlist = circuito.netlist_de_cables();
    let iniciales: Vec<String> = circuito
        .componentes
        .iter()
        .filter(|c| c.tipo == Tipo::Capacitor)
        .flat_map(|c| {
            [0, 1].map(|pata| {
                circuito
                    .nodo_de_cables(circuito::Extremo { id: c.id, pata })
        })
    })
        .filter(|n| n != "0")
        .filter_map(|n| {
            let v = previo.iter().find(|(k, _)| *k == n)?.1;
            Some(format!("v({n})={v}"))
    })
        .collect();
    if !iniciales.is_empty() {
        netlist.push_str(&format!("\n.ic {}", iniciales.join(" ")));
    }
    let mut serie = spice::transitorio(&netlist, duracion, &vectores).ok()?;
    let mut duracion = duracion;
    let calma = estabiliza(&serie);
    if calma > 0.0 && calma < 0.35 * duracion
        && let Ok(otra) = spice::transitorio(&netlist, calma * 1.6, &vectores)
    {
        serie = otra;
        duracion = calma * 1.6;
    }
    Some(Tran {
        serie,
        ncables: circuito.cables.len(),
        comps,
        sonda,
        duracion,
        inicio: None,
    })
}

pub(super) fn estabiliza(serie: &spice::Serie) -> f64 {
    let mut calma: f64 = 0.0;
    for v in &serie.valores {
        let Some(&fin) = v.last() else { continue };
        let (min, max) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
        let rango = max - min;
        if rango < 1e-12 {
            continue;
        }
        if let Some(k) = v.iter().rposition(|x| (x - fin).abs() > 0.02 * rango) {
            calma = calma.max(serie.tiempo.get(k).copied().unwrap_or(0.0));
        }
    }
    calma
}
