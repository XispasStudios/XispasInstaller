//! Datos de Kcodosz Hub: se descargan de Roblox y se guardan en disco para
//! poder verlos sin conexión.

use crate::roblox::{Client, Game, Group, Profile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Qué perfil y qué comunidad se muestran.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub username: String,
    pub group: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            username: "SecretKcodosz".into(),
            group: "Kcodosz".into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snapshot {
    /// Segundos desde 1970 en que se descargó.
    pub fetched_at: u64,
    pub profile: Profile,
    pub followers: Option<u64>,
    pub friends: Option<u64>,
    pub following: Option<u64>,
    pub group: Option<Group>,
    pub games: Vec<Game>,
    /// Imágenes descargadas: clave («avatar», «grupo», «juego-123») → archivo.
    pub images: BTreeMap<String, String>,
    /// Avisos de lo que no se pudo leer (el resto sí se muestra).
    pub warnings: Vec<String>,
}

impl Snapshot {
    pub fn total_visits(&self) -> u64 {
        self.games.iter().map(|g| g.visits).sum()
    }
    pub fn playing_now(&self) -> u64 {
        self.games.iter().map(|g| g.playing).sum()
    }
    pub fn total_favorites(&self) -> u64 {
        self.games.iter().map(|g| g.favorites).sum()
    }
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir)
        .join("kcodosz-hub")
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Descarga todo. `progress` recibe mensajes para mostrar mientras tanto.
pub fn fetch(
    client: &Client,
    settings: &Settings,
    dir: &Path,
    progress: &dyn Fn(&str),
) -> Result<Snapshot, String> {
    progress("Buscando tu perfil…");
    let profile = client.user_by_name(settings.username.trim())?;
    let mut snap = Snapshot {
        fetched_at: now(),
        ..Default::default()
    };
    progress("Contando seguidores y amigos…");
    (snap.followers, snap.friends, snap.following) = client.counts(profile.id);
    progress("Buscando la comunidad…");
    match client.find_group(profile.id, &settings.group) {
        Ok(Some(g)) => snap.group = Some(g),
        Ok(None) => snap.warnings.push(format!(
            "No se ha encontrado la comunidad «{}».",
            settings.group
        )),
        Err(e) => snap.warnings.push(e),
    }
    progress("Leyendo los juegos…");
    match client.games(profile.id, snap.group.as_ref()) {
        Ok(g) => snap.games = g,
        Err(e) => snap.warnings.push(e),
    }
    snap.profile = profile;

    progress("Descargando imágenes…");
    let img_dir = dir.join("imagenes");
    let _ = std::fs::create_dir_all(&img_dir);
    let mut want: Vec<(String, String)> = Vec::new();
    if let Some(u) = client.avatar_url(snap.profile.id) {
        want.push(("avatar".into(), u));
    }
    if let Some(u) = client.headshot_url(snap.profile.id) {
        want.push(("cabeza".into(), u));
    }
    if let Some(g) = &snap.group
        && let Some(u) = client.group_icon_url(g.id)
    {
        want.push(("grupo".into(), u));
    }
    let ids: Vec<u64> = snap.games.iter().map(|g| g.id).collect();
    for (id, u) in client.game_icon_urls(&ids) {
        want.push((format!("juego-{id}"), u));
    }
    for (key, url) in want {
        if let Some(bytes) = client.download(&url)
            && image::load_from_memory(&bytes).is_ok()
        {
            let f = img_dir.join(format!("{key}.img"));
            if std::fs::write(&f, &bytes).is_ok() {
                snap.images.insert(key, f.to_string_lossy().into_owned());
            }
        }
    }
    Ok(snap)
}

pub fn save(dir: &Path, settings: &Settings, snap: Option<&Snapshot>) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let write = |name: &str, text: String| -> Result<(), String> {
        let tmp = dir.join(format!("{name}.tmp"));
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dir.join(name)).map_err(|e| e.to_string())
    };
    write(
        "ajustes.json",
        serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?,
    )?;
    if let Some(s) = snap {
        write(
            "datos.json",
            serde_json::to_string(s).map_err(|e| e.to_string())?,
        )?;
    }
    Ok(())
}

pub fn load(dir: &Path) -> (Settings, Option<Snapshot>) {
    let settings = std::fs::read_to_string(dir.join("ajustes.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let snap = std::fs::read_to_string(dir.join("datos.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    (settings, snap)
}

/// Número corto: 1 234 → «1,2 mil», 3 400 000 → «3,4 M».
pub fn short(n: u64) -> String {
    let f = |v: f64, suf: &str| {
        let s = format!("{v:.1}");
        let s = s.trim_end_matches(".0").replace('.', ",");
        format!("{s} {suf}")
    };
    match n {
        0..=9_999 => {
            let s = n.to_string();
            if s.len() > 3 {
                format!("{}.{}", &s[..s.len() - 3], &s[s.len() - 3..])
            } else {
                s
            }
        }
        10_000..=999_999 => f(n as f64 / 1000.0, "mil"),
        _ => f(n as f64 / 1_000_000.0, "M"),
    }
}

/// «2024-05-17T10:20:00.123Z» → «17 may 2024».
pub fn date(iso: &str) -> String {
    const M: [&str; 12] = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ];
    let d = iso.get(..10).unwrap_or("");
    let parts: Vec<&str> = d.split('-').collect();
    match (
        parts.first(),
        parts.get(1).and_then(|m| m.parse::<usize>().ok()),
        parts.get(2).and_then(|x| x.parse::<u32>().ok()),
    ) {
        (Some(y), Some(m), Some(day)) if (1..=12).contains(&m) => format!("{day} {} {y}", M[m - 1]),
        _ => "—".into(),
    }
}

/// Hace cuánto: «hace 3 días».
pub fn ago(secs: u64, now: u64) -> String {
    let d = now.saturating_sub(secs);
    match d {
        0..=59 => "hace un momento".into(),
        60..=3599 => format!("hace {} min", d / 60),
        3600..=86_399 => format!("hace {} h", d / 3600),
        _ => format!("hace {} días", d / 86_400),
    }
}
