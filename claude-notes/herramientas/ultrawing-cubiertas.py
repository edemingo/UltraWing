"""Hace de un mapa cuadrado una cubierta cuatro veces más larga: el mapa a popa y tres tramos más, girados o
en espejo. python3 ultrawing-cubiertas.py carpeta_de_mapas_cuadrados carpeta_de_salida"""
import sys, os, glob
from ultrawing_mapa_leer import lee, D
GIRA = {'x':{'<':'>','>':'<'}, 'z':{'^':'v','v':'^'}, 't':{'<':'^','^':'<','>':'v','v':'>'}}
def mueve(p, op, n):
    k,c0,c1,f0,f1 = p; m = n*D-1; k = GIRA[op].get(k,k)
    if op=='x': return (k,m-c1,m-c0,f0,f1)
    if op=='z': return (k,c0,c1,m-f1,m-f0)
    return (k,f0,f1,c0,c1)
def transforma(P, ops, n):
    for op in ops: P=[mueve(p,op,n) for p in P]
    return P
NOMBRE = {'':'el mapa de siempre','x':'en espejo','z':'cabeza abajo','xz':'girado media vuelta','t':'traspuesto','tx':'girado un cuarto','tz':'girado un cuarto al otro lado','txz':'traspuesto y girado'}
def num(a,b):
    def h(x): return x//D+1, x%D+1
    (ha,sa),(hb,sb)=h(a),h(b)
    if sa==1 and sb==D: return f'{ha}' if ha==hb else f'{ha}-{hb}'
    return f'{ha}.{sa}' if a==b else f'{ha}.{sa}-{hb}.{sb}'
def quita(P, z):
    """Lo que queda fuera de un rectángulo. Un edificio no se parte: no puede tocarlo."""
    c0,c1,f0,f1=z; o=[]
    for p in P:
        k,a,b,c,d=p
        if a>c1 or b<c0 or c>f1 or d<f0: o.append(p); continue
        # Un acceso ya está libre.
        if k and k in '<>^v': o.append(p); continue
        if k=='b': return None
        if c<f0: o.append((k,a,b,c,f0-1))
        if d>f1: o.append((k,a,b,f1+1,d))
        x,y=max(c,f0),min(d,f1)
        if a<c0: o.append((k,a,c0-1,x,y))
        if b>c1: o.append((k,c1+1,b,x,y))
    return o
def lineas(ps):
    o,l=[], ''
    for p in ps:
        t=p[0]+num(*p[1:3])+','+num(*p[3:])
        if len(l)+len(t)>95: o.append(l); l=''
        l+=(' ' if l else '')+t
    return o+[l] if l else o
def cubierta(f):
    n,L=lee(f); P=[p for l in L if isinstance(l,list) for p in l]
    cab=[l for l in L if isinstance(l,str)]; v=lambda k: int(next(l for l in cab if l.startswith(k)).split('=')[1])
    mitad=(n//2)*D; pista=((mitad-2*D),(mitad+3*D-1),(n-9)*D,n*D-1)
    # A popa, el mapa de siempre si deja sitio para la pista; si no, el primero que lo deje.
    popa=next((o for o in ('','x','z','xz','t','tx','tz','txz') if quita(transforma(P,o,n),pista) is not None),None)
    if popa is None: raise SystemExit(f+': ningún giro deja sitio para la pista')
    otros=[o for o in ('tx','xz','t','z','tz','x','txz','') if o!=popa]
    i=v('cazas')%2; ops=[otros[i],otros[i+1],otros[i+2],popa]
    if popa and '' not in ops: ops[0]=''
    nombre=cab[0].split(':',1)[1].split('.')[0].strip(); nivel=cab[0].split()[2].rstrip(':')
    o=[f'# Nivel {nivel}: {nombre}. '+('Aquí también valen los parámetros de ultrawing.conf (nombre = valor).' if nivel=='1' and 'default' in f else 'Se lee como '+('mapa1.txt.' if 'default' in f else 'levels/default/mapa1.txt.')),
       f'horizontales = {n}',f'verticales = {4*n}','','# Enemigos de este nivel']+[f'{k} = {2*v(k)}' for k in ('helicopteros','tanques','cazas')]+['']
    if nivel=='1' and 'default' in f:
        a=cab.index(next(l for l in cab if l.startswith('# Muros: columna'))); b=next(i for i in range(a,len(cab)) if cab[i]=='#'); o+=cab[a:b+1]
    o+=[f'# Es la cubierta de una nave: cuatro tramos de {n} x {n}, de proa a popa. La tuya sale junto a la popa, en',
        f'# {n//2+1},{4*n-3}, que tiene que quedar libre, y va hacia la proa.']
    for i,op in enumerate(ops):
        Q=transforma(P,op,n)
        if i==3: Q=quita(Q,pista)
        Q=[(k,a,b,c+i*n*D,d+i*n*D) for k,a,b,c,d in Q]
        o+=['',f'# Tramo {i+1}{["",", la proa"][i==0]}{["",", la popa"][i==3]}: {NOMBRE[op]}. Filas {i*n+1} a {(i+1)*n}']
        ed=[p for p in Q if p[0]=='b']; ac=[p for p in Q if p[0] and p[0] in '<>^v']
        for e in range(max(len(ed),len(ac))): o+=lineas(ed[e:e+1]+ac[e:e+1])
        o+=lineas([p for p in Q if p[0]==''])+lineas([p for p in Q if p[0]=='o'])
    return '\n'.join(o)+'\n', ops
if __name__=='__main__':
    for f in sorted(glob.glob(sys.argv[1]+'/*/mapa*.txt')):
        t,ops=cubierta(f); g=f.replace(sys.argv[1],sys.argv[2],1); os.makedirs(os.path.dirname(g),exist_ok=True); open(g,'w').write(t); print(g[-22:],ops)
