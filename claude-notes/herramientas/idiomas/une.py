# Junta la traducción de un idioma con las claves y las notas del español: une.py fr fr-FR cabecera.txt
import sys,re
S='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/idi/'; U='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/languages/'
c,cod=sys.argv[1:3]; V={}
for f in (c+'1.txt',c+'2.txt'):
    for l in open(S+f).read().splitlines():
        n,t=l.split('|',1); assert int(n) not in V,n; V[int(n)]=t.strip()
faltan=[n for n in range(1,739) if n not in V]; assert not faltan,faltan
cab,*tit=open(S+c+'0.txt').read().rstrip('\n').split('\n@\n'); tit=tit[0].splitlines()
o=cab+'\n'; n=0; k=0
L=open(U+'es-ES.txt').read().split('\n\n',1)[1].splitlines(); E=0
for l in L:
    if l.startswith('# '): o+='# '+tit[k]+'\n'; k+=1
    elif ' = ' in l:
        n+=1; cl,es=l.split(' = ',1); v=V.get(n,es)
        if es.count('{}')!=v.count('{}') or es.count('\\n')!=v.count('\\n'): print('MAL',n,cl); E=1
        if v==es and n<739: print('igual',n,es)
        o+=cl+' = '+v+'\n'
    else: o+='\n'
assert k==len(tit),(k,len(tit)); assert not E
open(U+cod+'.txt','w').write(o.replace('@@','\n').rstrip('\n')+'\n'); print(cod,n)
