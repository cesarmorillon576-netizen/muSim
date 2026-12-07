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
                self.circuito = hoja.circuito;
                self.historial = hoja.historial;
                self.futuro = hoja.futuro;
                self.hoja_actual = nueva;
                self.hojas_marcadas.clear();
                self.cargar_dominio(hoja.dominio, hoja.frecuencia);
                self.lienzo.reiniciar_sin_animar();
                self.restaurando = true;
                self.sincronizar();
                self.restaurando = false;
                self.poner_vista(hoja.vista);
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
        let actual = Hoja {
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
        self.circuito = nueva.circuito;
        self.historial = nueva.historial;
        self.futuro = nueva.futuro;
        self.hoja_actual = k;
        self.cargar_dominio(nueva.dominio, nueva.frecuencia);
        self.lienzo.reiniciar_sin_animar();
        self.restaurando = true;
        self.sincronizar();
        self.restaurando = false;
        self.poner_vista(nueva.vista);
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
        self.analizar();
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
