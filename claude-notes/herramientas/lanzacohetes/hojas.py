from pinta import *
from lanza import *
from concurrent.futures import ProcessPoolExecutor
from PIL import ImageDraw,ImageFont
Ft=lambda n,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
FO=(17,18,23)
def uno(a):
    n,o,mi,w,h,fov,g,al,ti=a; f=globals()[n]; T,c,k,_=montar(lambda:f(ti),g,al)
    return pinta(T,c,k,o,mi,w,h,fov,colores=None if n=='vieja' else OLIVA)
VI=[((-4.6,3.9,8.4),(.05,1.45,.1),985,620,29,0,.22,False),((5.2,4.6,-7.4),(0,1.45,0),490,520,38,0,.22,False),((-10,1.8,.01),(0,1.6,.1),490,520,33,0,.22,False),((-9.5,4.2,-7.0),(.9,2.7,4.6),985,620,43,0,.14,True)]
TX={'A':('A · Araña','la más fiel a tu referencia: cajas casi cuadradas, visor redondo y cuatro patas'),
'B':('B · Trípode','la más ligera y alta: tres patas finas y cajas estrechas, con los cohetes de dos en dos'),
'C':('C · Escarabajo','la más baja y ancha: cajas en cuña y la cabina con visor de la Torre de ahora')}
if __name__=='__main__':
    tr=[(n,*v) for n in 'ABC' for v in VI]
    esc=[(n,(-17,7.5,22),(0,3.1,0),490,620,21,.75,.18 if n!='vieja' else -.1,False) for n in('vieja','A','B','C')]
    with ProcessPoolExecutor(7) as e: R=list(e.map(uno,tr+esc))
    im=Image.new('RGB',(2000,770),FO); d=ImageDraw.Draw(im); d.text((24,16),'La Torre de ahora y los tres lanzacohetes, a la misma escala',font=Ft(30),fill='white')
    alt=[]
    for n in 'ABC':
        T,c,k,g=montar(lambda:globals()[n](False),0,.0); alt.append((T[...,1].max(),T[...,0].max()-T[...,0].min(),len(T)))
    for i,(t,s) in enumerate([('Torre de ahora','6,28 huecos de alto')]+[(TX[n][0],f'{a[0]:.1f} de alto y {a[1]:.1f} de ancho'.replace('.',',')) for n,a in zip('ABC',alt)]):
        im.paste(R[12+i],(5+i*497,64)); d.text((24+i*497,696),t,font=Ft(24),fill='white'); d.text((24+i*497,730),s,font=Ft(18,False),fill=(185,190,205))
    im.save('lanzacohetes-0-comparacion.png'); print(alt)
    for j,n in enumerate('ABC'):
        im=Image.new('RGB',(2000,1250),FO); d=ImageDraw.Draw(im); a,b=TX[n]
        d.text((10,12),a,font=Ft(30),fill='white'); d.text((34+d.textlength(a,font=Ft(30)),20),b,font=Ft(20,False),fill=(185,190,205))
        def pon(I,x,y,t): im.paste(I,(x,y)); d.text((x+14,y+12),t,font=Ft(17,False),fill=(205,210,225))
        r=R[j*4:j*4+4]
        pon(r[0],10,64,'De cerca, con las dos cabezas cargadas'); pon(r[3],1005,64,'Lanzando una salva: una cabeza dispara y la otra espera cargada')
        pon(r[1],10,696,'Por detrás'); pon(r[2],505,696,'De costado')
        d.text((1010,712),'Cómo actuaría',font=Ft(22),fill='white')
        for i,t in enumerate(['Lanza 10 cohetes seguidos con una cabeza, y luego con la otra.','Cada cabeza tarda 3 segundos en recargar: los cohetes vuelven a verse.','Los cohetes van rectos: no te siguen. 11 huecos por segundo; un rayo, 18.','Apunta adonde vas a estar, contando también con el giro que llevas.','Te ve a 24 huecos y dispara a 22: un 20 % menos que la Torre de ahora.','Más ligera: aguanta la mitad que la Torre de ahora.','Todo se podrá cambiar en SETUP.']):
            d.text((1010,756+i*40),'·  '+t,font=Ft(19,False),fill=(205,210,225))
        im.save(f'lanzacohetes-{n}.png')
