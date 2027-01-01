p='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/esc/src/mundo.rs'
s=open(p).read(); a='                "orto" => {'
assert s.count(a)==1
s=s.replace(a,'''                "lanza" => { let mut e = Enemigo::lanzacohetes([v[1].parse().unwrap(), 6], &c, &self.tablero);
                    if v.len() > 3 { if v[3] != "0" { e.danar_canon(1000); } }
                    if v.len() > 2 { let t = e.cuerpo.solido.total() as f32 * c.clases[4].dureza as f32; for _ in 0..(t * n(v[2])) as usize { if let Some(k) = e.encajar(1) { for _ in 0..k { let p = e.cuerpo.centro(); e.cuerpo.perder([0.0, 0.0, 1.0], p); } } } } e }
'''+a)
s=s.replace('"torre" => e.cuerpo.marco.is_some() && e.tipo.vigila()','"torre" => e.cuerpo.marco.is_some() && e.tipo == Tipo::Ortoedro, "cohetes" => e.cuerpo.marco.is_some() && e.tipo == Tipo::Lanzacohetes')
open(p,'w').write(s)
s=open(p).read(); a='let mut e = Enemigo::torre([v[1].parse().unwrap(), 10], &c, &self.tablero);'
assert s.count(a)==1
s=s.replace(a,a+' if v.len() > 4 && v[4] == "rota" { e.danar_canon(1000); }')
open(p,'w').write(s)
