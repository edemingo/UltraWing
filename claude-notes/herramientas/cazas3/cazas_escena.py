# En la copia de las capturas: los cazas de ESCENA, con el modelo que se pide (caza:Aguijon)
p='src/mundo.rs'; s=open(p).read()
a='let mut e = Enemigo::new(Tipo::Caza, sitio(), &c);'; assert a in s
s=s.replace(a,'let suyo = crate::caza::MODELOS.into_iter().zip(&c.cazas).find(|(_, d)| d.proporcion > 0).unwrap().0; let mut e = Enemigo::de(Tipo::Caza, suyo, sitio(), &c);')
s=s.replace('crate::caza::Caza::new(n(v[4])','crate::caza::Caza::new(suyo, n(v[4])')
open(p,'w').write(s)
