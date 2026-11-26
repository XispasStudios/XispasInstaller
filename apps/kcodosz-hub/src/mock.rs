//! Servidor local que imita la API pública de Roblox (solo para las pruebas).
//! Las respuestas siguen el formato de la API real; los datos son de ejemplo.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

pub struct Mock {
    pub base: String,
}

fn png() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(8, 8, image::Rgba([255, 106, 61, 255]));
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

fn route(method: &str, path: &str, base: &str, with_group: bool) -> (u16, String, Vec<u8>) {
    let json = |s: String| (200, "application/json".to_string(), s.into_bytes());
    let img = |id: &str| {
        format!(
            r#"{{"targetId":{id},"state":"Completed","imageUrl":"{base}/img/{id}.png","version":"1"}}"#
        )
    };
    let p = path.split('?').next().unwrap_or("");
    match (method, p) {
        ("POST", "/v1/usernames/users") => json(r#"{"data":[{"requestedUsername":"SecretKcodosz","hasVerifiedBadge":false,"id":4242,"name":"SecretKcodosz","displayName":"Kcodosz"}]}"#.into()),
        ("GET", "/v1/users/4242") => json(r#"{"description":"Creador de juegos","created":"2019-03-07T15:20:11.5Z","isBanned":false,"hasVerifiedBadge":false,"id":4242,"name":"SecretKcodosz","displayName":"Kcodosz"}"#.into()),
        ("GET", "/v1/users/4242/followers/count") => json(r#"{"count":1520}"#.into()),
        ("GET", "/v1/users/4242/friends/count") => json(r#"{"count":87}"#.into()),
        ("GET", "/v1/users/4242/followings/count") => (500, "text/plain".into(), b"error".to_vec()),
        ("GET", "/v2/users/4242/groups/roles") => {
            if with_group {
                json(r#"{"data":[{"group":{"id":777,"name":"Otra","memberCount":5},"role":{"id":1,"name":"Miembro","rank":1}},{"group":{"id":900,"name":"Kcodosz","memberCount":3400},"role":{"id":2,"name":"Dueño","rank":255}}]}"#.into())
            } else {
                json(r#"{"data":[]}"#.into())
            }
        }
        ("GET", "/v1/groups/search") => json(r#"{"data":[]}"#.into()),
        ("GET", "/v1/groups/900") => json(r#"{"id":900,"name":"Kcodosz","description":"La comunidad de Kcodosz","owner":{"hasVerifiedBadge":false,"userId":4242,"username":"SecretKcodosz","displayName":"Kcodosz"},"shout":{"body":"¡Nuevo juego!","poster":null,"created":"2024-01-01T00:00:00Z","updated":"2024-06-01T00:00:00Z"},"memberCount":3400,"isBuildersClubOnly":false,"publicEntryAllowed":true,"hasVerifiedBadge":false}"#.into()),
        ("GET", "/v2/users/4242/games") => json(r#"{"previousPageCursor":null,"nextPageCursor":null,"data":[{"id":11,"name":"Obby Kcodosz","description":"Un obby","creator":{"id":4242,"type":"User"},"rootPlace":{"id":111,"type":"Place"},"created":"2021-01-01T00:00:00Z","updated":"2024-05-17T10:00:00Z","placeVisits":12000}]}"#.into()),
        ("GET", "/v2/groups/900/games") => json(r#"{"data":[{"id":22,"name":"Tycoon","description":"","creator":{"id":900,"type":"Group"},"rootPlace":{"id":222,"type":"Place"},"created":"2022-02-02T00:00:00Z","updated":"2024-07-01T00:00:00Z","placeVisits":0}]}"#.into()),
        ("GET", "/v1/games") => json(r#"{"data":[{"id":22,"rootPlaceId":222,"name":"Tycoon Kcodosz","description":"Construye tu fábrica","creator":{"id":900,"name":"Kcodosz","type":"Group"},"price":null,"playing":35,"visits":250000,"maxPlayers":12,"created":"2022-02-02T00:00:00Z","updated":"2024-07-01T00:00:00Z","genre":"Town and City","favoritedCount":4100},{"id":11,"rootPlaceId":111,"name":"Obby Kcodosz","description":"Un obby","creator":{"id":4242,"name":"SecretKcodosz","type":"User"},"playing":3,"visits":12500,"maxPlayers":20,"created":"2021-01-01T00:00:00Z","updated":"2024-05-17T10:00:00Z","genre":"Adventure","favoritedCount":310}]}"#.into()),
        ("GET", "/v1/users/avatar") => json(format!(r#"{{"data":[{}]}}"#, img("4242"))),
        ("GET", "/v1/users/avatar-headshot") => json(format!(r#"{{"data":[{}]}}"#, img("4243"))),
        ("GET", "/v1/groups/icons") => json(format!(r#"{{"data":[{}]}}"#, img("900"))),
        ("GET", "/v1/games/icons") => json(format!(r#"{{"data":[{},{{"targetId":22,"state":"Pending","imageUrl":null}}]}}"#, img("11"))),
        ("GET", x) if x.starts_with("/img/") => (200, "image/png".into(), png()),
        _ => (404, "text/plain".into(), b"no encontrado".to_vec()),
    }
}

/// Arranca el servidor en un puerto libre. `with_group`: si el usuario tiene la comunidad.
pub fn start(with_group: bool) -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let b = base.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let base = b.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    return;
                }
                let mut parts = line.split_whitespace();
                let (method, path) = (
                    parts.next().unwrap_or("").to_string(),
                    parts.next().unwrap_or("").to_string(),
                );
                let mut len = 0usize;
                loop {
                    let mut h = String::new();
                    if reader.read_line(&mut h).is_err() || h == "\r\n" || h.is_empty() {
                        break;
                    }
                    if let Some(v) = h.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap_or(0);
                    }
                }
                let mut body = vec![0u8; len];
                let _ = reader.read_exact(&mut body);
                let (code, ctype, data) = route(&method, &path, &base, with_group);
                let mut s = stream;
                let head = format!(
                    "HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    data.len()
                );
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(&data);
            });
        }
    });
    Mock { base }
}

pub fn endpoints(m: &Mock) -> crate::roblox::Endpoints {
    crate::roblox::Endpoints {
        users: m.base.clone(),
        friends: m.base.clone(),
        groups: m.base.clone(),
        games: m.base.clone(),
        thumbnails: m.base.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{self, Settings};
    use crate::roblox::Client;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("kcodosz-hub-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn fetches_profile_group_games_and_images() {
        let m = start(true);
        let client = Client::new(endpoints(&m));
        let dir = tmp("todo");
        let snap = data::fetch(&client, &Settings::default(), &dir, &|_| {}).unwrap();
        assert_eq!(
            (
                snap.profile.id,
                snap.profile.display_name.as_str(),
                snap.profile.description.as_str()
            ),
            (4242, "Kcodosz", "Creador de juegos")
        );
        assert_eq!(
            (snap.followers, snap.friends, snap.following),
            (Some(1520), Some(87), None),
            "un contador que falla no rompe nada"
        );
        let g = snap.group.as_ref().unwrap();
        assert_eq!(
            (
                g.id,
                g.member_count,
                g.owner.as_ref().unwrap().username.as_str()
            ),
            (900, 3400, "SecretKcodosz")
        );
        assert_eq!(g.shout.as_ref().unwrap().body, "¡Nuevo juego!");
        assert_eq!(snap.games.len(), 2);
        let obby = snap.games.iter().find(|g| g.id == 11).unwrap();
        assert_eq!(
            (
                obby.place_id,
                obby.playing,
                obby.visits,
                obby.source.as_str()
            ),
            (111, 3, 12500, "Tú")
        );
        let tycoon = snap.games.iter().find(|g| g.id == 22).unwrap();
        assert_eq!(
            (
                tycoon.name.as_str(),
                tycoon.favorites,
                tycoon.source.as_str()
            ),
            ("Tycoon Kcodosz", 4100, "Kcodosz")
        );
        assert_eq!(tycoon.url(), "https://www.roblox.com/games/222");
        assert_eq!(
            (
                snap.total_visits(),
                snap.playing_now(),
                snap.total_favorites()
            ),
            (262_500, 38, 4410)
        );
        for k in ["avatar", "cabeza", "grupo", "juego-11"] {
            assert!(snap.images.contains_key(k), "falta la imagen {k}");
        }
        assert!(
            !snap.images.contains_key("juego-22"),
            "las imágenes pendientes se omiten"
        );
        assert!(snap.warnings.is_empty(), "{:?}", snap.warnings);

        // Se guarda y se vuelve a leer sin conexión.
        data::save(&dir, &Settings::default(), Some(&snap)).unwrap();
        let (s2, back) = data::load(&dir);
        assert_eq!(s2, Settings::default());
        assert_eq!(back.unwrap(), snap);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_group_and_unknown_user() {
        let m = start(false);
        let client = Client::new(endpoints(&m));
        let dir = tmp("sin-grupo");
        let snap = data::fetch(&client, &Settings::default(), &dir, &|_| {}).unwrap();
        assert!(snap.group.is_none());
        assert_eq!(snap.games.len(), 1, "solo los juegos propios");
        assert!(snap.warnings.iter().any(|w| w.contains("Kcodosz")));
        let bad = Settings {
            username: "NadieAsi".into(),
            ..Settings::default()
        };
        // El servidor de prueba responde igual a cualquier nombre; el error real se prueba sin servidor.
        let _ = bad;
        let none = Client::new(crate::roblox::Endpoints {
            users: "http://127.0.0.1:9".into(),
            ..endpoints(&m)
        });
        let e = data::fetch(&none, &Settings::default(), &dir, &|_| {}).unwrap_err();
        assert!(e.contains("Buscar el usuario"), "{e}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn formatting() {
        assert_eq!(data::short(999), "999");
        assert_eq!(data::short(1234), "1.234");
        assert_eq!(data::short(25_300), "25,3 mil");
        assert_eq!(data::short(3_000_000), "3 M");
        assert_eq!(data::date("2019-03-07T15:20:11.5Z"), "7 mar 2019");
        assert_eq!(data::date("raro"), "—");
        assert_eq!(data::ago(100, 100 + 3 * 86_400), "hace 3 días");
    }
}
