//! Cliente de la API pública de Roblox (solo lectura, sin cuenta ni claves).
//!
//! Lee el perfil de un usuario, sus comunidades (grupos), sus juegos y los de
//! la comunidad, y las imágenes (avatar, icono de la comunidad e iconos de los
//! juegos). Todos los campos son opcionales: si Roblox cambia o no envía algo,
//! la app sigue funcionando con lo que haya.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Direcciones de cada servicio (se cambian en las pruebas por un servidor local).
#[derive(Clone, Debug)]
pub struct Endpoints {
    pub users: String,
    pub friends: String,
    pub groups: String,
    pub games: String,
    pub thumbnails: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Endpoints {
            users: "https://users.roblox.com".into(),
            friends: "https://friends.roblox.com".into(),
            groups: "https://groups.roblox.com".into(),
            games: "https://games.roblox.com".into(),
            thumbnails: "https://thumbnails.roblox.com".into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub description: String,
    pub created: String,
    #[serde(rename = "hasVerifiedBadge")]
    pub verified: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Owner {
    #[serde(rename = "userId")]
    pub user_id: u64,
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shout {
    pub body: String,
    pub updated: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub description: String,
    #[serde(rename = "memberCount")]
    pub member_count: u64,
    pub owner: Option<Owner>,
    pub shout: Option<Shout>,
    #[serde(rename = "publicEntryAllowed")]
    pub public_entry: bool,
    #[serde(rename = "hasVerifiedBadge")]
    pub verified: bool,
}

/// Un juego (en Roblox, «universo») con sus estadísticas.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    /// Id del universo.
    pub id: u64,
    #[serde(rename = "rootPlaceId")]
    pub place_id: u64,
    pub name: String,
    pub description: String,
    pub playing: u64,
    pub visits: u64,
    #[serde(rename = "favoritedCount")]
    pub favorites: u64,
    #[serde(rename = "maxPlayers")]
    pub max_players: u64,
    pub created: String,
    pub updated: String,
    pub genre: String,
    /// «Tú» o el nombre de la comunidad (lo rellena la app; Roblox no lo envía).
    pub source: String,
}

impl Game {
    pub fn url(&self) -> String {
        format!("https://www.roblox.com/games/{}", self.place_id)
    }
}

pub fn profile_url(id: u64) -> String {
    format!("https://www.roblox.com/users/{id}/profile")
}

pub fn group_url(id: u64) -> String {
    format!("https://www.roblox.com/communities/{id}")
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct List<T> {
    data: Vec<T>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Count {
    count: u64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Thumb {
    #[serde(rename = "targetId")]
    target_id: u64,
    state: String,
    #[serde(rename = "imageUrl")]
    image_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct GameRef {
    id: u64,
    #[serde(rename = "rootPlace")]
    root_place: Option<IdOnly>,
    name: String,
    description: String,
    created: String,
    updated: String,
    #[serde(rename = "placeVisits")]
    place_visits: u64,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct IdOnly {
    id: u64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Membership {
    group: GroupBrief,
    role: Role,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct GroupBrief {
    id: u64,
    name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Role {
    rank: u32,
}

pub struct Client {
    agent: ureq::Agent,
    ep: Endpoints,
}

fn err(what: &str, e: impl std::fmt::Display) -> String {
    format!("{what}: {e}")
}

impl Client {
    pub fn new(ep: Endpoints) -> Client {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(15))
            .user_agent(concat!("KcodoszHub/", env!("CARGO_PKG_VERSION")))
            .build();
        Client { agent, ep }
    }

    fn get<T: for<'de> Deserialize<'de>>(&self, url: &str, what: &str) -> Result<T, String> {
        let resp = self.agent.get(url).call().map_err(|e| match e {
            ureq::Error::Status(429, _) => format!("{what}: Roblox pide esperar un poco (demasiadas peticiones). Vuelve a intentarlo en un minuto."),
            ureq::Error::Status(code, _) => format!("{what}: Roblox respondió con el error {code}."),
            ureq::Error::Transport(t) => format!("{what}: no hay conexión con Roblox ({t})."),
        })?;
        resp.into_json::<T>()
            .map_err(|e| err(what, format!("respuesta no válida ({e})")))
    }

    /// Busca el usuario por su nombre exacto.
    pub fn user_by_name(&self, name: &str) -> Result<Profile, String> {
        #[derive(Serialize)]
        struct Req<'a> {
            usernames: [&'a str; 1],
            #[serde(rename = "excludeBannedUsers")]
            exclude: bool,
        }
        let url = format!("{}/v1/usernames/users", self.ep.users);
        let list: List<Profile> = self
            .agent
            .post(&url)
            .send_json(Req {
                usernames: [name],
                exclude: false,
            })
            .map_err(|e| err("Buscar el usuario", e))?
            .into_json()
            .map_err(|e| err("Buscar el usuario", e))?;
        let brief = list
            .data
            .into_iter()
            .next()
            .ok_or_else(|| format!("No existe ningún usuario de Roblox llamado «{name}»."))?;
        // Los detalles (descripción y fecha de alta) vienen de otra petición.
        let full: Profile = self
            .get(
                &format!("{}/v1/users/{}", self.ep.users, brief.id),
                "Leer el perfil",
            )
            .unwrap_or(brief);
        Ok(full)
    }

    pub fn counts(&self, user_id: u64) -> (Option<u64>, Option<u64>, Option<u64>) {
        let c = |path: &str| {
            self.get::<Count>(
                &format!("{}/v1/users/{user_id}/{path}", self.ep.friends),
                "Contar",
            )
            .ok()
            .map(|c| c.count)
        };
        (
            c("followers/count"),
            c("friends/count"),
            c("followings/count"),
        )
    }

    /// La comunidad: primero entre las del usuario (prefiere la suya), si no, por búsqueda.
    pub fn find_group(&self, user_id: u64, name: &str) -> Result<Option<Group>, String> {
        let wanted = name.trim().to_lowercase();
        let mine: List<Membership> = self
            .get(
                &format!("{}/v2/users/{user_id}/groups/roles", self.ep.groups),
                "Leer las comunidades",
            )
            .unwrap_or_default();
        let mut id = mine
            .data
            .iter()
            .filter(|m| m.group.name.to_lowercase() == wanted)
            .max_by_key(|m| m.role.rank)
            .map(|m| m.group.id);
        if id.is_none() && !wanted.is_empty() {
            let enc: String = name
                .trim()
                .bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() {
                        (b as char).to_string()
                    } else {
                        format!("%{b:02X}")
                    }
                })
                .collect();
            let found: List<GroupBrief> = self
                .get(
                    &format!(
                        "{}/v1/groups/search?keyword={enc}&prioritizeExactMatch=true&limit=10",
                        self.ep.groups
                    ),
                    "Buscar la comunidad",
                )
                .unwrap_or_default();
            id = found
                .data
                .iter()
                .find(|g| g.name.to_lowercase() == wanted)
                .map(|g| g.id);
        }
        match id {
            Some(id) => self
                .get(
                    &format!("{}/v1/groups/{id}", self.ep.groups),
                    "Leer la comunidad",
                )
                .map(Some),
            None => Ok(None),
        }
    }

    fn game_refs(&self, url: String, what: &str) -> Vec<GameRef> {
        self.get::<List<GameRef>>(&url, what)
            .map(|l| l.data)
            .unwrap_or_default()
    }

    /// Juegos públicos del usuario y de la comunidad, con sus estadísticas.
    pub fn games(&self, user_id: u64, group: Option<&Group>) -> Result<Vec<Game>, String> {
        let mut refs: Vec<(GameRef, String)> = self
            .game_refs(
                format!(
                    "{}/v2/users/{user_id}/games?accessFilter=Public&limit=50&sortOrder=Asc",
                    self.ep.games
                ),
                "Leer tus juegos",
            )
            .into_iter()
            .map(|g| (g, "Tú".to_string()))
            .collect();
        if let Some(g) = group {
            for r in self.game_refs(
                format!(
                    "{}/v2/groups/{}/games?accessFilter=Public&limit=50&sortOrder=Asc",
                    self.ep.games, g.id
                ),
                "Leer los juegos de la comunidad",
            ) {
                refs.push((r, g.name.clone()));
            }
        }
        if refs.is_empty() {
            return Ok(Vec::new());
        }
        // Estadísticas en lotes de 50 universos.
        let mut details: Vec<Game> = Vec::new();
        for chunk in refs.chunks(50) {
            let ids: Vec<String> = chunk.iter().map(|(r, _)| r.id.to_string()).collect();
            let list: List<Game> = self
                .get(
                    &format!("{}/v1/games?universeIds={}", self.ep.games, ids.join(",")),
                    "Leer las estadísticas",
                )
                .unwrap_or_default();
            details.extend(list.data);
        }
        Ok(refs
            .into_iter()
            .map(|(r, source)| {
                let mut g = details
                    .iter()
                    .find(|d| d.id == r.id)
                    .cloned()
                    .unwrap_or_default();
                g.id = r.id;
                if g.place_id == 0 {
                    g.place_id = r.root_place.map_or(0, |p| p.id);
                }
                if g.name.is_empty() {
                    g.name = r.name;
                }
                if g.description.is_empty() {
                    g.description = r.description;
                }
                if g.created.is_empty() {
                    g.created = r.created;
                }
                if g.updated.is_empty() {
                    g.updated = r.updated;
                }
                g.visits = g.visits.max(r.place_visits);
                g.source = source;
                g
            })
            .collect())
    }

    fn thumbs(&self, path: &str) -> Vec<(u64, String)> {
        self.get::<List<Thumb>>(&format!("{}{path}", self.ep.thumbnails), "Leer imágenes")
            .map(|l| {
                l.data
                    .into_iter()
                    .filter(|t| t.state == "Completed")
                    .filter_map(|t| t.image_url.map(|u| (t.target_id, u)))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn avatar_url(&self, user_id: u64) -> Option<String> {
        self.thumbs(&format!(
            "/v1/users/avatar?userIds={user_id}&size=720x720&format=Png&isCircular=false"
        ))
        .into_iter()
        .next()
        .map(|t| t.1)
    }

    pub fn headshot_url(&self, user_id: u64) -> Option<String> {
        self.thumbs(&format!(
            "/v1/users/avatar-headshot?userIds={user_id}&size=420x420&format=Png&isCircular=false"
        ))
        .into_iter()
        .next()
        .map(|t| t.1)
    }

    pub fn group_icon_url(&self, group_id: u64) -> Option<String> {
        self.thumbs(&format!(
            "/v1/groups/icons?groupIds={group_id}&size=420x420&format=Png&isCircular=false"
        ))
        .into_iter()
        .next()
        .map(|t| t.1)
    }

    pub fn game_icon_urls(&self, ids: &[u64]) -> Vec<(u64, String)> {
        let mut out = Vec::new();
        for chunk in ids.chunks(50) {
            let list: Vec<String> = chunk.iter().map(|i| i.to_string()).collect();
            out.extend(self.thumbs(&format!("/v1/games/icons?universeIds={}&returnPolicy=PlaceHolder&size=512x512&format=Png&isCircular=false", list.join(","))));
        }
        out
    }

    /// Descarga una imagen (como bytes).
    pub fn download(&self, url: &str) -> Option<Vec<u8>> {
        let resp = self.agent.get(url).call().ok()?;
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut resp.into_reader().take(20 * 1024 * 1024), &mut buf)
            .ok()?;
        Some(buf)
    }
}

use std::io::Read as _;
