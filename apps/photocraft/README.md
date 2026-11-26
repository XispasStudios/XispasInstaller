# Xispa Photocraft

Editor de imágenes de Xispa Creative Suite, escrito desde cero en Rust con egui. Todo el código y los iconos son propios.

## Interfaz

- **Arriba:** menús (Archivo, Editar, Imagen, Capa, Selección, Ajustes, Filtros, Vista, Ayuda) y barra de opciones de la herramienta activa.
- **Izquierda:** herramientas y colores principal/secundario.
- **Centro:** pestaña del documento y lienzo con damero para la transparencia.
- **Derecha:** paneles de Color (selector y código hex) / Muestras, Ajustes y Capas.
- **Abajo:** zoom editable, tamaño, posición del cursor y selección.

## Herramientas

| Tecla | Herramienta | Qué hace |
|---|---|---|
| V | Mover | Mueve la capa activa o lo seleccionado |
| M | Marco de selección | Rectangular o elíptico |
| L | Lazo | Selección a mano alzada |
| W | Varita mágica | Selecciona por color (tolerancia, contiguo, todas las capas) |
| C | Recortar | Marca la zona a conservar; Intro aplica, Esc cancela |
| B | Pincel | Tamaño, dureza y flujo |
| E | Borrador | Borra a transparente |
| S | Tampón de clonar | Alt+clic elige el origen; pinta copiando desde él |
| R | Desenfocar | Suaviza bajo el pincel |
| O | Sobreexponer / subexponer | Aclara u oscurece bajo el pincel |
| J | Dedo | Arrastra el color |
| K | Cubo de pintura | Relleno por zonas con tolerancia |
| G | Degradado | Del color principal al secundario |
| U | Formas y líneas | Rectángulo, elipse o línea; relleno o contorno |
| T | Texto | Fuentes incluidas y del sistema; crea una capa de texto |
| I | Cuentagotas | Toma un color de la imagen |
| H | Mano | Mueve la vista (también Espacio o botón central) |
| Z | Zoom | Clic acerca, Alt+clic aleja (también la rueda) |

Las selecciones pueden tener cualquier forma y bordes suaves. Con Mayús se añade a la selección y con Alt se resta. Todas las herramientas de pintura, los rellenos y los ajustes respetan la selección. Selección → Invertir (Ctrl+Mayús+I).

## Capas, ajustes y archivos

- Capas con miniatura, visibilidad, bloqueo, opacidad, 6 modos de fusión, renombrar con doble clic, duplicar, ordenar, fusionar y acoplar.
- Ajustes con vista previa: brillo y contraste, tono y saturación, posterizar, umbral, desenfoque y enfoque. Ajustes directos: invertir, blanco y negro, sepia.
- Imagen: tamaño (Lanczos), voltear, rotar y recortar a la selección.
- Deshacer y rehacer (40 pasos).
- Abre PNG y JPEG (también arrastrándolos a la ventana). Exporta PNG y JPEG. Guarda proyectos `.xpc` con todas las capas.

## Iconos

Todos los iconos, incluido el de la aplicación, están diseñados para Photocraft y se dibujan en código (`src/icons.rs` y `src/logo.rs`); no se usa ningún archivo de imagen externo.

## Fiabilidad

- Mientras hay un diálogo abierto, el resto de la interfaz queda en pausa.
- Cambiar de herramienta termina cualquier arrastre a medias, y no se puede deshacer en mitad de un trazo.
- El documento se revisa en cada fotograma para que ninguna capa quede con un tamaño distinto al del lienzo.
- Si aun así hubiera un error interno, el programa no se cierra: guarda una copia en `~/.local/share/xispa-photocraft/recuperado.xpc` y avisa.
- Las pruebas automáticas aplican miles de operaciones al azar al documento y usan la interfaz completa sin ventana (clics, arrastres, teclas y rueda) durante 15 000 fotogramas con todas las herramientas.

## Instalar

```sh
cargo build --release
./target/release/xispa-photocraft --install     # programa, icono y acceso en el menú
xispa-photocraft --uninstall                   # lo quita (no toca tus archivos)
```

## Compilar y ejecutar

```sh
cargo build --release
./target/release/xispa-photocraft [imagen.png | proyecto.xpc]
cargo test
```

En Linux necesita las bibliotecas habituales de escritorio (X11 o Wayland, OpenGL y xkbcommon). Los diálogos de abrir y guardar usan el portal de escritorio (xdg-desktop-portal).
