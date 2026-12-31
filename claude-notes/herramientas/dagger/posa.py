# POSA=1: los cazas y los aerodeslizadores quietos; SINCASCO=1: sin la nave capital ni sus luces
E='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/esc/src/'
s=open(E+'caza.rs').read(); i=s.index('    pub fn volar('); j=s.index('-> V3 {\n',i)+8
s=s[:j]+'        if std::env::var("POSA").is_ok() { return desde; }\n'+s[j:]; open(E+'caza.rs','w').write(s)
t=open(E+'escena.rs').read(); q='std::env::var("SINCASCO").is_err()'
for a,b in [('            if entera {\n                // Primero','            if entera && %s {\n                // Primero'%q),('    luz_de_los_hangares(&mut malla, mundo, camara);\n','    if %s { luz_de_los_hangares(&mut malla, mundo, camara); }\n'%q),('luz_de_objetivos(&mut malla, mundo, camara, color_objetivos);','if %s { luz_de_objetivos(&mut malla, mundo, camara, color_objetivos); }'%q)]:
    assert t.count(a)==1,a; t=t.replace(a,b)
open(E+'escena.rs','w').write(t)
s=open(E+'aerodeslizador.rs').read()
for f in ('    pub fn volar(','    pub fn volar_por_fuera('):
    i=s.index(f); j=s.index('-> V3 {\n',i)+8; s=s[:j]+'        if std::env::var("POSA").is_ok() { return desde; }\n'+s[j:]
open(E+'aerodeslizador.rs','w').write(s)
