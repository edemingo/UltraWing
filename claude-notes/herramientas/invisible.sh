#!/bin/bash
# invisible.sh SEGUNDOS programa...: lo arranca en un escritorio virtual sin ventana, con su propio bus y su propia configuración
T=$(mktemp -d /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/inv.XXXX); s=$1; shift
export XDG_CONFIG_HOME=$T/c XDG_DATA_HOME=$T/d XDG_CACHE_HOME=$T/k XDG_STATE_HOME=$T/s GSETTINGS_BACKEND=memory T s; mkdir -p $T/{c,d,k,s}
unset DISPLAY WAYLAND_DISPLAY
dbus-run-session -- bash -c 'gnome-shell --headless --no-x11 --virtual-monitor 1280x720 --wayland-display prueba-$$ >$T/shell.txt 2>&1 & G=$!
 for i in $(seq 60); do [ -S $XDG_RUNTIME_DIR/prueba-$$ ] && break; sleep 0.2; done; [ -S $XDG_RUNTIME_DIR/prueba-$$ ] || { echo "sin escritorio"; tail -5 $T/shell.txt; }
 WAYLAND_DISPLAY=prueba-$$ timeout $s "$@"; echo "salida $? (124: seguía en marcha)"; kill $G; wait $G 2>/dev/null' _ "$@"
rm -rf "$T"
