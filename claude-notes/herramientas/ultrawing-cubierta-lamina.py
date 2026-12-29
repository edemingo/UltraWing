"""Lámina de la cubierta: tres formas de casco con los muros del nivel 1 repetidos cuatro veces.
python3 ultrawing-cubierta-lamina.py mapa1.txt salida.png"""
import re, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
W, L = 60, 240
MURO, EDIF = 7.2, 12.8
ROSA, SUELO, ROJO = (190,140,150), (120,126,134), (229,57,53)
CASCO, OSCURO, AZUL, METAL = (92,100,112), (58,64,74), (120,200,255), (140,150,165)

def cajas():
    """Los muros del nivel, en cuatro tramos; los pares, en espejo."""
    r = lambda t: [int(float(x)) for x in (t.split('-') if '-' in t else [t, t])]
    uno = []
    for l in open(sys.argv[1]):
        if l.startswith('#') or '=' in l: continue
        for t in l.split():
            if t[0] in 'o<>^v': continue
            alto = EDIF if t[0] == 'b' else MURO
            c, f = t.lstrip('b').split(',')
            (c0, c1), (f0, f1) = r(c), r(f)
            uno.append((c0-1, c1, f0-1, f1, alto))
    return [((W-c1, W-c0) if i % 2 else (c0, c1)) + (f0+60*i, f1+60*i, a) for i in range(4) for c0, c1, f0, f1, a in uno]

class Lienzo:
    def __init__(s, w, h, ojo, mira, fov):
        s.w, s.h = w, h
        s.img = np.zeros((h, w, 3)); s.z = np.full((h, w), 1e9)
        rng = np.random.default_rng(4)
        for _ in range(500):
            y, x = rng.integers(h), rng.integers(w); s.img[y:y+2, x:x+2] = rng.uniform(60, 230)
        s.ojo = np.array(ojo, float); f = np.array(mira, float) - s.ojo; f /= np.linalg.norm(f)
        d = np.cross(f, [0, 1, 0]); d /= np.linalg.norm(d)
        s.m = np.array([d, np.cross(d, f), f]); s.k = h/2/np.tan(np.radians(fov/2))
    def cam(s, p): return (np.asarray(p, float) - s.ojo) @ s.m.T
    def recorta(s, q):
        o = []
        for a, b in zip(q, np.roll(q, -1, 0)):
            if a[2] > .1: o.append(a)
            if (a[2] > .1) != (b[2] > .1): o.append(a + (b-a)*(.1-a[2])/(b[2]-a[2]))
        return np.array(o)
    def cara(s, p, color, brillo=False):
        p = np.asarray(p, float); n = np.cross(p[1]-p[0], p[2]-p[0]); n = n/max(np.linalg.norm(n), 1e-9)
        luz = 1 if brillo else .5 + .5*abs(n @ np.array([.35, .85, .4]))
        q = s.recorta(s.cam(p))
        if len(q) < 3: return
        x, y, iz = s.w/2 + s.k*q[:,0]/q[:,2], s.h/2 - s.k*q[:,1]/q[:,2], 1/q[:,2]
        for i in range(1, len(q)-1):
            t = [0, i, i+1]; X, Y, Z = x[t], y[t], iz[t]
            a, b, c, d = int(max(X.min(),0)), int(min(X.max()+1,s.w)), int(max(Y.min(),0)), int(min(Y.max()+1,s.h))
            ar = (X[1]-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(Y[1]-Y[0])
            if a >= b or c >= d or abs(ar) < 1e-6: continue
            gx, gy = np.meshgrid(np.arange(a,b)+.5, np.arange(c,d)+.5)
            u = ((gx-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(gy-Y[0]))/ar; v = ((X[1]-X[0])*(gy-Y[0])-(gx-X[0])*(Y[1]-Y[0]))/ar
            zz = 1/np.maximum(Z[0]+u*(Z[1]-Z[0])+v*(Z[2]-Z[0]), 1e-9)
            ok = (u>=0)&(v>=0)&(u+v<=1)&(zz < s.z[c:d,a:b])
            s.img[c:d,a:b][ok] = np.array(color)*luz; s.z[c:d,a:b][ok] = zz[ok]
    def linea(s, a, b, color=ROJO, g=1):
        q = s.cam([a, b])
        if (q[:,2] < .1).all(): return
        for i in (0, 1):
            if q[i,2] < .1: q[i] = q[i] + (q[1-i]-q[i])*(.1-q[i,2])/(q[1-i,2]-q[i,2])
        P = np.c_[s.w/2+s.k*q[:,0]/q[:,2], s.h/2-s.k*q[:,1]/q[:,2]]
        n = int(min(np.abs(P[1]-P[0]).max()+2, 6000)); t = np.linspace(0, 1, n)
        X, Y = (P[0]+(P[1]-P[0])*t[:,None]).astype(int).T; zz = 1/(1/q[0,2]+(1/q[1,2]-1/q[0,2])*t)
        for dx in range(g):
            for dy in range(g):
                x, y = X+dx, Y+dy; ok = (x>=0)&(x<s.w)&(y>=0)&(y<s.h); x, y, z = x[ok], y[ok], zz[ok]
                ve = z < s.z[y,x]*1.004+.15; s.img[y[ve],x[ve]] = color
    def prisma(s, abajo, arriba, color, aristas=None, tapa=None):
        n = len(abajo)
        for i in range(n):
            j = (i+1) % n; s.cara([abajo[i], abajo[j], arriba[j], arriba[i]], color)
        s.cara(arriba, tapa or color); s.cara(abajo, color)
        if aristas:
            for i in range(n):
                j = (i+1) % n
                s.linea(arriba[i], arriba[j], aristas, 2); s.linea(abajo[i], arriba[i], aristas, 2); s.linea(abajo[i], abajo[j], aristas, 2)
    def caja(s, x0, x1, y0, y1, z0, z1, color, ar=None):
        q = [(x0,z0),(x1,z0),(x1,z1),(x0,z1)]
        s.prisma([(x,y0,z) for x,z in q], [(x,y1,z) for x,z in q], color, ar)

def casco(l, modelo):
    c = W/2
    if modelo == 'A':    # cuña: la proa se cierra en punta y el puente va a popa
        borde = [(c,-95),(W+7,0),(W+16,L+8),(W+8,L+26),(-8,L+26),(-16,L+8),(-7,0)]
        l.prisma([(c+(x-c)*.55,-26,z*.93+12) for x,z in borde], [(x,-.4,z) for x,z in borde], CASCO, METAL)
        l.caja(c-18,c+18,-.4,12,L+4,L+24,OSCURO,METAL); l.caja(c-9,c+9,12,22,L+8,L+20,OSCURO,METAL); l.caja(c-22,c+22,22,28,L+10,L+18,CASCO,METAL)
        motores = [(c+d,-12,7) for d in (-24,0,24)]; fin = L+26
    elif modelo == 'B':  # portaaviones: cubierta ancha de proa chata, con la isla a un lado
        borde = [(8,-34),(W-8,-34),(W+8,-10),(W+8,L*.45),(W+20,L*.52),(W+20,L*.8),(W+8,L*.87),(W+8,L+16),(-8,L+16),(-8,-10)]
        l.prisma([(c+(x-c)*.5,-22,z*.96+5) for x,z in borde], [(x,-.4,z) for x,z in borde], CASCO, METAL)
        l.caja(W+9,W+18,-.4,16,L*.56,L*.74,OSCURO,METAL); l.caja(W+10,W+17,16,24,L*.6,L*.68,OSCURO,METAL); l.caja(W+13,W+14,24,38,L*.63,L*.64,METAL)
        for x in range(10, W-6, 8): l.cara([(x,-.3,-28),(x+3,-.3,-28),(x+3,-.3,-6),(x,-.3,-6)], (230,190,70), True)
        motores = [(c+d,-11,6) for d in (-18,-6,6,18)]; fin = L+16
    else:                # crucero: casco por módulos, proa de doble horquilla y motores en góndolas
        for i in range(4):
            l.caja(-6-3*(i%2),W+6+3*(i%2),-16-4*(i%2),-.4,i*60-4*(i==0),i*60+60,CASCO if i%2 else OSCURO,METAL)
        for x0,x1 in ((-4,20),(W-20,W+4)):
            b = [(x0,-60),(x1,-60),(x1+(4 if x0<0 else 0),-4),(x0-(0 if x0<0 else 4),-4)]
            l.prisma([(x,-13,z) for x,z in b],[(x,-1,z) for x,z in b],CASCO,METAL)
        for x in (-30,W+12):
            l.caja(x,x+18,-20,-4,L*.62,L+24,CASCO,METAL); l.caja(min(x+18,W+4),max(x,-4),-14,-8,L*.7,L*.85,OSCURO,METAL)
        motores = [(-21,-12,7),(W+21,-12,7)]; fin = L+24
    for x,y,r in motores:
        a = np.linspace(0, 2*np.pi, 13)[:-1]
        for k,col in ((1.25,OSCURO),(1,AZUL),(.6,(235,250,255))):
            l.cara([(x+k*r*np.cos(t), y+k*r*np.sin(t), fin+.6-k*.3) for t in a], col, True)

def escena(modelo, w, h, ojo, mira, fov, g=1):
    l = Lienzo(w, h, ojo, mira, fov); casco(l, modelo)
    l.cara([(0,0,0),(W,0,0),(W,0,L),(0,0,L)], SUELO)
    for x0,x1,z0,z1,a in cajas():
        l.caja(x0,x1,0,a,z0,z1,ROSA)
    for x0,x1,z0,z1,a in cajas():
        q = [(x0,z0),(x1,z0),(x1,z1),(x0,z1)]
        for i in range(4):
            (x,z),(u,v) = q[i],q[(i+1)%4]; l.linea((x,a,z),(u,a,v),ROJO,g); l.linea((x,0,z),(x,a,z),ROJO,g)
    for a,b in (((0,0),(W,0)),((W,0),(W,L)),((W,L),(0,L)),((0,L),(0,0))): l.linea((a[0],.1,a[1]),(b[0],.1,b[1]),AZUL,2)
    # Las cuatro Torres, en los bordes.
    for x,z in ((W/2,-2.2),(W/2,L+2.2),(-2.2,L/2),(W+2.2,L/2)): l.caja(x-1.3,x+1.3,4,15.2,z-1.3,z+1.3,METAL,(200,210,225)); l.caja(x-.8,x+.8,15.2,16.5,z-.8,z+.8,ROJO)
    return Image.fromarray(l.img.clip(0,255).astype('uint8')).resize((w//2,h//2), Image.LANCZOS)

F = lambda n: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', n)
if __name__ == '__main__':
    nombres = {'A':'A  Destructor: proa en punta y puente a popa','B':'B  Portaaviones: proa chata, con pista y la isla a un lado','C':'C  Crucero: casco por módulos, proa doble y motores en góndolas'}
    hoja = Image.new('RGB', (1800, 2010), (16,18,24)); d = ImageDraw.Draw(hoja)
    for i,(m,t) in enumerate(nombres.items()):
        y = 15+495*i; d.text((20,y), t, font=F(26), fill=(255,255,255))
        hoja.paste(escena(m,1740,880,(-200,125,-105),(26,-12,80),50), (20,y+40))
        hoja.paste(escena(m,1740,880,(-175,120,385),(24,-12,125),50), (910,y+40))
    d.text((20,1500), 'Jugando: a la altura de los muros, y por encima de los edificios', font=F(26), fill=(255,255,255))
    hoja.paste(escena('A',1740,880,(23,9.5,236),(27,6,180),75,2), (20,1540))
    hoja.paste(escena('A',1740,880,(30,24,236),(30,3,130),70,2), (910,1540))
    hoja.save(sys.argv[2])
