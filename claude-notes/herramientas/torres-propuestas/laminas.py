from pinta import *
from concurrent.futures import ProcessPoolExecutor
from PIL import ImageDraw,ImageFont
F=lambda n,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
FO=(17,18,23)
def vieja():
    m=M(); m.loft([(-2.1,0,-2.4),(2.1,0,-2.4),(2.1,0,2.4),(-2.1,0,2.4)],[(-1.6,.5,-1.8),(1.6,.5,-1.8),(1.6,.5,1.8),(-1.6,.5,1.8)],2,'b')
    m.caja(-1.32,1.32,0.5,11.16,-1.14,1.14,0,'b'); m.caja(-.85,.85,11.16,12.56,-.85,.85,0,'b')
    m.tubo(0,2.7,.42,.42,5,'c',n=12); return m,(0,11.86,0),'V'
def uno(a):
    n,o,mi,w,h,fov,g,al=a; T,c,k,_=montar(globals()[n],g,al); return pinta(T,c,k,o,mi,w,h,fov)
VI=[((-5.6,8.4,8.6),(.1,5.0,.7),24,0,-.05),((5.6,7.6,-7.2),(0,5.0,.1),26,0,.15),((-10,2.4,0.01),(0,3.3,.9),40,0,0)]
TX={'A':('A · Artillería','un cañón como el de la referencia, sobre un prisma recto y esbelto','Base de 2 huecos de ancho. Cañón de 3 huecos. 2.120 triángulos'),
'B':('B · Bastión','la más robusta: cañón más grande y base en dos escalones','Base de 2,6 a 3 huecos de ancho. Cañón de 3,7 huecos. 2.108 triángulos'),
'C':('C · Doble cañón','dos cañones iguales, uno a cada lado de una cabina con visor','Base de 2,2 huecos de ancho. Cañones de 2,7 huecos. 2.792 triángulos')}
def main():
    tr=[(n,*v[:2],655,520,*v[2:]) for n in 'ABC' for v in VI]
    esc=[(n,(-26,9,30),(0,6.0,0),480,860,20,.9,-.12) for n in('vieja','A','B','C')]
    with ProcessPoolExecutor(7) as e: R=list(e.map(uno,tr+esc))
    im=Image.new('RGB',(2000,1010),FO); d=ImageDraw.Draw(im)
    d.text((30,18),'La Torre de ahora y las tres propuestas, a la misma escala',font=F(30),fill='white')
    for i,(t,s) in enumerate([('Ahora','12,56 huecos de alto')]+[(TX[n][0],'6,28 huecos: la mitad') for n in 'ABC']):
        im.paste(R[9+i],(20+i*495,70)); d.text((40+i*495,935),t,font=F(24),fill='white'); d.text((40+i*495,968),s,font=F(18,False),fill=(185,190,205))
    im.save('torres-0-comparacion.png')
    for j,n in enumerate('ABC'):
        im=Image.new('RGB',(2000,1240),FO); d=ImageDraw.Draw(im); a,b,c=TX[n]
        d.text((10,12),a,font=F(30),fill='white'); d.text((30+d.textlength(a,font=F(30)),20),b,font=F(20,False),fill=(185,190,205))
        def pon(I,x,y,t): im.paste(I,(x,y)); d.text((x+12,y+I.height-30),t,font=F(17,False),fill=(205,210,225))
        g=lambda v:Image.open(f'../fotos/g_t{n}{v}/a.png').convert('RGB')
        pon(g(3).resize((985,554),Image.LANCZOS),10,64,'En el juego, de cerca'); pon(g(1).resize((985,554),Image.LANCZOS),1005,64,' '*42+'En el juego, desde la nave')
        for i,t in enumerate(('Por delante','Por detrás','De costado')): pon(R[j*3+i],10+i*662,628,t)
        d.text((12,1172),c,font=F(20,False),fill=(215,220,235)); d.text((12,1202),'6,28 huecos de alto, base de 20 caras hasta el casco y maciza, sin transparencias',font=F(18,False),fill=(165,170,185))
        im.save(f'torres-{n}.png')
main()
