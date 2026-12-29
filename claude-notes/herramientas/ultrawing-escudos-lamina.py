import subprocess,os
D=os.path.dirname(os.path.abspath(__file__)); V='#35E07A'; S='#AAB5B0'
COL=dict(B='#35E07A',R='#26C6DA',T='#7CE81E',C='#E3E8F4',O='#FDC93A',Z='#9B6BE8',X='#FF5FA8')
NOM=dict(B='Blaster',R='Fuego rápido',T='triGun',C='Cañón',O='Bombas',Z='Ralentizador',X='Rompescudos')
def ic(a,x,y,e=1.0,c=None):
    c=c or COL[a]; L=lambda x1,y1,x2,y2,g:f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{c}" stroke-width="{g}"/>'; O=lambda x,y,r:f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>'
    if a=='B': s=L(-13,0,6,0,3)+O(8,0,5.5)
    if a=='R': s=''.join(L(x-11,y,x-6,y,2)+L(x-3,y,x+6,y,3)+O(x+8,y,2.8) for x,y in[(-4,-7),(4,0),(-4,7)])
    if a=='T': s=''.join(O(x,y,4.6) for x,y in[(0,-8),(-9.5,7.5),(9.5,7.5)])+f'<path d="M0-8L-9.5 7.5H9.5Z" fill="none" stroke="{c}" stroke-width="1.5"/>'
    if a=='C': s=O(-1,0,9)+f'<circle cx="-1" r="13" fill="none" stroke="{c}" stroke-width="2"/>'
    if a=='O': s=f'<ellipse cy="3" rx="6" ry="9.5" fill="{c}"/>'+L(0,-4,0,-12,3)+L(-6.5,-13,0,-7,2.5)+L(6.5,-13,0,-7,2.5)+L(-6.5,-13,6.5,-13,2)
    if a=='Z': s=f'<path d="M4-11L-6 1.5L5-1.5L-4 11" fill="none" stroke="{c}" stroke-width="3"/>'
    if a=='X': s=f'<path d="M-1-12L-11-8V0C-11 7-6 11-1 13" fill="none" stroke="{c}" stroke-width="2.6"/><path d="M4-12L13-8V0C13 7 9 11 4 13L6 5L1 1L6-4Z" fill="{c}"/>'
    return f'<g transform="translate({x} {y}) scale({e})">{s}</g>'
def t(x,y,s,z=15,c='#fff',a='start',f='Ubuntu',o=''): return f'<text x="{x}" y="{y}" font-size="{z}" fill="{c}" text-anchor="{a}" font-family="{f}" {o}>{s}</text>'
def tit(x,y,s,z=20,c='#fff',a='start'): return f'<g transform="translate({x} {y}) skewX(-11)">'+t(0,0,s.upper(),z,c,a,'L')+'</g>'
def r(x,y,w,h,f='#000',b=None,g=2,o=''): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{f}" '+(f'stroke="{b}" stroke-width="{g}"' if b else '')+f' {o}/>'
def hueco(x,y,n,a,sel=False,w=132,h=96,destino=False,aux=False):
    b=COL['Z'] if aux else V; s=''
    if a:
        s+=r(x,y,w,h,'#10241a' if sel else '#0b0f0d',b if sel or aux else '#4d6358',3 if sel else 2)
        s+=ic(a,x+w/2,y+(48 if aux else 40),1.3 if aux else 1.9)+t(x+w/2,y+h-10,NOM[a],14,'#fff','middle')+t(x+w-14,y+19,'×',19,S,'middle')
    else:
        s+=r(x,y,w,h,'#12301f' if destino else '#070908',b if destino else '#4d6358',3 if destino else 2,'' if destino else 'stroke-dasharray="7 6"')
        s+=t(x+w/2,y+h-10,'' if destino else 'Vacío',14,'#fff' if destino else S,'middle')+(t(x+w/2,y+52,'+',34,S,'middle') if not destino else '')
    return s+t(x+10,y+20,n,14,S)
def ficha_arma(x,y,a,puesta=None,dim=False,w=112,h=62):
    s=r(x,y,w,h,'#0b0f0d','#33403A',1.5)+ic(a,x+w/2,y+24,1.0)+t(x+w/2,y+h-8,NOM[a],12.5,'#fff','middle')
    if puesta: s=f'<g opacity=".38">{s}</g>'+r(x+w-24,y+5,18,17,V)+t(x+w-15,y+18,puesta,13,'#000','middle','Ubuntu','font-weight="bold"')
    return s if not dim else f'<g opacity=".3">{s}</g>'
def fila(y,n,d,v,p):
    s=t(298,y+5,n)+t(298+len(n)*7.6+14,y+5,d,12.5,S)
    for x,k in((623,'−'),(819,'+')): s+=r(x-12,y-12,24,24,'#000',V,1.5)+t(x,y+7,k,20,'#fff','middle')
    s+=r(648,y-3,146,6,'#33403A')+r(648,y-3,146*p,6,V)+f'<path d="M{648+146*p-1} {y-9}h8l-4 18h-8z" fill="#fff"/>'
    return s+t(892,y+5,v,15,'#fff','end')+r(290,y+16,610,1,'#1d2622')
def pagina(hs,sel,filas,ayuda,extra='',destino=None):
    s='<image href="garra_p.png" width="1280" height="720"/>'+r(286,164,620,446)+r(925,296,320,140)
    s+=t(290,188,'Armas principales',15)+t(740,188,'Auxiliar',15)
    for i,a in enumerate(hs): s+=hueco(290+i*142,198,str(i+1),a,i==sel,destino=destino==i)
    s+=hueco(740,198,'Botón derecho','Z',aux=True,w=160)
    s+=t(290,322,'Haz clic en un arma o arrástrala a un hueco',13,S)
    for i,a in enumerate('BRTCO'): s+=ficha_arma(290+i*122,332,a,str(hs.index(a)+1) if a in hs else None) if False else ficha_arma(290+i*88,332,a,str(hs.index(a)+1) if a in hs else None,w=82)
    s+=ficha_arma(740,332,'Z','✓',w=82)+t(830,360,'Por ahora,',12,S)+t(830,376,'solo hay una',12,S)
    a=hs[sel]; s+=ic(a,304,429,.95)+tit(328,436,NOM[a],18)
    for i,f in enumerate(filas): s+=fila(466+i*33,*f)
    for i,l in enumerate(ayuda): s+=t(930,322+(i>0)*6+i*19,l,16 if i==0 else 14,'#fff' if i==0 else S)
    return s+extra
def saca(n,s,w=1280,h=720):
    open(f'{D}/{n}.html','w').write(f'<style>@font-face{{font-family:L;src:url(letra.ttf)}}body{{margin:0;background:#000}}</style><svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{s}</svg>')
    subprocess.run(['google-chrome','--headless','--disable-gpu','--hide-scrollbars','--allow-file-access-from-files',f'--user-data-dir={D}/chrome',f'--window-size={w},{h}','--force-device-scale-factor=1.5',f'--screenshot={D}/{n}.png',f'file://{D}/{n}.html'],stderr=subprocess.DEVNULL,timeout=40)

AZ='#59B8FF'
def hue(x,y,n,a,sel=False,w=110,h=86):
    c=COL[a] if a in 'XZ' and a else V
    s=r(x,y,w,h,'#10241a' if sel and a not in 'XZ' else ('#2a1420' if sel else '#0b0f0d'),c if sel or a in 'XZ' else '#4d6358',3 if sel else 2)
    return s+ic(a,x+w/2,y+44,1.35)+t(x+w/2,y+h-9,NOM[a],13,'#fff','middle')+t(x+w-13,y+17,'×',18,S,'middle')+t(x+8,y+17,n,12,S)
def vac(x,y,n,w=110,h=86): return r(x,y,w,h,'#070908','#6b4f9c',2,'stroke-dasharray="7 6"')+t(x+8,y+17,n,12,S)+t(x+w/2,y+54,'+',30,S,'middle')+t(x+w/2,y+h-9,'Vacío',13,S,'middle')
def ban(x,y,a,p): return ficha_arma(x,y,a,p,w=86 if a in 'XZ' else 66,h=56)
def ayuda(l,y=322):
    return r(925,302,350,300)+''.join(t(930,y+(i>0)*6+i*20,k,16 if i==0 else 14,'#fff' if i==0 else S) for i,k in enumerate(l))
def nuevo(y): return r(284,y-16,4,32,AZ)
NOM['R']='Rápido'
# 1: ficha de nave
s='<image href="garra.png" width="1280" height="720"/>'+r(286,64,626,546)
for i,f in enumerate([('Velocidad','huecos por segundo','5.25',.3),('Vida','puntos','24',.35),('Blindaje','% de cada golpe','20',.2),('Escudo','puntos','10',.1),('Regeneración','puntos por segundo','0.5',.1)]): s+=fila(81+i*33,*f)
s+=nuevo(180)+nuevo(213)
s+=t(290,247,'Armas principales',14)+t(664,247,'Auxiliares',14)
for i,a in enumerate('BRO'): s+=hue(290+i*118,255,str(i+1),a)
s+=hue(664,255,'Botón derecho','X',True)+hue(782,255,'Tecla E','Z')
s+=t(290,360,'Haz clic en un arma o arrástrala a un hueco',12.5,S)
for i,(a,p) in enumerate([('B','1'),('R','2'),('T',None),('C',None),('O','3')]): s+=ban(290+i*71,368,a,p)
s+=ban(664,368,'X','1')+ban(755,368,'Z','2')
s+=ic('X',304,449,.95)+tit(328,456,'Rompescudos',18)
for i,f in enumerate([('Daño al escudo','puntos por impacto','2',.1),('Cadencia','por segundo','3',.3),('Disparos','caben','10',.2),('Recarga','segundos cada uno','0.8',.15)]): s+=fila(486+i*33,*f)
s+=ayuda(['Rompescudos','Solo gasta el escudo: no quita vida.','Se recarga solo, como el ralentizador.','','Escudo y Regeneración (en azul) son','también de cada nave. Con Escudo a 0,','la nave no lleva; con Regeneración a 0,','no se recupera hasta la vida siguiente.'])
saca('1-tu-nave',s)
# 2: enemigo
s='<image href="tanque.png" width="1280" height="720"/>'+r(286,58,626,610-20)
s+='<g transform="translate(290 66)">'+'<path d="M8 0H190L182 28H0Z" fill="#000" stroke="%s" stroke-width="2"/>'%V+tit(95,20,'Conducta',14,a='middle')+'<path d="M204 0H400L392 28H196Z" fill="%s"/>'%V+tit(298,20,'Escudo y armas',14,'#000','middle')+'</g>'
for i,f in enumerate([('Escudo','puntos','10',.1),('Dureza','','1',.02),('Tiempo entre disparos','segundos','3',.3),('Disparan a la vez','tanques y cazas','2',.1)]): s+=fila(122+i*33,*f)
s+=nuevo(122)
s+=t(290,258,'Arma principal',14)+t(428,258,'Auxiliares',14)
s+=hue(290,266,'','B',True)+hue(428,266,'Primera','X')+vac(546,266,'Segunda')
s+=t(290,372,'Haz clic en un arma o arrástrala a un hueco',12.5,S)
for i,(a,p) in enumerate([('B','✓'),('R',None),('T',None),('C',None)]): s+=ban(290+i*71,380,a,p)
s+=ban(602,380,'X','1')+ban(693,380,'Z',None)
s+=ic('B',304,461,.95)+tit(328,468,'Blaster',18)+fila(500,'Daño','por disparo','1',.05)
s+=t(290,626,'Fichero: ultrawing.dat',14)
s+=ayuda(['Cómo dispara','Con tu escudo en pie, el rompescudos.','Cuando cae, el arma principal.','','Los disparos salen al mismo ritmo que','ahora: llevar más armas no hace que','disparen más.','','Su escudo no se regenera.'],345)
saca('2-enemigo',s)
# 3: en combate
def burbuja(x,y,rx,ry,f,golpe=None):
    a=.10+.16*f; s=f'<radialGradient id="g{x}"><stop offset=".55" stop-color="{AZ}" stop-opacity=".03"/><stop offset="1" stop-color="{AZ}" stop-opacity="{a+.2}"/></radialGradient><ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="url(#g{x})" stroke="{AZ}" stroke-width="{1+1.6*f}" stroke-opacity="{.35+.6*f}" '+('' if f>.6 else 'stroke-dasharray="26 9 12 7"')+'/>'
    if golpe:
        gx,gy=golpe; s+=f'<radialGradient id="h"><stop offset="0" stop-color="#fff"/><stop offset=".25" stop-color="{COL["X"]}"/><stop offset="1" stop-color="{COL["X"]}" stop-opacity="0"/></radialGradient><circle cx="{gx}" cy="{gy}" r="30" fill="url(#h)"/>'+''.join(f'<ellipse cx="{gx}" cy="{gy}" rx="{k}" ry="{k*.8}" fill="none" stroke="{COL["X"]}" stroke-width="1.6" stroke-opacity="{o}"/>' for k,o in((20,.8),(32,.45)))
    return s
def barra(x,y,f,w=62): return r(x-w/2-1,y-1,w+2,8,'#000b')+r(x-w/2,y,w*f,6,AZ)
s='<image href="juego.png" width="1280" height="720"/>'
s+=burbuja(553,305,62,44,1)+barra(553,248,1)
s+=burbuja(742,309,66,42,.4,(706,330))+barra(742,254,.4)
s+=burbuja(644,437,104,56,.7)
for k,(x,y,z) in enumerate([(676,372,8),(660,400,9)]): s+=f'<circle cx="{x}" cy="{y}" r="{z*2}" fill="{COL["X"]}" opacity=".3"/><circle cx="{x}" cy="{y}" r="{z*.8}" fill="#ffd9ea"/>'
# marcador
s+=r(491,620,303,16,'#101514','#000',2)
for i in range(10):
    s+=r(494+i*29.8,623,27.5,10,AZ if i<7 else '#1b2733')
def hud(x,a,n,p,on=5,tot=5):
    c=COL[a]; q=r(x,663,69,44,'#0b0f0d',c,2)+ic(a,x+42,682,.75)+t(x+6,678,n,11,'#fff')
    g=min(8.5,56/tot); x0=x+35-(tot-1)*g/2
    return q+''.join(f'<circle cx="{x0+i*g}" cy="699" r="2.4" fill="{c}" opacity="{1 if i<on else .25}"/>' for i in range(tot))
s+=r(768,660,78,50,'#7d8086')+hud(771,'X','',0,6,10)+f'<g transform="translate(777 668)"><rect width="10" height="14" rx="5" fill="none" stroke="#fff"/><path d="M5 0V6H10V5Q10 0 5 0" fill="#fff"/></g>'+hud(848,'Z','E',0)
def nota(x,y,l,x2,y2,a='start'):
    w=max(len(k) for k in l)*7.4+20; x0=x if a=='start' else x-w
    return f'<path d="M{x0+(0 if x2<x0 else w)} {y+4}L{x2} {y2}" stroke="#fff" stroke-width="1.3"/>'+r(x0,y-18,w,len(l)*19+12,'#000d','#fff',1)+''.join(t(x0+10,y+1+i*19,k,14) for i,k in enumerate(l))
s+=nota(238,300,['Escudo entero:','no pierde placas'],490,305)
s+=nota(880,330,['Con 4 de 10: se va','apagando y rompiendo'],808,312)
s+=nota(880,440,['El tuyo, que se regenera'],750,440)
s+=nota(238,610,['Barra de tu escudo'],490,628)
s+=nota(945,640,['Las dos auxiliares, con','lo que les queda'],919,680)
saca('3-combate',s)
