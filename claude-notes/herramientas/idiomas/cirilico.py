# Pone en la letra de los títulos el alfabeto ruso: lo que es igual que en latín, tal cual, y lo demás, dibujado con las
# mismas medidas (palos de 210, barras de 180, el corte de 455 a 518 y las puntas al bies).   cirilico.py letra.ttf salida.ttf Necesita fonttools y shapely (en un venv).
import sys
from fontTools.ttLib import TTFont
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely.geometry import Polygon, box, MultiPolygon
from shapely.ops import unary_union as une
from shapely.affinity import translate, scale
from shapely.geometry.polygon import orient
f=TTFont(sys.argv[1]); cm=f.getBestCmap(); g=f['glyf']; K=.2; IZQ=-38
def latina(ch):  # recta y con la izquierda en 0; los huecos giran al revés
    x=g[cm[ord(ch)]]; p,e,_=x.getCoordinates(g); a=0; todo=Polygon()
    for b in e:
        todo=todo.symmetric_difference(Polygon([(X-K*Y-IZQ,Y) for X,Y in p[a:b+1]]).buffer(0)); a=b+1
    return todo
P=lambda *q: Polygon(q)
CORTE=box(-500,455,2000,518)
def panza(x0,y0,x1,y1,r,esq='de'):  # caja con las esquinas de la derecha redondas
    c=box(x0,y0,x1,y1); red=box(x0+r,y0+r,x1-r,y1-r).buffer(r,quad_segs=6)
    return une([red,box(x0,y0,x1-r,y1)]) if esq=='de' else une([red,box(x0+r,y0,x1,y1),box(x0,y0+r,x1,y1)])
def espejo(s): a,_,b,_=s.bounds; return translate(scale(s,-1,1,origin=(0,0)),a+b)
def barra(x0,x1): return P((x0,518),(x0,700),(x1,700),(x1-85,518))
palo=lambda x,w=210: box(x,0,x+w,700)
def blanda(x,w=590): return une([palo(x),panza(x,0,x+w,420,140)])-box(x+210,160,x+w-205,265)
def brazos(s,k):
    abajo=P((s-5,455),(s+242*k,455),(s+181*k,364),(s+412*k,0),(s+154*k,0),(s-5,252))
    return une([abajo,P((s+30*k,518),(s+153*k,700),(s+399*k,700),(s+277*k,518))])
n={}
n['Б']=une([palo(0),barra(0,575),panza(0,0,590,420,140)])-box(210,160,385,265)
n['Г']=une([palo(0),barra(0,560)])
n['Д']=P((130,700),(600,700),(600,175),(680,175),(680,-110),(500,-110),(500,0),(180,0),(180,-110),(0,-110),(0,175),(50,175))-P((302,518),(392,518),(392,175),(252,175))
m=375; der=translate(brazos(0,.86),m+185); n['Ж']=une([palo(m-5,190),der,translate(scale(der,-1,1,origin=(0,0)),2*m+180)]); n['Ж']=translate(n['Ж'],-n['Ж'].bounds[0])
n['З']=scale(latina('3'),1.05,1,origin=(0,0)); n['З']=translate(n['З'],-n['З'].bounds[0])
n['И']=espejo(latina('N'))
breve=P((-150,915),(-72,915),(-50,862),(50,862),(72,915),(150,915),(105,763),(-105,763))
n['Й']=une([n['И'],translate(breve,(n['И'].bounds[0]+n['И'].bounds[2])/2)])
n['Л']=P((125,700),(600,700),(600,0),(390,0),(390,518),(325,518),(284,190),(264,110),(218,42),(165,10),(110,0),(0,0),(0,175),(38,175),(58,186),(68,215))
n['П']=une([palo(0),palo(380),box(0,518,590,700)])
cuenco=une([box(0,390,210,700),panza(0,238,500,455,140,'iz')])-box(210,420,380,600)
n['Ч']=une([cuenco,palo(380)])
alto=une([box(0,460,210,700),panza(0,300,500,520,130,'iz')])-box(210,440,380,600)
n['У']=une([alto,box(380,145,590,700),panza(150,0,590,300,145)-box(0,165,380,300),P((40,0),(300,0),(300,165),(117,165))])
aro=box(140,90,660,610).buffer(0); aro=box(150,240,650,460).buffer(150,quad_segs=6)
n['Ф']=une([aro-box(185,262,615,438),palo(295)])
n['Ц']=une([palo(0),palo(370),box(0,0,670,175),box(490,-120,670,175)])
n['Ш']=une([palo(0,195),palo(298,195),palo(596,195),box(0,0,791,175)])
n['Щ']=une([n['Ш'],box(791,0,880,175),box(700,-120,880,175)])
n['Ь']=blanda(0)
n['Ъ']=une([translate(blanda(0),150),P((0,518),(62,700),(300,700),(300,518))])
n['Ы']=une([blanda(0,560),palo(615)])
c=espejo(latina('C')); n['Э']=une([c,box(150,273,c.bounds[2]-60,410)])
o=scale(latina('O'),.88,1,origin=(0,0)); n['Ю']=une([palo(0),box(150,273,330,440),translate(o,285)])
n['Я']=espejo(latina('R'))
CON_CORTE=set(n)-{'З','Ф'}
def pon(ch,s,nombre):
    if ch in CON_CORTE: s=s-CORTE
    s=s.buffer(0); pen=TTGlyphPen(None)
    for q in (s.geoms if isinstance(s,MultiPolygon) else [s]):
        if q.area<200: continue
        q=orient(q.simplify(1.2),-1)
        for r in [q.exterior,*q.interiors]:
            c=[(round(x+IZQ+K*y),round(y)) for x,y in r.coords[:-1]]
            pen.moveTo(c[0]); [pen.lineTo(z) for z in c[1:]]; pen.closePath()
    gl=pen.glyph(); f.setGlyphOrder(f.getGlyphOrder()+[nombre]); g[nombre]=gl; gl.recalcBounds(g)
    f['hmtx'][nombre]=(round(s.bounds[2]+62),gl.xMin)
def mapa(ch,nombre):
    for t in f['cmap'].tables:
        for x in (ch,ch.lower()): t.cmap[ord(x)]=nombre
for a,b in zip('АВЕЁКМНОРСТХ','ABEËKMHOPCTX'): mapa(a,cm[ord(b)])
for ch,s in n.items():
    nombre='g%04X'%ord(ch); pon(ch,s,nombre); mapa(ch,nombre)
f['maxp'].recalc(f); f.save(sys.argv[2])
falta=[c for c in 'АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ' if ord(c) not in f.getBestCmap()]; assert not falta,falta
