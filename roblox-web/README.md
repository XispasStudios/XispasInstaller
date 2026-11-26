# Web de Kcodosz en Roblox

Página sobre el perfil **SecretKcodosz**, la comunidad **Kcodosz** y sus juegos de Roblox, con los datos siempre al día.

## Cómo funciona

Los navegadores no pueden pedir datos directamente a Roblox (Roblox lo bloquea), así que:

1. Cada hora, el flujo de GitHub Actions `.github/workflows/kcodosz-roblox.yml` ejecuta `scripts/roblox-data.mjs`, que lee la **API pública de Roblox** (sin iniciar sesión ni claves) y genera `datos.json`.
2. El mismo flujo publica esta carpeta (`index.html` + `datos.json`) en **GitHub Pages**.
3. La página lee `datos.json` y muestra el perfil, las cifras, los juegos (con búsqueda, orden y filtros) y la comunidad.

Si un día Roblox no responde, no se publica nada y la web sigue mostrando la última versión.

## Activarla (una sola vez)

1. Une esta rama a `main` (los flujos programados solo se ejecutan desde la rama principal).
2. En GitHub: **Settings → Pages → Build and deployment → Source: GitHub Actions**.
3. En **Actions → «Web de Kcodosz en Roblox» → Run workflow** para la primera publicación.

La web quedará en `https://xispasstudios.github.io/XispasInstaller/`.

Para usar otro perfil o comunidad, cambia `ROBLOX_USER` y `ROBLOX_GROUP` en el flujo.

## Probar en local

```sh
node --test scripts/roblox-data.test.mjs          # pruebas con un servidor que imita a Roblox
node scripts/roblox-data.mjs roblox-web/datos.json # datos reales (necesita internet)
python3 -m http.server --directory roblox-web      # y abre http://localhost:8000
```
