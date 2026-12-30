from pinta import *
for f in(A,B,C):
    m,p,n=f(); T=np.array(m.t); k=np.array([x[1] for x in m.g]); _,l=filos(T,k); print(n,montar(f)[0][...,1].max(),len(T))
    with open(n+'.txt','w') as o:
        for t,c,(g,_),li in zip(T,m.c,m.g,l):
            o.write(' '.join('%.4f'%v for v in t.ravel())+f" {c} {'btc'.index(g)} {int(li[1])} {int(li[2])} {int(li[0])} {p[1]} {p[2]}\n")
