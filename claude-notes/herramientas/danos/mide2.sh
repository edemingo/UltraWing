# mide2.sh: lo mismo que mide.sh, con los daños del juego
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; R="caza mecha torre cohetes corbeta"
for v in 1 2 3; do
X="--cantidad-chispas 0" bash dan/fotos2.sh 3 1 "$R" >/dev/null 2>&1; for s in $R; do cp fotos/g_e${s}_3_1/a.png dan/h/$s$v.png; done
X="--cantidad-humo 0" bash dan/fotos2.sh 3 1 "$R" >/dev/null 2>&1; for s in $R; do cp fotos/g_e${s}_3_1/a.png dan/c/$s$v.png; done; done
bash dan/fotos2.sh 3 0 "$R" >/dev/null 2>&1; for s in $R; do cp fotos/g_e${s}_3_0/a.png dan/f/${s}_0.png; done
INVISIBLE=1 bash dan/fotos2.sh 3 0 "$R" >/dev/null 2>&1; for s in $R; do cp fotos/g_e${s}_3_0/a.png dan/v/$s.png; done
python3 -I dan/cubre.py
