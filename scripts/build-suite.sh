#!/bin/sh
# Compila el launcher y las aplicaciones disponibles y crea el paquete
# xispa-creative-suite-<versión>-linux-x86_64.tar.gz en dist/.
#
#   sh scripts/build-suite.sh
#
# Para instalar el paquete en otro equipo:
#   tar xf xispa-creative-suite-*.tar.gz
#   ./xispa-creative-suite-*/instalar.sh
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/apps/launcher/Cargo.toml" | head -n1)
NAME="xispa-creative-suite-$VERSION-linux-x86_64"
OUT="$ROOT/dist/$NAME"

for app in launcher photocraft illustrate; do
    echo "Compilando $app…"
    (cd "$ROOT/apps/$app" && cargo build --release --locked)
done

rm -rf "$OUT"
mkdir -p "$OUT/bin"
cp "$ROOT/apps/launcher/target/release/xispa-launcher" "$OUT/bin/"
cp "$ROOT/apps/photocraft/target/release/xispa-photocraft" "$OUT/bin/"
cp "$ROOT/apps/illustrate/target/release/xispa-illustrate" "$OUT/bin/"

cat > "$OUT/instalar.sh" <<'INSTALL'
#!/bin/sh
# Instala el launcher y todas las aplicaciones incluidas para este usuario.
set -eu
DIR=$(cd "$(dirname "$0")" && pwd)
"$DIR/bin/xispa-launcher" --install
INSTALL
chmod +x "$OUT/instalar.sh"

cat > "$OUT/LEEME.txt" <<README
Xispa Creative Suite $VERSION para Linux x86_64

Instalar:    ./instalar.sh
Abrir:       «Xispa Creative Suite» en el menú de aplicaciones
             (o ./bin/xispa-launcher sin instalar)
Desinstalar: xispa-launcher --uninstall, xispa-photocraft --uninstall
             y xispa-illustrate --uninstall

Incluye: launcher, Xispa Photocraft y Xispa Illustrate. El resto
de aplicaciones aparecen en el launcher como «En desarrollo».
README

(cd "$ROOT/dist" && tar czf "$NAME.tar.gz" "$NAME" && sha256sum "$NAME.tar.gz" > "$NAME.tar.gz.sha256")
echo "Paquete: dist/$NAME.tar.gz"
