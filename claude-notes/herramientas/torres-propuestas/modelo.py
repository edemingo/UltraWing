import numpy as np
from math import *
# tonos: 0 cuerpo 1 claro 2 oscuro 3 negro 4 ocre 5 rojo(luz) 6 blanco 7 luz azul
TONOS=np.array([[.50,.50,.60],[.72,.72,.80],[.33,.32,.38],[.13,.13,.16],[.78,.55,.18],[1,.22,.16],[.92,.92,.95],[.35,.80,1]])
class M:
    def __init__(s): s.t=[]; s.c=[]; s.g=[]; s.n=0
    def caras(s,caras,tono,grupo):
        """caras de una pieza convexa: listas de puntos"""
        cen=np.mean([p for c in caras for p in c],axis=0)
        s.n+=1
        for c in caras:
            c=[np.array(p,float) for p in c]
            nn=sum((np.cross(c[i]-c[0],c[i+1]-c[0]) for i in range(1,len(c)-1)),np.zeros(3))
            if np.linalg.norm(nn)<1e-9: continue
            if np.dot(nn,np.mean(c,axis=0)-cen)<0: c=c[::-1]
            for i in range(1,len(c)-1):
                s.t.append([c[0],c[i],c[i+1]]); s.c.append(tono); s.g.append((grupo,s.n))
    def loft(s,a,b,tono,g):
        n=len(a); s.caras([a,b]+[[a[i],a[(i+1)%n],b[(i+1)%n],b[i]] for i in range(n)],tono,g)
    def prisma(s,y0,y1,r0,r1,tono,g,n=20,cx=0,cz=0):
        f=lambda y,r:[(cx+r*sin(2*pi*(i+.5)/n),y,cz+r*cos(2*pi*(i+.5)/n)) for i in range(n)]
        s.loft(f(y0,r0),f(y1,r1),tono,g)
    def tubo(s,z0,z1,r0,r1,tono,g,x=0,y=0,n=16):
        f=lambda z,r:[(x+r*cos(2*pi*(i+.5)/n),y+r*sin(2*pi*(i+.5)/n),z) for i in range(n)]
        s.loft(f(z0,r0),f(z1,r1),tono,g)
    def anillo(s,z0,z1,r,R,tono,g,x=0,y=0,n=16):
        """boca hueca"""
        f=lambda z,r,i:(x+r*cos(2*pi*(i+.5)/n),y+r*sin(2*pi*(i+.5)/n),z)
        for i in range(n):
            s.loft([f(z0,r,i),f(z0,R,i),f(z0,R,i+1),f(z0,r,i+1)],[f(z1,r,i),f(z1,R,i),f(z1,R,i+1),f(z1,r,i+1)],tono,g)
    def caja(s,x0,x1,y0,y1,z0,z1,tono,g,ch=0,cim=0,atras=0,frente=0):
        """ch: chaflán de las 4 aristas a lo largo de z; cim: lo que se mete arriba en x"""
        def sec(z,m):
            a,b,c,d=x0+m,x1-m,y0+m,y1-m
            if ch: return [(a+ch,c,z),(b-ch,c,z),(b,c+ch,z),(b-cim,d-ch,z),(b-ch-cim,d,z),(a+ch+cim,d,z),(a+cim,d-ch,z),(a,c+ch,z)]
            return [(a,c,z),(b,c,z),(b-cim,d,z),(a+cim,d,z)]
        s.loft(sec(z0,atras),sec(z1,frente),tono,g)
    def perfil(s,zy,x0,x1,tono,g,mete=0):
        """perfil en (z,y) extruido de x0 (dentro) a x1 (fuera), encogido fuera"""
        c=np.mean(zy,axis=0)
        s.loft([(x0,y,z) for z,y in zy],[(x1,c[1]+(y-c[1])*(1-mete),c[0]+(z-c[0])*(1-mete)) for z,y in zy],tono,g)
def viga(m,lado,z0,z1,xa,xb,alto,y,g,tono=1,punta=(.7,.7)):
    a=[(lado*xa,y-alto,z0),(lado*xb,y-alto,z0),(lado*(xb+.05),y,z0),(lado*xb,y+alto,z0),(lado*xa,y+alto,z0)]
    p,q=punta
    b=[(lado*xa*q,y-alto*p,z1),(lado*xb*q,y-alto*p,z1),(lado*(xb+.05)*q,y,z1),(lado*xb*q,y+alto*p,z1),(lado*xa*q,y+alto*p,z1)]
    m.loft(a,b,tono,g)
    # marcas de los costados
    for k in range(3):
        f=.35+.18*k; z=z0+(z1-z0)*f; e=(xb+.05)*(1+(q-1)*f)
        m.caja(min(lado*(e-.03),lado*(e+.012)),max(lado*(e-.03),lado*(e+.012)),y-alto*.32,y+alto*.32,z-.03,z+.03,2,g)
def botes(m,x,y,z,g,n=4,paso=.2,tumba=0,ladeo=0):
    for i in range(n):
        zz=z+i*paso
        def aro(h,r): return [(x+ladeo*h+r*cos(2*pi*j/8),y+h,zz+tumba*h+r*sin(2*pi*j/8)) for j in range(8)]
        m.loft(aro(0,.07),aro(.24,.07),5,g); m.loft(aro(.24,.08),aro(.34,.07),6,g)
def base(m,h,r,g='b',luces=True,escalon=None):
    m.prisma(0,.32,r*1.28,r*1.2,2,g)
    m.prisma(.32,h-.3,r,r,0,g)
    if escalon: m.prisma(.32,h*escalon,r*1.14,r*1.1,0,g)
    m.prisma(h-.62,h-.5,r*1.03,r*1.03,3,g)
    m.prisma(h-.3,h,r*1.1,r*1.17,1,g)
    if luces:
        for i in range(0,20,5):
            a=2*pi*i/20; f=np.array([sin(a),0,cos(a)]); l=np.array([cos(a),0,-sin(a)]); R=r*cos(pi/20)
            for y in ([h*.62] if escalon else [h*.32,h*.58]):
                c=f*(R)+np.array([0,y,0]); w=r*.11
                q=lambda e:[c+f*e-l*w-[0,.17,0],c+f*e+l*w-[0,.17,0],c+f*e+l*w+[0,.17,0],c+f*e-l*w+[0,.17,0]]
                m.loft(q(-.02),q(.03),7,g)
def canon(m,y,largo,g='c',tubo=.2,xa=.24,xb=.44,alto=.27,x=0,cubierta=True,aros=6,z0=-.1):
    """origen en el muñón"""
    viga(m,1,z0,largo-.25,xa,xb,alto,0,g); viga(m,-1,z0,largo-.25,xa,xb,alto,0,g)
    m.tubo(.0,largo-.2,tubo,tubo*.82,3,g)
    a=.75; b=largo-.45
    for k in range(aros):
        z=a+(b-a)*k/(aros-1); r=tubo*(1.24-.2*k/(aros-1))
        m.tubo(z-.05,z+.05,r,r,1,g)
    w=xb*.7+.12; h=alto*.7+.08
    m.anillo(largo-.3,largo,tubo*.6,tubo*.95,2,g)
    # boca: marco alrededor del tubo
    for s in (1,-1):
        m.loft([(-w*.75,s*tubo*.7,largo-.36),(w*.75,s*tubo*.7,largo-.36),(w*.6,s*h,largo-.36),(-w*.6,s*h,largo-.36)],
               [(-w*.75,s*tubo*.7,largo-.04),(w*.75,s*tubo*.7,largo-.04),(w*.55,s*h*.9,largo-.04),(-w*.55,s*h*.9,largo-.04)],2,g)
        m.caja(min(s*tubo*.85,s*w),max(s*tubo*.85,s*w),-tubo*.75,tubo*.75,largo-.36,largo-.06,1,g)
    m.tubo(largo-.3,largo-.12,tubo*.58,tubo*.58,5,g)
    if cubierta:
        m.caja(-xb*.95,xb*.95,alto*.7,alto+.24,-.35,.62,0,g,cim=.1,frente=.03); m.caja(-xb*.6,xb*.6,alto+.2,alto+.28,-.25,.5,1,g)
def A():
    m=M(); H=4.26; base(m,H,1.0)
    g='t'; m.prisma(H,H+.16,.92,.92,3,g)
    m.caja(-.78,.78,H+.16,H+.62,-1.05,.75,2,g,ch=.1)
    m.loft([(-.55,H+.18,.7),(.55,H+.18,.7),(.55,H+.5,.7),(-.55,H+.5,.7)],[(-.4,H+.2,1.55),(.4,H+.2,1.55),(.4,H+.32,1.55),(-.4,H+.32,1.55)],3,g)
    for s in (1,-1):
        m.perfil([(1.0,H+.42),(.45,H+1.38),(-.45,H+1.5),(-.95,H+1.15),(-.95,H+.42)],s*.56,s*1.06,0,g,.1)
        m.perfil([(1.06,H+.4),(.93,H+.4),(.40,H+1.40),(.5,H+1.42)],s*.6,s*1.08,4,g)
        m.perfil([(.42,H+.78),(.42,H+.9),(.2,H+1.26),(.08,H+1.32),(-.36,H+1.36),(-.5,H+1.3),(-.74,H+1.06),(-.74,H+.86),(-.62,H+.72),(.3,H+.7)],s*1.0,s*1.1,1,g,.06)
        for z in(-.62,-.3): m.tubo(z-.04,z+.04,.05,.05,4,g,x=s*.8,y=H+.3,n=8)
    m.caja(-.62,.62,H+1.0,H+1.78,-1.45,-.38,0,g,ch=.12); m.caja(-.42,.42,H+1.74,H+1.84,-1.3,-.5,1,g)
    m.caja(-.74,.74,H+.62,H+1.02,-1.4,-.6,2,g,ch=.1)
    for s in(1,-1): botes(m,s*.52,H+1.68,-1.2,g,ladeo=s*.35)
    canon(m,0,3.0); return m,(0,H+1.05,.15),'A'
def B():
    m=M(); H=3.92; base(m,H,1.3,escalon=.42)
    g='t'; m.prisma(H,H+.18,1.2,1.2,3,g)
    m.caja(-1.0,1.0,H+.18,H+.7,-1.3,.95,2,g,ch=.14)
    for s in(1,-1):
        m.perfil([(1.45,H+.5),(.45,H+1.62),(-.75,H+1.75),(-1.25,H+1.3),(-1.25,H+.5)],s*.62,s*1.32,0,g,.12)
        m.perfil([(1.52,H+.48),(1.36,H+.48),(.4,H+1.64),(.52,H+1.66)],s*.66,s*1.34,4,g)
        m.perfil([(.75,H+.88),(.75,H+1.0),(.38,H+1.42),(.22,H+1.5),(-.56,H+1.56),(-.74,H+1.48),(-1.04,H+1.2),(-1.04,H+.96),(-.88,H+.8),(.6,H+.78)],s*1.24,s*1.38,1,g,.06)
        m.caja(min(s*1.0,s*1.2),max(s*1.0,s*1.2),H+.2,H+.5,-.9,.5,1,g)
    m.caja(-.72,.72,H+1.0,H+2.2,-1.75,-.62,0,g,ch=.18); m.caja(-.5,.5,H+2.16,H+2.27,-1.6,-.75,1,g)
    m.caja(-.9,.9,H+.6,H+1.15,-1.7,-.8,2,g,ch=.12)
    for s in(1,-1): botes(m,s*.62,H+2.02,-1.52,g,ladeo=s*.35,paso=.22)
    canon(m,0,3.7,tubo=.27,xa=.32,xb=.58,alto=.35,aros=7); return m,(0,H+1.2,.2),'B'
def C():
    m=M(); H=4.32; base(m,H,1.1)
    g='t'; m.prisma(H,H+.16,1.0,1.0,3,g)
    m.caja(-.5,.5,H+.16,H+1.5,-.95,.55,2,g,ch=.12)
    # caja central con su visor
    m.loft([(-.42,H+.5,.5),(.42,H+.5,.5),(.36,H+1.45,.5),(-.36,H+1.45,.5)],[(-.28,H+.62,.95),(.28,H+.62,.95),(.22,H+1.1,.8),(-.22,H+1.1,.8)],0,g)
    m.loft([(-.17,H+.76,.9),(.17,H+.76,.9),(.15,H+.92,.86),(-.15,H+.92,.86)],[(-.17,H+.76,.95),(.17,H+.76,.95),(.15,H+.92,.91),(-.15,H+.92,.91)],5,g)
    m.caja(-.58,.58,H+1.3,H+1.72,-1.25,.1,0,g,ch=.1); m.caja(-.4,.4,H+1.68,H+1.78,-1.1,-.05,1,g)
    for s in(1,-1):
        botes(m,s*.48,H+1.62,-1.0,g,ladeo=s*.35)
        m.caja(min(s*.45,s*.62),max(s*.45,s*.62),H+.6,H+1.2,-.35,.35,3,g)
    for s in(1,-1):
        sub=M(); canon(sub,0,2.7,tubo=.15,xa=.17,xb=.31,alto=.22,aros=6,z0=-.75)
        # blindaje en cuña, por fuera
        sub.perfil([(.85,-.3),(.3,.3),(-.55,.36),(-.8,.05),(-.8,-.3)],s*.3,s*.52,0,'c',.12)
        sub.perfil([(.9,-.32),(.77,-.32),(.25,.32),(.35,.33)],s*.32,s*.54,4,'c')
        n=m.n
        for t,c,(gg,k) in zip(sub.t,sub.c,sub.g):
            m.t.append([p+[s*.92,0,0] for p in t]); m.c.append(c); m.g.append((gg,k+n))
        m.n+=sub.n
    return m,(0,H+.95,0),'C'
def montar(f,guin=0,alza=0):
    m,p,n=f(); T=np.array(m.t); g=np.array([x[0] for x in m.g]); k=np.array([x[1] for x in m.g]); c=np.array(m.c)
    q=g=='c'; ca,sa=cos(alza),sin(alza)
    v=T[q]; T[q]=np.stack([v[...,0],v[...,1]*ca+v[...,2]*sa,-v[...,1]*sa+v[...,2]*ca],-1)+p
    q=g!='b'; cg,sg=cos(guin),sin(guin); v=T[q]
    T[q]=np.stack([v[...,0]*cg+v[...,2]*sg,v[...,1],-v[...,0]*sg+v[...,2]*cg],-1)
    return T,c,k,g
