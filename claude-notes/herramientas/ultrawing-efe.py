class F:
    def __init__(s,p): s.p=p; s.t=open(p).read()
    def r(s,a,b,n=1):
        assert s.t.count(a)==n,(s.p,s.t.count(a),a[:180]); s.t=s.t.replace(a,b); return s
    def c(s,d,h,nuevo=''):
        assert s.t.count(d)==1,(s.p,s.t.count(d),d[:120]); i=s.t.index(d); j=s.t.index(h,i+1); s.t=s.t[:i]+nuevo+s.t[j:]; return s
    def g(s): open(s.p,'w').write(s.t)
