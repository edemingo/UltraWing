import subprocess,os
D=os.path.dirname(os.path.abspath(__file__)); V='#35E07A'; S='#AAB5B0'
COL=dict(B='#35E07A',R='#26C6DA',T='#7CE81E',C='#E3E8F4',O='#FDC93A',Z='#9B6BE8')
NOM=dict(B='Blaster',R='Fuego rápido',T='triGun',C='Cañón',O='Bombas',Z='Ralentizador')
def ic(a,x,y,e=1.0,c=None):
    c=c or COL[a]; L=lambda x1,y1,x2,y2,g:f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{c}" stroke-width="{g}"/>'; O=lambda x,y,r:f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>'
    if a=='B': s=L(-13,0,6,0,3)+O(8,0,5.5)
    if a=='R': s=''.join(L(x-11,y,x-6,y,2)+L(x-3,y,x+6,y,3)+O(x+8,y,2.8) for x,y in[(-4,-7),(4,0),(-4,7)])
    if a=='T': s=''.join(O(x,y,4.6) for x,y in[(0,-8),(-9.5,7.5),(9.5,7.5)])+f'<path d="M0-8L-9.5 7.5H9.5Z" fill="none" stroke="{c}" stroke-width="1.5"/>'
    if a=='C': s=O(-1,0,9)+f'<circle cx="-1" r="13" fill="none" stroke="{c}" stroke-width="2"/>'
    if a=='O': s=f'<ellipse cy="3" rx="6" ry="9.5" fill="{c}"/>'+L(0,-4,0,-12,3)+L(-6.5,-13,0,-7,2.5)+L(6.5,-13,0,-7,2.5)+L(-6.5,-13,6.5,-13,2)
    if a=='Z': s=f'<path d="M4-11L-6 1.5L5-1.5L-4 11" fill="none" stroke="{c}" stroke-width="3"/>'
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
NOM['Z']='Ralentizador'; NOM['S']='Rompescudos'; COL['S']='#FF6FB5'
_ic=ic
def ic(a,x,y,e=1.0,c=None):
    if a!='S': return _ic(a,x,y,e,c)
    return f'<g transform="translate({x} {y}) scale({e})" fill="none" stroke="{COL["S"]}" stroke-width="2.4"><path d="M0-12L10-8V0C10 7 5 11 0 13C-5 11-10 7-10 0V-8Z"/><path d="M2-11L-3-2L3 2L-1 12"/></g>'
def fila(y,n,d,v,p,g=False,am=False):
    c='#8c8c8c' if g else '#fff'
    s=t(298,y+5,n,16,c)+f'<text x="{298+len(n)*8.1+12}" y="{y+5}" font-size="13" fill="{"#FDD835" if am else S}" font-family="Ubuntu">{d}</text>'
    for x,k in((623,'−'),(819,'+')): s+=r(x-12,y-12,24,24,'#000',V,1.5)+t(x,y+7,k,20,'#fff','middle')
    s+=r(648,y-3,146,6,'#33403A')+r(648,y-3,146*p,6,V)+f'<path d="M{648+138*p+1} {y-9}h8l-4 18h-8z" fill="#fff"/>'
    return s+t(892,y+5,v,16,c,'end')+r(290,y+16,610,1,'#262626')
C10='#E53935 #35E07A #1E88E5 #FDD835 #F58C46 #8E24AA #EC407A #FFFFFF #9E9EA8 #000000'.split()
def color(y,n,suyo,sel=10):
    s=t(298,y+5,n,16)
    for i,c in enumerate(C10+[suyo]): s+=r(610+i*26,y-10.5,21,21,c,V if i==sel else '#5a5a5a',3 if i==sel else 1)
    return s+r(290,y+16,610,1,'#262626')
def boton(x,y,w,s,on=True):
    return f'<g opacity="{1 if on else .4}"><path d="M{x+7} {y}H{x+w}L{x+w-3} {y+20}L{x+w-14} {y+31}H{x}Z" fill="#000" stroke="{V}" stroke-width="2"/>'+tit(x+w/2,y+21,s,14,a='middle')+'</g>'
def marco(cual,tab):
    s='<image href="base.png" width="1280" height="720"/>'+r(60,314,205,292)+r(284,20,624,590)+r(925,60,320,310)+r(284,611,330,28)+t(290,630,'Fichero: ultrawing.dat',14)
    L=[('cobra','Aerodeslizadores'),('mecha','Mechas'),('ligero','Mechas ligeros'),('dagger','Dagger'),('red-scorpion','Red Scorpion'),('aguijon','Aguijón'),('torre','Torres'),('lanzacohetes','Torres de cohetes'),(None,'Hangares')]
    for i,(f,n) in enumerate(L):
        y=316+i*32; p=f==cual
        s+=r(70,y,184,28,'#0d2a18' if p else 'none')+r(70,y,3,28,V if p else '#33403A')
        if f: s+=f'<image href="{f}.png" x="97" y="{y+2}" width="32" height="24"/>'
        s+=t(140 if f else 86,y+19,n,14.5)
    s+=tit(290,48,dict(L)[cual],20)
    for i,n in enumerate(('Conducta y color','Defensa y armas')):
        x=286+i*212; on=i==tab
        s+=f'<path d="M{x+6} 62H{x+213}L{x+210} 80L{x+196} 91H{x}Z" fill="{V if on else "#000"}" stroke="{V}" stroke-width="2"/>'+tit(x+106,82,n,14,'#000' if on else '#fff','middle')
    return s+f'<image href="{cual}.png" x="931" y="65" width="304" height="228"/>'+r(931,65,304,228,'none',V,2)
def ayuda(l): return ''.join(t(930,328+(i>0)*8+i*19,x,16 if i==0 else 14,'#fff' if i==0 else S) for i,x in enumerate(l))
def saca(n,s,w=1280,h=720):
    open(f'{D}/{n}.html','w').write(f'<style>@font-face{{font-family:L;src:url(letra.ttf)}}body{{margin:0;background:#000}}</style><svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{s}</svg>')
    subprocess.run(['google-chrome','--headless','--disable-gpu','--hide-scrollbars','--allow-file-access-from-files',f'--user-data-dir={D}/chrome',f'--window-size={w},{h}','--force-device-scale-factor=1.5',f'--screenshot={D}/{n}.png',f'file://{D}/{n}.html'],capture_output=True,timeout=40)
s=marco('red-scorpion',0)
F=[('Multiplicador','%, todos los cazas','100',.33),('Cuántos','lo dicen los niveles','4',.08,True,True),('Proporción','de cada tipo de caza','1',.1),('Velocidad','% de la base','42',.36),('Velocidad al perseguir','% de la base','80',.78),('Vista','huecos','12',.22),('Tiempo de alerta','segundos, todos','20',.16),('Separación','largos de nave','3',.5)]
for i,f in enumerate(F): s+=fila(117+i*33,*f)
s+=color(381,'Color del casco','#C8102E',2)+color(414,'Color de los disparos','#FF3B30')
s+=boton(666,440,234,'Color por defecto')
s+=ayuda(['Color por defecto','Devuelve a esta nave los colores con los','que se diseñó. No toca nada más.'])
saca('1-conducta',s)
s=marco('red-scorpion',1)
F=[('Vida','puntos','18',.09),('Blindaje','% de cada golpe','20',.22),('Escudo','puntos','16',.08),('Regeneración','puntos por segundo','0',0)]
for i,f in enumerate(F): s+=fila(117+i*33,*f)
def arma(x,y,a,on,w):
    return r(x,y,w,62,'#10241a' if on else '#0b0f0d',V if on else '#33403A',3 if on else 1.5)+f'<g opacity="{1 if on else .55}">'+ic(a,x+w/2,y+25,1.1)+t(x+w/2,y+55,NOM[a],12.5,'#fff','middle')+'</g>'
s+=t(290,264,'Arma principal',15)+t(690,264,'Auxiliares',15)
for i,a in enumerate('BRTC'): s+=arma(290+i*96,274,a,a=='C',90)
for i,a in enumerate('SZ'): s+=arma(690+i*106,274,a,a=='S',100)
s+=ic('C',304,366,.8)+tit(328,372,'Cañón',18)+fila(400,'Daño','por disparo','5',.1)+fila(433,'Tiempo entre disparos','segundos','4.5',.08)
s+=ic('S',304,472,.85)+tit(328,478,'Rompescudos',18)+fila(506,'Daño al escudo','puntos por impacto','2',.04)
s+=ayuda(['Cañón','El que más daño hace, y el que más','tarda en volver a disparar.'])
saca('2-defensa',s)
s=tit(640,42,'Los tres cazas, de serie',26,a='middle')+t(640,70,'Propuesta: cada uno con su carácter. Todo se cambia en AJUSTES.',15,S,'middle')
D3=[('dagger','Dagger','Equilibrado: se queda como ahora',['48 %','90 %','12','0 %','10','B','2','3 s'],['#FF750D','#FF3B30']),('red-scorpion','Red Scorpion','Pesado: lento, duro y pega fuerte',['42 %','80 %','18','20 %','16','C','5','4,5 s'],['#FF3B30','#FF3B30']),('aguijon','Aguijón','Ligero: rápido, frágil e insistente',['56 %','100 %','8','0 %','6','R','1','1,5 s'],['#FFB317','#FF3B30'])]
R=['Velocidad','Al perseguir','Vida','Blindaje','Escudo','Arma principal','Daño por disparo','Entre disparos','Color: casco y disparos']
for i,n in enumerate(R): y=338+i*39; s+=t(40,y+5,n,16,S)+r(40,y+19,1200,1,'#262626')
for k,(f,n,d,v,c) in enumerate(D3):
    x=260+k*330; m=x+155
    s+=f'<image href="{f}.png" x="{m-120}" y="86" width="240" height="180"/>'+tit(m,290,n,19,a='middle')+t(m,312,d,13.5,V,'middle')
    for i,q in enumerate(v):
        y=338+i*39
        s+=(ic(q,m-52,y,.75)+t(m-26,y+5,NOM[q],16)) if q in NOM else t(m,y+5,q,17,'#fff','middle')
    for j,q in enumerate(c): s+=r(m-30+j*34,338+8*39-11,24,22,q,'#5a5a5a',1)
saca('3-reparto',s)
