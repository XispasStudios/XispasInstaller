# Xispa Creative Suite — Launcher

Launcher nativo (Rust + egui) desde el que se instalan, abren y desinstalan las aplicaciones de la suite. Escrito desde cero, con el mismo estilo que las apps: fondo negro, paneles gris oscuro y controles azules redondeados.

## Qué hace

- Muestra las 15 aplicaciones con buscador y filtro por categoría (Imagen, Diseño, Vídeo y audio, Documentos, 3D y CAD).
- Detecta qué apps están instaladas (`~/.local/bin/xispa-<app>`), también si se instalaron desde fuera.
- **Instalar:** ejecuta la app incluida en el paquete con `--install`, que copia el programa, su icono y su acceso en el menú.
- **Abrir**, **Reinstalar** y **Desinstalar** (pide confirmación; no borra tus archivos).
- Las apps que aún no existen aparecen como «En desarrollo».

## Paquete de la suite

```sh
sh scripts/build-suite.sh            # crea dist/xispa-creative-suite-<versión>-linux-x86_64.tar.gz
tar xf xispa-creative-suite-*.tar.gz
./xispa-creative-suite-*/instalar.sh  # instala el launcher y las apps incluidas
```

## Desarrollo

```sh
cargo run --release
cargo test
```
