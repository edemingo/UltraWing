# copia2.sh: copia.sh, y además LIMPIO, PARADA que orienta la nave, y START que no pasa por el hangar si no está HANGAR
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
V=$(sed -n "s/^version = //p" /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/Cargo.toml | head -1); sed -i "3s/.*/version = $V/" $S/esc/Cargo.toml
mkdir -p $S/esc/src/configurador; cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/configurador/*.rs $S/esc/src/configurador/
U=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing; mkdir -p $S/esc/src/mecha $S/esc/src/enemigos; cp $U/src/mecha/*.rs $S/esc/src/mecha/; cp $U/src/enemigos/*.rs $S/esc/src/enemigos/; rm -f $S/esc/src/tanque.rs; mkdir -p $S/esc/src/torre; cp $U/src/torre/*.rs $S/esc/src/torre/
mkdir -p $S/esc/src/disenos $S/esc/src/de_antes; cp $U/src/ventanas.rs $S/esc/src/; cp $U/src/disenos/*.rs $S/esc/src/disenos/; cp $U/src/de_antes/* $S/esc/src/de_antes/
mkdir -p $S/esc/src/corbetas; cp $U/src/corbetas/*.rs $S/esc/src/corbetas/
mkdir -p $S/esc/src/caza; cp $U/src/caza/*.rs $S/esc/src/caza/; cp $U/src/modelos/*.png $S/esc/src/modelos/
rm -f $S/esc/src/helicoptero.rs; mkdir -p $S/esc/src/aerodeslizador; cp $U/src/aerodeslizador/*.rs $S/esc/src/aerodeslizador/
rm -f $S/esc/src/modelos/{ala,xwing}.png; cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/letra.ttf $S/esc/src/
sed '/^touch src\/lib.rs; sh/,$d' $S/copia.sh > $S/copia_a.sh; sed -i "s/; touch src.lib.rs examples.captura.rs;.*//" $S/copia_a.sh; bash $S/copia_a.sh
cd $S/esc; python3 - <<'P'
import re
def c(p,pares):
    s=open(p).read()
    for a,b in pares:
        if a not in s: print("FALTA en",p,":",a[:70])
        s=s.replace(a,b,1)
    open(p,'w').write(s)
L='std::env::var("LIMPIO").is_ok()'
c('src/juego.rs',[("Some(Opcion::Seguir) if !self.empezada =>",'Some(Opcion::Seguir) if !self.empezada && std::env::var("HANGAR").is_ok() =>')])
c('src/mundo.rs',[('        let ficha = *config.ficha();\n        Self {','        let ficha = *config.ficha();\n        let mut m = Self {'),('c.velocidad)','c.velocidad_enemigos)'),('            self.volar(segundos, ordenes);','if std::env::var("PARADA").is_err() { self.volar(segundos, ordenes); } else { let a = self.tablero.arriba(self.centro()); self.nave.base = Base::RECTA; if a != ARRIBA { self.nave.base.poner([if a[0] < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0]); } self.nave.base.poner(a); self.cuerpo.solido.orientar(self.nave.giro()); }')])
c('src/escena.rs',[
("self.alza = v[1].to_radians();","self.alza = v[1].to_radians(); if %s { self.apertura = 40.0; }"%L),
("self.enemigos.iter().filter(|e| !e.tipo.vigila())" if False else "for e in mundo.enemigos.iter().filter(ligeros)","for e in mundo.enemigos.iter().filter(ligeros).filter(|_| !%s)"%L),
("    luz_de_objetivos(&mut malla, mundo, camara, color_objetivos);\n","    if !%s { luz_de_objetivos(&mut malla, mundo, camara, color_objetivos); }\n"%L),
("    let (mut senales, mut bocas) = (Vec::new(), Vec::new());\n","    let (mut senales, mut bocas) = (Vec::new(), Vec::new());\n    if %s { return malla; }\n"%L),
("    let estrellas = malla_estrellas(config.estrellas);\n","    if %s { return Default::default(); }\n    let estrellas = malla_estrellas(config.estrellas);\n"%L),
("dianas: malla_dianas(","dianas: if %s { Malla::default() } else { malla_dianas("%L),
("torres: estampas_de_torres(mundo, camara, zona.aspect_ratio(), &self.ventanas),","torres: if %s { Vec::new() } else { estampas_de_torres(mundo, camara, zona.aspect_ratio(), &self.ventanas) },"%L),
])
s=open('src/escena.rs').read()
i=s.index("{ malla_dianas("); j=s.index(")",i); s=s[:j+1]+" }"+s[j+1:]; open('src/escena.rs','w').write(s)
P
[ -n "$SINCOMPILAR" ] && exit 0; touch src/lib.rs; sh $S/c.sh build --example captura 2>&1 | grep -E "^error" -A9 | head -60; cp $S/tultra/debug/examples/captura $S/cap_v
