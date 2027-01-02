# funciones para los guiones: k T X Y pulsa; fo desde cada cuantas
k() { python3 -c "t=$1;print(f'{t} en $2 $3 0;{t+.1:.2f} en $2 $3 1;{t+.2:.2f} en $2 $3 0')"; }
fo() { python3 -c "print(';'.join(f'{$1+i*$2:.2f} foto {chr(97+i)}' for i in range($3)))"; }
P="$(k 5 332 576);5.8 tecla Enter 1;5.9 tecla Enter 0"; A="--super-corbeta 1 --godMode 0"
