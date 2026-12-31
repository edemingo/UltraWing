# ROTO=i,j SALE=tipo,hangar LLEVA=s TOCADOS=escudo,vida; HERIDO=n: las placas que ha perdido cada caza o aerodeslizador de ESCENA
p='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/esc/src/mundo.rs'; s=open(p).read()
s=s.replace("        m.escena();\n","        m.escena();\n        m.hangares_de_escena();\n",1)
s=s.replace("    fn escena(&mut self) {",'''    fn hangares_de_escena(&mut self) { let m = self;
            if let Ok(v) = std::env::var("ROTO") { for i in v.split(',') { let i: usize = i.parse().unwrap(); m.hangares[i].escudo = 0; let c = m.hangares[i].hangar.bulto()[0]; m.herir_hangar(i, 1000, c); if std::env::var("FRIO").is_ok() { m.particulas.clear(); m.destellos.clear(); m.cascotes.clear(); } } }
            if let Ok(v) = std::env::var("SALE") { let v: Vec<usize> = v.split(',').map(|n| n.parse().unwrap()).collect(); m.sacar(TIPOS[v[0]], v[1]); let quieto = std::env::var("LLEVA").map_or(0.0, |n| n.parse().unwrap()); for _ in 0..(quieto * 60.0) as usize { let t = &m.tablero; m.enemigos.last_mut().unwrap().avanzar(1.0 / 60.0, t, None, &Vec::new(), &mut Azar::new()); } }
            if let Ok(v) = std::env::var("TOCADOS") { let v: Vec<usize> = v.split(',').map(|n| n.parse().unwrap()).collect(); for h in &mut m.hangares { (h.escudo, h.vida, h.tocado) = (v[0], v[1], 0.0); } }
            if let Ok(n) = std::env::var("HERIDO") { for e in m.enemigos.iter_mut().filter(|e| e.caza.is_some() || e.aerodeslizador.is_some()) { for _ in 0..n.parse::<usize>().unwrap() { let c = e.cuerpo.centro(); e.cuerpo.perder([0.3, 0.2, -1.0], suma(c, [0.2, 0.1, -0.5])); } } }
    }
    fn escena(&mut self) {''',1)
open(p,'w').write(s)
