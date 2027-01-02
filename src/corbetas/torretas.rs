//! Las torretas de las corbetas: dos laterales por banda, con dos cañones cada una, y dos cúpulas de tres, una arriba y
//! otra abajo. Cada una se dibuja por partes: la que va fija al casco, la que gira y la que además se levanta.
//!
//! Sus medidas son en radios de su bola, con el centro en ella. Miran hacia -z y tienen lo alto hacia +y. El casco queda
//! detrás de una lateral, y debajo de una cúpula.

use super::astillero::suerte;
use crate::caza::piezas::{Pieza, TONOS, Trozo, barra, caja, caras, espejo, juntar_tonos, mover};
use crate::caza::piezas::{redondo, tubo};
use crate::mates::*;
use crate::mecha::piezas::unir;
use crate::solido::media;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

const BLANCO: usize = 0;
const GRIS: usize = 1;
const SOMBRA: usize = 2;
const NEGRO: usize = 3;
const ACERO: usize = 4;
const ROJO: usize = 5;
const OLIVA: usize = 6;
const BRONCE: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase {
    Lateral,
    Cupula,
    /// Las de la Super Corbeta: la misma, de cuatro cañones, contra un costado o tumbada sobre el casco.
    Cuadruple,
    Tumbada,
}

/// Lo que mide el radio de la bola de cada clase, en las medidas de la corbeta, y lo que hay de su centro al casco.
const RADIO: [f32; 4] = [0.052, 0.062, 0.0208, 0.0208];
const AL_CASCO: [f32; 4] = [1.55, 1.45, 1.55, 1.55];

/// Las partes de las dos, por orden: el pie y los cañones de una lateral, y el pie, los brazos y los cañones de una cúpula.
pub const PARTES: usize = 10;
/// Los cuatro cañones sin la bola: lo que ve el artillero desde dentro.
pub const POR_DENTRO: usize = 9;

/// Lo que se mueve una parte con la torreta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mueve {
    Nada,
    Gira,
    Apunta,
}

impl Clase {
    pub fn partes(self) -> &'static [(usize, Mueve)] {
        match self {
            Self::Lateral => &[(0, Mueve::Nada), (1, Mueve::Apunta)],
            Self::Cupula => &[(2, Mueve::Nada), (3, Mueve::Gira), (4, Mueve::Apunta)],
            Self::Cuadruple => &[(5, Mueve::Nada), (6, Mueve::Apunta)],
            Self::Tumbada => &[(7, Mueve::Nada), (8, Mueve::Gira), (6, Mueve::Apunta)],
        }
    }

    /// Lo más que gira hacia cada lado, y lo que baja y sube sus cañones.
    pub fn topes(self) -> (f32, [f32; 2]) {
        match self {
            Self::Lateral | Self::Cuadruple => (1.05, [-0.85, 0.85]),
            Self::Cupula => (PI, [-0.06, 1.35]),
            Self::Tumbada => (PI, [-0.06, 1.35]),
        }
    }

    /// Las puntas de sus cañones.
    pub fn bocas(self) -> &'static [V3] {
        match self {
            Self::Lateral => &[[-1.42, 0.0, -4.3], [1.42, 0.0, -4.3]],
            Self::Cupula => &[[-0.6, 0.0, -3.5], [0.0, 0.0, -3.5], [0.6, 0.0, -3.5]],
            // De dos en dos: las de arriba y las de abajo.
            Self::Cuadruple | Self::Tumbada => &[
                [-LADO, PISO, BOCA],
                [LADO, PISO, BOCA],
                [-LADO, -PISO, BOCA],
                [LADO, -PISO, BOCA],
            ],
        }
    }
}

/// Dónde va una torreta de una corbeta.
pub struct Soporte {
    pub clase: Clase,
    /// El centro de su bola, y cómo está puesta.
    pub sitio: V3,
    pub puesta: Giro,
    /// La placa del casco en la que va: si salta, salta con ella.
    pub placa: usize,
}

impl Soporte {
    /// Con el punto del casco en el que se apoya y hacia dónde mira el casco allí.
    pub fn new(clase: Clase, apoyo: V3, fuera: V3, piezas: &[Pieza]) -> Self {
        let puesta = match clase {
            Clase::Lateral | Clase::Cuadruple => {
                Giro::new([0.0, 1.0, 0.0], -FRAC_PI_2 * fuera[0].signum())
            }
            Clase::Cupula | Clase::Tumbada if fuera[1] < 0.0 => Giro::new([0.0, 0.0, 1.0], PI),
            Clase::Cupula | Clase::Tumbada => Giro::default(),
        };
        let lejos = |p: &Pieza| {
            let suyos = p
                .triangulos
                .iter()
                .map(|(t, ..)| largo(resta(media(t), apoyo)));
            suyos.fold(f32::MAX, f32::min)
        };
        let gruesas = piezas.iter().filter(|p| !p.fina);
        let placa = gruesas.min_by(|a, b| lejos(a).total_cmp(&lejos(b)));
        let alto = AL_CASCO[clase as usize] * RADIO[clase as usize];
        Self {
            clase,
            sitio: suma(apoyo, por(fuera, alto)),
            puesta,
            placa: placa.map_or(0, |p| p.placa),
        }
    }

    /// Los ángulos con los que apunta hacia un lado, en las medidas de la corbeta, sin contar sus topes.
    pub fn angulos(&self, hacia: V3) -> [f32; 2] {
        let [x, y, z] = self.puesta.al_reves().girar(hacia);
        [x.atan2(-z), y.atan2(x.hypot(z))]
    }

    /// Cómo está una de sus partes.
    pub fn giro(&self, mueve: Mueve, [gira, alza]: [f32; 2]) -> Giro {
        let gira = Giro::new([0.0, 1.0, 0.0], -gira);
        match mueve {
            Mueve::Nada => self.puesta,
            Mueve::Gira => gira.luego(self.puesta),
            Mueve::Apunta => Giro::new([1.0, 0.0, 0.0], alza)
                .luego(gira)
                .luego(self.puesta),
        }
    }

    /// Un punto de sus cañones, en las medidas de la corbeta.
    pub fn en(&self, angulos: [f32; 2], punto: V3) -> V3 {
        let suyo = por(punto, RADIO[self.clase as usize]);
        suma(self.sitio, self.giro(Mueve::Apunta, angulos).girar(suyo))
    }
}

/// Las partes, ya en las medidas de la corbeta.
pub fn partes() -> &'static [Vec<Pieza>; PARTES] {
    static TODAS: OnceLock<[Vec<Pieza>; PARTES]> = OnceLock::new();
    TODAS.get_or_init(|| {
        let [lateral, cupula, cuatro, tumbada] = RADIO;
        [
            pie_lateral().acabar(lateral),
            canones_laterales().acabar(lateral),
            pie_de_cupula().acabar(cupula),
            brazos_de_cupula().acabar(cupula),
            canones_de_cupula().acabar(cupula),
            pie_fino().acabar(cuatro),
            cuatro_canones().acabar(cuatro),
            tumbar(trompeta()).acabar(tumbada),
            tumbar(abrazo()).acabar(tumbada),
            solo_los_cuatro().acabar(cuatro),
        ]
    })
}

pub fn tonos(color: V3) -> [f32; 4 * TONOS] {
    juntar_tonos([
        (color, 1.0),
        (por(color, 0.74), 1.0),
        (por(color, 0.42), 1.0),
        ([0.05, 0.053, 0.06], 1.0),
        ([0.42, 0.47, 0.54], 1.0),
        ([0.86, 0.3, 0.14], 1.0),
        ([0.36, 0.34, 0.2], 1.0),
        ([0.58, 0.42, 0.16], 1.0),
    ])
}

#[derive(Default)]
struct Taller(Vec<(bool, Trozo)>);

impl Taller {
    fn pon(&mut self, trozos: impl IntoIterator<Item = Trozo>) {
        self.0.extend(trozos.into_iter().map(|t| (false, t)));
    }

    /// Detalles que de lejos no se distinguen.
    fn fino(&mut self, trozos: impl IntoIterator<Item = Trozo>) {
        self.0.extend(trozos.into_iter().map(|t| (true, t)));
    }

    /// Lo que se ha puesto desde cierto punto, también al otro lado.
    fn reflejar(&mut self, desde: usize) {
        let otros: Vec<_> = (self.0[desde..].iter())
            .map(|(fino, t)| (*fino, espejo(t)))
            .collect();
        self.0.extend(otros);
    }

    fn acabar(self, radio: f32) -> Vec<Pieza> {
        let pieza = |(fina, t): (bool, Trozo)| {
            let (tono, triangulos) = mover(&t, |p| por(p, radio), |n| n);
            Pieza {
                placa: 0,
                tono,
                fina,
                triangulos,
            }
        };
        self.0.into_iter().map(pieza).collect()
    }
}

/// Un punto a cierta distancia del centro, por su ángulo alrededor de x, de 0 delante a 90 arriba, y lo que se va hacia
/// el lado.
fn polar(r: f32, a: f32, b: f32) -> V3 {
    let ((s, c), (sb, cb)) = (a.to_radians().sin_cos(), b.to_radians().sin_cos());
    [r * sb, r * cb * s, -r * cb * c]
}

/// Alrededor de y, desde delante hacia la derecha.
fn rueda(r: f32, y: f32, grados: f32) -> V3 {
    let (s, c) = grados.to_radians().sin_cos();
    [r * s, y, -r * c]
}

/// Una superficie lisa dada por dos parámetros de 0 a 1, que mira hacia donde se aleja de un punto.
fn piel(
    tono: usize,
    [nu, nv]: [usize; 2],
    dentro: V3,
    bordes: bool,
    en: impl Fn(f32, f32) -> V3,
) -> Trozo {
    let normal = |u: f32, v: f32| {
        const E: f32 = 2e-3;
        let (u, v) = (u.clamp(E, 1.0 - E), v.clamp(E, 1.0 - E));
        let n = unitario(vectorial(
            resta(en(u + E, v), en(u - E, v)),
            resta(en(u, v + E), en(u, v - E)),
        ));
        if escalar(n, resta(en(u, v), dentro)) < 0.0 {
            por(n, -1.0)
        } else {
            n
        }
    };
    let mut t = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let uv = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                .map(|(i, j)| [i as f32 / nu as f32, j as f32 / nv as f32]);
            let (p, n) = (uv.map(|[u, v]| en(u, v)), uv.map(|[u, v]| normal(u, v)));
            // Los lados de cada cuadro que no son el borde de la superficie.
            let liso = [j > 0, i + 1 < nu, j + 1 < nv, i > 0].map(|l| l || !bordes);
            for (k, l) in [
                ([0, 1, 2], [liso[1], true, liso[0]]),
                ([0, 2, 3], [liso[2], liso[3], true]),
            ] {
                let (mut e, mut m, mut l) = (k.map(|k| p[k]), k.map(|k| n[k]), l);
                let cara = vectorial(resta(e[1], e[0]), resta(e[2], e[0]));
                if largo(cara) < 1e-7 {
                    continue;
                }
                if escalar(cara, m[0]) < 0.0 {
                    e.swap(1, 2);
                    m.swap(1, 2);
                    l.swap(1, 2);
                }
                t.push((e, l, Some(m)));
            }
        }
    }
    (tono, t)
}

/// Una plancha curva con su grueso: el tercer parámetro va de la cara de dentro, 0, a la de fuera, 1.
fn concha(tono: usize, n: [usize; 2], dentro: V3, en: impl Fn(f32, f32, f32) -> V3) -> Vec<Trozo> {
    let medio = en(0.5, 0.5, 0.5);
    vec![
        piel(tono, n, dentro, true, |u, v| en(u, v, 1.0)),
        piel(tono, [n[0], 1], medio, true, |u, h| en(u, 0.0, h)),
        piel(tono, [n[0], 1], medio, true, |u, h| en(u, 1.0, h)),
        piel(tono, [n[1], 1], medio, true, |v, h| en(0.0, v, h)),
        piel(tono, [n[1], 1], medio, true, |v, h| en(1.0, v, h)),
    ]
}

/// Una junta que va de punto en punto sobre una bola, cada uno por sus dos ángulos.
fn junta(tono: usize, puntos: &[[f32; 2]], ancho: f32) -> Vec<Trozo> {
    let tramo = |p: &[[f32; 2]]| {
        let ([a0, b0], [a1, b1]) = (p[0], p[1]);
        let trozos = ((a1 - a0).hypot(b1 - b0) / 12.0).ceil().max(1.0) as usize;
        let en = |k: f32| polar(1.006, a0 + (a1 - a0) * k, b0 + (b1 - b0) * k);
        let lado = unitario(vectorial(resta(en(1.0), en(0.0)), en(0.5)));
        let n = [trozos, 1];
        piel(tono, n, [0.0; 3], false, move |u, v| {
            suma(en(u), por(lado, ancho * (v - 0.5)))
        })
    };
    puntos.windows(2).map(tramo).collect()
}

/// Un trozo de casquete que sobresale de una bola.
fn placa(tono: usize, [a0, a1]: [f32; 2], [b0, b1]: [f32; 2], saca: f32) -> Vec<Trozo> {
    let n = [
        ((a1 - a0).abs() / 11.0).ceil() as usize,
        ((b1 - b0).abs() / 11.0).ceil() as usize,
    ];
    concha(tono, n, [0.0; 3], |u, v, h| {
        polar(1.0 + saca * h, a0 + (a1 - a0) * u, b0 + (b1 - b0) * v)
    })
}

/// Un cilindro de un punto a otro, con su radio en cada extremo.
fn rodillo(tono: usize, a: V3, b: V3, [r0, r1]: [f32; 2], n: usize) -> Trozo {
    redondo(tono, [a, b], n, &[[0.0, r0], [1.0, r1]], 1.0, [true; 2])
}

/// Algo redondo alrededor de y: por secciones, su altura y su radio.
fn torno(tono: usize, n: usize, secciones: &[[f32; 2]]) -> Trozo {
    redondo(
        tono,
        [[0.0; 3], [0.0, 1.0, 0.0]],
        n,
        secciones,
        1.0,
        [false; 2],
    )
}

/// El pie de una lateral: una trompeta contra el casco y las dos pestañas que abrazan la bola por arriba y por abajo.
fn pie_lateral() -> Taller {
    let mut t = trompeta();
    pestanas(&mut t, [1.0; 2]);
    t
}

/// El de una de cuatro cañones: solo un cuello fino hasta el casco, sin plato.
fn pie_fino() -> Taller {
    let mut t = Taller::default();
    let eje = [[0.0; 3], [0.0, 0.0, 1.0]];
    let cuello = |tono, s: &[[f32; 2]]| redondo(tono, eje, 28, s, 1.0, [true, false]);
    t.pon([
        cuello(BLANCO, &[[0.66, 0.74], [0.95, 0.66], [1.12, 0.56]]),
        cuello(SOMBRA, &[[1.12, 0.5], [1.2, 0.5]]),
        cuello(BLANCO, &[[1.2, 0.56], [1.42, 0.58]]),
        // Lo que se mete en el casco, que va inclinado.
        cuello(GRIS, &[[1.42, 0.64], [3.4, 0.64]]),
    ]);
    pestanas(&mut t, [1.0; 2]);
    t
}

fn trompeta() -> Taller {
    let mut t = Taller::default();
    let eje = [[0.0; 3], [0.0, 0.0, 1.0]];
    let trompeta = |tono, s: &[[f32; 2]]| redondo(tono, eje, 40, s, 1.0, [true, false]);
    t.pon([
        trompeta(
            BLANCO,
            &[
                [0.62, 0.8],
                [0.82, 0.84],
                [0.98, 0.94],
                [1.1, 1.1],
                [1.2, 1.3],
            ],
        ),
        trompeta(SOMBRA, &[[1.2, 1.27], [1.23, 1.33]]),
        trompeta(BLANCO, &[[1.22, 1.34], [1.33, 1.66], [1.38, 1.84]]),
        trompeta(GRIS, &[[1.38, 1.84], [1.5, 1.86]]),
        // Lo que se mete en el casco, por si no es plano.
        trompeta(SOMBRA, &[[1.5, 1.78], [3.2, 1.6]]),
    ]);
    t
}

/// Las dos pestañas, con la parte de su largo que tiene cada una.
fn pestanas(t: &mut Taller, largos: [f32; 2]) {
    for (lado, largo) in [(1.0, largos[0]), (-1.0, largos[1])] {
        let ancho = |u: f32| {
            let punta = ((u - 0.78) / 0.22).max(0.0);
            0.66 * (1.0 - 0.42 * punta * punta) * (1.0 - 0.18 * (1.0 - u))
        };
        let pestana = |u0: f32, u1: f32, parte: f32, r0: f32, r1: f32| {
            move |u: f32, v: f32, h: f32| {
                let u = u0 + (u1 - u0) * u;
                let a = (168.0 - 112.0 * largo * u).to_radians();
                // Se abre hacia el casco.
                let r = r0 + (r1 - r0) * h + 0.1 * (1.0 - u).powi(3);
                let x = parte * ancho(u) * (2.0 * v - 1.0);
                // Algo curva también a lo ancho.
                let r = r - 0.16 * x * x;
                [x, lado * r * a.sin(), -r * a.cos()]
            }
        };
        t.pon(concha(
            BLANCO,
            [14, 6],
            [0.0; 3],
            pestana(0.0, 1.0, 1.0, 1.07, 1.24),
        ));
        // La cara que mira a la bola.
        let dentro = pestana(0.0, 1.0, 1.0, 1.07, 1.24);
        t.pon([piel(
            SOMBRA,
            [14, 2],
            [0.0, lado * 9.0, 0.0],
            false,
            |u, v| dentro(u, v, 0.0),
        )]);
        t.pon(concha(
            BLANCO,
            [8, 3],
            [0.0; 3],
            pestana(0.4, 0.93, 0.62, 1.23, 1.29),
        ));
        t.fino(concha(
            SOMBRA,
            [5, 1],
            [0.0; 3],
            pestana(0.52, 0.8, 0.2, 1.28, 1.3),
        ));
    }
}

/// Las pestañas de una tumbada: la de delante, corta, para que se vea el visor.
fn abrazo() -> Taller {
    let mut t = Taller::default();
    pestanas(&mut t, [0.46, 1.0]);
    t
}

/// De apoyarse por detrás a apoyarse por debajo.
fn tumbar(t: Taller) -> Taller {
    let g = |[x, y, z]: V3| [x, -z, -y];
    // Es un reflejo: se le da la vuelta a cada triángulo.
    let vuelta = |(fino, (tono, ts)): (bool, Trozo)| {
        let ts = ts.into_iter().map(|([a, b, c], [i, j, k], n)| {
            (
                [g(a), g(c), g(b)],
                [i, k, j],
                n.map(|[a, b, c]| [g(a), g(c), g(b)]),
            )
        });
        (fino, (tono, ts.collect()))
    };
    Taller(t.0.into_iter().map(vuelta).collect())
}

/// Lo que se mueve de una lateral: la bola, sus dos tambores y los dos cañones.
fn canones_laterales() -> Taller {
    let mut t = Taller::default();
    bola(&mut t);
    let desde = t.0.len();
    un_canon_lateral(&mut t);
    t.reflejar(desde);
    t
}

/// Lo que están los cañones de una de cuatro por encima y por debajo del medio, y lo que adelgazan.
const PISO: f32 = 0.55;
const FINO: f32 = 1.12;
/// Lo que queda de su largo: el 40 %, con la bola un 20 % menor.
const CORTO: f32 = 0.5;
/// Hasta dónde llegan, y lo que están hacia los lados.
const BOCA: f32 = -4.3 * CORTO;
const LADO: f32 = X + 0.06;

/// Lo mismo, con cuatro cañones: dos por lado, uno encima de otro.
fn cuatro_canones() -> Taller {
    let mut t = Taller::default();
    bola(&mut t);
    t.0.extend(solo_los_cuatro().0);
    t
}

fn solo_los_cuatro() -> Taller {
    let mut t = Taller::default();
    let desde = t.0.len();
    tambor(&mut t);
    fuelles(&mut t, 0.96);
    let mut uno = Taller::default();
    un_canon(&mut uno);
    for y in [PISO, -PISO] {
        let en = |[x, y0, z]: V3| [X + 0.06 + (x - X) * FINO, y + y0 * FINO, z * CORTO];
        t.0.extend((uno.0.iter()).map(|(fino, t)| (*fino, mover(t, en, |n| n))));
    }
    // Lo que une los dos, por detrás y a media caña.
    for (d, medio) in [(0.3, 0.16), (1.9 * CORTO, 0.09)] {
        t.pon([caja(
            GRIS,
            [X - 0.15, -0.2, -d - medio],
            [X + 0.15, 0.2, -d + medio],
        )]);
    }
    t.reflejar(desde);
    t
}

fn bola(t: &mut Taller) {
    t.pon([piel(GRIS, [36, 12], [0.0; 3], false, |u, v| {
        polar(1.0, 360.0 * u, 62.0 * (2.0 * v - 1.0))
    })]);
    // Las juntas, quebradas como las de un circuito.
    for s in [1.0, -1.0] {
        for camino in [
            vec![
                [20.0, 48.0],
                [34.0, 48.0],
                [42.0, 38.0],
                [42.0, 22.0],
                [56.0, 8.0],
            ],
            vec![[42.0, 30.0], [30.0, 22.0], [30.0, 10.0]],
            vec![
                [-18.0, 50.0],
                [-32.0, 40.0],
                [-32.0, 20.0],
                [-46.0, 20.0],
                [-52.0, 4.0],
            ],
            vec![[6.0, 52.0], [-4.0, 42.0], [-4.0, 26.0]],
            vec![[60.0, 52.0], [60.0, 34.0], [70.0, 26.0]],
            vec![[-60.0, 50.0], [-54.0, 34.0], [-66.0, 26.0]],
            vec![[24.0, 30.0], [12.0, 30.0], [8.0, 36.0]],
            vec![[110.0, 50.0], [110.0, 20.0], [130.0, 10.0]],
        ] {
            let puntos: Vec<_> = camino.iter().map(|[a, b]| [*a, s * b]).collect();
            t.fino(junta(SOMBRA, &puntos, 0.022));
        }
        t.fino(placa(BLANCO, [33.0, 41.0], [24.0 * s, 36.0 * s], 0.014));
        t.fino(placa(BLANCO, [-30.0, -20.0], [22.0 * s, 38.0 * s], 0.014));
        t.fino(placa(BLANCO, [46.0, 58.0], [30.0 * s, 46.0 * s], 0.014));
    }
    // El visor de delante: negro, con su telaraña.
    let ojo =
        |tono, z: [f32; 2], r: [f32; 2]| rodillo(tono, [0.0, 0.0, -z[0]], [0.0, 0.0, -z[1]], r, 28);
    t.pon([
        ojo(BLANCO, [0.9, 1.0], [0.42, 0.4]),
        ojo(NEGRO, [0.9, 1.012], [0.35, 0.35]),
    ]);
    for i in 0..8 {
        let (s, c) = (i as f32 * TAU / 8.0 + 0.2).sin_cos();
        let (s2, c2) = ((i + 1) as f32 * TAU / 8.0 + 0.2).sin_cos();
        let en = |r: f32, s: f32, c: f32| [r * c, r * s, -1.014];
        t.fino([
            barra(GRIS, en(0.1, s, c), en(0.33, s, c), 0.011),
            barra(GRIS, en(0.21, s, c), en(0.21, s2, c2), 0.01),
        ]);
    }
}

/// Donde va el cañón de la derecha.
const X: f32 = 1.42;

/// El tambor y el cañón de la derecha.
fn un_canon_lateral(t: &mut Taller) {
    tambor(t);
    fuelles(t, 0.74);
    un_canon(t);
}

fn tambor(t: &mut Taller) {
    let eje = |a: f32, b: f32| [[a, 0.0, 0.0], [b, 0.0, 0.0]];
    let disco = |tono, a, b, s: &[[f32; 2]]| redondo(tono, eje(a, b), 36, s, 1.0, [false, true]);
    t.pon([
        disco(BLANCO, 0.5, 0.78, &[[0.0, 0.93], [0.7, 0.97], [1.0, 0.92]]),
        disco(SOMBRA, 0.76, 0.84, &[[0.0, 0.84], [1.0, 0.84]]),
        disco(BLANCO, 0.82, 1.12, &[[0.0, 0.88], [0.6, 0.87], [1.0, 0.78]]),
        disco(GRIS, 1.1, 1.17, &[[0.0, 0.66], [1.0, 0.6]]),
    ]);
    // Las juntas del tambor.
    for (a, b) in [
        ([0.1, 0.58], [0.34, 0.36]),
        ([0.34, 0.36], [0.56, 0.16]),
        ([-0.3, 0.5], [-0.2, 0.2]),
        ([-0.2, 0.2], [0.1, 0.05]),
        ([-0.56, 0.1], [-0.3, -0.1]),
        ([-0.3, -0.1], [-0.34, -0.46]),
        ([0.0, -0.3], [0.3, -0.48]),
    ] {
        let en = |[z, y]: [f32; 2]| [1.172, y, z];
        t.fino([barra(SOMBRA, en(a), en(b), 0.01)]);
    }
}

/// Los fuelles, por encima y por debajo de donde nace el cañón.
fn fuelles(t: &mut Taller, alto: f32) {
    for s in [1.0, -1.0] {
        let en = |k: f32| {
            let a = (128.0 - 72.0 * k).to_radians();
            [1.0 + 0.3 * k, s * alto * a.sin(), -0.95 * a.cos() - 0.05]
        };
        for i in 0..13 {
            let (a, b) = (en(i as f32 / 13.0), en((i as f32 + 0.94) / 13.0));
            let r = if i % 2 == 0 { 0.15 } else { 0.115 };
            t.pon([rodillo(OLIVA, a, b, [r, r], 12)]);
        }
    }
}

fn un_canon(t: &mut Taller) {
    // La horquilla que lo une al tambor.
    let seccion = |d: f32, [a, b]: [f32; 2], c: f32| -> Vec<V3> {
        [
            [a - c, b],
            [a, b - c],
            [a, c - b],
            [a - c, -b],
            [c - a, -b],
            [-a, c - b],
            [-a, b - c],
            [c - a, b],
        ]
        .map(|[x, y]| [X + x, y, -d])
        .to_vec()
    };
    t.pon([
        rodillo(GRIS, [1.0, 0.0, 0.0], [X + 0.1, 0.0, 0.0], [0.36, 0.3], 24),
        caras(
            BLANCO,
            unir(
                seccion(-0.42, [0.13, 0.17], 0.05),
                seccion(0.05, [0.2, 0.3], 0.07),
            ),
        ),
        caras(
            BLANCO,
            unir(
                seccion(0.05, [0.2, 0.3], 0.07),
                seccion(0.5, [0.25, 0.37], 0.08),
            ),
        ),
        // El alma, con los tubos que asoman entre las dos tapas.
        caras(
            NEGRO,
            unir(
                seccion(0.45, [0.2, 0.3], 0.06),
                seccion(2.84, [0.18, 0.25], 0.06),
            ),
        ),
    ]);
    for (x, y) in [(0.2, 0.066), (0.2, -0.066), (-0.2, 0.066), (-0.2, -0.066)] {
        let tramo = |a: f32, b: f32| tubo(ACERO, [X + x, y], 10, &[[-b, 0.062], [-a, 0.062]]);
        t.pon([
            tramo(0.52, 1.02),
            tramo(1.1, 1.62),
            tramo(1.72, 2.26),
            tramo(2.34, 2.8),
        ]);
    }
    for d in [1.06, 1.67, 2.3] {
        t.pon([caja(
            NEGRO,
            [X - 0.255, -0.15, -d - 0.045],
            [X + 0.255, 0.15, -d + 0.045],
        )]);
    }
    for s in [1.0, -1.0] {
        let tapa = |d: f32, a: f32, [y0, y1]: [f32; 2]| -> Vec<V3> {
            let p = [
                [a, y0],
                [a, y1 - 0.09],
                [a - 0.1, y1],
                [0.1 - a, y1],
                [-a, y1 - 0.09],
                [-a, y0],
            ];
            p.map(|[x, y]| [X + x, s * y, -d]).to_vec()
        };
        // Cada tapa, más fina hacia la punta.
        t.pon([
            caras(
                BLANCO,
                unir(
                    tapa(0.48, 0.265, [0.14, 0.39]),
                    tapa(1.25, 0.265, [0.145, 0.385]),
                ),
            ),
            caras(
                BLANCO,
                unir(
                    tapa(1.25, 0.265, [0.145, 0.385]),
                    tapa(2.72, 0.245, [0.13, 0.32]),
                ),
            ),
            caras(
                GRIS,
                unir(
                    tapa(2.72, 0.245, [0.0, 0.32]),
                    tapa(2.86, 0.21, [0.0, 0.27]),
                ),
            ),
        ]);
        // Las aletas de atrás.
        for i in 0..7 {
            let d = 0.34 + 0.125 * i as f32;
            let (a, b) = (
                tapa(d, 0.3, [0.17, 0.45]),
                tapa(d + 0.06, 0.3, [0.17, 0.43]),
            );
            t.pon([caras(BLANCO, unir(a, b))]);
        }
        for i in 0..6 {
            let d = 0.43 + 0.125 * i as f32;
            t.fino([caja(
                SOMBRA,
                [X - 0.268, (s * 0.17).min(s * 0.3), -d - 0.03],
                [X + 0.268, (s * 0.17).max(s * 0.3), -d],
            )]);
        }
        // Los conductos de bronce.
        let en = |x: f32, y: f32, d: f32| [X + x, s * y, -d];
        for x in [0.275, -0.275] {
            let camino = [
                en(x * 0.8, 0.1, -0.2),
                en(x, 0.14, 0.12),
                en(x, 0.2, 0.26),
                en(x, 0.14, 0.44),
                en(x, 0.14, 1.2),
                en(x, 0.19, 1.3),
            ];
            t.fino(camino.windows(2).map(|p| barra(BRONCE, p[0], p[1], 0.014)));
        }
        for (d, ancho) in [(1.24, 0.16), (1.34, 0.12), (1.44, 0.15), (1.54, 0.1)] {
            let (a, b) = (en(-ancho, 0.3, d + 0.06), en(ancho, 0.392, d));
            let [p, q] = [0, 1].map(|i| {
                let f = [f32::min, f32::max][i];
                [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
            });
            t.fino([caja(BRONCE, p, q)]);
        }
        // Los paneles rojos, solo por fuera, con sus marcas.
        let d = if s > 0.0 { 1.34 } else { 1.48 };
        let panel = |tono, d0: f32, d1: f32, y0: f32, y1: f32, x: f32| {
            let (y0, y1) = ((s * y0).min(s * y1), (s * y0).max(s * y1));
            caja(tono, [X + 0.2, y0, -d1], [X + x, y1, -d0])
        };
        t.pon([panel(ROJO, d, d + 0.56, 0.165, 0.285, 0.278)]);
        for i in 0..4 {
            let d = d + 0.07 + 0.045 * i as f32;
            t.fino([panel(NEGRO, d, d + 0.016, 0.19, 0.26, 0.282)]);
        }
        // Las tres ventanillas.
        for (i, tono) in [ACERO, NEGRO, ACERO].into_iter().enumerate() {
            let d = 2.06 + 0.2 * i as f32;
            t.fino([
                panel(SOMBRA, d, d + 0.14, 0.17, 0.25, 0.262),
                panel(tono, d + 0.02, d + 0.12, 0.185, 0.235, 0.268),
            ]);
        }
    }
    // La boca: un cuello blanco y el tubo de acero, estriado.
    t.pon([
        tubo(
            BLANCO,
            [X, 0.0],
            24,
            &[[-3.1, 0.2], [-3.0, 0.24], [-2.84, 0.31]],
        ),
        tubo(SOMBRA, [X, 0.0], 24, &[[-3.16, 0.2], [-3.08, 0.2]]),
        tubo(
            ACERO,
            [X, 0.0],
            24,
            &[[-4.28, 0.175], [-4.2, 0.205], [-3.15, 0.165]],
        ),
        tubo(NEGRO, [X, 0.0], 20, &[[-4.286, 0.13], [-4.2, 0.13]]),
    ]);
    for i in 0..14 {
        let (s, c) = (i as f32 * TAU / 14.0).sin_cos();
        let en = |r: f32, d: f32| [X + r * c, r * s, -d];
        t.fino([barra(SOMBRA, en(0.166, 3.2), en(0.2, 4.14), 0.01)]);
    }
}

/// Un bloque puesto en una rueda alrededor de y: lo que ocupa hacia fuera, hacia arriba y en grados.
fn dovela(tono: usize, r: [f32; 2], y: [f32; 2], g: [f32; 2]) -> Trozo {
    let en = |y: f32| {
        vec![
            rueda(r[0], y, g[0]),
            rueda(r[1], y, g[0]),
            rueda(r[1], y, g[1]),
            rueda(r[0], y, g[1]),
        ]
    };
    caras(tono, unir(en(y[0]), en(y[1])))
}

/// El pie de una cúpula: un tronco de cono ancho, con su corona llena de maquinaria.
fn pie_de_cupula() -> Taller {
    let mut t = Taller::default();
    t.pon([
        torno(BLANCO, 48, &[[-1.28, 2.42], [-0.5, 1.68]]),
        torno(GRIS, 48, &[[-0.5, 1.68], [-0.4, 1.64]]),
        torno(SOMBRA, 48, &[[-1.34, 2.44], [-1.28, 2.44]]),
        torno(BLANCO, 48, &[[-1.48, 2.62], [-1.34, 2.58], [-1.34, 2.4]]),
        // Lo que se mete en el casco, por si no es plano.
        torno(SOMBRA, 48, &[[-3.0, 2.3], [-1.48, 2.5]]),
        torno(GRIS, 48, &[[-0.4, 1.64], [-0.4, 1.3]]),
        torno(NEGRO, 32, &[[-0.4, 1.3], [-0.5, 0.2]]),
    ]);
    // Los dientes del borde de abajo.
    for i in 0..24 {
        let g = i as f32 * 15.0;
        t.pon([dovela(
            BLANCO,
            [2.3, 2.7],
            [-1.46, -1.3],
            [g + 1.5, g + 11.0],
        )]);
    }
    // Las juntas del cono, y sus remates.
    let cono = |k: f32, g: f32, saca: f32| rueda(1.68 + 0.74 * k + saca, -0.5 - 0.78 * k + saca, g);
    for i in 0..9 {
        let g = 12.0 + i as f32 * 40.0;
        t.fino([barra(SOMBRA, cono(0.04, g, 0.0), cono(0.78, g, 0.0), 0.014)]);
        let k = 0.78 + 0.05 * suerte(i);
        for j in 0..5 {
            let (a, b) = (g + 8.0 * j as f32, g + 8.0 * (j + 1) as f32);
            let k = k + if j % 2 == 0 { 0.0 } else { 0.05 };
            t.fino([barra(SOMBRA, cono(k, a, 0.0), cono(k, b, 0.0), 0.012)]);
        }
        for (k, suelta) in [(0.2, 20.0), (0.9, 9.0), (0.92, 31.0)] {
            let p = cono(k, g + suelta, 0.0);
            t.fino([rodillo(SOMBRA, p, suma(p, [0.0, 0.03, 0.0]), [0.035; 2], 6)]);
        }
    }
    // El brocal, en tres arcos, y la maquinaria de la corona.
    for i in 0..3 {
        let g = 14.0 + 120.0 * i as f32;
        t.pon(concha(BLANCO, [10, 1], [0.0, -0.3, 0.0], |u, v, h| {
            let (r, y) = (1.16 + 0.17 * v, -0.45 + 0.22 * h);
            rueda(r, y, g + 92.0 * u)
        }));
    }
    for i in 0..64 {
        let (g, n) = (i as f32 * 5.625, i * 13);
        let tono = [GRIS, SOMBRA, BLANCO, ACERO, GRIS, SOMBRA][(suerte(n) * 5.9) as usize];
        let fuera = 1.4 + 0.22 * suerte(n + 1);
        let alto = -0.36 + 0.15 * suerte(n + 2);
        let ancho = 2.6 + 2.6 * suerte(n + 3);
        t.fino([dovela(
            tono,
            [fuera - 0.14, fuera + 0.02],
            [-0.42, alto],
            [g, g + ancho],
        )]);
        if i % 4 == 0 {
            let p = rueda(1.5, -0.4, g + 3.0);
            t.fino([rodillo(GRIS, p, suma(p, [0.0, 0.16, 0.0]), [0.05, 0.04], 8)]);
        }
    }
    for i in 0..6 {
        let p = rueda(1.66, -0.52, 28.0 + 60.0 * i as f32);
        let arriba = |alto: f32| suma(p, [0.0, alto, 0.0]);
        t.pon([
            rodillo(BLANCO, p, arriba(0.2), [0.2; 2], 18),
            rodillo(GRIS, arriba(0.2), arriba(0.25), [0.13, 0.11], 14),
        ]);
    }
    // La ranura de delante y la tubería de atrás.
    t.pon([
        dovela(BLANCO, [1.5, 1.84], [-0.74, -0.34], [-15.0, 15.0]),
        dovela(NEGRO, [1.6, 1.85], [-0.66, -0.52], [-12.0, 12.0]),
    ]);
    for (r, y) in [(1.72, -0.3), (1.8, -0.38)] {
        let en = |g: f32| rueda(r, y, g);
        t.fino((0..5).map(|i| {
            let g = 128.0 + 9.0 * i as f32;
            barra(ACERO, en(g), en(g + 9.4), 0.032)
        }));
        t.fino([128.0, 173.0].map(|g| barra(ACERO, en(g), rueda(r + 0.16, y - 0.4, g), 0.032)));
    }
    t
}

/// Los dos brazos en los que se apoya la bola de una cúpula, y el pistón de atrás.
fn brazos_de_cupula() -> Taller {
    let mut t = Taller::default();
    let pie = |x: f32, medio: f32, y: f32| {
        vec![
            [x, y, -medio],
            [x + 0.13, y, -medio],
            [x + 0.13, y, medio],
            [x, y, medio],
        ]
    };
    t.pon([
        caras(GRIS, unir(pie(1.0, 0.34, -0.42), pie(1.0, 0.2, 0.02))),
        rodillo(BLANCO, [0.9, 0.06, 0.0], [1.17, 0.06, 0.0], [0.27; 2], 24),
        rodillo(GRIS, [1.16, 0.06, 0.0], [1.21, 0.06, 0.0], [0.19, 0.17], 20),
        caja(SOMBRA, [0.98, -0.46, -0.42], [1.2, -0.36, 0.42]),
        rodillo(ACERO, [0.34, -0.1, 1.17], [0.0, -0.1, 1.17], [0.12; 2], 16),
        rodillo(
            BLANCO,
            [0.46, -0.1, 1.17],
            [0.32, -0.1, 1.17],
            [0.17; 2],
            16,
        ),
        caja(GRIS, [0.32, -0.46, 1.06], [0.46, -0.1, 1.28]),
    ]);
    for z in [-0.1, 0.1] {
        t.pon([barra(ACERO, [1.1, -0.4, z], [1.1, 0.0, z], 0.05)]);
    }
    for i in 0..6 {
        let (s, c) = (i as f32 * TAU / 6.0).sin_cos();
        let en = |x: f32| [x, 0.06 + 0.11 * s, 0.11 * c];
        t.fino([barra(SOMBRA, en(1.2), en(1.23), 0.022)]);
    }
    t.reflejar(0);
    t
}

/// La bola de una cúpula, con su ventana redonda y sus tres cañones.
fn canones_de_cupula() -> Taller {
    let mut t = Taller::default();
    t.pon([piel(BLANCO, [44, 24], [0.0; 3], false, |u, v| {
        polar(1.0, 360.0 * u, 89.9 * (2.0 * v - 1.0))
    })]);
    // La banda que la cruza de delante atrás, con los dientes de sus lados.
    t.pon(placa(BLANCO, [56.0, 196.0], [-17.0, 17.0], 0.035));
    for s in [1.0, -1.0] {
        for i in 0..9 {
            let a = 66.0 + 12.0 * i as f32;
            let en = |a: f32, b: f32, r: f32| polar(r, a, s * b);
            let pico = |r: f32| vec![en(a, 17.0, r), en(a + 11.0, 17.0, r), en(a + 2.0, 24.5, r)];
            t.pon([caras(GRIS, unir(pico(0.98), pico(1.035)))]);
        }
        let g = |puntos: &[[f32; 2]]| -> Vec<[f32; 2]> {
            puntos.iter().map(|[a, b]| [*a, s * b]).collect()
        };
        for camino in [
            g(&[[-30.0, 27.0], [60.0, 27.0], [200.0, 27.0]]),
            g(&[[-25.0, 46.0], [205.0, 46.0]]),
            g(&[[62.0, 27.0], [62.0, 50.0]]),
            g(&[[100.0, 27.0], [100.0, 50.0]]),
            g(&[[138.0, 27.0], [138.0, 50.0]]),
            g(&[[20.0, 27.0], [20.0, 46.0]]),
            g(&[[176.0, 27.0], [176.0, 50.0]]),
        ] {
            t.fino(junta(SOMBRA, &camino, 0.018));
        }
    }
    let desde = t.0.len();
    // El disco del costado: rehundido, en gajos y con sus remaches.
    let eje = |a: f32, b: f32| [[a, 0.0, 0.0], [b, 0.0, 0.0]];
    t.pon([
        redondo(
            GRIS,
            eje(0.74, 0.87),
            32,
            &[[0.0, 0.62], [1.0, 0.57]],
            1.0,
            [false, true],
        ),
        redondo(
            SOMBRA,
            eje(0.8, 0.885),
            24,
            &[[0.0, 0.3], [1.0, 0.3]],
            1.0,
            [false, true],
        ),
    ]);
    for i in 0..10 {
        let (s, c) = (i as f32 * TAU / 10.0 + 0.15).sin_cos();
        let en = |r: f32, x: f32| [x, r * s, r * c];
        t.fino([barra(SOMBRA, en(0.3, 0.872), en(0.55, 0.872), 0.01)]);
        for (r, giro) in [(0.52, 0.16), (0.52, 0.42), (0.36, 0.3)] {
            let (s, c) = (i as f32 * TAU / 10.0 + 0.15 + giro).sin_cos();
            t.fino([barra(
                SOMBRA,
                [0.86, r * s, r * c],
                [0.885, r * s, r * c],
                0.014,
            )]);
        }
    }
    // El carenado del cañón de fuera.
    let largo_de = |tono, s: &[[f32; 2]]| {
        let eje = [[0.6, 0.0, 0.0], [0.6, 0.0, -1.0]];
        redondo(tono, eje, 26, s, 1.0, [false, true])
    };
    t.pon([largo_de(
        BLANCO,
        &[
            [0.3, 0.44],
            [0.55, 0.42],
            [0.78, 0.35],
            [0.94, 0.27],
            [1.02, 0.23],
        ],
    )]);
    un_canon_de_cupula(&mut t, 0.6);
    t.reflejar(desde);
    t.pon([rodillo(
        BLANCO,
        [0.0, 0.0, -0.9],
        [0.0, 0.0, -1.04],
        [0.29, 0.23],
        26,
    )]);
    un_canon_de_cupula(&mut t, 0.0);
    // La ventana, encima del cañón de en medio.
    let (s, c) = 35.0f32.to_radians().sin_cos();
    let (fuera, sube) = ([0.0, s, -c], [0.0, c, s]);
    let en =
        |lejos: f32, x: f32, y: f32| suma(por(fuera, lejos), suma([x, 0.0, 0.0], por(sube, y)));
    let disco =
        |tono, a: f32, b: f32, r: [f32; 2]| rodillo(tono, en(a, 0.0, 0.0), en(b, 0.0, 0.0), r, 36);
    t.pon([
        disco(GRIS, 0.8, 0.96, [0.47, 0.45]),
        disco(BLANCO, 0.9, 1.0, [0.42, 0.41]),
        disco(NEGRO, 0.9, 1.01, [0.35, 0.35]),
        disco(BLANCO, 0.9, 1.04, [0.11, 0.09]),
    ]);
    for i in 0..8 {
        let angulo = |k: f32| (i as f32 + k) * TAU / 8.0;
        let punto = |r: f32, k: f32, lejos: f32| {
            let (s, c) = angulo(k).sin_cos();
            en(lejos, r * c, r * s)
        };
        // Un gajo entre radio y radio.
        let gajo = |lejos: f32| {
            vec![
                punto(0.13, 0.25, lejos),
                punto(0.325, 0.12, lejos),
                punto(0.325, 0.88, lejos),
                punto(0.13, 0.75, lejos),
            ]
        };
        t.pon([caras(GRIS, unir(gajo(0.98), gajo(1.022)))]);
        t.fino([barra(
            SOMBRA,
            punto(0.435, 0.5, 0.95),
            punto(0.435, 0.5, 0.985),
            0.016,
        )]);
    }
    t
}

/// Uno de los tres: la camisa estriada, el cuello y el tubo fino, con la boca en cuatro.
fn un_canon_de_cupula(t: &mut Taller, x: f32) {
    t.pon([
        tubo(ACERO, [x, 0.0], 20, &[[-1.72, 0.17], [-0.98, 0.18]]),
        tubo(SOMBRA, [x, 0.0], 20, &[[-1.8, 0.13], [-1.7, 0.15]]),
        tubo(
            ACERO,
            [x, 0.0],
            18,
            &[[-2.2, 0.085], [-2.02, 0.13], [-1.78, 0.14]],
        ),
        tubo(GRIS, [x, 0.0], 14, &[[-3.28, 0.07], [-2.18, 0.082]]),
        tubo(ACERO, [x, 0.0], 14, &[[-3.3, 0.1], [-3.2, 0.1]]),
    ]);
    for i in 0..5 {
        let d = 1.06 + 0.13 * i as f32;
        t.fino([tubo(
            NEGRO,
            [x, 0.0],
            20,
            &[[-d - 0.05, 0.184], [-d, 0.184]],
        )]);
    }
    for i in 0..4 {
        let (s, c) = (i as f32 * TAU / 4.0 + TAU / 8.0).sin_cos();
        let p = [x + 0.075 * c, 0.075 * s];
        t.pon([
            tubo(ACERO, p, 10, &[[-3.5, 0.068], [-3.28, 0.05]]),
            tubo(NEGRO, p, 8, &[[-3.504, 0.042], [-3.45, 0.042]]),
        ]);
    }
}
