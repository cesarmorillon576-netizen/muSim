use super::*;

impl App {
    pub(super) fn pedir_pagina(&mut self, ctx: &egui::Context, accion: Accion) {
        if self.accion_pendiente.is_none() && self.pagina.is_none() {
            self.accion_pendiente = Some(accion);
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
    }

    pub(super) fn hacer(&mut self, accion: Accion) {
        match accion {
            Accion::Snapshot => {
                let hora = reporte::marca_de_tiempo();
                let hora = hora.split('_').nth(1).map(|h| format!("{}:{}", &h[..2], &h[2..])).unwrap_or(hora);
                let piezas = self.circuito.componentes.iter().filter(|c| c.tipo != Tipo::Nodo).count();
                self.snapshots.push((format!("Snapshot {} de las {hora}, {piezas} piezas", self.snapshots.len() + 1), self.circuito.clone()));
            }
            Accion::Reiniciar => {
                self.circuito = Circuito::default();
                self.lienzo.reiniciar();
                self.chat.clear();
                self.simulando = false;
                self.sincronizar();
            }
            Accion::IrA(k) => self.cambiar_hoja(k),
            Accion::BorrarHoja => {
                let k = self.hoja_actual;
                self.hojas.remove(k);
                let nueva = k.min(self.hojas.len() - 1);
                let hoja = std::mem::take(&mut self.hojas[nueva]);
                self.poner_medidas(hoja.medidas.unwrap_or_default());
                self.circuito = hoja.circuito;
                self.historial = hoja.historial;
                self.futuro = hoja.futuro;
                self.hoja_actual = nueva;
                self.hojas_marcadas.clear();
                self.cargar_dominio(hoja.dominio, hoja.frecuencia);
                self.lienzo.reiniciar_sin_animar();
                self.poner_vista(hoja.vista);
                self.restaurando = true;
                self.sincronizar();
                self.restaurando = false;
                self.analizar();
            }
        }
    }

    pub(super) fn borrar_hoja(&mut self, ctx: &egui::Context, k: usize) {
        if self.hojas.len() == 1 {
            self.pedir_pagina(ctx, Accion::Reiniciar);
        } else if k == self.hoja_actual {
            self.pedir_pagina(ctx, Accion::BorrarHoja);
        } else {
            self.hojas.remove(k);
            self.hojas_marcadas.clear();
            self.fotos.clear();
            if k < self.hoja_actual {
                self.hoja_actual -= 1;
            }
        }
    }

    pub(super) fn cambiar_hoja(&mut self, k: usize) {
        if k == self.hoja_actual {
            return;
        }
        let medidas = self.guardar_medidas();
        let actual = Hoja {
            medidas: Some(medidas),
            circuito: std::mem::take(&mut self.circuito),
            historial: std::mem::take(&mut self.historial),
            futuro: std::mem::take(&mut self.futuro),
            dominio: self.lienzo.dominio,
            frecuencia: self.lienzo.frecuencia,
            vista: self.vista(),
        };
        self.hojas[self.hoja_actual] = actual;
        while self.hojas.len() <= k {
            self.hojas.push(Hoja::default());
        }
        let nueva = std::mem::take(&mut self.hojas[k]);
        self.poner_medidas(nueva.medidas.unwrap_or_default());
        self.circuito = nueva.circuito;
        self.historial = nueva.historial;
        self.futuro = nueva.futuro;
        self.hoja_actual = k;
        self.cargar_dominio(nueva.dominio, nueva.frecuencia);
        self.lienzo.reiniciar_sin_animar();
        self.poner_vista(nueva.vista);
        self.restaurando = true;
        self.sincronizar();
        self.restaurando = false;
        self.analizar();
    }

    fn guardar_medidas(&mut self) -> Medidas {
        Medidas {
            tran: self.tran.take(),
            cables: std::mem::take(&mut self.cables),
            corrientes: std::mem::take(&mut self.corrientes),
            lecturas: std::mem::take(&mut self.lecturas),
            quemados: std::mem::take(&mut self.quemados),
            valores: std::mem::take(&mut self.valores),
            puntos: std::mem::take(&mut self.puntos),
            corte: self.corte.take(),
            clave: if self.calculando.is_some() { String::new() } else { std::mem::take(&mut self.clave_analisis) },
            estado_previo: std::mem::take(&mut self.estado_previo),
            mensaje: std::mem::take(&mut self.mensaje),
            historia: std::mem::take(&mut self.historia),
            t_osc: std::mem::take(&mut self.t_osc),
            t_local: self.t_local.take(),
            nodo_osc: std::mem::take(&mut self.nodo_osc),
            salida: self.reloj,
        }
    }

    fn poner_medidas(&mut self, mut m: Medidas) {
        if let Some(i) = m.tran.as_mut().and_then(|t| t.inicio.as_mut()) {
            *i += self.reloj - m.salida;
        }
        self.calculando = None;
        self.tran = m.tran;
        self.cables = m.cables;
        self.corrientes = m.corrientes;
        self.lecturas = m.lecturas;
        self.quemados = m.quemados;
        self.valores = m.valores;
        self.puntos = m.puntos;
        self.corte = m.corte;
        self.clave_analisis = m.clave;
        self.estado_previo = m.estado_previo;
        self.mensaje = m.mensaje;
        self.historia = m.historia;
        self.t_osc = m.t_osc;
        self.t_local = m.t_local;
        self.nodo_osc = m.nodo_osc;
    }

    fn vista(&self) -> Vista {
        Vista { simulando: self.simulando, ver_abajo: self.ver_abajo, abajo: self.abajo, osc_tiempo: self.osc_tiempo, osc_ventana: self.osc_ventana }
    }

    fn poner_vista(&mut self, v: Vista) {
        self.ver_abajo = v.ver_abajo;
        self.abajo = v.abajo;
        self.osc_tiempo = v.osc_tiempo;
        self.osc_ventana = v.osc_ventana;
        self.simulando = v.simulando;
    }

    pub(super) fn restaurar(&mut self, c: Circuito, texto: &'static str, adelante: bool) {
        let antes = std::mem::replace(&mut self.circuito, c);
        self.lienzo.anunciar(&antes, &self.circuito, texto, adelante, self.reloj as f32);
        self.lienzo.seleccion = None;
        self.lienzo.grupo.clear();
        self.restaurando = true;
        self.sincronizar();
        self.restaurando = false;
    }

    pub(super) fn deshacer(&mut self) {
        if let Some(c) = self.historial.pop() {
            self.futuro.push(self.circuito.clone());
            self.restaurar(c, "Deshacer", false);
        }
    }

    pub(super) fn rehacer(&mut self) {
        if let Some(c) = self.futuro.pop() {
            self.historial.push(self.circuito.clone());
            self.restaurar(c, "Rehacer", true);
        }
    }
}
