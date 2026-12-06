mod app;
mod circuito;
mod estilo;
mod ia;
mod intro;
mod lienzo;
mod mcp;
mod reporte;
mod vision;

use eframe::egui;


fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--mcp") {
        mcp::servir();
        return Ok(());
    }
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0]),
        vsync: false,
        ..Default::default()
    };
    eframe::run_native(
        "µSim",
        opciones,
        Box::new(|cc| {
            estilo::aplicar(&cc.egui_ctx);
            Ok(Box::new(app::App::nueva()))
        }),
    )
}
