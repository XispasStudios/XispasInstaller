//! Catálogo de aplicaciones de Xispa Creative Suite y cómo se instalan y abren.
//!
//! Cada aplicación es un programa independiente llamado `xispa-<id>`. El
//! launcher la considera:
//! - **instalada** si existe `~/.local/bin/xispa-<id>`;
//! - **incluida** si su ejecutable está junto al del launcher (paquete de la suite).
//!
//! Instalar = ejecutar el programa incluido con `--install`; desinstalar =
//! ejecutar el instalado con `--uninstall`. Así cada app gestiona su propio
//! icono y acceso en el menú.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Image,
    Design,
    VideoAudio,
    Documents,
    Cad3d,
}

impl Category {
    pub const ALL: [Category; 5] = [Category::Image, Category::Design, Category::VideoAudio, Category::Documents, Category::Cad3d];

    pub fn label(self) -> &'static str {
        match self {
            Category::Image => "Imagen",
            Category::Design => "Diseño",
            Category::VideoAudio => "Vídeo y audio",
            Category::Documents => "Documentos",
            Category::Cad3d => "3D y CAD",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Ya se puede instalar y usar.
    Available,
    /// Todavía se está construyendo.
    InDevelopment,
}

#[derive(Clone, Copy, Debug)]
pub struct AppInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub summary: &'static str,
    pub stage: Stage,
    /// Tono del icono (0..360).
    pub hue: f32,
}

impl AppInfo {
    pub fn binary(&self) -> String {
        format!("xispa-{}", self.id)
    }
    /// Dos letras para el icono.
    pub fn initials(&self) -> String {
        let mut it = self.name.split_whitespace();
        let first = it.next().unwrap_or("");
        let mut s: String = first.chars().take(1).collect();
        match it.next() {
            Some(second) => s.extend(second.chars().take(1)),
            None => s.extend(first.chars().nth(1).map(|c| c.to_ascii_lowercase())),
        }
        s
    }
}

pub const APPS: [AppInfo; 15] = [
    AppInfo { id: "photocraft", name: "Photocraft", category: Category::Image, summary: "Edición de fotos con capas, selecciones, pinceles, texto y ajustes.", stage: Stage::Available, hue: 220.0 },
    AppInfo { id: "illustrate", name: "Illustrate", category: Category::Design, summary: "Dibujo vectorial: formas, pluma, texto y exportación a SVG y PNG.", stage: Stage::Available, hue: 18.0 },
    AppInfo { id: "premiere-plus", name: "Premiere Plus", category: Category::VideoAudio, summary: "Edición de vídeo con línea de tiempo.", stage: Stage::InDevelopment, hue: 265.0 },
    AppInfo { id: "lightstudio", name: "Lightstudio", category: Category::Image, summary: "Revelado y organización de fotografías.", stage: Stage::InDevelopment, hue: 200.0 },
    AppInfo { id: "document-pro", name: "Document Pro", category: Category::Documents, summary: "Ver, anotar y editar documentos PDF.", stage: Stage::InDevelopment, hue: 0.0 },
    AppInfo { id: "beyond-effects", name: "Beyond Effects", category: Category::VideoAudio, summary: "Efectos visuales y animación.", stage: Stage::InDevelopment, hue: 285.0 },
    AppInfo { id: "inlayout", name: "InLayout", category: Category::Design, summary: "Maquetación de revistas, libros y carteles.", stage: Stage::InDevelopment, hue: 330.0 },
    AppInfo { id: "figstudio", name: "Figstudio", category: Category::Design, summary: "Diseño de interfaces y prototipos.", stage: Stage::InDevelopment, hue: 160.0 },
    AppInfo { id: "writer", name: "Writer", category: Category::Documents, summary: "Procesador de textos.", stage: Stage::InDevelopment, hue: 210.0 },
    AppInfo { id: "audiowave", name: "Audiowave", category: Category::VideoAudio, summary: "Grabación y edición de audio.", stage: Stage::InDevelopment, hue: 175.0 },
    AppInfo { id: "present", name: "Present", category: Category::Documents, summary: "Presentaciones con diapositivas.", stage: Stage::InDevelopment, hue: 20.0 },
    AppInfo { id: "autodraft", name: "Autodraft", category: Category::Cad3d, summary: "Dibujo técnico y planos en 2D.", stage: Stage::InDevelopment, hue: 0.0 },
    AppInfo { id: "sheets", name: "Sheets", category: Category::Documents, summary: "Hojas de cálculo.", stage: Stage::InDevelopment, hue: 135.0 },
    AppInfo { id: "create", name: "Create", category: Category::Cad3d, summary: "Modelado y escultura 3D.", stage: Stage::InDevelopment, hue: 45.0 },
    AppInfo { id: "solid", name: "Solid", category: Category::Cad3d, summary: "Modelado 3D paramétrico para piezas.", stage: Stage::InDevelopment, hue: 240.0 },
];

/// Dónde buscar las aplicaciones.
#[derive(Clone, Debug)]
pub struct Env {
    /// Carpeta personal (para `~/.local/bin`).
    pub home: Option<PathBuf>,
    /// Carpeta del paquete de la suite (junto al launcher).
    pub bundle_dir: Option<PathBuf>,
}

impl Env {
    pub fn detect() -> Env {
        let home = std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute());
        let bundle_dir = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok()).and_then(|e| e.parent().map(Path::to_path_buf));
        Env { home, bundle_dir }
    }

    fn bin_dir(&self) -> Option<PathBuf> {
        self.home.as_ref().map(|h| h.join(".local/bin"))
    }

    pub fn installed(&self, app: &AppInfo) -> Option<PathBuf> {
        self.bin_dir().map(|d| d.join(app.binary())).filter(|p| is_executable(p))
    }

    pub fn bundled(&self, app: &AppInfo) -> Option<PathBuf> {
        let p = self.bundle_dir.as_ref()?.join(app.binary());
        // Si el launcher está instalado en ~/.local/bin, «incluido» e «instalado» coinciden.
        (is_executable(&p) && Some(&p) != self.installed(app).as_ref()).then_some(p)
    }

    pub fn status(&self, app: &AppInfo) -> AppStatus {
        if app.stage == Stage::InDevelopment {
            AppStatus::InDevelopment
        } else if self.installed(app).is_some() {
            AppStatus::Installed { can_reinstall: self.bundled(app).is_some() }
        } else if self.bundled(app).is_some() {
            AppStatus::ReadyToInstall
        } else {
            AppStatus::NotIncluded
        }
    }

    fn run(&self, exe: &Path, arg: &str) -> Result<String, String> {
        let mut cmd = Command::new(exe);
        cmd.arg(arg).stdin(Stdio::null());
        if let Some(h) = &self.home {
            cmd.env("HOME", h);
        }
        let out = cmd.output().map_err(|e| format!("No se pudo ejecutar {}: {e}", exe.display()))?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.status.success() {
            Ok(text)
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() { format!("{} terminó con error", exe.display()) } else { err })
        }
    }

    pub fn install(&self, app: &AppInfo) -> Result<String, String> {
        let exe = self.bundled(app).ok_or_else(|| format!("{} no está incluido en este paquete.", app.name))?;
        self.run(&exe, "--install")
    }

    pub fn uninstall(&self, app: &AppInfo) -> Result<String, String> {
        let exe = self.installed(app).ok_or_else(|| format!("{} no está instalado.", app.name))?;
        self.run(&exe, "--uninstall")
    }

    /// Abre la aplicación sin esperar a que termine.
    pub fn launch(&self, app: &AppInfo) -> Result<(), String> {
        let exe = self.installed(app).or_else(|| self.bundled(app)).ok_or_else(|| format!("{} no está instalado.", app.name))?;
        let mut child = Command::new(&exe)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("No se pudo abrir {}: {e}", app.name))?;
        // Recoge el proceso cuando termine para no dejar procesos zombis.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppStatus {
    InDevelopment,
    NotIncluded,
    ReadyToInstall,
    Installed { can_reinstall: bool },
}

fn is_executable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        p.is_file()
    }
}

/// Filtra el catálogo por texto (nombre o descripción) y categoría.
pub fn filter<'a>(query: &str, cat: Option<Category>) -> Vec<&'a AppInfo> {
    let q = query.trim().to_lowercase();
    APPS.iter()
        .filter(|a| cat.is_none_or(|c| a.category == c))
        .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q) || a.summary.to_lowercase().contains(&q))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xispa-launcher-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Programa falso que imita `--install` y `--uninstall` de una app real.
    fn fake_app(dir: &Path, id: &str) -> PathBuf {
        let p = dir.join(format!("xispa-{id}"));
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in\n  --install) mkdir -p \"$HOME/.local/bin\" && cp \"$0\" \"$HOME/.local/bin/xispa-{id}\" && echo instalado ;;\n  --uninstall) rm -f \"$HOME/.local/bin/xispa-{id}\" && echo desinstalado ;;\n  *) sleep 0 ;;\nesac\n"
        );
        std::fs::write(&p, script).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn catalog_has_fifteen_unique_apps() {
        assert_eq!(APPS.len(), 15);
        let mut ids: Vec<_> = APPS.iter().map(|a| a.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 15);
        assert_eq!(APPS[0].initials(), "Ph");
        assert_eq!(APPS[2].initials(), "PP");
    }

    #[test]
    fn search_and_category_filter() {
        assert_eq!(filter("", None).len(), 15);
        assert_eq!(filter("FOTO", None).iter().map(|a| a.id).collect::<Vec<_>>(), ["photocraft", "lightstudio"]);
        assert!(filter("", Some(Category::Cad3d)).iter().all(|a| a.category == Category::Cad3d));
        assert!(filter("zzz", None).is_empty());
    }

    #[test]
    fn install_launch_uninstall_cycle() {
        let home = temp_dir("home");
        let bundle = temp_dir("bundle");
        fake_app(&bundle, "photocraft");
        let env = Env { home: Some(home.clone()), bundle_dir: Some(bundle.clone()) };
        let app = &APPS[0];

        assert_eq!(env.status(app), AppStatus::ReadyToInstall);
        assert_eq!(env.status(&APPS[1]), AppStatus::NotIncluded, "Illustrate está disponible pero no en este paquete de prueba");
        assert_eq!(env.status(&APPS[2]), AppStatus::InDevelopment);
        assert_eq!(env.install(app).unwrap(), "instalado");
        assert_eq!(env.status(app), AppStatus::Installed { can_reinstall: true });
        env.launch(app).unwrap();
        assert_eq!(env.uninstall(app).unwrap(), "desinstalado");
        assert_eq!(env.status(app), AppStatus::ReadyToInstall);

        let empty = Env { home: Some(home.clone()), bundle_dir: Some(temp_dir("vacio")) };
        assert_eq!(empty.status(app), AppStatus::NotIncluded);
        assert!(empty.install(app).is_err());
        assert!(empty.launch(app).is_err());
        let _ = std::fs::remove_dir_all(home);
        let _ = std::fs::remove_dir_all(bundle);
    }
}
