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
saca('1-ficha',pagina(['B','R','O'],1,[('Daño','por disparo','2',.05),('Capacidad','disparos','300',.3),('Al empezar','disparos','100',.1)],['Hueco 2: Fuego rápido','Debajo están sus números. Para cambiarla, haz','clic en otra arma. Con × se queda vacío.']))
mano='<g transform="translate(668 262)">'+r(-38,-30,84,62,'#0b0f0d',COL['T'],2,'opacity=".95"')+ic('T',4,-6,1.0)+t(4,24,'triGun',12.5,'#fff','middle')+'<path d="M22 14v22l5-5 4 9 4-2-4-9h7z" fill="#fff" stroke="#000"/></g>'
saca('2-rellenar',pagina(['B','R',None],1,[('Daño','por disparo','2',.05),('Capacidad','disparos','300',.3),('Al empezar','disparos','100',.1)],['triGun','Suéltala en un hueco. Si está ocupado, cambia','el arma que había. Cada arma, una sola vez.'],mano,destino=2))
s=tit(640,46,'Reparto de armas',26,a='middle')+t(640,74,'De serie, solo con armas que cada nave ya llevaba',14,S,'middle')
N=[('flecha','Flecha','BRC','RCO'),('garra','Garra','BRO','T'),('bastion','Bastión','BTC','O'),('arpon','Arpón','BCO',''),('halcon','Halcón','BTO','R'),('kross','Kross','BRT','O'),('flatwing','FlatWing','BCO','R')]
N[0]=('flecha','Flecha','BRC','TO')
for x,c in((250,'1'),(370,'2'),(490,'3')): s+=t(x+52,104,'Hueco '+c,13,S,'middle')
s+=t(672,104,'Botón derecho',13,S,'middle')+t(960,104,'Se quedan fuera',13,S,'middle')
for i,(f,n,a,q) in enumerate(N):
    y=114+i*84; s+=r(40,y,1200,78,'#0a0d0c')+f'<image href="{f}.png" x="46" y="{y+3}" width="96" height="72"/>'+t(156,y+45,n,18)
    for k,c in enumerate(a): s+=r(250+k*120,y+6,104,66,'#0b0f0d','#4d6358',2)+ic(c,302+k*120,y+30,1.25)+t(302+k*120,y+64,NOM[c],12.5,'#fff','middle')
    s+=r(620,y+6,104,66,'#0b0f0d',COL['Z'],2)+ic('Z',672,y+30,1.15)+t(672,y+64,NOM['Z'],12.5,'#fff','middle')
    q0=960-(len(q)-1)*60
    for k,c in enumerate(q): s+=f'<g opacity=".45">'+ic(c,q0+k*120,y+30,1.1)+t(q0+k*120,y+62,NOM[c],12.5,'#fff','middle')+'</g>'
    if not q: s+=t(960,y+45,'Ninguna: ya llevaba tres',13,S,'middle')
saca('3-reparto',s)
