import re,glob,sys
D=5
def tr(t):
    a,_,b=t.partition('-'); b=b or a
    def p(x,fin):
        h,_,s=x.partition('.'); h=int(h)
        return (h-1)*D+(int(s)-1 if s else (D-1 if fin else 0))
    return p(a,False),p(b,True)
def lee(f):
    n=None; L=[]; cab=[]
    for l in open(f):
        l=l.rstrip('\n')
        if l.startswith('horizontales'): n=int(l.split('=')[1])
        if not l or l[0]=='#' or '=' in l: L.append(l); continue
        fs=[]
        for t in l.split():
            m=re.match(r'([ob<>^v]?)(.*)',t); c,r=m[2].split(','); fs.append((m[1],*tr(c),*tr(r)))
        L.append(fs)
    return n,L
def reja(n,h,piezas):
    g=[bytearray(n*D) for _ in range(h*D)]
    # como el juego: bloques, luego accesos (tunel) ; 1 muro 2 edificio
    for k,c0,c1,f0,f1 in piezas:
        if k in ('','b'):
            for f in range(f0,f1+1):
                for c in range(c0,c1+1): g[f][c]=2 if k=='b' else 1
    for k,c0,c1,f0,f1 in piezas:
        if k and k in '<>^v':
            dx,dz={'<':(-1,0),'>':(1,0),'^':(0,-1),'v':(0,1)}[k]
            if dx: 
                c=c1+1 if dx>0 else c0-1
                while 0<=c<n*D and g[f0][c]==2:
                    for f in range(f0,f1+1): g[f][c]=3
                    c+=dx
            else:
                f=f1+1 if dz>0 else f0-1
                while 0<=f<h*D and g[f][c0]==2:
                    for c in range(c0,c1+1): g[f][c]=3
                    f+=dz
    return g
if __name__=='__main__':
    for f in sorted(glob.glob('levels/*/mapa*.txt')):
        n,L=lee(f); P=[p for l in L if isinstance(l,list) for p in l]; g=reja(n,n,P)
        lib=lambda s: sum(1 for x in s if x in(0,3))*100//len(s)
        print(f[7:],n,'libre borde N/S/O/E',lib(g[0]),lib(g[-1]),lib([r[0] for r in g]),lib([r[-1] for r in g]), 'lleno %d%%'%(sum(1 for r in g for x in r if x in(1,2))*100//(n*n*25)))
