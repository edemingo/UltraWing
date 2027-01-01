
/// PROTOTIPO de daños: chispas y humo sobre la superficie. PROP=1|2|3 NIVEL=0..1
fn mundo_de(m: &[f32], p: &[f32]) -> V3 {
    std::array::from_fn(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i])
}
fn danos_de_prueba(luz: &mut Malla, camara: &Camara, reloj: f32, malla: &Malla, huesos: &[f32], semilla: u32) {
    let Ok(prop) = std::env::var("PROP") else { return };
    let prop: u32 = prop.parse().unwrap();
    let nivel: f32 = std::env::var("DANOS").unwrap().parse().unwrap();
    if nivel <= 0.0 { return; }
    let az = |k: u32| 0.5 + 0.5 * suerte(semilla.wrapping_mul(7919), k);
    let mut tris: Vec<([V3; 3], V3, f32)> = Vec::new();
    let (mut lo, mut hi) = ([1e9f32; 3], [-1e9f32; 3]);
    for t in malla.0.chunks_exact(3 * POR_VERTICE) {
        let h = &huesos[16 * (t[6] + 0.5) as usize..];
        let v: [V3; 3] = std::array::from_fn(|i| mundo_de(h, &t[i * POR_VERTICE..]));
        for p in v { for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } }
        let c = vectorial(resta(v[1], v[0]), resta(v[2], v[0]));
        let a = largo(c);
        if a > 1e-7 { tris.push((v, por(c, 1.0 / a), a)); }
    }
    let l = 0.5 * largo(resta(hi, lo));
    let medio = por(suma(hi, lo), 0.5);
    let total: f32 = tris.iter().map(|t| t.2).sum();
    let mut acumulada = Vec::new();
    let mut va = 0.0;
    for t in &tris { va += t.2; acumulada.push(va); }
    let punto = |k: u32| {
        let i = acumulada.partition_point(|a| *a < az(k) * total).min(tris.len() - 1);
        let (v, n, _) = &tris[i];
        let (mut a, mut b) = (az(k + 1), az(k + 2));
        if a + b > 1.0 { (a, b) = (1.0 - a, 1.0 - b); }
        (suma(v[0], suma(por(resta(v[1], v[0]), a), por(resta(v[2], v[0]), b))), *n)
    };
    let grande = l > 4.0;
    // Los impactos: en lo que se ve, lo mas afuera de varios, y separados.
    let cuantos = ((if grande { 16.0 } else { 9.0 }) * nivel).round().max(1.0) as usize;
    let mut sitios: Vec<(V3, V3)> = Vec::new();
    let mut k = 0;
    while sitios.len() < cuantos && k < 9000 {
        k += 3;
        let (p, n) = punto(k);
        let ojo = unitario(resta(camara.ojo, p));
        // Nada por delante: que de verdad sea la superficie.
        if escalar(n, ojo) < 0.25 || sitios.iter().any(|s| largo(resta(s.0, p)) < 0.24 * l) { continue; }
        let tapa = tris.iter().any(|(v, _, _)| {
            let (e1, e2, d) = (resta(v[1], v[0]), resta(v[2], v[0]), ojo);
            let h = vectorial(d, e2); let a = escalar(e1, h);
            if a.abs() < 1e-9 { return false; }
            let s = resta(p, v[0]); let u = escalar(s, h) / a;
            let q = vectorial(s, e1); let w = escalar(d, q) / a; let t = escalar(e2, q) / a;
            (0.0..=1.0).contains(&u) && w >= 0.0 && u + w <= 1.0 && t > 0.01 * l
        });
        if !tapa { sitios.push((p, n)); }
    }
    let e = if grande { l * 0.6 } else { l };
    let blanco = [1.0, 0.97, 0.9];
    let mut altos = 0;
    let caben = (if grande { 5.0 } else { 2.4 } * nivel).round().max(1.0) as usize;
    // Primero el humo, que tapa; las chispas van encima.
    for (i, (p, n)) in sitios.iter().enumerate() {
        if std::env::var("SOLO").is_ok_and(|q| q == "chispas") { break; }
        let s = 50_000 + 500 * i as u32;
        // Echan humo solo los mas castigados.
        let (echa, motas, sube, abre, vida, denso) = match prop {
            1 => (true, 16, 0.62, [0.022, 0.075], 1.5, 0.5),
            2 => (true, 24, 1.15, [0.022, 0.13], 2.0, 0.5),
            _ => (true, 14, 0.45, [0.035, 0.13], 1.7, 0.55),
        };
        if !echa || p[1] < medio[1] + 0.06 * (hi[1] - lo[1]) || altos >= caben { continue; }
        altos += 1;
        let mut puestas: Vec<(f32, V3)> = (0..motas).map(|j| {
            let edad = ((reloj / vida) + j as f32 / motas as f32 + az(s)).fract();
            let gen_ = ((reloj / vida) + j as f32 / motas as f32 + az(s)).floor() as u32;
            let r = |c: u32| suerte(s + gen_ * 131, j * 7 + c);
            let t = edad * vida;
            let onda = 0.05 * e * edad;
            let aire = [0.10 * e * t + onda * (4.0 * edad + 6.0 * az(s + 1)).sin(), sube * e * 0.42 * t, 0.05 * e * t];
            (edad, suma(suma(*p, por(*n, 0.03 * e + 0.10 * e * edad)), suma(aire, [r(0) * onda, r(1) * onda, r(2) * onda])))
        }).collect();
        puestas.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (edad, sitio) in puestas {
            let radio = e * (abre[0] + (abre[1] - abre[0]) * edad.sqrt());
            let fuerza = denso * (edad * 9.0).min(1.0) * (1.0 - edad).powf(1.2);
            luz.mancha(camara, sitio, radio * 1.5, [0.66, 0.68, 0.7], [-(fuerza * 2.2) - 10.0, 0.12 * e]);
        }
    }
    for (i, (p, n)) in sitios.iter().enumerate() {
        if std::env::var("SOLO").is_ok_and(|q| q == "humo") { break; }
        let s = 90_000 + 900 * i as u32;
        let p = suma(*p, por(*n, 0.008 * e));
        let late = |v: f32| 0.5 + 0.5 * suerte(s + 7, (reloj * v) as u32);
        let tangente = unitario(vectorial(*n, [0.3, 0.8, 0.52]));
        let otra = vectorial(*n, tangente);
        // Una chispa que sale de p, cae con su peso y deja un rasgo corto.
        let chispa = |luz: &mut Malla, desde: V3, v: V3, peso: f32, t: f32, queda: f32, ancho: f32, rasgo: f32, color: V3, f: f32| {
            let en = |t: f32| suma(desde, suma(por(v, t), [0.0, -0.5 * peso * t * t, 0.0]));
            let fondo: V3 = if prop == 1 { [0.08, 0.3, 0.95] } else { [0.95, 0.3, 0.02] };
            luz.estela(camara, en((t - 1.3 * rasgo).max(0.0)), en(t), 1.35 * ancho, fondo, -3.0 * queda);
            luz.estela(camara, en((t - rasgo).max(0.0)), en(t), 0.75 * ancho, color, f * queda);
        };
        match prop {
            1 => {
                // Cortocircuito: arquitos blancos y azules que corren por la chapa, y pocas chispas frias.
                let (azul, claro) = ([0.35, 0.65, 1.0], [0.85, 0.94, 1.0]);
                for a in 0..3u32 {
                    let paso = (reloj * 14.0) as u32 + a * 3;
                    let r = |c: u32| suerte(s + paso * 17, a * 40 + c);
                    if r(0) > 0.45 { continue; }
                    let hacia = unitario(suma(por(tangente, r(1)), por(otra, r(2))));
                    let lejos = e * (0.10 + 0.07 * r(3));
                    let tramos = 6;
                    let mut ant = p;
                    for j in 1..=tramos {
                        let f = j as f32 / tramos as f32;
                        let sale = (f * std::f32::consts::PI).sin() * 0.05 * e;
                        let tor = e * 0.022;
                        let sig = suma(suma(p, por(hacia, lejos * f)), suma(por(*n, sale + 0.01 * e), suma(por(tangente, r(4 + j) * tor), por(otra, r(14 + j) * tor))));
                        luz.estela(camara, ant, sig, 0.018 * e, [0.06, 0.28, 0.95], -1.6);
                        luz.estela(camara, ant, sig, 0.020 * e, azul, 0.6);
                        luz.estela(camara, ant, sig, 0.0065 * e, claro, 2.2);
                        ant = sig;
                    }
                }
                luz.mancha(camara, p, 0.10 * e * (0.7 + 0.3 * late(14.0)), [0.08, 0.3, 0.95], [-1.1, 0.06 * e]);
                luz.mancha(camara, p, 0.11 * e * (0.7 + 0.3 * late(14.0)), azul, [0.5, 0.06 * e]);
                luz.mancha(camara, p, 0.035 * e, claro, [1.8, 0.06 * e]);
                for j in 0..7u32 {
                    let vida = 0.45; let x = reloj / vida + j as f32 / 7.0 + az(s + 3);
                    let (edad, g) = (x.fract(), x.floor() as u32);
                    let r = |c: u32| suerte(s + g * 101 + 31, j * 9 + c);
                    let v = suma(por(*n, 0.55 * e), suma(por(tangente, 0.5 * e * r(0)), por(otra, 0.5 * e * r(1))));
                    chispa(luz, p, v, 0.9 * e, edad * vida, 1.0 - edad, 0.006 * e, 0.05, claro, 2.2);
                }
            }
            2 => {
                // Soldadura: un chorro dorado que cae, y el punto al rojo.
                let (oro, naranja) = ([1.0, 0.72, 0.28], [1.0, 0.42, 0.1]);
                luz.mancha(camara, p, 0.10 * e, [0.95, 0.3, 0.02], [-1.3, 0.06 * e]);
                luz.mancha(camara, p, 0.11 * e * (0.8 + 0.2 * late(20.0)), naranja, [0.5, 0.06 * e]);
                luz.mancha(camara, p, 0.045 * e, blanco, [2.0, 0.06 * e]);
                for j in 0..30u32 {
                    let vida = 0.75; let x = reloj / vida + j as f32 / 30.0 + az(s + 3);
                    let (edad, g) = (x.fract(), x.floor() as u32);
                    let r = |c: u32| suerte(s + g * 101 + 31, j * 9 + c);
                    let v = suma(por(*n, e * (0.42 + 0.22 * r(2))), suma(por(tangente, 0.26 * e * r(0)), suma(por(otra, 0.26 * e * r(1)), [0.0, 0.16 * e, 0.0])));
                    let color = suma(por(oro, 1.0 - edad), por(naranja, edad));
                    chispa(luz, p, v, 2.1 * e, edad * vida, (1.0 - edad).powf(0.7), 0.0065 * e, 0.065, color, 2.4);
                }
            }
            _ => {
                // Fogonazos: cada impacto revienta de vez en cuando en todas direcciones, y entre medias, brasas.
                let (ambar, rojo) = ([1.0, 0.8, 0.45], [1.0, 0.32, 0.08]);
                let vida = 0.55; let x = reloj / 0.8 + az(s + 3);
                let (t, g) = (x.fract() * 0.8, x.floor() as u32);
                let edad = (t / vida).min(1.0);
                for j in 0..20u32 {
                    let r = |c: u32| suerte(s + 77, j * 5 + c);
                    let lejos = 0.055 * e * r(1).abs();
                    let a = r(0) * std::f32::consts::PI;
                    let q = suma(p, suma(por(tangente, a.cos() * lejos), por(otra, a.sin() * lejos)));
                    let arde = 0.55 + 0.45 * (reloj * (5.0 + 4.0 * r(2)) + 9.0 * r(3)).sin();
                    let radio = e * (0.0075 + 0.004 * r(4));
                    luz.mancha(camara, q, 1.5 * radio, [0.95, 0.28, 0.02], [-2.2 * arde, 0.06 * e]);
                    luz.mancha(camara, q, radio, ambar, [1.1 * arde, 0.06 * e]);
                }
                luz.mancha(camara, p, 0.09 * e, rojo, [0.22, 0.06 * e]);
                let fogonazo = (1.0 - 2.5 * edad).max(0.0);
                luz.mancha(camara, p, 0.10 * e * fogonazo, ambar, [1.6 * fogonazo, 0.06 * e]);
                for j in 0..26u32 {
                    let r = |c: u32| suerte(s + g * 101 + 31, j * 9 + c);
                    let rapida = 0.55 + 0.45 * r(3);
                    let v = por(suma(por(*n, 0.75 + 0.25 * r(2)), suma(por(tangente, r(0)), por(otra, r(1)))), 0.75 * e * rapida);
                    let suya = vida * (0.5 + 0.5 * (0.5 + 0.5 * r(4)));
                    if t < suya { chispa(luz, p, v, 0.7 * e, t, 1.0 - 0.7 * t / suya, 0.0065 * e, 0.09, ambar, 2.4); }
                }
            }
        }
    }
    let _ = medio;
}
