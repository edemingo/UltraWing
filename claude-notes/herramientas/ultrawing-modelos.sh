# modelos.sh: las fotos de las siete naves del jugador para SETUP y el hangar (con la copia de copia2.sh)
S=/tmp/claude-1000/s/079682529310/scratchpad; U=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing
una() { n=$1; f=$2; export QUIETOS=1 PARADA=1 NIVEL=0 SINMARCA=1 LIMPIO=1 RETRATO="$3"
 W=1200 H=900 bash $S/foto.sh mod_$f "2 boton 1;2.1 boton 0;2.9 foto a;3 fin" --nave $n --color-cielo "#7B7E85" --flota 0 --estrellas 0 >/dev/null
 convert $S/fotos/mod_$f/a.png -resize 400x300 -strip -colors 200 PNG8:$U/src/modelos/$f.png; }
una Flecha flecha "30,-24,1.65,0,0,.04" & una Garra garra "30,-24,1.65,0,0,.08" & una Bastion bastion "30,-24,1.65,0,0,.04" & una Arpon arpon "30,-24,1.95,0,0,.28" & wait
una Halcon halcon "30,-24,1.65,0,0,.04" & una Kross kross "30,-24,1.65,0,0,.04" & una FlatWing flatwing "30,-24,1.65,0,0,.04" & wait
