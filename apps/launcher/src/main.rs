//! Launcher de Xispa Creative Suite: instala, abre y desinstala las aplicaciones.

mod app;
mod art;
mod catalog;
#[path = "../../assets/theme.rs"]
mod theme;

use std::path::PathBuf;

const DESKTOP: &str = "[Desktop Entry]
Type=Application
Name=Xispa Creative Suite
GenericName=Launcher de aplicaciones creativas
Comment=Instala y abre las aplicaciones de Xispa Creative Suite
Exec=xispa-launcher
Icon=xispa-launcher
Terminal=false
Categories=Graphics;
StartupWMClass=xispa-launcher
";

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute())
}

fn data_home() -> Option<PathBuf> {
    // Según la especificación XDG, un valor vacío o relativo se ignora.
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home().map(|h| h.join(".local/share")))
}

/// Instala el launcher para el usuario actual (programa, icono y menú).
fn install() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let bin = home().ok_or("No se encuentra la carpeta personal (HOME).")?.join(".local/bin");
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = bin.join("xispa-launcher");
    std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    if exe.canonicalize().ok() != target.canonicalize().ok() {
        let tmp = bin.join(".xispa-launcher.tmp");
        std::fs::copy(&exe, &tmp).map_err(|e| format!("No se pudo copiar el programa: {e}"))?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    }
    for size in [32u32, 64, 128, 256, 512] {
        let dir = data.join(format!("icons/hicolor/{size}x{size}/apps"));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        art::render_logo(size).save(dir.join("xispa-launcher.png")).map_err(|e| format!("No se pudo guardar el icono: {e}"))?;
    }
    let apps = data.join("applications");
    std::fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
    let desktop = DESKTOP.replace("Exec=xispa-launcher", &format!("Exec=\"{}\"", target.display()));
    std::fs::write(apps.join("xispa-launcher.desktop"), desktop).map_err(|e| e.to_string())?;

    // Instala también las aplicaciones incluidas junto al launcher.
    let env = catalog::Env::detect();
    for a in catalog::APPS.iter() {
        if env.status(a) == catalog::AppStatus::ReadyToInstall {
            match env.install(a) {
                Ok(_) => println!("Instalada: Xispa {}", a.name),
                Err(e) => eprintln!("No se pudo instalar {}: {e}", a.name),
            }
        }
    }
    println!("Launcher instalado en {}", target.display());
    println!("Abre «Xispa Creative Suite» desde el menú de aplicaciones.");
    Ok(())
}

fn uninstall() -> Result<(), String> {
    let data = data_home().ok_or("No se encuentra la carpeta personal (HOME).")?;
    let mut files = vec![data.join("applications/xispa-launcher.desktop")];
    for size in [32u32, 64, 128, 256, 512] {
        files.push(data.join(format!("icons/hicolor/{size}x{size}/apps/xispa-launcher.png")));
    }
    if let Some(h) = home() {
        files.push(h.join(".local/bin/xispa-launcher"));
    }
    for f in files.iter().filter(|f| f.exists()) {
        std::fs::remove_file(f).map_err(|e| format!("No se pudo borrar {}: {e}", f.display()))?;
    }
    println!("Launcher desinstalado. Las aplicaciones instaladas siguen disponibles.");
    Ok(())
}

fn main() -> eframe::Result<()> {
    if let Some(arg) = std::env::args().nth(1) {
        let result = match arg.as_str() {
            "--version" | "-V" => {
                println!("xispa-launcher {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--install" => install(),
            "--uninstall" => uninstall(),
            _ => {
                println!("Uso: xispa-launcher [--install | --uninstall | --version]");
                return Ok(());
            }
        };
        if let Err(e) = result {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let icon = art::render_logo(128);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Xispa Creative Suite")
            .with_app_id("xispa-launcher")
            .with_icon(eframe::egui::IconData { width: icon.width(), height: icon.height(), rgba: icon.into_raw() })
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Xispa Creative Suite",
        options,
        Box::new(|cc| Ok(Box::new(app::LauncherApp::new(&cc.egui_ctx, catalog::Env::detect())))),
    )
}
