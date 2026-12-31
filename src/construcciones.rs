//! Las construcciones de la nave capital: grupos pequeños de su misma chapa, con ventanas encendidas, repartidos por
//! la cubierta, los costados y la panza, y las bases en las que se apoyan las Torres.

use crate::casco::{Casco, Plano, Tono};
use crate::flota::azar;
use crate::hangares::Hangar;
use crate::mates::*;
use crate::objetivos;
use crate::ventanas::{self, Banda, Ventanas};
use std::sync::{Arc, Mutex};

/// Las más que se pueden pedir en la cubierta y en el resto del casco.
pub const EN_LA_CUBIERTA: usize = 24;
pub const EN_EL_CASCO: usize = 60;

/// Los cuadros por hueco a los que se ajustan las de la cubierta, y los escalones de altura por hueco: así son
/// macizas justo donde se ven.
const CUADROS: f32 = 5.0;
pub const ESCALONES: f32 = 4.0;
/// Lo que se hunden en el casco, que no es del todo plano, y lo que entran sus paredes hacia arriba.
const HUNDIDA: f32 = 1.5;
const ENTRA: f32 = 0.3;
/// Lo que miden las del casco respecto a las de la cubierta.
const MENORES: f32 = 0.75;
/// Lo más juntos que están dos sitios del casco, con las medidas del dibujo, y las veces que se busca uno.
const SEPARADOS: f32 = 17.0;
const INTENTOS: usize = 6000;
/// Lo que tiene que haber libre por encima, y lo que se aparta de un punto estratégico.
const DESPEJADO: f32 = 25.0;
const DEL_PUNTO: f32 = 12.0;
/// Lo alto que tiene que estar libre donde va una Torre del casco. Le sobra: es lo que medían antes, y así todo lo
/// demás sigue en su sitio.
const HUECO_DE_TORRE: f32 = 12.56;
/// Lo mismo, de una de cohetes. Van después de todo lo demás, algo más juntas, y así no cambian nada de sitio.
const HUECO_DE_COHETES: f32 = 4.0;
const ENTRE_LO_DEMAS: f32 = 11.0;

/// Un grupo: la casamata, lo que lleva encima y los bultos de alrededor. Medidas a cada lado del centro.
#[derive(Clone, Debug)]
pub struct Grupo {
    casa: [f32; 2],
    alto: f32,
    /// Lo de encima: lo que se aparta del centro a lo largo, lo que mide y hasta dónde llega.
    atras: f32,
    bloque: [f32; 2],
    cima: f32,
    bultos: Vec<([f32; 2], [f32; 2], f32)>,
    escala: f32,
}

/// Uno de los de la cubierta, y dónde está.
#[derive(Clone, Debug)]
pub struct Puesto {
    pub grupo: Grupo,
    pub sitio: [f32; 2],
}

/// Lo que hay en un sitio del casco.
#[derive(Clone, Debug)]
pub enum Lleva {
    Grupo(Grupo),
    Torre,
    Lanzacohetes,
}

/// Un sitio del casco, con lo alto hacia fuera.
#[derive(Clone, Debug)]
pub struct Sitio {
    pub marco: Marco,
    pub lleva: Lleva,
}

fn ajustar(n: f32, por_hueco: f32) -> f32 {
    ((n * por_hueco).round() / por_hueco).max(1.0 / por_hueco)
}

impl Grupo {
    fn new(semilla: usize, k: f32) -> Self {
        let n = |i: usize| azar(77 + semilla, i);
        let cuadros = |n: f32| ajustar(n * k, CUADROS);
        let escalones = |n: f32| ajustar(n * k, ESCALONES);
        let casa = [cuadros(4.0 + 2.5 * n(1)), cuadros(5.0 + 4.0 * n(2))];
        let alto = escalones(2.5 + 2.0 * n(3));
        let largo = casa[1] * (0.35 - 0.7 * n(4));
        Self {
            casa,
            alto,
            atras: (largo * CUADROS).round() / CUADROS,
            bloque: [casa[0] * 0.55, casa[1] * 0.42].map(|n| ajustar(n, CUADROS)),
            cima: alto + escalones(3.0 + 4.0 * n(5)),
            bultos: (0..5)
                .map(|i| {
                    let lado = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let sitio = [
                        lado * (casa[0] + k * (2.4 + 1.5 * n(10 + i))),
                        (n(20 + i) * 2.0 - 1.0) * casa[1],
                    ];
                    let mide = [0.7 + 0.7 * n(30 + i), 1.0 + 2.0 * n(40 + i)];
                    (
                        sitio.map(|n| (n * CUADROS).round() / CUADROS),
                        mide.map(cuadros),
                        escalones(0.75 + 1.4 * n(50 + i)),
                    )
                })
                .collect(),
            escala: k,
        }
    }

    /// Lo que ocupa a cada lado de su centro.
    fn ocupa(&self) -> [f32; 2] {
        let suyos = self
            .bultos
            .iter()
            .map(|(s, m, _)| [0, 1].map(|i| s[i].abs() + m[i]));
        suyos.fold(self.casa, |a, b| [0, 1].map(|i| a[i].max(b[i])))
    }

    /// Lo que tiene de macizo: el centro de cada pieza, lo que mide a cada lado y hasta qué altura llega.
    fn piezas(&self) -> impl Iterator<Item = ([f32; 2], [f32; 2], f32)> {
        let suyas = [
            ([0.0; 2], self.casa, self.alto),
            ([0.0, self.atras], self.bloque, self.cima),
        ];
        suyas.into_iter().chain(self.bultos.iter().copied())
    }
}

impl Puesto {
    /// La altura a la que llega en un punto de la cubierta.
    pub fn altura(&self, [x, z]: [f32; 2]) -> f32 {
        let (x, z) = (x - self.sitio[0], z - self.sitio[1]);
        let suyas = self.grupo.piezas();
        suyas
            .filter(|([a, b], [w, l], _)| (x - a).abs() < *w && (z - b).abs() < *l)
            .fold(0.0, |m, (.., alto)| m.max(alto))
    }

    /// De una esquina a otra.
    pub fn rectangulo(&self) -> [[f32; 2]; 2] {
        let mide = self.grupo.ocupa();
        [-1.0, 1.0].map(|s| [0, 1].map(|i| self.sitio[i] + s * mide[i]))
    }
}

/// Lo que hay de un punto a un rectángulo.
fn aparta([x, z]: [f32; 2], [min, max]: [[f32; 2]; 2]) -> f32 {
    (x - x.clamp(min[0], max[0])).hypot(z - z.clamp(min[1], max[1]))
}

/// Las de una cubierta, repartidas a lo largo y a un lado y a otro, lejos de los puntos estratégicos y de la salida.
/// Las mismas siempre en cada nave.
pub fn de_la_cubierta(
    cuantas: usize,
    nave: usize,
    [ancho, largo]: [f32; 2],
    puntos: &[[f32; 2]],
    salida: [f32; 2],
    hangares: &[Hangar],
) -> Vec<Puesto> {
    const BORDE: f32 = 1.0;
    const CALLE: f32 = 2.4;
    let k = (ancho / 60.0).clamp(0.4, 1.0);
    let mut puestos: Vec<Puesto> = Vec::new();
    for i in 0..cuantas {
        let semilla = 100 * nave + i;
        let grupo = Grupo::new(semilla, k);
        let [w, l] = grupo.ocupa();
        let trozo = largo / cuantas as f32;
        let elegido = (0..400).find_map(|intento| {
            let n = |j: usize| azar(311 + semilla, intento * 2 + j);
            // A un lado y a otro por turnos; si no cabe, en cualquiera.
            let lado = match i % 2 {
                _ if intento > 30 => n(0),
                0 => 0.5 * n(0),
                _ => 0.5 + 0.5 * n(0),
            };
            let entre = |medio: f32, total: f32, parte: f32| {
                medio + BORDE + parte * (total - 2.0 * (medio + BORDE)).max(0.0)
            };
            // En su trozo de la cubierta; si ahí no cabe, en cualquiera.
            let z = match intento < 60 {
                true => (i as f32 + 0.5 + 1.2 * (n(1) - 0.5)) * trozo,
                false => n(1) * largo,
            };
            let sitio = [
                entre(w, ancho, lado),
                z.clamp(l + BORDE, (largo - l - BORDE).max(l + BORDE)),
            ]
            .map(f32::round);
            let puesto = Puesto {
                grupo: grupo.clone(),
                sitio,
            };
            let [min, max] = puesto.rectangulo();
            let cabe =
                min.iter().all(|n| *n >= 0.5) && max[0] <= ancho - 0.5 && max[1] <= largo - 0.5;
            let libre = |p: &[f32; 2], lejos: f32| aparta(*p, [min, max]) > lejos;
            let suelta = (puestos.iter().map(Puesto::rectangulo))
                .chain(hangares.iter().map(Hangar::con_su_salida))
                .all(|[a, b]| (0..2).any(|i| a[i] - max[i] > CALLE || min[i] - b[i] > CALLE));
            let vale = cabe
                && suelta
                && libre(&salida, 6.0)
                && puntos.iter().all(|p| libre(p, objetivos::RADIO + CALLE));
            vale.then_some(puesto)
        });
        puestos.extend(elegido);
    }
    puestos
}

type Triangulo = [V3; 3];

/// Lo primero que hay por una línea: a qué distancia, y hacia dónde mira.
fn rayo(triangulos: &[Triangulo], desde: V3, rumbo: V3) -> Option<(f32, V3)> {
    let mut mejor: Option<(f32, &Triangulo)> = None;
    for t in triangulos {
        let (a, b) = (resta(t[1], t[0]), resta(t[2], t[0]));
        let p = vectorial(rumbo, b);
        let det = escalar(a, p);
        if det.abs() < 1e-7 {
            continue;
        }
        let s = resta(desde, t[0]);
        let u = escalar(s, p) / det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = vectorial(s, a);
        let (v, lejos) = (escalar(rumbo, q) / det, escalar(b, q) / det);
        if v >= 0.0 && u + v <= 1.0 && lejos > 1e-3 && mejor.is_none_or(|(m, _)| lejos < m) {
            mejor = Some((lejos, t));
        }
    }
    let (lejos, [a, b, c]) = mejor?;
    let mira = unitario(vectorial(resta(*b, *a), resta(*c, *a)));
    // Hacia el lado del que viene la línea.
    let s = if escalar(mira, rumbo) > 0.0 {
        -1.0
    } else {
        1.0
    };
    Some((lejos, por(mira, s)))
}

/// Los sitios del casco, que se buscan una sola vez para cada nave: son siempre los mismos.
pub fn del_casco(plano: &Plano, macizo: &[Triangulo]) -> Arc<Vec<Sitio>> {
    type Clave = (u8, [u32; 2], [usize; 3]);
    static HECHOS: Mutex<Vec<(Clave, Arc<Vec<Sitio>>)>> = Mutex::new(Vec::new());
    let clave = (
        plano.capital as u8,
        [plano.ancho, plano.largo].map(f32::to_bits),
        [plano.grupos, plano.torres, plano.lanzacohetes],
    );
    let mut hechos = HECHOS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, suyos)) = hechos.iter().find(|(c, _)| *c == clave) {
        return suyos.clone();
    }
    let suyos = Arc::new(buscar(plano, macizo));
    if hechos.len() >= 16 {
        hechos.remove(0);
    }
    hechos.push((clave, suyos.clone()));
    suyos
}

/// Busca donde el casco es plano y está despejado, mirándolo desde abajo, desde los costados y desde arriba por
/// turnos: así no queda ningún lado vacío.
fn buscar(plano: &Plano, macizo: &[Triangulo]) -> Vec<Sitio> {
    let total = plano.grupos + plano.torres;
    let k = plano.escala();
    let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in macizo.iter().flatten() {
        min = [0, 1, 2].map(|i| min[i].min(p[i]));
        max = [0, 1, 2].map(|i| max[i].max(p[i]));
    }
    let puntos: Vec<V3> = (plano.capital.anclajes().iter())
        .filter_map(|(desde, hacia)| {
            let (desde, a) = (plano.punto(*desde), plano.punto(suma(*desde, *hacia)));
            let rumbo = unitario(resta(a, desde));
            Some(suma(desde, por(rumbo, rayo(macizo, desde, rumbo)?.0)))
        })
        .collect();
    let medio = plano.ancho / 2.0;
    let mut sitios: Vec<Sitio> = Vec::new();
    let mut torres = 0;
    let mut desde_aqui = None;
    for i in 0..2 * INTENTOS {
        let de_cohetes = sitios.len() >= total || i >= INTENTOS || desde_aqui.is_some();
        if de_cohetes
            && sitios.len() >= *desde_aqui.get_or_insert(sitios.len()) + plano.lanzacohetes
        {
            break;
        }
        let n = |k: usize| azar(1234, i * 7 + k);
        let entre = |eje: usize, parte: f32| min[eje] + (max[eje] - min[eje]) * parte;
        let (z, fuera) = (entre(2, n(0)), 5.0 * k);
        let bajo = min[1] * (1.0 - n(1));
        let (desde, rumbo) = match i % 4 {
            0 => ([entre(0, n(1)), min[1] - fuera, z], [0.0, 1.0, 0.0]),
            1 => ([min[0] - fuera, bajo, z], [1.0, 0.0, 0.0]),
            2 => ([max[0] + fuera, bajo, z], [-1.0, 0.0, 0.0]),
            _ => ([entre(0, n(1)), max[1] + fuera, z], [0.0, -1.0, 0.0]),
        };
        let Some((lejos, mira)) = rayo(macizo, desde, rumbo) else {
            continue;
        };
        let o = suma(desde, por(rumbo, lejos));
        // Encima del tablero, en su borde y en el puente no.
        let tablero = o[1] > -0.5 * k
            && (o[0] - medio).abs() < medio + 5.0 * k
            && (-2.0 * k..plano.largo + 26.0 * k).contains(&o[2]);
        let cerca = |p: V3, lejos: f32| largo(resta(p, o)) < lejos * k;
        if tablero
            || plano.junto_a_una_boca(o)
            || puntos.iter().any(|p| cerca(*p, DEL_PUNTO))
            || (sitios.iter()).any(|s| {
                cerca(
                    s.marco.o,
                    if de_cohetes {
                        ENTRE_LO_DEMAS
                    } else {
                        SEPARADOS
                    },
                )
            })
        {
            continue;
        }
        // A lo largo de la nave. Mirando a proa o a popa están la turbina y los motores.
        let v = resta([0.0, 0.0, 1.0], por(mira, mira[2]));
        if largo(v) < 0.6 {
            continue;
        }
        let v = unitario(v);
        let marco = Marco {
            o,
            e: [vectorial(mira, v), mira, v],
        };
        // Las Torres, por igual entre lo demás.
        let toca_torre = !de_cohetes
            && ((torres + 1) * total <= (sitios.len() + 1) * plano.torres
                || sitios.len() - torres >= plano.grupos);
        let grupo = Grupo::new(200 + i, MENORES * k);
        let ocupa = match toca_torre || de_cohetes {
            true => [2.6; 2],
            false => [0, 1].map(|j| grupo.casa[j] + ENTRA),
        };
        // Las esquinas caen en el mismo plano, y por encima no hay nada.
        let firme = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .iter()
            .all(|[a, b]| {
                let desde = marco.en([a * ocupa[0], 3.0, b * ocupa[1]]);
                rayo(macizo, desde, por(mira, -1.0)).is_some_and(|(l, _)| (l - 3.0).abs() < 0.8)
            });
        let libre = || {
            let encima = rayo(macizo, marco.en([0.0, 0.5, 0.0]), mira);
            encima.is_none_or(|(l, _)| l > DESPEJADO * k)
        };
        // Ni a los lados, en todo lo que mide de alto.
        let (cima, aire) = match toca_torre {
            _ if de_cohetes => (HUECO_DE_COHETES, 1.0),
            true => (HUECO_DE_TORRE, 1.6),
            false => (grupo.cima, 0.5),
        };
        let holgada = || {
            [0.25, 0.6, 1.0].iter().all(|parte| {
                let desde = marco.en([0.0, parte * cima, 0.0]);
                [(marco.e[0], ocupa[0]), (marco.e[2], ocupa[1])]
                    .into_iter()
                    .flat_map(|(eje, mide)| [(eje, mide), (por(eje, -1.0), mide)])
                    .all(|(eje, mide)| {
                        rayo(macizo, desde, eje).is_none_or(|(l, _)| l > mide + aire)
                    })
            })
        };
        if firme && libre() && holgada() {
            torres += toca_torre as usize;
            sitios.push(Sitio {
                marco,
                lleva: match toca_torre {
                    _ if de_cohetes => Lleva::Lanzacohetes,
                    true => Lleva::Torre,
                    false => Lleva::Grupo(grupo),
                },
            });
        }
    }
    sitios
}

impl Casco {
    /// Lo que se le añade a una nave: las construcciones del casco.
    pub fn construir(&mut self, plano: &Plano) {
        let sitios = match plano.grupos + plano.torres + plano.lanzacohetes {
            0 => Arc::default(),
            _ => del_casco(plano, &self.macizo),
        };
        let grupos = sitios.iter().filter_map(|s| match &s.lleva {
            Lleva::Grupo(grupo) => Some((s, grupo)),
            _ => None,
        });
        for (i, (s, grupo)) in grupos.enumerate() {
            self.grupo(&s.marco, grupo, -HUNDIDA, (&plano.ventanas, i));
        }
    }

    /// Las de una cubierta.
    pub fn sobre_la_cubierta(&mut self, puestos: &[Puesto], ventanas: &Ventanas) {
        for (i, p) in puestos.iter().enumerate() {
            let marco = Marco::recto([p.sitio[0], 0.0, p.sitio[1]]);
            self.grupo(&marco, &p.grupo, 0.0, (ventanas, i));
        }
    }

    pub fn plana(&mut self, marco: &Marco, cara: &[V3], tono: Tono, dentro: V3, macizo: bool) {
        self.cara(
            cara.iter().map(|p| marco.en(*p)).collect(),
            tono,
            marco.en(dentro),
        );
        if macizo {
            // Ya vuelta hacia fuera.
            let c = &self.caras[self.caras.len() - 1].0;
            (self.macizo).extend((1..c.len() - 1).map(|i| [c[0], c[i], c[i + 1]]));
        }
    }

    /// Un tronco de pirámide: lo que mide a cada lado y a qué altura está, abajo y arriba; y el tono de las paredes y
    /// el del techo.
    fn tronco(
        &mut self,
        marco: &Marco,
        (abajo, y0): ([f32; 2], f32),
        (arriba, y1): ([f32; 2], f32),
        [pared, techo]: [Tono; 2],
    ) {
        let esquinas = |[x, z]: [f32; 2], y: f32| [[-x, y, -z], [x, y, -z], [x, y, z], [-x, y, z]];
        let (a, b) = (esquinas(abajo, y0), esquinas(arriba, y1));
        let medio = [0.0, (y0 + y1) / 2.0, 0.0];
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.plana(marco, &[a[i], a[j], b[j], b[i]], pared, medio, true);
            for filo in [[b[i], b[j]], [a[i], b[i]], [a[i], a[j]]] {
                self.filos.push(filo.map(|p| marco.en(p)));
            }
        }
        self.plana(marco, &b, techo, medio, true);
        self.plana(marco, &a, pared, medio, true);
    }

    /// Las ventanas de un tronco, por sus cuatro paredes: a qué altura están y lo que miden de alto.
    fn luces(
        &mut self,
        marco: &Marco,
        ([ax, az], y0): ([f32; 2], f32),
        ([bx, bz], y1): ([f32; 2], f32),
        [y, alto]: [f32; 2],
        (bandas, trozos, color): (&[Banda], &[[f32; 2]], V3),
    ) {
        for b in bandas {
            let [y, arriba] = b.altos.map(|a| y + (0.5 + a) * alto);
            let en = |y: f32| {
                let t = (y - y0) / (y1 - y0);
                [ax + (bx - ax) * t + 0.05, az + (bz - az) * t + 0.05]
            };
            let ([wx, wz], [vx, vz]) = (en(y), en(arriba));
            for lado in 0..4 {
                for [p, q] in trozos {
                    // Las paredes van de dos en dos: la línea dobla la esquina que comparten.
                    let [p, q] = match lado {
                        0 | 3 => [1.0 - q, 1.0 - p],
                        _ => [*p, *q],
                    };
                    let s = |w: f32, t: f32| (2.0 * t - 1.0) * w;
                    let cara = match lado {
                        0 | 2 => {
                            let l = lado as f32 - 1.0;
                            [[p, y], [q, y], [q, arriba], [p, arriba]].map(|[t, alto]| {
                                let (x, z) = if alto == y { (wx, wz) } else { (vx, vz) };
                                [s(x, t), alto, l * z]
                            })
                        }
                        _ => {
                            let l = 2.0 - lado as f32;
                            [[p, y], [q, y], [q, arriba], [p, arriba]].map(|[t, alto]| {
                                let (x, z) = if alto == y { (wx, wz) } else { (vx, vz) };
                                [l * x, alto, s(z, t)]
                            })
                        }
                    };
                    let tono = Tono::Luz(por(color, b.luz));
                    self.plana(marco, &cara, tono, [0.0, y, 0.0], false);
                }
            }
        }
    }

    fn grupo(
        &mut self,
        marco: &Marco,
        g: &Grupo,
        suelo: f32,
        (ventanas, puesto): (&Ventanas, usize),
    ) {
        // Mezclados, van por turnos: así no se juntan los del mismo. Los dos cuerpos de un edificio llevan el suyo.
        let estilo = ventanas.toca(puesto);
        let (bandas, trozos) = (ventanas.bandas(estilo), ventanas::trozos(estilo));
        let [de_abajo, de_arriba] = ventanas.colores();
        let (claro, oscuro) = (Tono::Casco, Tono::Oscuro);
        let menos = |m: [f32; 2], n: f32| m.map(|m| m - n);
        let (abajo, arriba) = ((g.casa, suelo), (menos(g.casa, ENTRA), g.alto));
        self.tronco(marco, abajo, arriba, [oscuro, claro]);
        let donde = [g.alto * 0.45, 0.5 * g.escala.max(0.6)];
        self.luces(marco, abajo, arriba, donde, (&bandas, trozos, de_abajo));
        let encima = marco.mueve([0.0, 0.0, g.atras]);
        let (abajo, arriba) = ((g.bloque, g.alto), (menos(g.bloque, ENTRA), g.cima));
        self.tronco(&encima, abajo, arriba, [claro, claro]);
        let donde = [g.cima - 1.4 * g.escala.max(0.6), 0.6 * g.escala.max(0.6)];
        self.luces(&encima, abajo, arriba, donde, (&bandas, trozos, de_arriba));
        // La antena no para a nadie.
        let macizo = self.macizo.len();
        let antena = marco.mueve([g.bloque[0] * 0.3, 0.0, g.atras]);
        let (abajo, arriba) = (([0.2; 2], g.cima), ([0.08; 2], g.cima + 4.0 * g.escala));
        self.tronco(&antena, abajo, arriba, [oscuro, oscuro]);
        self.macizo.truncate(macizo);
        for (i, ([x, z], mide, alto)) in g.bultos.iter().enumerate() {
            let marco = marco.mueve([*x, 0.0, *z]);
            let tono = if i % 3 == 0 { claro } else { oscuro };
            let arriba = (mide.map(|m| m * 0.88), *alto);
            self.tronco(&marco, (*mide, suelo), arriba, [tono, claro]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::CAPITALES;
    use crate::config::Config;
    use crate::tablero::{CUERPO, Cuadro, Tablero};

    fn plano(capital: crate::capitales::Capital, medidas: [f32; 2]) -> Plano {
        Plano {
            grupos: 40,
            torres: 12,
            lanzacohetes: 6,
            ..Plano::pelado(capital, medidas)
        }
    }

    #[test]
    fn no_queda_ningun_lado_de_la_nave_vacio() {
        for capital in CAPITALES {
            let sitios = plano(capital, [60.0, 240.0]).sitios();
            let torres = sitios.iter().filter(|s| matches!(s.lleva, Lleva::Torre));
            assert_eq!((sitios.len(), torres.count()), (58, 12), "{capital:?}");
            // Las de cohetes no cambian de sitio nada de lo demás.
            let sin = Plano {
                lanzacohetes: 0,
                ..plano(capital, [60.0, 240.0])
            };
            let iguales = sin.sitios();
            assert!(
                iguales.len() == 52
                    && (iguales.iter().zip(&**sitios)).all(|(a, b)| a.marco.o == b.marco.o)
            );
            let miran =
                |vale: &dyn Fn(V3) -> bool| sitios.iter().filter(|s| vale(s.marco.e[1])).count();
            let abajo = miran(&|n| n[1] < -0.5);
            let lados = [miran(&|n| n[0] < -0.3), miran(&|n| n[0] > 0.3)];
            assert!(
                abajo >= 8 && lados.iter().all(|n| *n >= 5),
                "{capital:?} {abajo} {lados:?}"
            );
            // A lo largo, en cada tercio hay unas cuantas.
            for i in 0..3 {
                let z = 80.0 * i as f32;
                let suyas = sitios
                    .iter()
                    .filter(|s| (z..z + 80.0).contains(&s.marco.o[2]));
                assert!(suyas.count() >= 5, "{capital:?} {i}");
            }
        }
    }

    #[test]
    fn las_del_casco_se_apartan_unas_de_otras_y_de_los_puntos() {
        for capital in CAPITALES {
            for medidas in [[20.0, 80.0], [60.0, 240.0]] {
                let plano = plano(capital, medidas);
                let (sitios, k) = (plano.sitios(), plano.escala());
                let puntos = crate::chapa::Chapa::new(plano).anclajes();
                assert_eq!(puntos.len(), 4);
                for (i, s) in sitios.iter().enumerate() {
                    let lejos = |p: V3| largo(resta(p, s.marco.o));
                    let separados = match s.lleva {
                        Lleva::Lanzacohetes => 10.9,
                        _ => 16.9,
                    };
                    assert!(
                        sitios[..i]
                            .iter()
                            .all(|o| lejos(o.marco.o) >= separados * k)
                    );
                    assert!(
                        puntos.iter().all(|p| lejos(p.sitio) > 11.0 * k),
                        "{capital:?}"
                    );
                    // Los ejes son perpendiculares y miden 1.
                    let [a, b, c] = s.marco.e;
                    assert!(largo(resta(vectorial(a, b), c)) < 1e-3);
                }
            }
        }
    }

    #[test]
    fn las_de_la_cubierta_dejan_sitio_a_los_puntos_a_la_salida_y_a_quien_pasa() {
        for (cual, capital) in CAPITALES.into_iter().enumerate() {
            for (columnas, filas) in [(20, 80), (60, 240), (30, 120)] {
                for cuantas in [0, 10, EN_LA_CUBIERTA] {
                    let mut config = Config {
                        columnas,
                        filas,
                        construcciones: cuantas,
                        ..Config::default()
                    };
                    config.capital = capital;
                    let t = Tablero::new(&config, Some("")).unwrap();
                    let hay = t.construcciones.len();
                    // En una cubierta estrecha no caben tantas.
                    let bastan = if columnas < 60 { 3 } else { 9 };
                    assert!(
                        hay <= cuantas && (cuantas == 0 || hay >= bastan),
                        "{cual} {columnas} {hay}"
                    );
                    assert_eq!(t.puntos.len(), 4);
                    assert!(!t.aislados());
                    let salida = t.inicio();
                    for p in &t.construcciones {
                        let suyo = p.rectangulo();
                        assert!(aparta(salida, suyo) > 5.0);
                        assert!(t.puntos.iter().all(|q| aparta(*q, suyo) > 3.0));
                        // Es maciza hasta su altura, y encima no.
                        let [x, z] = p.sitio;
                        let alto = p.altura(p.sitio);
                        assert!(t.choca([x, alto - 0.1, z]) && !t.choca([x, alto + 0.1, z]));
                        assert!(t.tope(p.sitio, CUERPO) >= alto);
                    }
                    let muros = |c| matches!(c, Cuadro::Muro | Cuadro::Bloque | Cuadro::Tunel(_));
                    assert!(t.cajas().iter().all(|(.., c)| !muros(*c)));
                }
            }
        }
    }

    #[test]
    fn las_ventanas_solo_cambian_lo_que_se_ve() {
        use crate::ventanas::{Estilo, Ventanas};
        for capital in CAPITALES {
            let caras = |estilo| {
                let ventanas = Ventanas {
                    estilo,
                    ..Ventanas::default()
                };
                let plano = Plano {
                    ventanas,
                    ..plano(capital, [60.0, 240.0])
                };
                let casco = Casco::new(plano);
                // Las ventanas no paran a nadie ni cambian nada más.
                let luces = casco.caras.iter().filter(|c| matches!(c.1, Tono::Luz(_)));
                (casco.macizo.len(), casco.filos.len(), luces.count())
            };
            let mezcladas = caras(None);
            let puras = [Estilo::Continua, Estilo::Ventanal, Estilo::Corte].map(|e| caras(Some(e)));
            for p in puras {
                assert_eq!((p.0, p.1), (mezcladas.0, mezcladas.1), "{capital:?}");
                assert_ne!(p.2, mezcladas.2);
            }
        }
    }

    #[test]
    fn el_laberinto_solo_sale_si_se_pide() {
        let con = |laberinto| {
            let config = Config {
                laberinto,
                ..Config::default()
            };
            Tablero::new(&config, Some("1-9,40\nb12-15,50-54")).unwrap()
        };
        let (sin, con) = (con(false), con(true));
        assert!(sin.cajas().is_empty() && !sin.construcciones.is_empty());
        assert!(con.cajas().len() >= 2 && con.construcciones.is_empty());
        // Menos el que sale al azar, que lo es siempre.
        let azar = Tablero::new(&Config::default(), None).unwrap();
        assert!(azar.cajas().len() >= 2 && azar.construcciones.is_empty());
    }
}
