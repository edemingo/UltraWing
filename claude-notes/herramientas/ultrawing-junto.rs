        if let Ok(j) = std::env::var("JUNTO") {
            // JUNTO=mecha|torre|heli,cual,arriba,atras : la nave delante de uno de los del casco
            let v: Vec<&str> = j.split(',').collect();
            let suyo = (self.enemigos.iter()).filter(|e| match v[0] { "ligero" => e.cuerpo.marco.is_some() && e.tipo == Tipo::Ligero, "mecha" => e.cuerpo.marco.is_some() && e.tipo == Tipo::Mecha, "torre" => e.cuerpo.marco.is_some() && e.tipo.vigila(), _ => e.fuera.is_some() && e.aerodeslizador.is_some() }).filter(|e| v.len() < 5 || e.cuerpo.arriba()[1] < n(v[4])).nth(v[1].parse().unwrap()).unwrap();
            let (c, a) = (suyo.cuerpo.centro(), suyo.cuerpo.arriba());
            let p = suma(suma(c, por(a, n(v[2]))), [0.0, 0.0, -n(v[3])]);
            self.cuerpo.poner(p);
            let a = self.tablero.arriba(self.centro()); self.nave.base = Base::RECTA; if a != ARRIBA { self.nave.base.poner([if a[0] < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0]); } self.nave.base.poner(a); let [r, al] = crate::caza::angulos(self.nave.base.traer(resta(c, p))); eprintln!("JUNTO {c:?} {a:?} {r} {al}");
            let _ = (r, al); self.cuerpo.solido.orientar(self.nave.giro());
        }
