//! Xispa Illustrate: editor vectorial de Xispa Creative Suite.

mod app;
mod files;
mod fonts;
mod icons;
mod logo;
mod model;
mod render;
#[path = "../../assets/theme.rs"]
mod theme;

use std::path::PathBuf;

const DESKTOP: &str = include_str!("../xispa-illustrate.desktop");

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
    let target = bin.join("xispa-illustrate");
    std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    if exe.canonicalize().ok() != target.canonicalize().ok() {
        let tmp = bin.join(".xispa-illustrate.tmp");
        std::fs::copy(&exe, &tmp).map_err(|e| format!("No se pudo copiar el programa: {e}"))?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    }
    for size in [32u32, 64, 128, 256, 512] {
        let dir = data.join(format!("icons/hicolor/{size}x{size}/apps"));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        logo::render(size)
            .save(dir.join("xispa-illustrate.png"))
            .map_err(|e| format!("No se pudo guardar el icono: {e}"))?;
    }
    let apps = data.join("applications");
    std::fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
    let desktop = DESKTOP.replace("Exec=xispa-illustrate", &format!("Exec=\"{}\"", target.display()));
    std::fs::write(apps.join("xispa-illustrate.desktop"), desktop).map_err(|e| e.to_string())?;
    println!("Instalado en {}", target.display());
    println!("Abre «Xispa Illustrate» desde el menú de aplicaciones.");
    Ok(())
}

fn uninstall() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let mut files = vec![data.join("applications/xispa-illustrate.desktop")];
    for size in [32u32, 64, 128, 256, 512] {
        files.push(data.join(format!("icons/hicolor/{size}x{size}/apps/xispa-illustrate.png")));
    }
    if let Some(bin) = bin_dir() {
        files.push(bin.join("xispa-illustrate"));
    }
    for f in files.iter().filter(|f| f.exists()) {
        std::fs::remove_file(f).map_err(|e| format!("No se pudo borrar {}: {e}", f.display()))?;
    }
    println!("Xispa Illustrate desinstalado. Tus imágenes y proyectos no se han tocado.");
    Ok(())
}

/// `xispa-illustrate --exportar entrada.xvec salida.svg|png [escala]`
fn export_cli() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(2).collect();
    let (Some(input), Some(output)) = (args.first(), args.get(1)) else {
        return Err("Uso: xispa-illustrate --exportar entrada.xvec salida.svg|png [escala]".into());
    };
    let doc = files::load(std::path::Path::new(input))?;
    let fonts = fonts::Fonts::load();
    let out = std::path::Path::new(output);
    match out.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("svg") => files::export_svg(&doc, &fonts, out, !args.iter().any(|a| a == "--texto-editable"))?,
        Some("png") => {
            let scale = args.get(2).and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0).clamp(0.1, 8.0);
            files::export_png(&doc, &fonts, out, scale)?
        }
        _ => return Err("La salida debe terminar en .svg o .png".into()),
    }
    println!("Exportado: {}", out.display());
    Ok(())
}

fn main() -> eframe::Result<()> {
    let mut path: Option<PathBuf> = None;
    for arg in std::env::args().skip(1) {
        let result = match arg.as_str() {
            "--version" | "-V" => {
                println!("xispa-illustrate {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!("Uso: xispa-illustrate [ARCHIVO.xvec]");
                println!("     xispa-illustrate --exportar entrada.xvec salida.svg|png [escala] [--texto-editable]");
                println!("     xispa-illustrate --install     instala el programa y su icono en el menú");
                println!("     xispa-illustrate --uninstall   lo quita del sistema");
                return Ok(());
            }
            "--install" => install(),
            "--exportar" | "--export" => export_cli(),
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
            .with_title("Xispa Illustrate")
            .with_app_id("xispa-illustrate")
            .with_icon(eframe::egui::IconData { width: icon.width(), height: icon.height(), rgba: icon.into_raw() })
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Xispa Illustrate",
        options,
        Box::new(move |cc| Ok(Box::new(app::IllustrateApp::new(cc, path)))),
    )
}
