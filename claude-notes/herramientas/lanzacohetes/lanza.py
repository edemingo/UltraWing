from modelo import *
import modelo
OLIVA=np.array([[.47,.52,.30],[.64,.69,.43],[.29,.32,.20],[.10,.11,.10],[.80,.58,.18],[1,.30,.14],[.80,.82,.84],[.35,.80,1],[1,.72,.25],[.55,.55,.58]])
def octo(w,h,ch,z,x=0,y=0): return [(x+a,y+b,z) for a,b in [(-w+ch,-h),(w-ch,-h),(w,-h+ch),(w,h-ch),(w-ch,h),(-w+ch,h),(-w,h-ch),(-w,-h+ch)]]
def marco(m,z0,z1,w,h,ch,e,tono,g,x=0):
    A,B=octo(w,h,ch,z0,x),octo(w,h,ch,z1,x); a,b=octo(w-e,h-e,ch*.8,z0,x),octo(w-e,h-e,ch*.8,z1,x)
    for i in range(8):
        j=(i+1)%8; m.loft([a[i],A[i],A[j],a[j]],[b[i],B[i],B[j],b[j]],tono,g)
def cohete(m,x,y,z,r,g,punta=5,largo=.28):
    m.tubo(z-.1,z+.02,r*1.0,r*1.0,6,g,x,y,10); m.tubo(z+.02,z+largo*.6,r,r*.72,punta,g,x,y,10); m.tubo(z+largo*.6,z+largo,r*.72,r*.18,punta,g,x,y,10)
def vacio(m,x,y,z,r,g): m.tubo(z,z+.012,r,r,3,g,x,y,10)
def cabeza(m,x,w,h,z0,z1,filas,r,g='c',lleno=True,ch=.2,fuera=1,cuna=False):
    """filas: lista de (y, [xs])"""
    if cuna:
        m.loft(octo(w*.72,h*.7,ch*.7,z0,x),octo(w,h,ch,z0+(z1-z0)*.45,x),0,g); m.loft(octo(w,h,ch,z0+(z1-z0)*.45,x),octo(w,h,ch,z1-.2,x),0,g)
    else:
        m.loft(octo(w*.86,h*.86,ch*.9,z0,x),octo(w*.95,h*.95,ch,z0+.2,x),2,g); m.loft(octo(w*.95,h*.95,ch,z0+.2,x),octo(w*.95,h*.95,ch,z1-.2,x),0,g)
    marco(m,z1-.24,z1+.06,w*1.07,h*1.07,ch*1.1,.12,1,g,x)
    m.loft(octo(w*.97,h*.97,ch,z1-.2,x),octo(w*.97,h*.97,ch,z1-.08,x),2,g)
    for y,xs in filas:
        for a in xs: (cohete if lleno else vacio)(m,x+a,y,z1-.07,r,g)
    # planchas de los costados y del techo
    s=fuera; X=x+s*w*(1.0 if cuna else .95)
    c=lambda a,b,c0,d,e,f,t: m.caja(min(a,b),max(a,b),c0,d,e,f,t,g)
    L=z1-z0
    c(X-s*.03,X+s*.04,-h*.1,h*.55,z0+L*(.5 if cuna else .42),z1-.42,1)
    for k in range(0 if cuna else 4): c(X-s*.03,X+s*.05,-h*.62,-h*.18,z0+.28+k*.16,z0+.36+k*.16,2)
    c(x-w*.5,x+w*.5,h*.9,h*1.0+.03,z0+L*.35,z1-.45,1)
    c(x-w*.34,x+w*.34,h*.9,h*1.0+.05,z1-.42,z1-.33,4)
    # toberas de detrás
    for a in(-.4,.4):
        for b in(-.35,.35): m.tubo(z0-.09,z0+.02,r*1.1,r*.9,3,g,x+a*w*(.75 if cuna else 1),b*h*(.8 if cuna else 1),10)
def pata(m,ang,tramos,g='b'):
    """tramos: (radio, y, ancho, grueso, tono)"""
    d=np.array([sin(ang),0,cos(ang)]); l=np.array([cos(ang),0,-sin(ang)])
    def sec(r,y,w,t): 
        p=d*r+np.array([0,y,0]); return [p-l*w-[0,t,0],p+l*w-[0,t,0],p+l*w*.8+[0,t,0],p-l*w*.8+[0,t,0]]
    for a,b in zip(tramos,tramos[1:]): m.loft(sec(*a[:4]),sec(*b[:4]),b[4],g)
def pie(m,ang,r,w,l,g='b'):
    d=np.array([sin(ang),0,cos(ang)]); q=np.array([cos(ang),0,-sin(ang)])
    f=lambda y,k:[d*(r-l*k)+q*w*k+[0,y,0],d*(r+l*k)+q*w*k*.7+[0,y,0],d*(r+l*k)-q*w*k*.7+[0,y,0],d*(r-l*k)-q*w*k+[0,y,0]]
    m.loft(f(0,1),f(.13,.85),1,g)
def salva(m,x,filas,g='c',n=5,z=3.2,paso=1.75):
    pts=[(a,y) for y,xs in filas for a in xs][:n]
    for i,(a,y) in enumerate(pts):
        zz=z+paso*(n-1-i); k=max(0,1-zz/16)
        X,Y=x*k+a*k,y*k
        m.tubo(zz-.45,zz+.2,.1,.1,6,g,X,Y,8); m.tubo(zz+.2,zz+.5,.1,.02,5,g,X,Y,8)
        for q in range(4):
            t=q*pi/2+pi/4; m.loft([(X+cos(t)*.08,Y+sin(t)*.08,zz-.45),(X+cos(t+.15)*.08,Y+sin(t+.15)*.08,zz-.45),(X+cos(t)*.24,Y+sin(t)*.24,zz-.45)],[(X+cos(t)*.08,Y+sin(t)*.08,zz-.15),(X+cos(t+.15)*.08,Y+sin(t+.15)*.08,zz-.15),(X+cos(t)*.1,Y+sin(t)*.1,zz-.2)],1,g)
        m.tubo(zz-.95,zz-.45,.02,.1,8,g,X,Y,8)
        for h in range(2): m.tubo(zz-1.25-h*.22,zz-1.12-h*.22,.07-.02*h,.07-.02*h,9,g,X,Y,8)
F4=[(.42,(-.36,.0,.36)),(.14,(-.18,.18)),(-.14,(-.36,0,.36)),(-.42,(-.18,.18))]
def A(tira=False):
    m=M(); g='t'
    m.prisma(.42,.78,1.05,1.12,2,'b'); m.prisma(.78,.9,1.0,.96,3,'b')
    for k in range(4):
        a=pi/4+k*pi/2; pata(m,a,[(.8,.62,.34,.17,0),(1.35,.66,.32,.15,0),(1.95,.34,.2,.1,1),(2.25,.12,.18,.06,2)]); pie(m,a,2.4,.32,.34)
        pata(m,a,[(1.1,.84,.14,.03,1),(1.4,.82,.12,.03,1)])
    m.prisma(.9,1.08,1.08,1.08,0,g); m.prisma(1.08,1.16,.98,.98,1,g)
    for s in(1,-1): m.perfil([(.55,1.1),(.42,1.95),(.1,2.25),(-.4,2.2),(-.6,1.1)],s*.34,s*.5,0,g,.05)
    m.caja(-.36,.36,1.14,1.7,-.5,.38,3,g)
    for x in(-.24,-.08,.08,.24): m.prisma(1.16,1.62,.05,.05,6,g,8,x,.42)
    m.tubo(.2,.5,.25,.25,6,g,0,1.9,16); m.tubo(.5,.53,.19,.19,5,g,0,1.9,16)
    m.tubo(-.42,.2,.3,.3,2,g,0,1.9,12)
    m.loft([(-.5,0+0,.14),(-.5,.14,0),(-.5,0,-.14),(-.5,-.14,0)],[(.5,0,.14),(.5,.14,0),(.5,0,-.14),(.5,-.14,0)],3,'c')
    for s in(1,-1): cabeza(m,s*1.12,.62,.68,-1.25,1.05,F4,.13,fuera=s,lleno=not(tira and s>0))
    if tira: salva(m,1.12,F4)
    return m,(0,1.95,-.05),'A'
F5=[(.62-.31*i,(-.17,.17)) for i in range(5)]
def B(tira=False):
    m=M(); g='t'
    m.prisma(1.25,1.5,.55,.62,2,'b'); m.prisma(1.5,1.62,.52,.52,3,'b'); m.prisma(.85,1.25,.2,.34,3,'b')
    for k in range(3):
        a=pi/3+k*2*pi/3; pata(m,a,[(.35,1.36,.2,.13,0),(.95,1.3,.18,.12,0),(1.75,.35,.12,.08,1),(1.95,.12,.12,.05,2)]); pie(m,a,2.05,.26,.28)
        pata(m,a,[(.15,.95,.06,.04,6),(1.25,.86,.05,.04,6)])
    m.prisma(1.62,1.78,.62,.62,0,g); m.caja(-.2,.2,1.75,2.75,-.32,.24,2,g,ch=.06)
    m.caja(-.26,.26,2.7,3.0,-.42,.34,0,g,ch=.08); m.tubo(.3,.42,.13,.13,5,g,0,2.85,12); m.prisma(3.0,3.55,.025,.012,6,g,6,-.12,-.25)
    m.loft([(-.4,0,.12),(-.4,.12,0),(-.4,0,-.12),(-.4,-.12,0)],[(.4,0,.12),(.4,.12,0),(.4,0,-.12),(.4,-.12,0)],3,'c')
    for s in(1,-1): cabeza(m,s*.74,.4,.86,-1.0,.85,F5,.115,fuera=s,ch=.14,lleno=not(tira and s>0))
    if tira: salva(m,.74,F5)
    return m,(0,2.35,-.05),'B'
F2=[(.18,[-.62+.31*i for i in range(5)]),(-.18,[-.62+.31*i for i in range(5)])]
def C(tira=False):
    m=M(); g='t'
    m.prisma(.3,.62,1.2,1.25,2,'b'); m.prisma(.62,.72,1.05,1.05,3,'b')
    for k in range(4):
        a=pi/4+k*pi/2; pata(m,a,[(.95,.46,.42,.16,0),(1.5,.44,.4,.15,0),(2.0,.2,.3,.09,1),(2.2,.1,.28,.05,2)]); pie(m,a,2.3,.42,.3)
    m.prisma(.72,.88,1.15,1.15,0,g)
    m.caja(-.4,.4,.86,1.75,-.85,.5,2,g,ch=.12)
    m.loft([(-.34,.95,.48),(.34,.95,.48),(.3,1.7,.48),(-.3,1.7,.48)],[(-.24,1.05,.85),(.24,1.05,.85),(.2,1.4,.72),(-.2,1.4,.72)],0,g)
    m.loft([(-.15,1.16,.8),(.15,1.16,.8),(.13,1.3,.76),(-.13,1.3,.76)],[(-.15,1.16,.85),(.15,1.16,.85),(.13,1.3,.81),(-.13,1.3,.81)],5,g)
    m.caja(-.44,.44,1.62,1.95,-1.0,.15,0,g,ch=.1); m.caja(-.28,.28,1.92,2.0,-.85,.0,1,g)
    m.loft([(-.6,0,.14),(-.6,.14,0),(-.6,0,-.14),(-.6,-.14,0)],[(.6,0,.14),(.6,.14,0),(.6,0,-.14),(.6,-.14,0)],3,'c')
    for s in(1,-1):
        cabeza(m,s*1.42,.86,.44,-1.3,1.05,F2,.125,fuera=s,ch=.13,cuna=True,lleno=not(tira and s>0))
        m.perfil([(.62,-.42),(.5,-.42),(.1,.42),(.22,.42)],s*2.26,s*2.31,4,'c')
    if tira: salva(m,1.42,F2)
    return m,(0,1.5,-.05),'C'
def vieja(tira=False): return modelo.C()
