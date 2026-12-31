# El turbo en el juego: a mitad, gastado, y sin él para comparar. Con turbo/capt (copia de copia3.sh)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/turbo/capt; . $S/capf.sh; unset TODOS PARADA; export ESCENA=
(f u1 "$P;2.6 foto a;2.7 tecla Space 1;4 foto b;4.3 foto c;5 tecla Space 0;5.8 foto d;6 fin" --plantilla $M) &
(f u2 "$P;2.6 tecla Space 1;8 foto a;8.2 fin" --plantilla $M --nave Harpoon --tamano-circulos 150) &
(f u3 "$P;2.6 foto a;2.7 fin" --plantilla $M --armas-avanzadas 1 --tamano-circulos 50) & wait
