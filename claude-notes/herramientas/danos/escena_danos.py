# En la copia de las capturas: DANO=0..1 pone daño a todos, con los impactos por el lado de la camara; POSA congela al mecha
S='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/'
t=open(S+'dan/pon.py').read(); i=t.index("\nm=S+'esc/src/mecha.rs'"); j=t.index("\nm=S+'esc/src/escena.rs'; s=open(m).read(); a='        let pintor")
exec(t[i:j])
m=S+'esc/src/escena.rs'; s=open(m).read(); a='        let pintor = Arc::clone(&self.pintor);\n'
s=s.replace(a,'        let mut imagen = imagen;\n        if std::env::var("INVISIBLE").is_ok() { imagen.mechas.clear(); imagen.naves.clear(); imagen.torres.clear(); }\n'+a); open(m,'w').write(s)
m=S+'esc/src/mundo.rs'; s=open(m).read()
a='    fn poner_heridas(&mut self, segundos: f32) {\n'; assert s.count(a)==1
s=s.replace(a,a+'''        if let Ok(d) = std::env::var("DANO") {
            let hasta: f32 = d.parse().unwrap(); let d = (self.reloj * 1.2).min(hasta);
            let cam: Option<Vec<f32>> = std::env::var("CAM").ok().map(|c| c.split(',').map(|n| n.parse().unwrap()).collect());
            let yo = self.centro();
            let da = |h: &mut Heridas, c: V3, l: f32, azar: &mut Azar| {
                let hacia = match (&cam, std::env::var("SIGUE")) { (Some(n), Ok(_)) => [n[0], n[1], n[2]], (Some(n), _) => resta([n[0], n[1], n[2]], c), _ => resta(yo, c) };
                h.en(suma(c, suma(por(unitario(hacia), 0.8 * l), por(azar.flecha(), 0.9 * l))));
            };
            for e in &mut self.enemigos {
                let mut h = std::mem::take(&mut e.heridas); let c = e.cuerpo.centro();
                da(&mut h, c, if e.tipo.vigila() { 3.0 } else { 1.0 }, &mut self.azar);
                h.poner(d, 0, || Cuadro::de_enemigo(e)); h.mover(c, segundos); e.heridas = h;
            }
            for e in &mut self.corbetas { let mut h = std::mem::take(&mut e.heridas); da(&mut h, e.centro, 8.0, &mut self.azar); h.poner(d, 0, || Some(Cuadro::de_corbeta(e))); h.mover(e.centro, segundos); e.heridas = h; }
            if std::env::var("YOTB").is_ok() { let mut h = std::mem::take(&mut self.heridas); da(&mut h, yo, 1.0, &mut self.azar); h.poner(d, 0, || Some(Cuadro::del_jugador(self))); h.mover(yo, segundos); self.heridas = h; }
            return;
        }
'''); open(m,'w').write(s)
