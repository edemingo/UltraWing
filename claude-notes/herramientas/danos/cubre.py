# cubre.py: % de la silueta que tapan chispas (dan/c) y humo (dan/h) con el daño al máximo
import numpy as np
from PIL import Image
D='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/dan/'
o=lambda p:np.asarray(Image.open(D+p).convert('RGB')).astype(int)
d=lambda a,b,u:np.abs(a-b).max(2)>u
for s in 'caza mecha torre cohetes corbeta'.split():
    limpia=o(f'f/{s}_0.png'); sil=d(limpia,o(f'v/{s}.png'),6)
    print(f'{s:8}',f'{sil.mean()*100:5.1f}% del cuadro',*[f'| {p}: chispas {100*(d(limpia,o(f"c/{s}{p}.png"),25)&sil).sum()/sil.sum():4.1f} humo {100*(d(limpia,o(f"h/{s}{p}.png"),25)&sil).sum()/sil.sum():4.1f}' for p in (1,2,3)])
