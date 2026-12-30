# capt128.sh: las capturas con el marcador de serie, sin armas avanzadas (con la copia de copia2.sh y sin su mapa vacio)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; D=$S/esc/levels/default; M=$D/mapa1.txt; P="2 en 332 576 0;2.05 en 332 576 1;2.12 en 332 576 0"
f() { n=$1; shift; timeout 50 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -i "panic\|error"; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
f pausa "$P;3 tecla Escape 1;3.1 tecla Escape 0;3.6 foto a;3.7 fin"
ESC=3 f escudo "$P;2.5 foto a;2.6 fin" --plantilla $M
YO=0,4,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 4.65 5 20" f barras "$P;2.3 tecla Q 1;2.4 tecla Q 0;2.5 boton 1;8.6 boton 0;8.7 tecla Q 1;8.8 tecla Q 0;9.1 tecla Q 1;9.2 tecla Q 0;9.3 boton 1;10.1 foto a;10.2 fin" --plantilla $M
YO=0,4,0 PARADA=1 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20" f estado "$P;$(for t in $(seq 3 0.5 8); do echo -n "$t foto t$t;"; done)8.2 fin" --plantilla $M
