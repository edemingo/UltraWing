def ed(p,rs):
    s=open(p).read()
    for a,b in rs:
        assert s.count(a)>=1,(p,a); s=s.replace(a,b,1)
    open(p,'w').write(s)
ed('src/mundo.rs',[
('/// Trozo alargado que salta','''/// Lo que hace una bomba al caer.
pub struct Explosion { pub sitio: V3, pub radio: f32, pub edad: f32 }
pub const DURA: f32 = 0.75;

/// Trozo alargado que salta'''),
('pub struct Mundo {\n','pub struct Mundo {\n    pub explosiones: Vec<Explosion>,\n'),
('let mut m = Self {\n','let mut m = Self {\n            explosiones: Vec::new(),\n'),
('        self.reloj += segundos;\n','''        let antes = self.reloj;
        self.reloj += segundos;
        for e in &mut self.explosiones { e.edad += segundos; }
        self.explosiones.retain(|e| e.edad < DURA);
        if let Ok(b) = std::env::var("BOOM") && antes < 1.0 && self.reloj >= 1.0 {
            let v: Vec<f32> = b.split(',').map(|n| n.parse().unwrap()).collect();
            let [x, _, z] = self.centro();
            let sitio = [x + v[0], 0.05, z + v[1]];
            self.explotar(sitio, v[2]);
        }
'''),
('    fn destello(&mut self','''    fn explotar(&mut self, sitio: V3, radio: f32) {
        const CHISPA: u32 = 0xFFD84A;
        self.explosiones.push(Explosion { sitio, radio, edad: 0.0 });
        self.destello(suma(sitio, [0.0, 0.4, 0.0]), FUEGO, radio * 1.1);
        for i in 0..90 {
            let mut v = self.azar.flecha();
            v[1] = v[1].abs() * 0.9 + 0.15;
            let v = por(v, radio * (1.6 + 1.9 * self.azar.parte()));
            let color = [CHISPA, FUEGO, 0xFFFFFF][i % 3];
            let vida = 0.35 + 0.5 * self.azar.parte();
            self.particulas.push(Particula { sitio, velocidad: v, color, edad: 0.0, vida });
        }
    }

    /// Donde caeria una bomba que se suelte ahora, y por donde.
    pub fn caida(&self) -> Vec<V3> {
        let (mut p, [x, z]) = (self.centro(), hacia(self.nave.rumbo));
        let mut v = por([x, 0.0, z], self.velocidad);
        let mut camino = vec![p];
        for _ in 0..400 {
            v[1] -= 14.0 * 0.02;
            p = suma(p, por(v, 0.02));
            camino.push(p);
            if self.tablero.choca(p) || p[1] <= 0.0 { break; }
        }
        let suelo = self.tablero.debajo([p[0], p[1] + 0.6, p[2]]);
        camino.last_mut().unwrap()[1] = suelo + 0.03;
        camino
    }

    fn destello(&mut self'''),
])
ed('src/escena.rs',[
('        INCLINACION - self.alza','        INCLINACION - self.alza + std::env::var("BAJA").map_or(0.0, |b| b.parse::<f32>().unwrap())'),
('/// El resplandor de la descarga.','''/// Los rayos de una bomba: salen de donde cae hacia los lados y hacia arriba, y llegan hasta donde hace dano.
fn rayos_de_bomba(e: &crate::mundo::Explosion) -> Vec<Rayo> {
    const CUANTOS: u32 = 13;
    const TRAMOS: u32 = 9;
    let paso = (e.edad * 18.0) as u32;
    let sale = (e.edad / 0.1).min(1.0);
    (0..CUANTOS).map(|i| {
        let semilla = paso.wrapping_mul(977).wrapping_add(i * 131 + (e.sitio[0] * 91.0) as u32);
        // Unos corren por el suelo y otros suben.
        let alza = if i % 3 == 0 { 0.9 + 0.4 * suerte(semilla, 0) } else { 0.12 + 0.12 * suerte(semilla, 0) };
        let vuelta = i as f32 * 2.4 + 0.5 * suerte(semilla, 1) + paso as f32;
        let rumbo = [alza.cos() * vuelta.cos(), alza.sin(), alza.cos() * vuelta.sin()];
        let [u, v] = alrededor(rumbo);
        let largo = e.radio * sale * (0.9 + 0.12 * suerte(semilla, 2));
        let puntos = (0..=TRAMOS).map(|k| {
            let parte = k as f32 / TRAMOS as f32;
            let tuerce = e.radio * 0.11 * (parte * 4.0).min(1.0);
            let lado = suma(por(u, tuerce * suerte(semilla, 10 + 2 * k)), por(v, tuerce * suerte(semilla, 11 + 2 * k)));
            let [x, y, z] = suma(e.sitio, suma(por(rumbo, largo * parte), lado));
            [x, y.max(e.sitio[1] + 0.02), z]
        });
        Rayo { puntos: puntos.collect(), claro: (0..=TRAMOS).map(|k| 1.0 - 0.8 * k as f32 / TRAMOS as f32).collect() }
    }).collect()
}

const RAYO: V3 = [1.0, 0.82, 0.25];

fn malla_bombas(malla: &mut Malla, mundo: &Mundo, camara: &Camara, luz: bool) {
    for e in &mundo.explosiones {
        let parte = e.edad / crate::mundo::DURA;
        let fuerza = (1.0 - parte) * (1.0 - parte * parte);
        for rayo in rayos_de_bomba(e) {
            for (k, par) in rayo.puntos.windows(2).enumerate() {
                let tramo = Tramo { puntas: [(par[0], rayo.claro[k]), (par[1], rayo.claro[k + 1])], resto: 1.0 - 0.6 * k as f32 / 9.0 };
                let lado = costado(&tramo, camara, if luz { 0.13 } else { 0.026 * fuerza.sqrt() });
                let [(a, ca), (b, cb)] = tramo.puntas;
                for (sitio, claro, signo) in [(a, ca, -1.0), (a, ca, 1.0), (b, cb, 1.0), (a, ca, -1.0), (b, cb, 1.0), (b, cb, -1.0)] {
                    let sitio = suma(sitio, por(lado, signo));
                    if luz {
                        malla.vertice(sitio, camara.ejes()[2], RAYO, 0.5 * fuerza * tramo.resto, [signo, 0.0, 0.02]);
                    } else {
                        let color = suma(por(RAYO, 1.0 - 0.8 * claro), por([1.0; 3], 0.8 * claro));
                        malla.vertice(sitio, [0.0, 1.0, 0.0], color, 1.0, PROPIA);
                    }
                }
            }
        }
        if luz {
            // La onda, que corre por el suelo hasta donde llega el dano.
            let r = e.radio * (1.0 - (1.0 - (e.edad / 0.35).min(1.0)).powi(3));
            let en = |i: usize| { let (s, c) = (i as f32 * std::f32::consts::TAU / 48.0).sin_cos(); suma(e.sitio, [r * c, 0.02, r * s]) };
            for i in 0..48 { malla.estela(camara, en(i), en(i + 1), 0.09, [1.0, 0.6, 0.2], 1.3 * fuerza); }
            let centro = suma(e.sitio, [0.0, 0.3, 0.0]);
            malla.halo(camara, centro, e.radio * 1.5, [1.0, 0.5, 0.15], 0.8 * fuerza);
            malla.halo(camara, centro, e.radio * 0.55, [1.0, 0.95, 0.8], (1.0 - parte * 3.0).max(0.0));
        }
    }
}

/// El resplandor de la descarga.'''),
('    let blanco = [1.0; 3];\n    let mut malla = Malla::default();\n    let Some(tiempos)','    let blanco = [1.0; 3];\n    let mut malla = Malla::default();\n    malla_bombas(&mut malla, mundo, camara, false);\n    let Some(tiempos)'),
('    for d in &mundo.destellos {\n        let parte','    malla_bombas(&mut malla, mundo, camara, true);\n    for d in &mundo.destellos {\n        let parte'),
])
ed('src/juego.rs',[
('        reticula(pintor, mira, arma, color);\n','''        if let Ok(cual) = std::env::var("MIRA") { mira_de_bombas(pintor, zona, &self.camara, &self.mundo, &cual); } else {
        reticula(pintor, mira, arma, color); }
'''),
('/// El icono de un arma o de la salud','''fn mira_de_bombas(pintor: &egui::Painter, zona: Rect, camara: &Camara, mundo: &Mundo, cual: &str) {
    let camino = mundo.caida();
    let fin = *camino.last().unwrap();
    let radio: f32 = std::env::var("RADIOB").map_or(1.86, |r| r.parse().unwrap());
    let color = Color32::from_rgb(0xFF, 0xD8, 0x4A);
    let en = |r: f32, a: f32| { let (s, c) = a.to_radians().sin_cos(); camara.proyectar(zona, [fin[0] + r * s, fin[1], fin[2] - r * c]) };
    let centro = camara.proyectar(zona, fin);
    for (mas, color) in [(2.5, Color32::from_black_alpha(130)), (0.0, color)] {
        let linea = |a: egui::Pos2, b: egui::Pos2, g: f32| { pintor.line_segment([a, b], Stroke::new(g + mas, color)); };
        let arco = |r: f32, de: f32, a: f32, g: f32| {
            let n = ((a - de) / 5.0).ceil() as usize;
            let p: Vec<_> = (0..=n).map(|i| en(r, de + (a - de) * i as f32 / n as f32)).collect();
            pintor.add(egui::Shape::line(p, Stroke::new(g + mas, color)));
        };
        match cual {
            // Zona en el suelo: el circulo es justo lo que alcanza la explosion.
            "A" => {
                arco(radio, 0.0, 360.0, 2.2);
                for a in [0.0, 90.0, 180.0, 270.0] { linea(en(radio * 0.62, a), en(radio * 1.18, a), 2.2); }
                arco(radio * 0.12, 0.0, 360.0, 2.0);
                for i in (0..camino.len().saturating_sub(4)).step_by(6).skip(2) {
                    linea(camara.proyectar(zona, camino[i]), camara.proyectar(zona, camino[i + 2]), 1.6);
                }
            }
            // Visor de bombardero: de frente, con su escala.
            "B" => {
                pintor.circle_stroke(centro, 46.0, Stroke::new(2.0 + mas, color));
                for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0)] { linea(centro + vec2(x, y) * 14.0, centro + vec2(x, y) * 58.0, 2.0); }
                let arriba = centro - vec2(0.0, 130.0);
                linea(centro - vec2(0.0, 14.0), arriba, 1.8);
                for i in 1..=5 { let y = i as f32 * 23.0; let l = if i % 2 == 0 { 14.0 } else { 8.0 }; linea(centro + vec2(-l, -y - 14.0), centro + vec2(l, -y - 14.0), 1.8); }
                let r = 7.0; for (a, b) in [((0.0, -r), (r, 0.0)), ((r, 0.0), (0.0, r)), ((0.0, r), (-r, 0.0)), ((-r, 0.0), (0.0, -r))] { linea(centro + vec2(a.0, a.1), centro + vec2(b.0, b.1), 2.0); }
            }
            // Diana en el suelo con puntas que se cierran, y flechas que bajan de la nave.
            _ => {
                for k in 0..4 { let a = k as f32 * 90.0; arco(radio, a + 12.0, a + 78.0, 3.2); }
                arco(radio * 0.5, 0.0, 360.0, 1.4);
                for a in [0.0, 90.0, 180.0, 270.0] {
                    let p = [en(radio * 0.6, a), en(radio * 1.12, a - 9.0), en(radio * 1.12, a + 9.0)];
                    if mas == 0.0 { pintor.add(egui::Shape::convex_polygon(p.to_vec(), color, Stroke::NONE)); } else { pintor.add(egui::Shape::closed_line(p.to_vec(), Stroke::new(mas, color))); }
                }
                pintor.circle_filled(centro, 2.5 + mas / 2.0, color);
                let n = camino.len();
                for i in 1..=5 {
                    let [a, b] = [i * n / 7, i * n / 7 + 2].map(|i| camara.proyectar(zona, camino[i]));
                    let d = (b - a).normalized() * (5.0 + i as f32); let l = vec2(-d.y, d.x);
                    linea(a - d + l, a, 2.0); linea(a - d - l, a, 2.0);
                }
            }
        }
    }
}

/// El icono de un arma o de la salud'''),
])
