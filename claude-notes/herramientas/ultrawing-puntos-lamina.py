"""Lámina de los puntos estratégicos: python3 ultrawing-puntos-lamina.py carpeta_fotos mapa1.txt salida.png"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw, ImageFont
from ultrawing_mapa_leer import lee, reja, D
F,M,S=sys.argv[1:4]
f=lambda n,b=0: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
W=1800; im=Image.new('RGB',(W,1440),(18,20,26)); d=ImageDraw.Draw(im); ORO=(255,200,40); B=(235,238,245); G=(165,172,185)
d.text((30,20),'Puntos estratégicos: tres propuestas, vistas en el juego',font=f(30,1),fill=B)
for i,(k,t,s) in enumerate([('A','A: Reactor','Un núcleo flotante con dos anillos que giran.\nLos anillos se paran y se rompen con el daño.'),('B','B: Generador','Una esfera sobre una torre de celosía.\nSe apaga gajo a gajo.'),('C','C: Condensador','Una columna blindada con el núcleo a la vista.\nEl más macizo; de lado se ve menos.')]):
    x=30+i*587; p=Image.open(f'{F}/p{k}/a.png').convert('RGB').crop((330,80,950,500)).resize((567,384)); im.paste(p,(x,75))
    d.text((x,468),t,font=f(24,1),fill=ORO); d.multiline_text((x,500),s,font=f(17),fill=G,spacing=5)
y=570
for x,q,t in ((30,'vA','Desde la salida: un haz de luz señala cada uno, por lejos que esté'),(910,'puente','El puente: sus 11 luces son los puntos débiles, de 20 de vida cada una')):
    p=Image.open(f'{F}/{q}/a.png').convert('RGB').crop((0,20,1280,620)).resize((860,403)); im.paste(p,(x,y)); d.text((x,y+410),t,font=f(18,1),fill=B)
# El plano, con la proa a la izquierda.
n,L=lee(M); h=4*n; e=1270/h; x0,y0=250,1105
X=lambda z:x0+z*e; Y=lambda c:y0+c*e
d.text((30,1030),'El plano del nivel 1',font=f(24,1),fill=B)
a=e
d.polygon([(X(-22),Y(n/2)),(X(0),Y(-4)),(X(h+4),Y(-7)),(X(h+17),Y(0)),(X(h+17),Y(n)),(X(h+4),Y(n+7)),(X(0),Y(n+4))],fill=(70,78,92))
d.rectangle([X(0),Y(0),X(h),Y(n)],fill=(120,124,134))
for l in L:
    if isinstance(l,list):
        for k,c0,c1,f0,f1 in l:
            if k in('','b'): d.rectangle([X(f0/D),Y(c0/D),X((f1+1)/D),Y((c1+1)/D)],fill=(205,150,162) if k else (170,120,132))
g=reja(n,h,[p for l in L if isinstance(l,list) for p in l])
def libre(x,z): return all(g[int((z+j*.9-1.8)*D)][int((x+i*.9-1.8)*D)]==0 for i in range(5) for j in range(5))
P=[]
for i in range(4):
    mx,mz=n/2+(9 if i%2 else -9),(i+.5)*h/4
    P.append(min(((x,z) for a in range(41) for b in range(41) for x,z in [(mx+a-20,mz+b-20)] if 2<x<n-2 and 2<z<h-2 and libre(x,z)),key=lambda q:(q[0]-mx)**2+(q[1]-mz)**2))
for i,(px,pz) in enumerate(P):
    d.ellipse([X(pz)-13,Y(px)-13,X(pz)+13,Y(px)+13],fill=ORO,outline=(60,40,0),width=2); d.text((X(pz),Y(px)),str(i+1),font=f(16,1),fill=(40,25,0),anchor='mm')
for i in range(5):
    for c in (-2.2,n+2.2): z=(i+.5)*h/5; d.rectangle([X(z)-8,Y(c)-8,X(z)+8,Y(c)+8],fill=(170,175,200),outline=(240,80,60),width=3)
d.rectangle([X(h+5),Y(8),X(h+14),Y(n-8)],fill=(40,45,55))
for i in range(11): d.rectangle([X(h+4),Y(n/2+(i-5)*3.8)-3,X(h+6),Y(n/2+(i-5)*3.8)+3],fill=ORO)
d.text((40,Y(n/2)-10),'Proa',font=f(18,1),fill=G); d.text((X(h+17)+6,Y(n/2)-10),'Popa',font=f(18,1),fill=G)
d.text((x0,Y(n)+38),'● Punto estratégico, 25 de vida     ■ Torre fija, cañón de 10 de vida     ▌Luces del puente, 20 de vida     (el blaster quita 2 por disparo)',font=f(17),fill=B)
im.save(S)
