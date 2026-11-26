# Xispa Illustrate

Editor vectorial de Xispa Creative Suite, escrito desde cero en Rust (egui + tiny-skia). La vista y la exportación a PNG usan el mismo motor de dibujo, así que lo que ves es lo que exportas.

## Herramientas

| Tecla | Herramienta | Qué hace |
|---|---|---|
| V | Selección | Clic, Mayús+clic o marco para seleccionar; arrastra para mover; tiradores para escalar (Mayús: proporción) |
| A | Selección directa | Mueve nodos y tiradores de trazados y extremos de líneas (Alt: tiradores independientes) |
| P | Pluma | Clic: punto recto; arrastrar: curva; clic en el primer punto: cerrar; clic en el último o Intro: terminar |
| N | Lápiz | Dibujo a mano alzada que se suaviza solo |
| M | Rectángulo | Con radio de esquinas (Mayús: cuadrado) |
| L | Elipse | Mayús: círculo |
| \ | Línea | Mayús: ángulos de 45° |
| T | Texto | Fuentes incluidas y del sistema; clic en un texto para editarlo |
| I | Cuentagotas | Copia el estilo de un objeto (a la selección, si la hay) |
| H / Z | Mano / Zoom | Mover la vista y acercar (Alt+clic aleja; también la rueda) |

## Objetos y capas

- Relleno y trazo (con o sin cada uno), grosor, opacidad y radio de esquinas.
- Posición y tamaño exactos (X, Y, ancho y alto) en la barra de opciones.
- Alinear a la izquierda, centro, derecha, arriba, medio y abajo (con un solo objeto, respecto a la mesa de trabajo).
- Orden: traer al frente, adelante, atrás y al fondo.
- Capas: una fila por objeto con visibilidad, bloqueo, nombre (doble clic) y selección múltiple con Mayús.
- Copiar, cortar, pegar, duplicar, eliminar y moverse con las flechas (Mayús: 10 px).
- Deshacer y rehacer (100 pasos).

## Archivos

- Proyectos `.xvec` (JSON legible, con versión de formato).
- Exportar **SVG**: por defecto, el texto se convierte en contornos para verse igual en cualquier equipo; también hay «Exportar SVG con texto editable».
- Exportar **PNG** a 1×, 2× o 4×, con o sin fondo transparente.
- Desde la terminal: `xispa-illustrate --exportar dibujo.xvec dibujo.svg` (o `.png [escala]`).

## Compilar, probar e instalar

```sh
cargo build --release
cargo test
./target/release/xispa-illustrate --install
```
