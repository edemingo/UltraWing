import sys
t=.5; o=[]
for p in sys.argv[1:]:
    k,*a=p.split(':')
    if k=='c': o+= [f'{t:.2f} en {a[0]} {a[1]} 0',f'{t+.08:.2f} en {a[0]} {a[1]} 1',f'{t+.16:.2f} en {a[0]} {a[1]} 0']; t+=.26
    elif k=='f': o.append(f'{t+.15:.2f} foto {a[0]}'); t+=.4
print(';'.join(o+[f'{t+.3:.2f} fin']))
