#!/bin/bash
# Prepara la versión para repartir, en dist/: la carpeta UltraWing, con el .AppImage, los idiomas y los
# niveles a su lado, y la misma carpeta comprimida.
#
# Vale para Linux de 64 bits con una glibc igual o más nueva que la del equipo donde se compila.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

HERRAMIENTAS=target/herramientas
MONTAJE=target/empaquetar
JUEGO=$MONTAJE/UltraWing
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

# Descarga una herramienta oficial de AppImage, solo la primera vez, y comprueba que es la esperada.
traer() { # nombre, dirección, sha256
    local destino=$HERRAMIENTAS/$1
    if ! echo "$3  $destino" | sha256sum --check --status 2>/dev/null; then
        echo "Descargando $1..."
        curl -fsSL --retry 3 -o "$destino.tmp" "https://github.com/AppImage/$2"
        echo "$3  $destino.tmp" | sha256sum --check --quiet
        mv "$destino.tmp" "$destino"
    fi
    chmod +x "$destino"
}
mkdir -p $HERRAMIENTAS
traer appimagetool appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
traer runtime type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

# Sin las carpetas de este equipo en los mensajes de error del ejecutable.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=~"$'\x1f'"--remap-path-prefix=$PWD=."
cargo build --release --locked --target-dir target

# Lo que va dentro del .AppImage.
rm -rf $MONTAJE
mkdir -p $MONTAJE/AppDir/usr/bin $JUEGO
cp target/release/ultrawing $MONTAJE/AppDir/usr/bin/
cp empaquetar/ultrawing.desktop empaquetar/ultrawing.png $MONTAJE/AppDir/
ln -s ultrawing.png $MONTAJE/AppDir/.DirIcon
ln -s usr/bin/ultrawing $MONTAJE/AppDir/AppRun
ARCH=x86_64 $HERRAMIENTAS/appimagetool --appimage-extract-and-run --no-appstream \
    --runtime-file $HERRAMIENTAS/runtime $MONTAJE/AppDir $JUEGO/UltraWing.AppImage

# Y lo que va a su lado. La configuración no: la de fábrica va dentro del juego, que la escribe la primera vez.
cp -r levels MANUAL.md capturas LICENSE $JUEGO/
# Los idiomas, sellados: en texto solo están en el repositorio.
mkdir $JUEGO/languages
cp languages/README.md $JUEGO/languages/
cargo run --quiet --release --locked --target-dir target --example sellar-idiomas $JUEGO/languages
python3 empaquetar/licencias.py > $JUEGO/LICENCIAS-DE-TERCEROS.txt

# En dist/ no se borra nada: ahí pueden estar las partidas de quien lo pruebe.
mkdir -p dist
# Los mapas y los idiomas de dist/ se pueden haber cambiado desde SETUP. Los que no son los de ningún paquete son de quien
# juega: se quedan como están, y los nuevos van a su lado.
es_de_un_paquete() { # ruta dentro de UltraWing
    cmp -s "$JUEGO/$1" "dist/UltraWing/$1" && return
    local paquete
    for paquete in dist/*.tar.gz; do
        cmp -s <(tar xzOf "$paquete" "UltraWing/$1" 2>/dev/null) "dist/UltraWing/$1" && return
    done
    return 1
}
mkdir -p dist/UltraWing
while IFS= read -r -d '' ruta; do
    ruta=${ruta#./}
    destino=dist/UltraWing/$ruta
    case $ruta in
    # Que no acabe en .txt: el juego lo tomaría por otro nivel, o por otro idioma.
    levels/* | languages/*) nuevo=$destino.nuevo ;;
    *) nuevo= ;;
    esac
    if [ -n "$nuevo" ] && [ -f "$destino" ] && ! es_de_un_paquete "$ruta"; then
        echo "Se conserva $destino, que tiene cambios: el nuevo es $nuevo"
        destino=$nuevo
    fi
    mkdir -p "$(dirname "$destino")"
    cp --remove-destination "$JUEGO/$ruta" "$destino"
done < <(cd $JUEGO && find . -type f -print0)
# Hasta la 1.57.0 los idiomas se repartían en texto. Se quitan los que siguen como venían: los cambiados son de quien juega.
for destino in dist/UltraWing/languages/*.txt; do
    if [ -f "$destino" ] && es_de_un_paquete "languages/${destino##*/}"; then
        rm "$destino"
    fi
done
tar czf "dist/UltraWing-$VERSION-x86_64.tar.gz" -C $MONTAJE UltraWing
echo
echo "Hecho:"
du -h dist/UltraWing/UltraWing.AppImage dist/*.tar.gz
