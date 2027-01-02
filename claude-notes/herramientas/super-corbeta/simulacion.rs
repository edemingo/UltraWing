// Va en las pruebas de mundo.rs, detrás de jugar_de_artillero. SUPER="vision-super = 80;..." NIVELES="1 5"
// de_artillero leía: Config::leer(&format!("plantilla = m\n{extra}"), ...), con extra = SUPER y los ; como saltos de línea
    #[test]
    #[ignore = "para equilibrarla: dice cómo le va a un artillero en cada nivel"]
    fn simular_la_super_corbeta() {
        std::thread::scope(|hilos| {
            for nivel in std::env::var("NIVELES")
                .unwrap_or("1 2 3 4 5 6 7 8 9 10 11".into())
                .split(' ')
                .map(|n| n.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
            {
                hilos.spawn(move || {
                    let mut m = de_artillero(nivel, |_| {});
                    let mut linea = String::new();
                    for minuto in 1..=12 {
                        let (fin, t) = jugar_de_artillero(&mut m, 60.0);
                        let s = la_super(&m);
                        linea += &format!(
                            " | {minuto}: {:?} {t:.0}s T{:.0} e{:.0} v{} t{} p{} l{}",
                            fin,
                            s.torretas.iter().map(|t| t.vida + t.escudo).sum::<f32>(),
                            m.barrera,
                            m.vida,
                            s.quedan(),
                            m.quedan(Meta::Punto)[0],
                            m.quedan(Meta::Luz)[0]
                        );
                        if fin.is_some() {
                            break;
                        }
                    }
                    println!("{nivel}{linea}");
                });
            }
        });
    }

