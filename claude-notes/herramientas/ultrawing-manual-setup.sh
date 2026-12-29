# manual116.sh: las capturas del manual que enseñan SETUP, las naves y el hangar (con la copia de copia2.sh)
S=/tmp/claude-1000/s/079682529310/scratchpad; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
clics() { python3 -I -c '
import sys; t=2.0; o=[]
for p in sys.argv[1:]:
    k,*a=p.split(":")
    if k=="c": o+=[f"{t:.2f} en {a[0]} {a[1]} 0",f"{t+.08:.2f} en {a[0]} {a[1]} 1",f"{t+.16:.2f} en {a[0]} {a[1]} 0"]; t+=.28
    if k=="m": o.append(f"{t:.2f} en {a[0]} {a[1]} 0"); t+=.1
    if k=="f": o.append(f"{t+.2:.2f} foto {a[0]}"); t+=.5
print(";".join(o+[f"{t+.2:.2f} fin"]))' "$@"; }
una() { n=$1; shift; bash $S/foto.sh m_$n "$(clics "$@")" --idioma ${I:-Inglés} >/dev/null; convert $S/fotos/m_$n/a.png -resize 960x $O $C/$n.jpg; }
una setup c:794:576 c:148:540 c:160:388 m:450:80 f:a &
una idioma c:794:576 c:148:357 c:878:80 f:a &
una niveles c:794:576 c:148:632 c:691:162 c:478:226 f:a &
una setup-nave c:794:576 c:148:448 c:148:285 m:450:312 f:a & wait
HANGAR=1 una hangar c:332:576 c:460:160 m:700:300 f:a
G=$(sed 's/3.3 foto a;/3.3 mueve 1000 560;/;s/3.9 foto b.*/3.9 foto a;4.1 fin/' $S/huecos.g)
bash $S/foto.sh m_huecos "$G" --idioma Inglés >/dev/null; convert $S/fotos/m_huecos/a.png -resize 960x $O $C/huecos.jpg
