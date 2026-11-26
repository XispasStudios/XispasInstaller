//! Kcodosz Hub: el perfil de Roblox SecretKcodosz, la comunidad Kcodosz y sus juegos.

mod app;
mod data;
mod logo;
#[cfg(test)]
mod mock;
mod roblox;
#[path = "../../assets/theme.rs"]
mod theme;

use std::path::PathBuf;

const DESKTOP: &str = include_str!("../kcodosz-hub.desktop");

fn data_home() -> Option<PathBuf> {
    // Según la especificación XDG, un valor vacío o relativo se ignora.
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home().map(|h| h.join(".local/share")))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

fn bin_dir() -> Option<PathBuf> {
    home().map(|h| h.join(".local/bin"))
}

/// Instala el programa para el usuario actual: ejecutable, icono y acceso en el menú.
fn install() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let bin = bin_dir().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = bin.join("kcodosz-hub");
    std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    if exe.canonicalize().ok() != target.canonicalize().ok() {
        let tmp = bin.join(".kcodosz-hub.tmp");
        std::fs::copy(&exe, &tmp).map_err(|e| format!("No se pudo copiar el programa: {e}"))?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    }
    for size in [32u32, 64, 128, 256, 512] {
        let dir = data.join(format!("icons/hicolor/{size}x{size}/apps"));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        logo::render(size)
            .save(dir.join("kcodosz-hub.png"))
            .map_err(|e| format!("No se pudo guardar el icono: {e}"))?;
    }
    let apps = data.join("applications");
    std::fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
    let desktop = DESKTOP.replace(
        "Exec=kcodosz-hub",
        &format!("Exec=\"{}\"", target.display()),
    );
    std::fs::write(apps.join("kcodosz-hub.desktop"), desktop).map_err(|e| e.to_string())?;
    println!("Instalado en {}", target.display());
    println!("Abre «Kcodosz Hub» desde el menú de aplicaciones.");
    Ok(())
}

fn uninstall() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let mut files = vec![data.join("applications/kcodosz-hub.desktop")];
    for size in [32u32, 64, 128, 256, 512] {
        files.push(data.join(format!("icons/hicolor/{size}x{size}/apps/kcodosz-hub.png")));
    }
    if let Some(bin) = bin_dir() {
        files.push(bin.join("kcodosz-hub"));
    }
    for f in files.iter().filter(|f| f.exists()) {
        std::fs::remove_file(f).map_err(|e| format!("No se pudo borrar {}: {e}", f.display()))?;
    }
    println!("Kcodosz Hub desinstalado. Tus datos guardados no se han tocado.");
    Ok(())
}

fn main() -> eframe::Result<()> {
    if let Some(arg) = std::env::args().nth(1) {
        let result = match arg.as_str() {
            "--version" | "-V" => {
                println!("kcodosz-hub {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!("Uso: kcodosz-hub");
                println!(
                    "     kcodosz-hub --install     instala el programa y su icono en el menú"
                );
                println!("     kcodosz-hub --uninstall   lo quita del sistema");
                return Ok(());
            }
            "--install" => install(),
            "--uninstall" => uninstall(),
            _ => {
                println!("Opción desconocida: {arg}. Usa --help.");
                return Ok(());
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
            .with_title("Kcodosz Hub")
            .with_app_id("kcodosz-hub")
            .with_icon(eframe::egui::IconData {
                width: icon.width(),
                height: icon.height(),
                rgba: icon.into_raw(),
            })
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Kcodosz Hub",
        options,
        Box::new(|cc| Ok(Box::new(app::HubApp::new(&cc.egui_ctx)))),
    )
}
