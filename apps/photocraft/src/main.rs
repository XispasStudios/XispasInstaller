//! Xispa Photocraft: editor de imágenes de Xispa Creative Suite.

mod adjust;
mod app;
mod icons;
mod document;
mod paint;
mod project;
mod theme;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let mut path: Option<PathBuf> = None;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("xispa-photocraft {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!("Uso: xispa-photocraft [ARCHIVO.png|.jpg|.xpc]");
                return Ok(());
            }
            _ => path = Some(PathBuf::from(arg)),
        }
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Xispa Photocraft")
            .with_app_id("xispa-photocraft")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Xispa Photocraft",
        options,
        Box::new(move |cc| Ok(Box::new(app::PhotocraftApp::new(cc, path)))),
    )
}
