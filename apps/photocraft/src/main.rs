//! Xispa Photocraft: editor de imágenes de Xispa Creative Suite.

mod adjust;
mod app;
mod document;
mod icons;
mod logo;
mod paint;
mod project;
mod selection;
mod text;
#[path = "../../assets/theme.rs"]
mod theme;

use std::path::PathBuf;

const DESKTOP: &str = include_str!("../xispa-photocraft.desktop");

fn data_home() -> Option<PathBuf> {
    // Según la especificación XDG, un valor vacío o relativo se ignora.
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home().map(|h| h.join(".local/share")))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute())
}

fn bin_dir() -> Option<PathBuf> {
    home().map(|h| h.join(".local/bin"))
}

/// Instala el programa para el usuario actual: ejecutable, icono y acceso en el menú.
fn install() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let bin = bin_dir().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = bin.join("xispa-photocraft");
    std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    if exe.canonicalize().ok() != target.canonicalize().ok() {
        let tmp = bin.join(".xispa-photocraft.tmp");
        std::fs::copy(&exe, &tmp).map_err(|e| format!("No se pudo copiar el programa: {e}"))?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    }
    for size in [32u32, 64, 128, 256, 512] {
        let dir = data.join(format!("icons/hicolor/{size}x{size}/apps"));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        logo::render(size)
            .save(dir.join("xispa-photocraft.png"))
            .map_err(|e| format!("No se pudo guardar el icono: {e}"))?;
    }
    let apps = data.join("applications");
    std::fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
    let desktop = DESKTOP.replace("Exec=xispa-photocraft", &format!("Exec=\"{}\"", target.display()));
    std::fs::write(apps.join("xispa-photocraft.desktop"), desktop).map_err(|e| e.to_string())?;
    println!("Instalado en {}", target.display());
    println!("Abre «Xispa Photocraft» desde el menú de aplicaciones.");
    Ok(())
}

fn uninstall() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let mut files = vec![data.join("applications/xispa-photocraft.desktop")];
    for size in [32u32, 64, 128, 256, 512] {
        files.push(data.join(format!("icons/hicolor/{size}x{size}/apps/xispa-photocraft.png")));
    }
    if let Some(bin) = bin_dir() {
        files.push(bin.join("xispa-photocraft"));
    }
    for f in files.iter().filter(|f| f.exists()) {
        std::fs::remove_file(f).map_err(|e| format!("No se pudo borrar {}: {e}", f.display()))?;
    }
    println!("Xispa Photocraft desinstalado. Tus imágenes y proyectos no se han tocado.");
    Ok(())
}

fn main() -> eframe::Result<()> {
    let mut path: Option<PathBuf> = None;
    for arg in std::env::args().skip(1) {
        let result = match arg.as_str() {
            "--version" | "-V" => {
                println!("xispa-photocraft {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!("Uso: xispa-photocraft [ARCHIVO.png|.jpg|.xpc]");
                println!("     xispa-photocraft --install     instala el programa y su icono en el menú");
                println!("     xispa-photocraft --uninstall   lo quita del sistema");
                return Ok(());
            }
            "--install" => install(),
            "--uninstall" => uninstall(),
            _ => {
                path = Some(PathBuf::from(arg));
                continue;
            }
        };
        if let Err(e) = result {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let icon = logo::render(128);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Xispa Photocraft")
            .with_app_id("xispa-photocraft")
            .with_icon(eframe::egui::IconData { width: icon.width(), height: icon.height(), rgba: icon.into_raw() })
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
