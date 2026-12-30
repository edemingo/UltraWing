import numpy as np
from modelo import *
from PIL import Image
def filos(T,k):
    d={}
    N=np.cross(T[:,1]-T[:,0],T[:,2]-T[:,0]); N/=np.linalg.norm(N,axis=1)[:,None]+1e-12
    for i,t in enumerate(T):
        r=[tuple(np.round(p,4)) for p in t]
        for a in range(3): d.setdefault((k[i],*sorted((r[a],r[(a+1)%3]))),[]).append((i,a))
    liso=np.zeros((len(T),3),bool)  # arista a->a+1
    for v in d.values():
        if len(v)==2 and N[v[0][0]]@N[v[1][0]]>.97:
            for i,a in v: liso[i,a]=True
    return N,liso
def pinta(T,c,k,ojo,mira,W=900,H=700,fov=30,fondo=(17,18,23),ss=2,colores=None):
    W*=ss;H*=ss; ojo,mira=np.array(ojo,float),np.array(mira,float)
    z=mira-ojo; z/=np.linalg.norm(z); x=np.cross(z,[0,1,0]); x/=np.linalg.norm(x); y=np.cross(x,z)
    N,liso=filos(T,k); foco=H/2/np.tan(np.radians(fov/2))
    P=(T-ojo)@np.stack([x,y,z],1); X=W/2+foco*P[...,0]/P[...,2]; Y=H/2-foco*P[...,1]/P[...,2]; I=1/P[...,2]
    img=np.ones((H,W,3))*np.array(fondo)/255; zb=np.zeros((H,W))
    L1=np.array([.45,.8,.55]); L1/=np.linalg.norm(L1); L2=np.array([-.8,.2,.3]); L2/=np.linalg.norm(L2)
    base=TONOS if colores is None else colores
    for i in range(len(T)):
        if N[i]@(T[i,0]-ojo)>=0 : continue
        a,b,d=[(X[i,j],Y[i,j]) for j in range(3)]
        x0,x1=max(int(X[i].min()),0),min(int(X[i].max())+2,W); y0,y1=max(int(Y[i].min()),0),min(int(Y[i].max())+2,H)
        if x0>=x1 or y0>=y1: continue
        A=(b[0]-a[0])*(d[1]-a[1])-(d[0]-a[0])*(b[1]-a[1])
        if abs(A)<1e-6: continue
        gx,gy=np.meshgrid(np.arange(x0,x1)+.5,np.arange(y0,y1)+.5)
        w1=((gx-a[0])*(d[1]-a[1])-(d[0]-a[0])*(gy-a[1]))/A; w2=((b[0]-a[0])*(gy-a[1])-(gx-a[0])*(b[1]-a[1]))/A; w0=1-w1-w2
        iz=w0*I[i,0]+w1*I[i,1]+w2*I[i,2]; ok=(w0>=-1e-6)&(w1>=-1e-6)&(w2>=-1e-6)&(iz>zb[y0:y1,x0:x1]+1e-7)
        if not ok.any(): continue
        col=base[c[i]]; luz=1 if c[i] in(5,7,8) else .30+.62*max(N[i]@L1,0)+.22*max(N[i]@L2,0)+.06*N[i][1]
        cc=np.clip(col*luz,0,1); px=np.repeat(cc[None],ok.sum(),0)
        # filo: distancia en píxeles a cada arista viva
        lad=[np.hypot(b[0]-a[0],b[1]-a[1]),np.hypot(d[0]-b[0],d[1]-b[1]),np.hypot(a[0]-d[0],a[1]-d[1])]
        for ar,(w,l) in enumerate(((w2,lad[0]),(w0,lad[1]),(w1,lad[2]))):
            if liso[i,ar]: continue
            q=(w[ok]*abs(A)/max(l,1e-6))<.9*ss; px[q]=np.clip(cc*.45+np.array([.40,.42,.50])*.75,0,1)
        img[y0:y1,x0:x1][ok]=px; zb[y0:y1,x0:x1][ok]=iz[ok]
    return Image.fromarray((np.clip(img,0,1)*255).astype('uint8')).resize((W//ss,H//ss),Image.LANCZOS)
