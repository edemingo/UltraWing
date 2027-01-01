//! Las piezas del mecha: trozos convexos de caras planas, cada uno unido a un hueso. Miran hacia -z, y +x es
//! su derecha. Las medidas son las del modelo, sin escalar.

use crate::mates::*;
use crate::solido::media;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Los huesos. Los que van a pares son el de la derecha y, después, el de la izquierda.
pub const PELVIS: usize = 0;
pub const FALDON: usize = 1;
pub const MUSLO: usize = 3;
pub const TIBIA: usize = 5;
pub const PIE: usize = 7;
pub const TORSO: usize = 9;
pub const CANON: usize = 10;
pub const TUBO: usize = 11;
pub const HOMBRERA: usize = 12;
pub const BRAZO: usize = 14;
pub const ANTEBRAZO: usize = 16;
pub const ANTENA: usize = 18;
pub const HUESOS: usize = 19;
/// El de los escudos del pesado: va con el torso, pero no crece con él. Solo cuenta al hacer las piezas.
pub const ESCUDO: usize = 30;

/// De qué está hecha una pieza: así se elige su color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tono {
    Blindaje,
    Claro,
    Oscuro,
    Canon,
    /// El freno de la boca, que avisa de la munición.
    Boca,
    Luz,
    /// Las franjas de color y las lentes rojas de los tanques bípedos.
    Adorno,
    Ojo,
}

/// Los tonos que hay.
pub const TONOS: usize = 8;

/// Un triángulo, y los lados que no son una arista: el i es el de enfrente de la esquina i.
pub type Triangulo = ([V3; 3], [bool; 3]);

pub struct Pieza {
    pub hueso: usize,
    /// La placa con la que se pierde.
    pub placa: usize,
    pub tono: Tono,
    /// Un detalle que de lejos no se distingue.
    pub fina: bool,
    pub triangulos: Vec<Triangulo>,
}

/// Las placas: lo que pierde con los impactos.
const FRENTE: usize = 0;
const DERECHA: usize = 1;
const ESPALDA: usize = 2;
const IZQUIERDA: usize = 3;
const PIERNAS: usize = 4;
const ARRIBA: usize = 5;

pub type Poligonos = Vec<Vec<V3>>;

/// Un trozo convexo entre dos tapas con los mismos puntos: sus lados, y las tapas al final. Todos
/// miran hacia fuera.
pub fn unir(a: Vec<V3>, b: Vec<V3>) -> Poligonos {
    let n = a.len();
    let dentro = media(&[a.clone(), b.clone()].concat());
    let mut caras: Vec<_> = (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            vec![a[i], a[j], b[j], b[i]]
        })
        .collect();
    caras.extend([a, b]);
    for cara in &mut caras {
        let medio = media(cara);
        let normal = vectorial(resta(cara[0], medio), resta(cara[1], medio));
        if escalar(normal, resta(medio, dentro)) < 0.0 {
            cara.reverse();
        }
    }
    caras
}

/// Un perfil visto de lado, con su altura y su fondo, de un lado a otro.
fn perfil(puntos: &[[f32; 2]], [x0, x1]: [f32; 2]) -> Poligonos {
    chaflan(puntos, puntos, [x0, x1])
}

/// Lo mismo, con otro perfil en el segundo lado.
fn chaflan(uno: &[[f32; 2]], otro: &[[f32; 2]], [x0, x1]: [f32; 2]) -> Poligonos {
    let en = |puntos: &[[f32; 2]], x: f32| puntos.iter().map(|[y, z]| [x, *y, *z]).collect();
    unir(en(uno, x0), en(otro, x1))
}

/// De una planta a otra, vistas desde arriba, cada una a su altura.
fn planta(abajo: &[[f32; 2]], y0: f32, arriba: &[[f32; 2]], y1: f32) -> Poligonos {
    let en = |puntos: &[[f32; 2]], y: f32| puntos.iter().map(|[x, z]| [*x, y, *z]).collect();
    unir(en(abajo, y0), en(arriba, y1))
}

fn rect(x: f32, a: f32, b: f32) -> [[f32; 2]; 4] {
    [[-x, a], [x, a], [x, b], [-x, b]]
}

/// Un rectángulo con las esquinas cortadas: medio ancho, medio fondo y lo que se corta.
fn ochavado(x: f32, z: f32, c: f32) -> [[f32; 2]; 8] {
    [
        [-x + c, -z],
        [x - c, -z],
        [x, -z + c],
        [x, z - c],
        [x - c, z],
        [-x + c, z],
        [-x, z - c],
        [-x, -z + c],
    ]
}

fn caja(x: [f32; 2], y: [f32; 2], z: [f32; 2]) -> Poligonos {
    let base = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
    planta(&base, y[0], &base, y[1])
}

fn anillo(lados: usize, punto: impl Fn(f32, f32) -> V3) -> Vec<V3> {
    (0..lados)
        .map(|i| {
            let (s, c) = (i as f32 * TAU / lados as f32).sin_cos();
            punto(c, s)
        })
        .collect()
}

/// Un tubo a lo largo de z, con un radio en cada punta.
fn tubo([desde, hasta]: [f32; 2], [r0, r1]: [f32; 2]) -> Poligonos {
    let en = |z: f32, r: f32| anillo(8, |c, s| [r * c, r * s, z]);
    unir(en(desde, r0), en(hasta, r1))
}

/// Una articulación: un tubo a lo ancho.
fn eje([x0, x1]: [f32; 2], y: f32, z: f32, radio: f32) -> Poligonos {
    let en = |x: f32| anillo(8, |c, s| [x, y + radio * c, z + radio * s]);
    unir(en(x0), en(x1))
}

/// Una barra de un punto a otro.
fn barra(a: V3, b: V3, radio: f32) -> Poligonos {
    let d = unitario(resta(b, a));
    let x = unitario(vectorial(d, [0.3, 0.2, 1.0]));
    let y = vectorial(x, d);
    let en = |o: V3| {
        anillo(4, |c, s| {
            suma(o, suma(por(x, radio * c), por(y, radio * s)))
        })
    };
    unir(en(a), en(b))
}

fn mover(mut trozo: Poligonos, a: V3) -> Poligonos {
    for p in trozo.iter_mut().flatten() {
        *p = suma(*p, a);
    }
    trozo
}

/// Los triángulos de un polígono convexo, sin marcar los lados de dentro.
pub fn triangular(poligono: &[V3]) -> impl Iterator<Item = Triangulo> {
    let n = poligono.len();
    (1..n - 1).map(move |i| {
        let esquinas = [poligono[0], poligono[i], poligono[i + 1]];
        (esquinas, [false, i + 1 != n - 1, i != 1])
    })
}

#[derive(Default)]
struct Obra(Vec<Pieza>);

impl Obra {
    fn pon(&mut self, hueso: usize, placa: usize, tono: Tono, trozo: Poligonos) {
        self.0.push(Pieza {
            hueso,
            placa,
            tono,
            fina: false,
            triangulos: trozo.iter().flat_map(|p| triangular(p)).collect(),
        });
    }

    fn fina(&mut self, hueso: usize, placa: usize, tono: Tono, trozo: Poligonos) {
        self.pon(hueso, placa, tono, trozo);
        self.0.last_mut().expect("la acaba de poner").fina = true;
    }
}

/// Todas las piezas. Solo se hacen una vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut obra = Obra::default();
        cadera(&mut obra);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            pierna(&mut obra, i, s);
            brazo(&mut obra, i, s);
        }
        torso(&mut obra);
        mochila(&mut obra);
        canon(&mut obra);
        obra.0
    })
}

use Tono::*;

fn cadera(obra: &mut Obra) {
    let mut b = |tono, trozo| obra.pon(PELVIS, FRENTE, tono, trozo);
    b(
        Oscuro,
        planta(
            &rect(0.13, -0.11, 0.11),
            -0.1,
            &rect(0.19, -0.14, 0.15),
            0.09,
        ),
    );
    b(Oscuro, eje([-0.3, 0.3], 0.0, 0.0, 0.07));
    b(
        Blindaje,
        perfil(
            &[
                [0.11, -0.16],
                [-0.02, -0.25],
                [-0.2, -0.25],
                [-0.31, -0.21],
                [-0.29, -0.16],
                [0.06, -0.1],
            ],
            [-0.1, 0.1],
        ),
    );
    b(
        Blindaje,
        perfil(
            &[
                [0.1, 0.15],
                [0.0, 0.25],
                [-0.17, 0.25],
                [-0.24, 0.2],
                [-0.18, 0.15],
            ],
            [-0.13, 0.13],
        ),
    );
    b(
        Oscuro,
        planta(
            &ochavado(0.13, 0.1, 0.03),
            0.07,
            &ochavado(0.16, 0.13, 0.04),
            0.16,
        ),
    );
    obra.fina(
        PELVIS,
        FRENTE,
        Claro,
        perfil(
            &[
                [0.02, -0.245],
                [-0.14, -0.275],
                [-0.2, -0.27],
                [-0.18, -0.24],
            ],
            [-0.055, 0.055],
        ),
    );
    obra.fina(
        PELVIS,
        FRENTE,
        Oscuro,
        caja([-0.08, 0.08], [-0.13, -0.03], [0.24, 0.27]),
    );
}

fn pierna(obra: &mut Obra, i: usize, s: f32) {
    let lados = |a: f32, b: f32| [s * a, s * b];
    let p = MUSLO + i;
    obra.pon(p, PIERNAS, Oscuro, eje([-0.11, 0.11], 0.0, 0.0, 0.1));
    obra.pon(
        p,
        PIERNAS,
        Oscuro,
        planta(
            &ochavado(0.075, 0.085, 0.025),
            -0.44,
            &ochavado(0.09, 0.1, 0.03),
            -0.02,
        ),
    );
    obra.pon(
        p,
        PIERNAS,
        Blindaje,
        perfil(
            &[
                [-0.08, -0.1],
                [-0.34, -0.13],
                [-0.38, -0.08],
                [-0.36, 0.02],
                [-0.1, 0.03],
            ],
            [-0.085, 0.085],
        ),
    );
    // El émbolo.
    obra.fina(
        p,
        PIERNAS,
        Claro,
        barra([s * 0.02, -0.08, 0.13], [s * 0.02, -0.4, 0.1], 0.022),
    );
    // El faldón de fuera, que cuelga de la cadera.
    let f = FALDON + i;
    obra.pon(
        f,
        PIERNAS,
        Blindaje,
        chaflan(
            &[
                [0.17, -0.12],
                [0.11, -0.21],
                [-0.24, -0.21],
                [-0.33, -0.13],
                [-0.33, 0.12],
                [-0.23, 0.18],
                [0.14, 0.16],
            ],
            &[
                [0.13, -0.09],
                [0.08, -0.17],
                [-0.21, -0.17],
                [-0.29, -0.1],
                [-0.29, 0.09],
                [-0.2, 0.14],
                [0.1, 0.12],
            ],
            lados(0.115, 0.19),
        ),
    );
    obra.fina(
        f,
        PIERNAS,
        Claro,
        perfil(
            &[
                [0.03, -0.1],
                [-0.2, -0.1],
                [-0.24, -0.05],
                [-0.24, 0.05],
                [-0.2, 0.09],
                [0.03, 0.09],
            ],
            lados(0.19, 0.212),
        ),
    );
    // La rodilla y la espinilla.
    let q = TIBIA + i;
    obra.pon(q, PIERNAS, Oscuro, eje([-0.115, 0.115], 0.0, 0.0, 0.08));
    obra.pon(
        q,
        PIERNAS,
        Claro,
        perfil(
            &[
                [0.1, -0.1],
                [0.08, -0.17],
                [-0.06, -0.2],
                [-0.13, -0.15],
                [-0.06, -0.08],
            ],
            [-0.1, 0.1],
        ),
    );
    let ancha = [
        [-0.1, -0.16],
        [0.1, -0.16],
        [0.19, -0.04],
        [0.15, 0.14],
        [-0.15, 0.14],
        [-0.19, -0.04],
    ];
    let sube = [
        [-0.12, -0.15],
        [0.12, -0.15],
        [0.18, -0.05],
        [0.15, 0.1],
        [-0.15, 0.1],
        [-0.18, -0.05],
    ];
    let baja = [
        [-0.07, -0.12],
        [0.07, -0.12],
        [0.12, -0.03],
        [0.1, 0.1],
        [-0.1, 0.1],
        [-0.12, -0.03],
    ];
    obra.pon(q, PIERNAS, Blindaje, planta(&sube, -0.08, &ancha, -0.16));
    obra.pon(q, PIERNAS, Blindaje, planta(&ancha, -0.16, &baja, -0.42));
    obra.fina(
        q,
        PIERNAS,
        Oscuro,
        caja([-0.05, 0.05], [-0.34, -0.2], [0.1, 0.15]),
    );
    for x in [-1.0, 1.0] {
        obra.fina(
            q,
            PIERNAS,
            Claro,
            barra([x * 0.06, -0.2, 0.13], [x * 0.05, -0.45, 0.07], 0.018),
        );
    }
    // El pie: tobillo, dos garras y talón. Su punto es el tobillo.
    let pie = PIE + i;
    obra.pon(pie, PIERNAS, Oscuro, eje([-0.075, 0.075], 0.0, 0.0, 0.065));
    obra.pon(
        pie,
        PIERNAS,
        Oscuro,
        perfil(
            &[
                [0.05, -0.04],
                [-0.02, -0.15],
                [-0.09, -0.15],
                [-0.09, 0.07],
                [0.02, 0.05],
            ],
            [-0.07, 0.07],
        ),
    );
    for d in [-1.0, 1.0] {
        obra.pon(
            pie,
            PIERNAS,
            Blindaje,
            unir(
                vec![
                    [d * 0.02, -0.02, -0.1],
                    [d * 0.11, -0.03, -0.08],
                    [d * 0.12, -0.11, -0.06],
                    [d * 0.02, -0.11, -0.08],
                ],
                vec![
                    [d * 0.05, -0.075, -0.29],
                    [d * 0.12, -0.075, -0.27],
                    [d * 0.13, -0.11, -0.27],
                    [d * 0.045, -0.11, -0.3],
                ],
            ),
        );
    }
    obra.pon(
        pie,
        PIERNAS,
        Blindaje,
        perfil(
            &[[0.02, 0.05], [-0.05, 0.17], [-0.11, 0.18], [-0.11, 0.05]],
            [-0.055, 0.055],
        ),
    );
    obra.fina(
        pie,
        PIERNAS,
        Claro,
        perfil(
            &[
                [0.045, -0.06],
                [-0.01, -0.17],
                [-0.04, -0.16],
                [0.02, -0.04],
            ],
            [-0.06, 0.06],
        ),
    );
}

fn torso(obra: &mut Obra) {
    let bajo = [
        [-0.2, -0.36],
        [0.2, -0.36],
        [0.31, -0.18],
        [0.31, 0.28],
        [-0.31, 0.28],
        [-0.31, -0.18],
    ];
    let medio = [
        [-0.25, -0.44],
        [0.25, -0.44],
        [0.38, -0.2],
        [0.37, 0.37],
        [-0.37, 0.37],
        [-0.38, -0.2],
    ];
    let alto = [
        [-0.2, -0.24],
        [0.2, -0.24],
        [0.28, -0.1],
        [0.28, 0.33],
        [-0.28, 0.33],
        [-0.28, -0.1],
    ];
    let collar = ochavado(0.2, 0.17, 0.05);
    let mut t = |tono, trozo| obra.pon(TORSO, FRENTE, tono, trozo);
    t(Oscuro, planta(&collar, -0.03, &collar, 0.04));
    t(Blindaje, planta(&bajo, 0.04, &medio, 0.2));
    t(Claro, planta(&medio, 0.2, &medio, 0.25));
    t(Blindaje, planta(&medio, 0.25, &alto, 0.44));
    // El visor.
    t(
        Blindaje,
        perfil(
            &[
                [0.36, -0.31],
                [0.42, -0.34],
                [0.49, -0.26],
                [0.49, -0.02],
                [0.36, -0.02],
            ],
            [-0.25, -0.03],
        ),
    );
    t(
        Luz,
        perfil(
            &[
                [0.385, -0.345],
                [0.425, -0.352],
                [0.45, -0.32],
                [0.4, -0.31],
            ],
            [-0.22, -0.06],
        ),
    );
    // La rejilla, la escotilla, un asidero y un faro.
    for i in 0..5 {
        let x = -0.2 + i as f32 * 0.085;
        let en = |z: f32| {
            [
                [x, 0.1, z],
                [x + 0.05, 0.1, z],
                [x + 0.05, 0.17, z - 0.035],
                [x, 0.17, z - 0.035],
            ]
            .to_vec()
        };
        obra.fina(TORSO, FRENTE, Oscuro, unir(en(-0.405), en(-0.38)));
    }
    let escotilla = planta(
        &ochavado(0.09, 0.09, 0.03),
        0.42,
        &ochavado(0.07, 0.07, 0.025),
        0.51,
    );
    obra.fina(TORSO, ARRIBA, Claro, mover(escotilla, [-0.14, 0.0, 0.1]));
    obra.fina(
        TORSO,
        ARRIBA,
        Oscuro,
        barra([-0.24, 0.52, 0.05], [-0.24, 0.52, 0.2], 0.011),
    );
    obra.fina(
        TORSO,
        FRENTE,
        Luz,
        caja([0.235, 0.305], [0.3, 0.36], [-0.3, -0.24]),
    );
}

fn mochila(obra: &mut Obra) {
    obra.pon(
        TORSO,
        ESPALDA,
        Blindaje,
        perfil(
            &[
                [0.06, 0.34],
                [0.5, 0.3],
                [0.57, 0.4],
                [0.52, 0.5],
                [0.12, 0.5],
            ],
            [-0.27, 0.27],
        ),
    );
    let rejilla = [[0.18, 0.5], [0.45, 0.5], [0.42, 0.54], [0.2, 0.54]];
    for lado in [[-0.2, -0.03], [0.03, 0.2]] {
        obra.fina(TORSO, ESPALDA, Oscuro, perfil(&rejilla, lado));
    }
    let cuadrado = |x: f32, y: f32, z: f32, r: f32| {
        [[-r, -r], [r, -r], [r, r], [-r, r]]
            .map(|[a, d]| [x + a, y, z + d])
            .to_vec()
    };
    for x in [-0.2, 0.2] {
        obra.fina(
            TORSO,
            ESPALDA,
            Oscuro,
            unir(cuadrado(x, 0.5, 0.42, 0.035), cuadrado(x, 0.66, 0.47, 0.03)),
        );
    }
    for x in TOBERAS {
        let en = |y: f32, z: f32, r: f32| anillo(8, |c, s| [x + r * c, y, z + r * s]);
        obra.pon(
            TORSO,
            ESPALDA,
            Oscuro,
            unir(en(0.1, 0.46, 0.06), en(-0.02, 0.48, 0.1)),
        );
        obra.fina(
            TORSO,
            ESPALDA,
            Claro,
            unir(en(-0.02, 0.48, 0.1), en(-0.05, 0.485, 0.085)),
        );
    }
    // La antena: desde su base.
    obra.fina(
        ANTENA,
        ESPALDA,
        Oscuro,
        barra([0.0; 3], [0.0, 0.5, 0.12], 0.009),
    );
}

/// Lo que se separan del centro las toberas, y su boca.
pub const TOBERAS: [f32; 2] = [-0.14, 0.14];
pub const BOCA_DE_TOBERA: [f32; 2] = [-0.05, 0.485];
pub const BASE_DE_ANTENA: V3 = [-0.25, 0.53, 0.4];
/// Dónde está el eje del cañón en el torso, y su boca desde ese eje.
pub const EJE_DEL_CANON: V3 = [0.14, 0.47, -0.04];
pub const BOCA: f32 = -1.42;

fn canon(obra: &mut Obra) {
    let mut e = |hueso, tono, trozo| obra.pon(hueso, ARRIBA, tono, trozo);
    e(CANON, Oscuro, eje([-0.16, 0.16], -0.02, 0.02, 0.075));
    e(
        CANON,
        Blindaje,
        perfil(
            &[
                [-0.11, -0.17],
                [-0.07, -0.27],
                [0.07, -0.27],
                [0.12, -0.17],
                [0.12, 0.17],
                [0.05, 0.24],
                [-0.11, 0.22],
            ],
            [-0.12, 0.12],
        ),
    );
    e(CANON, Claro, tubo([-0.25, -0.4], [0.088, 0.072]));
    // El tubo, que retrocede, y su freno de boca.
    e(TUBO, Tono::Canon, tubo([-0.3, -0.72], [0.058, 0.054]));
    e(TUBO, Tono::Canon, tubo([-0.72, -1.14], [0.047, 0.043]));
    e(TUBO, Boca, tubo([-1.24, -1.29], [0.078, 0.078]));
    e(TUBO, Boca, tubo([-1.33, -1.41], [0.078, 0.07]));
    e(TUBO, Tono::Canon, tubo([-1.12, -1.19], [0.055, 0.078]));
    e(TUBO, Oscuro, tubo([-1.19, -1.33], [0.052, 0.052]));
    obra.fina(
        TUBO,
        ARRIBA,
        Tono::Canon,
        tubo([-0.7, -0.75], [0.064, 0.064]),
    );
    obra.fina(
        CANON,
        ARRIBA,
        Claro,
        perfil(
            &[[-0.05, -0.05], [0.08, -0.05], [0.08, 0.14], [-0.05, 0.14]],
            [0.12, 0.145],
        ),
    );
    obra.fina(
        CANON,
        ARRIBA,
        Oscuro,
        barra([0.0, 0.075, -0.25], [0.0, 0.075, -0.6], 0.022),
    );
}

fn brazo(obra: &mut Obra, i: usize, s: f32) {
    let placa = [DERECHA, IZQUIERDA][i];
    let lados = |a: f32, b: f32| [s * a, s * b];
    obra.pon(
        TORSO,
        placa,
        Oscuro,
        eje(lados(0.32, 0.42), 0.26, 0.05, 0.09),
    );
    let p = BRAZO + i;
    obra.pon(p, placa, Oscuro, eje([-0.07, 0.07], 0.0, 0.0, 0.09));
    obra.pon(
        p,
        placa,
        Oscuro,
        planta(
            &ochavado(0.05, 0.055, 0.015),
            -0.34,
            &ochavado(0.06, 0.065, 0.02),
            -0.03,
        ),
    );
    let h = HOMBRERA + i;
    obra.pon(
        h,
        placa,
        Blindaje,
        chaflan(
            &[
                [0.25, -0.13],
                [0.14, -0.24],
                [-0.14, -0.2],
                [-0.23, -0.07],
                [-0.23, 0.11],
                [-0.12, 0.23],
                [0.21, 0.2],
            ],
            &[
                [0.21, -0.1],
                [0.11, -0.2],
                [-0.13, -0.16],
                [-0.2, -0.05],
                [-0.2, 0.09],
                [-0.11, 0.19],
                [0.17, 0.16],
            ],
            lados(0.055, 0.15),
        ),
    );
    obra.fina(
        h,
        placa,
        Claro,
        perfil(
            &[
                [0.13, -0.08],
                [0.06, -0.13],
                [-0.1, -0.1],
                [-0.14, -0.03],
                [-0.14, 0.06],
                [-0.08, 0.12],
                [0.1, 0.1],
            ],
            lados(0.15, 0.18),
        ),
    );
    obra.fina(
        h,
        placa,
        Oscuro,
        barra([s * 0.1, 0.25, -0.05], [s * 0.1, 0.235, 0.12], 0.013),
    );
    let q = ANTEBRAZO + i;
    let codo = [
        [-0.07, -0.08],
        [0.07, -0.08],
        [0.1, 0.0],
        [0.07, 0.09],
        [-0.07, 0.09],
        [-0.1, 0.0],
    ];
    let ancho = [
        [-0.1, -0.12],
        [0.1, -0.12],
        [0.14, 0.0],
        [0.1, 0.13],
        [-0.1, 0.13],
        [-0.14, 0.0],
    ];
    let muneca = [
        [-0.06, -0.075],
        [0.06, -0.075],
        [0.08, 0.0],
        [0.06, 0.08],
        [-0.06, 0.08],
        [-0.08, 0.0],
    ];
    obra.pon(q, placa, Oscuro, eje([-0.08, 0.08], 0.0, 0.0, 0.07));
    obra.pon(q, placa, Blindaje, planta(&codo, 0.05, &ancho, -0.12));
    obra.pon(q, placa, Blindaje, planta(&ancho, -0.12, &muneca, -0.36));
    obra.pon(
        q,
        placa,
        Oscuro,
        planta(
            &ochavado(0.04, 0.04, 0.012),
            -0.42,
            &ochavado(0.045, 0.045, 0.012),
            -0.36,
        ),
    );
    obra.fina(
        q,
        placa,
        Claro,
        perfil(
            &[[-0.06, 0.09], [-0.12, 0.155], [-0.28, 0.13], [-0.3, 0.09]],
            [-0.05, 0.05],
        ),
    );
    for d in [-0.032, 0.0, 0.032] {
        obra.fina(
            q,
            placa,
            Oscuro,
            barra([d, -0.41, -0.03], [d * 1.4, -0.53, -0.02], 0.016),
        );
    }
    obra.fina(
        q,
        placa,
        Oscuro,
        barra([0.0, -0.4, 0.03], [0.0, -0.48, 0.06], 0.017),
    );
}
