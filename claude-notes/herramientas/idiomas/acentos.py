# Pone en la letra de los títulos las mayúsculas con acento que le falten, con piezas de las que ya tiene.
# acentos.py letra.ttf salida.ttf
import sys
from fontTools.ttLib import TTFont
from fontTools.pens.ttGlyphPen import TTGlyphPen
f=TTFont(sys.argv[1]); cm=f.getBestCmap(); g=f['glyf']; K=.2  # lo que se inclina
def cont(ch):
    x=g[cm[ord(ch)]]; p,e,_=x.getCoordinates(g); o=[];a=0
    for b in e: o.append([tuple(q) for q in p[a:b+1]]); a=b+1
    return o
def marca(ch):  # lo que va por encima de la letra
    return [c for c in cont(ch) if min(y for _,y in c)>=705]
def area(c): return sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(c,c[1:]+c[:1]))
def recto(m): return [[(x-K*y,y) for x,y in c] for c in m]
def torcido(m,dx=0,dy=0): return [[(round(x+dx+K*(y+dy)),round(y+dy)) for x,y in c] for c in m]
def centro(m): xs=[x for c in m for x,_ in c]; return (min(xs)+max(xs))/2
def en0(m): c0=centro(m); return [[(x-c0,y) for x,y in c] for c in m]
agudo=en0(recto(marca('É'))); dos=en0(recto(marca('Ü'))); tilde=en0(recto(marca('Ñ')))
assert agudo and dos and tilde
grave=[[(-x,y) for x,y in c][::-1] for c in agudo]
ys=[y for c in agudo for _,y in c]; b,h=min(ys),max(ys)
circ=[[(-150,b),(-45,h),(45,h),(150,b),(62,b),(0,b+(h-b)*.5),(-62,b)]]
if area(circ[0])*area(agudo[0])<0: circ=[circ[0][::-1]]
aro=[[(-75,b-10),(-75,h),(75,h),(75,b-10)],[(-30,b+35),(30,b+35),(30,h-45),(-30,h-45)]]
if area(aro[0])*area(agudo[0])<0: aro[0].reverse()
if area(aro[1])*area(aro[0])>0: aro[1].reverse()
ced=[[(-20,0),(50,0),(50,-110),(-70,-110),(-70,-60),(-20,-60)]]
if area(ced[0])*area(agudo[0])<0: ced=[ced[0][::-1]]
M={'grave':grave,'circ':circ,'dos':dos,'tilde':tilde,'aro':aro}
def nueva(ch,cs,ancho):
    if ord(ch) in cm: return
    pen=TTGlyphPen(None)
    for c in cs:
        pen.moveTo(c[0]); [pen.lineTo(q) for q in c[1:]]; pen.closePath()
    n='g%04X'%ord(ch); gl=pen.glyph(); f.setGlyphOrder(f.getGlyphOrder()+[n]) if n not in f.getGlyphOrder() else None
    g[n]=gl; gl.recalcBounds(g); f['hmtx'][n]=(ancho,gl.xMin)
    for t in f['cmap'].tables:
        for x in {ch,ch.lower()}:
            if len(x)==1: t.cmap[ord(x)]=n
for ch,base,m in [('À','A','grave'),('Â','A','circ'),('Ä','A','dos'),('Ã','A','tilde'),('Å','A','aro'),('È','E','grave'),('Ê','E','circ'),('Ë','E','dos'),('Ì','I','grave'),('Î','I','circ'),('Ï','I','dos'),('Ò','O','grave'),('Ô','O','circ'),('Ö','O','dos'),('Õ','O','tilde'),('Ù','U','grave'),('Û','U','circ')]:
    bs=cont(base); nueva(ch,bs+torcido(M[m],centro(recto(bs))),f['hmtx'][cm[ord(base)]][0])
bs=cont('C'); nueva('Ç',bs+torcido(ced,centro(recto(bs))),f['hmtx'][cm[ord('C')]][0])
def juntas(a,b,menos):
    w=f['hmtx'][cm[ord(a)]][0]-menos; return cont(a)+[[(x+w,y) for x,y in c] for c in cont(b)], w+f['hmtx'][cm[ord(b)]][0]
nueva('Œ',*juntas('O','E',60)); nueva('ß',*juntas('S','S',0))
f['maxp'].recalc(f); f.save(sys.argv[2])
