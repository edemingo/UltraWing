def ed(p,rs):
    s=open(p).read()
    for a,b in rs:
        assert s.count(a)==1,(p,s.count(a),a); s=s.replace(a,b)
    open(p,'w').write(s)
ed('src/config.rs',[
('    pub color_muros: u32,\n','    pub color_muros: u32,\n    /// Las aristas de los muros y de los edificios.\n    pub color_aristas: u32,\n'),
('            color_muros: 0xD9A3AE,\n','            color_muros: 0xD9A3AE,\n            color_aristas: 0xE53935,\n'),
('            "color-muros" => self.color_muros = color(valor)?,\n','            "color-muros" => self.color_muros = color(valor)?,\n            "color-aristas" => self.color_aristas = color(valor)?,\n'),
('            "color-muros" => nombre_de_color(self.color_muros),\n','            "color-muros" => nombre_de_color(self.color_muros),\n            "color-aristas" => nombre_de_color(self.color_aristas),\n'),
])
ed('src/ajustes.rs',[('                    color("color-bloques", "Buildings"),\n','                    color("color-bloques", "Buildings"),\n                    color("color-aristas", "Wall and building edges"),\n')])
ed('ultrawing.conf',[('color-bloques = D9A3AE\n','color-bloques = D9A3AE\n# Las aristas de los muros y de los edificios\ncolor-aristas = rojo\n')])
s=open('src/tablero.rs').read(); k='    /// Si un punto está dentro de algo, o bajo el suelo.'; assert s.count(k)==1
s=s.replace(k,'''    /// Las aristas de los muros y de los edificios, también donde tocan el suelo: de un punto a otro. Entre
    /// dos cuadros iguales no hay ninguna.
    pub fn aristas(&self) -> Vec<[V3; 2]> {
        let (w, h, d) = (self.ancho(), self.largo(), self.divisiones as f32);
        let macizo = |c: usize, f: usize| {
            let cuadro = (c < w && f < h).then(|| self.cuadro(c, f))?;
            let alto = matches!(cuadro, Cuadro::Muro | Cuadro::Bloque | Cuadro::Tunel(_));
            alto.then(|| self.macizo(cuadro))
        };
        // Antes del primero hay un hueco, como después del último.
        let lleno = |c: usize, f: usize, y: f32| {
            let (c, f) = (c.wrapping_sub(1), f.wrapping_sub(1));
            if y < 0.0 {
                return c < w && f < h;
            }
            macizo(c, f).is_some_and(|[desde, hasta]| y > desde && y < hasta)
        };
        // Lo que hay en los cuatro lados de una línea. Si es liso, no es una arista.
        let hay = |[a, b, c, d]: [bool; 4]| match [a, b, c, d].iter().filter(|l| **l).count() {
            1 | 3 => true,
            2 => a == d,
            _ => false,
        };
        let mut alturas: Vec<f32> = [Cuadro::Muro, Cuadro::Bloque]
            .into_iter()
            .chain([Cuadro::Tunel(false), Cuadro::Tunel(true)])
            .flat_map(|cuadro| self.macizo(cuadro))
            .chain([0.0])
            .collect();
        alturas.sort_by(f32::total_cmp);
        alturas.dedup();
        let poco = 1e-3;

        let mut aristas = Vec::new();
        // Junta los trozos seguidos de una línea.
        let mut linea = |trozos: &mut dyn Iterator<Item = (V3, bool)>| {
            let mut desde = None;
            for (punto, hay) in trozos {
                match (desde, hay) {
                    (None, true) => desde = Some(punto),
                    (Some(inicio), false) => {
                        aristas.push([inicio, punto]);
                        desde = None;
                    }
                    _ => {}
                }
            }
        };
        for &y in &alturas {
            // Al lado de algo: el borde del suelo no es una arista.
            let borde = |uno: (usize, usize), otro: (usize, usize)| {
                let [a, b] = [uno, otro].map(|(c, f)| lleno(c, f, y + poco));
                let [c, d] = [uno, otro].map(|(c, f)| lleno(c, f, y - poco));
                hay([a, b, c, d]) && (y > 0.0 || a || b)
            };
            for f in 0..=h {
                let punto = |c: usize| [c as f32 / d, y, f as f32 / d];
                let trozo = |c| (punto(c), borde((c + 1, f), (c + 1, f + 1)));
                linea(&mut (0..=w).map(trozo));
            }
            for c in 0..=w {
                let punto = |f: usize| [c as f32 / d, y, f as f32 / d];
                let trozo = |f| (punto(f), borde((c, f + 1), (c + 1, f + 1)));
                linea(&mut (0..=h).map(trozo));
            }
        }
        for f in 0..=h {
            for c in 0..=w {
                let trozo = |i: usize| {
                    let y = alturas[i];
                    let medio = alturas.get(i + 1).map(|otra| (y + otra) / 2.0);
                    let lados = [(c, f), (c + 1, f), (c, f + 1), (c + 1, f + 1)];
                    let es = |medio| hay(lados.map(|(c, f)| lleno(c, f, medio)));
                    ([c as f32 / d, y, f as f32 / d], medio.is_some_and(es))
                };
                linea(&mut (0..alturas.len()).map(trozo));
            }
        }
        aristas
    }

'''+k); open('src/tablero.rs','w').write(s)
ed('src/escena.rs',[
('/// Las piezas de lo que da una ayuda:','''/// Las aristas de los muros y de los edificios: cintas que el shader pone de cara a la cámara. La normal es
/// hacia dónde van y, en el extra, a qué lado y a qué punta está cada vértice.
fn malla_aristas(config: &Config, tablero: &Tablero) -> Malla {
    let (mut malla, color) = (Malla::default(), rgb(config.color_aristas));
    for [a, b] in tablero.aristas() {
        let hasta = resta(b, a);
        let rumbo = unitario(hasta);
        // En trozos cortos: así cada uno mira bien a la cámara.
        let trozos = largo(hasta).ceil().max(1.0) as usize;
        for i in 0..trozos {
            let en = |i: usize| suma(a, por(hasta, i as f32 / trozos as f32));
            let punta = |i: usize| (i == trozos) as i32 as f32 - (i == 0) as i32 as f32;
            for (i, signo) in [
                (i, -1.0),
                (i, 1.0),
                (i + 1, 1.0),
                (i, -1.0),
                (i + 1, 1.0),
                (i + 1, -1.0),
            ] {
                malla.vertice(en(i), rumbo, color, 1.0, [signo, punta(i), 0.0]);
            }
        }
    }
    malla
}

/// Las piezas de lo que da una ayuda:'''),
('uniform highp int u_modo;\nout vec3 v_sitio;','uniform highp int u_modo;\nuniform vec3 u_ojo;\n// Lo que hay del centro de una arista a su borde, en huecos y por hueco de distancia.\nuniform vec2 u_arista;\nout vec3 v_sitio;'),
('        gl_Position.z = cerca.z / cerca.w * gl_Position.w;\n    }\n','''        gl_Position.z = cerca.z / cerca.w * gl_Position.w;
    }
    if (u_modo >= 4) {
        vec3 hasta = u_ojo - a_sitio;
        float lejos = max(length(hasta), 1e-3);
        vec3 lado = cross(a_normal, hasta / lejos);
        lado /= max(length(lado), 1e-3);
        // De lejos no baja de un punto: si no, parpadearia.
        float medio = max(u_arista.x, u_arista.y * lejos);
        vec3 sitio = a_sitio + lado * a_extra.x * medio;
        if (u_modo == 4) sitio += a_normal * a_extra.y * medio;
        gl_Position = u_matriz * vec4(sitio, 1.0);
        // Un poco por delante de las paredes que se juntan en ella.
        vec4 cerca = u_matriz * vec4(sitio + hasta / lejos * min(1.5 * medio, 0.5 * lejos), 1.0);
        gl_Position.z = cerca.z / cerca.w * gl_Position.w;
    }
'''),
('    vec3 normal = normalize(v_normal);\n    vec3 mirada','''    if (u_modo == 4) {
        f_color = vec4(v_color.rgb, 1.0);
        return;
    }
    if (u_modo == 5) {
        float r = 1.0 - abs(v_extra.x);
        f_color = vec4(v_color.rgb * 0.55 * r * r, 0.0);
        return;
    }
    vec3 normal = normalize(v_normal);
    vec3 mirada'''),
('    nuevo: Option<Malla>,\n','    nuevo: Option<[Malla; 2]>,\n    aristas: Buffer,\n'),
('        if let Some(malla) = self.nuevo.take() {\n            self.tablero.cargar(gl, &malla);\n','        if let Some([tablero, aristas]) = self.nuevo.take() {\n            self.tablero.cargar(gl, &tablero);\n            self.aristas.cargar(gl, &aristas);\n'),
('            self.tablero.dibujar(gl);\n','''            self.tablero.dibujar(gl);
            let arista = |medio, lejos| gl.uniform_2_f32(u("u_arista").as_ref(), medio, lejos);
            gl.disable(glow::CULL_FACE);
            modo(4);
            let estilo = std::env::var("ARISTAS").unwrap_or_default();
            match estilo.as_str() { "B" => arista(0.05, 0.0013), "C" => arista(0.018, 0.0011), _ => arista(0.02, 0.0009) }
            self.aristas.dibujar(gl);
            if estilo == "C" {
                modo(5);
                arista(0.28, 0.004);
                gl.depth_mask(false);
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
                gl.blend_func(glow::ONE, glow::ONE);
                self.aristas.dibujar(gl);
                gl.disable(glow::BLEND);
                gl.depth_mask(true);
            }
            gl.enable(glow::CULL_FACE);
            modo(0);
'''),
('            nuevo: Some(malla_tablero(config, tablero)),\n','            nuevo: Some(mallas_fijas(config, tablero)),\n            aristas: Buffer::new(gl)?,\n'),
('        pintor.nuevo = Some(malla_tablero(config, tablero));','        pintor.nuevo = Some(mallas_fijas(config, tablero));'),
('struct Pintor {\n','fn mallas_fijas(config: &Config, tablero: &Tablero) -> [Malla; 2] {\n    [\n        malla_tablero(config, tablero),\n        malla_aristas(config, tablero),\n    ]\n}\n\nstruct Pintor {\n'),
])
