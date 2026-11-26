# Kcodosz Hub

App de escritorio para Linux sobre el mundo de Kcodosz en Roblox: el perfil **SecretKcodosz**, la comunidad **Kcodosz** y los juegos creados por ambos.

## Qué muestra

- **Inicio**: avatar, nombre, @usuario, descripción, fecha de alta, seguidores, amigos y seguidos; totales (juegos, visitas, jugando ahora, favoritos); la comunidad y los juegos más jugados.
- **Juegos**: todos los juegos públicos del perfil y de la comunidad, con icono, jugadores ahora, visitas, favoritos y última actualización. Se pueden buscar, ordenar y filtrar (tuyos o de la comunidad). «Jugar en Roblox» abre el juego.
- **Comunidad**: icono, miembros, dueño, último anuncio, descripción, juegos y botón para unirse.
- **Ajustes**: otro usuario o comunidad, si hace falta.

## Cómo obtiene los datos

Lee en directo la **API pública de Roblox** (sin iniciar sesión, sin contraseñas ni claves): `users`, `friends`, `groups`, `games` y `thumbnails.roblox.com`. La comunidad se busca primero entre las del perfil (prefiriendo la que es suya) y, si no, por nombre.

Cada actualización se guarda en `~/.local/share/kcodosz-hub/` (datos e imágenes), así que la app se puede abrir sin conexión y muestra la última copia. Se actualiza sola al abrirla si los datos tienen más de 10 minutos, y con el botón «Actualizar».

Si Roblox no responde o limita las peticiones, la app lo dice y sigue mostrando la copia guardada.

## Compilar, probar e instalar

```sh
cargo build --release
cargo test            # usa un servidor local que imita la API de Roblox
./target/release/kcodosz-hub --install
```
