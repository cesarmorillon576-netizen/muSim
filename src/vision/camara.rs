use std::io::Read;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

const PUERTO: u16 = 8080;

type Cuadro = Result<(ColorImage, Vec<u8>), String>;

#[derive(Default)]
pub struct Camara {
    rx: Option<Receiver<Cuadro>>,
    parar: Arc<AtomicBool>,
    pub textura: Option<TextureHandle>,
    pub foto: Vec<u8>,
    pub error: Option<String>,
    pub linterna: bool,
}

fn conectar() -> Result<(), String> {
    let salida = Command::new("adb")
        .args([
            "forward",
            &format!("tcp:{PUERTO}"),
            &format!("tcp:{PUERTO}"),
        ])
        .output()
        .map_err(|_| "No encuentro adb. Instálalo con: sudo apt install adb".to_string())?;
    if salida.status.success() {
        Ok(())
    } else {
        Err("No veo el celular. Conéctalo por USB con la depuración USB activada.".into())
    }
}

fn pedir_cuadro(agente: &ureq::Agent) -> Cuadro {
    let respuesta = agente
        .get(&format!("http://127.0.0.1:{PUERTO}/shot.jpg"))
        .call()
        .map_err(|_| {
            "IP Webcam no responde. Abre la app en el celular y toca «Iniciar servidor»."
                .to_string()
        })?;
    let mut jpg = Vec::new();
    respuesta
        .into_reader()
        .take(20_000_000)
        .read_to_end(&mut jpg)
        .map_err(|e| e.to_string())?;
    let imagen = image::load_from_memory(&jpg).map_err(|e| e.to_string())?;
    let chica = imagen.thumbnail(720, 720).to_rgba8();
    let tam = [chica.width() as usize, chica.height() as usize];
    Ok((ColorImage::from_rgba_unmultiplied(tam, chica.as_raw()), jpg))
}

impl Camara {
    pub fn encender(&mut self, ctx: &egui::Context) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let parar = Arc::new(AtomicBool::new(false));
        self.parar = parar.clone();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let agente = ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(3))
                .build();
            let mut conectado = false;
            while !parar.load(Ordering::Relaxed) {
                if !conectado {
                    match conectar() {
                        Ok(()) => conectado = true,
                        Err(e) => {
                            let _ = tx.send(Err(e));
                            ctx.request_repaint();
                            std::thread::sleep(Duration::from_secs(1));
                            continue;
                        }
                    }
                }
                let cuadro = pedir_cuadro(&agente);
                if cuadro.is_err() {
                    conectado = false;
                }
                let espera = if cuadro.is_ok() { 120 } else { 1000 };
                if tx.send(cuadro).is_err() {
                    break;
                }
                ctx.request_repaint();
                std::thread::sleep(Duration::from_millis(espera));
            }
        });
    }

    pub fn apagar(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        self.rx = None;
        if self.linterna {
            self.alternar_linterna();
        }
    }

    pub fn alternar_linterna(&mut self) {
        self.linterna = !self.linterna;
        let ruta = if self.linterna { "enabletorch" } else { "disabletorch" };
        std::thread::spawn(move || {
            let _ = ureq::get(&format!("http://127.0.0.1:{PUERTO}/{ruta}"))
                .timeout(Duration::from_secs(3))
                .call();
        });
    }

    pub fn actualizar(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.rx else {
            return;
        };
        let mut ultimo = None;
        while let Ok(c) = rx.try_recv() {
            ultimo = Some(c);
        }
        match ultimo {
            Some(Ok((imagen, jpg))) => {
                self.error = None;
                self.foto = jpg;
                match &mut self.textura {
                    Some(t) => t.set(imagen, TextureOptions::LINEAR),
                    None => {
                        self.textura =
                            Some(ctx.load_texture("camara", imagen, TextureOptions::LINEAR))
                    }
                }
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
    }
}
