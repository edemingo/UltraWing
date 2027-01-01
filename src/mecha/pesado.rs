//! Las piezas del mecha: un robot blanco con el pecho, el casco y las tobilleras de otro color, un lanzador en el hombro
//! derecho y, en la mano izquierda, un arma casi tan larga como él.
use super::piezas::{Tono::*, *};
use super::taller::*;
use super::{Ejes, Hueso};
use crate::mates::*;
use std::sync::OnceLock;

/// Las articulaciones de la derecha, con las piernas y los brazos estirados. Aquí +z es hacia delante.
const CADERA: V3 = [0.15, 0.93, 0.0];
const RODILLA: V3 = [0.15, 0.57, 0.0];
const TOBILLO: V3 = [0.15, 0.13, 0.0];
const TORRE: V3 = [0.0, 1.0, 0.0];
const HOMBRO: V3 = [0.29, 1.34, 0.0];
const CODO: V3 = [0.29, 1.14, 0.0];
const CUELLO: V3 = [0.0, 1.385, 0.0];

/// Lo que mide, frente a como está dibujado.
pub const TAMANO: f32 = 0.96;
/// Los largos del muslo y de la espinilla, lo que hay del tobillo a la suela, y lo que se separan del centro la cadera y el pie.
pub const PATA: [f32; 2] = [
    (CADERA[1] - RODILLA[1]) * TAMANO,
    (RODILLA[1] - TOBILLO[1]) * TAMANO,
];
pub const SUELA: f32 = TOBILLO[1] * TAMANO;
pub const LADOS: [f32; 2] = [CADERA[0] * TAMANO, 0.2];
/// Los del brazo, y del codo a la mano cerrada.
pub const BRAZOS: [f32; 2] = [(HOMBRO[1] - CODO[1]) * TAMANO, 0.37 * TAMANO];
/// Lo demás, desde donde empieza el torso, mirando hacia -z y como está dibujado.
pub const TORSO_SOBRE_LA_CADERA: f32 = TORRE[1] - CADERA[1];
pub const EN_EL_HOMBRO: V3 = [HOMBRO[0], HOMBRO[1] - TORRE[1], 0.0];
pub const CABEZA: V3 = [0.0, CUELLO[1] - TORRE[1], 0.0];
pub const TOBERA: V3 = [0.075, 0.13, 0.19];
/// El centro del arma cuando cuelga, cuando apunta y cuando la lleva a la espalda.
pub const COLGADA: V3 = [-0.47, -0.13, -0.16];
pub const EN_RISTRE: V3 = [-0.45, 0.16, -0.32];
pub const A_LA_ESPALDA: V3 = [-0.1, 0.3, 0.31];
/// Por dónde la coge, desde su centro, y su boca.
pub const AGARRE: V3 = [0.12, -0.1, 0.0];
pub const BOCA: f32 = -0.66;

/// Las placas: lo que pierde con los impactos.
const FRENTE: usize = 0;
const DERECHA: usize = 1;
const ESPALDA: usize = 2;
const IZQUIERDA: usize = 3;
const PIERNAS: usize = 4;
const ARMA: usize = 5;

/// Todas las piezas. Solo se hacen una vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let cabezon = |hueso, p: V3| match hueso {
            ANTENA => suma(CUELLO, por(resta(p, CUELLO), 1.15)),
            _ => p,
        };
        let mut o = Obra::con_huesos(estirado(), CADERA[1], 1.0, &cabezon);
        cintura(&mut o);
        torso(&mut o);
        espalda(&mut o);
        cabeza(&mut o);
        lanzador(&mut o);
        arma(&mut o);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            brazo(&mut o, i, s);
            pierna(&mut o, i, s);
        }
        o.piezas
    })
}

/// Los huesos con todo estirado, como está dibujado. El arma va aparte, desde su centro.
fn estirado() -> [Hueso; HUESOS] {
    let en = |p: V3, s: f32| {
        let sitio = [s * p[0], p[1] - CADERA[1], -p[2]];
        (Ejes::rumbo(0.0), sitio)
    };
    let mut huesos = [en(TORRE, 1.0); HUESOS];
    huesos[PELVIS] = en([0.0, CADERA[1], 0.0], 1.0);
    huesos[ANTENA] = en(CUELLO, 1.0);
    huesos[CANON] = en([0.0; 3], 1.0);
    huesos[TUBO] = en([0.0; 3], 1.0);
    for (i, s) in [1.0, -1.0].into_iter().enumerate() {
        for (hueso, punto) in [
            (FALDON, CADERA),
            (MUSLO, CADERA),
            (TIBIA, RODILLA),
            (PIE, TOBILLO),
            (HOMBRERA, HOMBRO),
            (BRAZO, HOMBRO),
            (ANTEBRAZO, CODO),
        ] {
            huesos[hueso + i] = en(punto, s);
        }
    }
    huesos
}

/// Una planta con proa: recta por detrás y en punta por delante.
fn proa(y: f32, z: f32, ancho: f32, fondo: f32) -> Vec<V3> {
    [
        [-ancho, 0.0],
        [ancho, 0.0],
        [ancho, 0.45 * fondo],
        [0.0, fondo],
        [-ancho, 0.45 * fondo],
    ]
    .map(|[x, d]| [x, y, z + d])
    .to_vec()
}

/// Una planta de esquinas cortadas.
fn planta([x, y, z]: V3, medio: P2, corte: f32) -> Vec<V3> {
    Plano::arriba([x, y, z]).seccion(&octo(medio, [corte, corte]), 0.0)
}

/// Mirando hacia delante, girado hacia fuera y echado hacia atrás.
fn girado(o: V3, fuera: f32, echado: f32) -> Plano {
    let p = Plano::frente(o, echado);
    let (s, c) = fuera.sin_cos();
    let gira = |[x, y, z]: V3| [x * c + z * s, y, z * c - x * s];
    Plano {
        o,
        u: gira(p.u),
        v: gira(p.v),
        n: gira(p.n),
    }
}

/// Un punto rojo de señal, o una raya.
fn senal(o: &mut Obra, q: Parte, p: &Plano, [a, b]: P2, medio: P2, c: f32) {
    let marca = corrido(octo(medio, [0.0, 0.0]), [a, b]);
    o.fina(q, Adorno, prisma(p, &marca, [c, c + 0.002]));
}

/// El mismo contorno, en otro sitio de su plano.
fn corrido(c: Vec<P2>, [a, b]: P2) -> Vec<P2> {
    c.into_iter().map(|[x, y]| [x + a, y + b]).collect()
}

fn cintura(o: &mut Obra) {
    let q = Parte {
        hueso: PELVIS,
        placa: FRENTE,
        s: 1.0,
    };
    o.pon(
        q,
        Oscuro,
        loft(&[
            planta([0.0, 0.86, -0.01], [0.055, 0.06], 0.015),
            planta([0.0, 0.92, 0.0], [0.1, 0.085], 0.02),
            planta([0.0, 1.0, 0.0], [0.1, 0.08], 0.02),
        ]),
    );
    o.pon(
        q,
        Oscuro,
        cil([-0.17, 0.93, 0.0], [0.17, 0.93, 0.0], 0.06, 10),
    );
    // La quilla, redonda por debajo.
    o.pon(
        q,
        Blindaje,
        loft(&[
            planta([0.0, 0.825, 0.01], [0.03, 0.05], 0.015),
            planta([0.0, 0.85, 0.025], [0.05, 0.08], 0.02),
            planta([0.0, 0.9, 0.03], [0.055, 0.09], 0.02),
            planta([0.0, 0.915, 0.03], [0.045, 0.075], 0.02),
        ]),
    );
    // El cinto, con las alas hacia arriba.
    let f = Plano::frente([0.0, 0.955, 0.085], 0.1);
    o.pon(
        q,
        Claro,
        chapa(
            &f,
            &[
                [-0.035, -0.055],
                [0.035, -0.055],
                [0.055, -0.005],
                [0.05, 0.05],
                [-0.05, 0.05],
                [-0.055, -0.005],
            ],
            [-0.03, 0.045],
            0.008,
        ),
    );
    senal(o, q, &f, [0.0, -0.025], [0.011, 0.009], 0.045);
    for s in [1.0, -1.0] {
        let q = Parte { s, ..q };
        o.pon(
            q,
            Blindaje,
            chapa(
                &girado([0.075, 0.975, 0.07], 0.5, 0.1),
                &[
                    [-0.03, -0.035],
                    [0.03, -0.01],
                    [0.045, 0.045],
                    [0.01, 0.05],
                    [-0.035, 0.02],
                ],
                [-0.03, 0.03],
                0.007,
            ),
        );
        o.fina(
            q,
            Canon,
            prisma(
                &Plano::lado([0.054, 0.885, 0.05]),
                &octo([0.022, 0.018], [0.008, 0.008]),
                [0.0, 0.006],
            ),
        );
        // Las escarcelas, en dos trozos a cada lado.
        for (sitio, fuera, medio) in [
            ([0.14, 1.03, 0.065], 0.75, [0.05, 0.042]),
            ([0.165, 1.04, -0.015], 1.5, [0.045, 0.05]),
        ] {
            let [a, b] = medio;
            o.pon(
                q,
                Adorno,
                chapa(
                    &girado(sitio, fuera, 0.15),
                    &[
                        [-a, -0.8 * b],
                        [0.5 * a, -b],
                        [a, -0.6 * b],
                        [0.8 * a, 0.5 * b],
                        [0.3 * a, b],
                        [-0.7 * a, 0.8 * b],
                    ],
                    [-0.03, 0.02],
                    0.008,
                ),
            );
        }
    }
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::frente([0.0, 0.94, -0.1], -0.1),
            &octo([0.075, 0.065], [0.015, 0.03]),
            [-0.04, 0.03],
            0.01,
        ),
    );
}

fn torso(o: &mut Obra) {
    let q = Parte {
        hueso: TORSO,
        placa: FRENTE,
        s: 1.0,
    };
    o.pon(
        q,
        Oscuro,
        loft(&[
            planta([0.0, 0.98, 0.0], [0.085, 0.07], 0.02),
            planta([0.0, 1.1, 0.0], [0.085, 0.075], 0.02),
            planta([0.0, 1.2, 0.0], [0.15, 0.1], 0.03),
            planta([0.0, 1.36, 0.0], [0.19, 0.1], 0.03),
            planta([0.0, 1.39, 0.0], [0.09, 0.07], 0.02),
        ]),
    );
    // El vientre, en dos quillas.
    o.pon(
        q,
        Claro,
        loft(&[
            proa(1.0, 0.03, 0.035, 0.075),
            proa(1.035, 0.02, 0.055, 0.115),
            proa(1.1, 0.02, 0.06, 0.12),
        ]),
    );
    o.pon(
        q,
        Blindaje,
        loft(&[
            proa(1.08, 0.02, 0.045, 0.13),
            proa(1.115, 0.01, 0.08, 0.175),
            proa(1.21, 0.01, 0.1, 0.18),
        ]),
    );
    // El pecho.
    o.pon(
        q,
        Adorno,
        loft(&[
            proa(1.185, 0.0, 0.06, 0.18),
            proa(1.215, 0.0, 0.1, 0.225),
            proa(1.325, -0.01, 0.185, 0.23),
            proa(1.37, -0.03, 0.17, 0.17),
        ]),
    );
    o.pon(
        q,
        Adorno,
        loft(&[proa(1.365, 0.0, 0.055, 0.15), proa(1.395, 0.0, 0.065, 0.13)]),
    );
    // La pieza clara del cuello del peto.
    o.fina(
        q,
        Claro,
        loft(&[
            proa(1.325, 0.15, 0.012, 0.062),
            proa(1.345, 0.13, 0.03, 0.075),
            proa(1.37, 0.1, 0.03, 0.07),
        ]),
    );
    for s in [1.0, -1.0] {
        let q = Parte { s, ..q };
        // Las tomas doradas, en su hueco.
        let f = girado([0.12, 1.275, 0.118], 0.5, -0.1);
        o.pon(
            q,
            Canon,
            prisma(
                &f,
                &[
                    [-0.055, -0.02],
                    [0.03, -0.035],
                    [0.065, 0.02],
                    [0.02, 0.032],
                    [-0.05, 0.02],
                ],
                [-0.02, 0.018],
            ),
        );
        o.pon(
            q,
            Oro,
            chapa(
                &f,
                &[
                    [-0.045, -0.01],
                    [0.02, -0.025],
                    [0.053, 0.015],
                    [0.018, 0.022],
                    [-0.042, 0.012],
                ],
                [0.0, 0.028],
                0.005,
            ),
        );
        // Las placas bajas del peto.
        let f = girado([0.095, 1.215, 0.125], 0.5, -0.25);
        o.pon(
            q,
            Adorno,
            chapa(
                &f,
                &[
                    [-0.035, -0.03],
                    [0.015, -0.04],
                    [0.045, -0.015],
                    [0.05, 0.02],
                    [0.0, 0.035],
                    [-0.035, 0.02],
                ],
                [-0.02, 0.028],
                0.008,
            ),
        );
        o.fina(
            q,
            Canon,
            caja([0.03, 0.036], [1.225, 1.265], [0.165, 0.208]),
        );
        // Los costados: dos costillas blancas que bajan hacia la cintura, y sus émbolos dorados.
        o.pon(
            q,
            Blindaje,
            chapa(
                &girado([0.138, 1.155, 0.045], 0.6, 0.0),
                &[
                    [-0.035, -0.05],
                    [0.005, -0.06],
                    [0.05, 0.03],
                    [0.045, 0.06],
                    [-0.01, 0.055],
                    [-0.05, 0.0],
                ],
                [-0.05, 0.03],
                0.01,
            ),
        );
        o.pon(
            q,
            Claro,
            chapa(
                &girado([0.1, 1.195, 0.11], 0.75, 0.1),
                &[
                    [-0.05, -0.025],
                    [-0.01, -0.03],
                    [0.06, 0.02],
                    [0.055, 0.04],
                    [0.02, 0.04],
                ],
                [-0.02, 0.02],
                0.006,
            ),
        );
        o.pon(
            q,
            Blindaje,
            chapa(
                &girado([0.095, 1.075, 0.04], 0.8, 0.0),
                &[
                    [-0.03, -0.06],
                    [0.02, -0.055],
                    [0.035, 0.0],
                    [0.04, 0.05],
                    [-0.03, 0.045],
                ],
                [-0.04, 0.022],
                0.008,
            ),
        );
        o.fina(
            q,
            Oro,
            cil([0.07, 1.115, 0.1], [0.095, 1.18, 0.11], 0.011, 6),
        );
        o.fina(
            q,
            Oro,
            cil([0.055, 1.02, 0.09], [0.075, 1.09, 0.095], 0.009, 6),
        );
        // El cuello blanco, alto por detrás.
        o.pon(
            q,
            Blindaje,
            chapa(
                &Plano::lado_torcido([0.1, 1.385, 0.0], 0.55, 0.0),
                &[
                    [-0.1, -0.035],
                    [0.11, -0.035],
                    [0.115, -0.005],
                    [0.03, 0.03],
                    [-0.06, 0.055],
                    [-0.1, 0.04],
                ],
                [-0.03, 0.02],
                0.008,
            ),
        );
        o.fina(
            q,
            Canon,
            prisma(
                &Plano::lado_torcido([0.1, 1.385, 0.0], 0.55, 0.0),
                &corrido(octo([0.02, 0.018], [0.01, 0.01]), [-0.01, 0.0]),
                [0.0, 0.022],
            ),
        );
        o.pon(
            q,
            Oscuro,
            cil([0.15, 1.34, 0.0], [0.27, 1.34, 0.0], 0.055, 10),
        );
    }
}

fn espalda(o: &mut Obra) {
    let q = Parte {
        hueso: TORSO,
        placa: ESPALDA,
        s: 1.0,
    };
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::frente([0.0, 1.285, -0.13], 0.0),
            &octo([0.13, 0.105], [0.03, 0.045]),
            [-0.06, 0.05],
            0.018,
        ),
    );
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::frente([0.0, 1.3, -0.19], 0.0),
            &octo([0.05, 0.06], [0.015, 0.02]),
            [-0.025, 0.02],
            0.008,
        ),
    );
    for k in 0..3 {
        let y = 1.265 + 0.028 * k as f32;
        o.fina(
            q,
            Canon,
            caja([-0.032, 0.032], [y, y + 0.012], [-0.217, -0.21]),
        );
    }
    o.pon(
        q,
        Oscuro,
        bloque([-0.07, 0.07], [1.02, 1.18], [-0.1, -0.05], 0.015),
    );
    for k in 0..4 {
        let y = 1.035 + 0.035 * k as f32;
        o.fina(
            q,
            Blindaje,
            bloque([-0.045, 0.045], [y, y + 0.022], [-0.12, -0.09], 0.005),
        );
    }
    for s in [1.0, -1.0] {
        let q = Parte { s, ..q };
        o.pon(
            q,
            Adorno,
            chapa(
                &Plano::frente([0.095, 1.335, -0.19], 0.0),
                &octo([0.03, 0.04], [0.01, 0.015]),
                [-0.012, 0.015],
                0.006,
            ),
        );
        o.pon(
            q,
            Oscuro,
            torno(
                [0.075, 1.2, -0.17],
                [0.0, -1.0, -0.25],
                &[[0.0, 0.032], [0.03, 0.035], [0.08, 0.05]],
                10,
            ),
        );
        o.fina(
            q,
            Canon,
            torno(
                [0.075, 1.123, -0.189],
                [0.0, -1.0, -0.25],
                &[[0.0, 0.042], [0.004, 0.04]],
                10,
            ),
        );
    }
}

fn cabeza(o: &mut Obra) {
    let q = Parte {
        hueso: ANTENA,
        placa: FRENTE,
        s: 1.0,
    };
    o.pon(
        q,
        Oscuro,
        cil([0.0, 1.365, -0.01], [0.0, 1.44, 0.0], 0.038, 8),
    );
    o.pon(
        q,
        Oscuro,
        loft(&[
            planta([0.0, 1.405, -0.005], [0.03, 0.035], 0.01),
            planta([0.0, 1.43, -0.012], [0.043, 0.05], 0.015),
            planta([0.0, 1.49, -0.012], [0.046, 0.055], 0.015),
        ]),
    );
    // El casco, redondo, con la visera adelantada.
    o.pon(
        q,
        Adorno,
        loft(&[
            planta([0.0, 1.482, 0.014], [0.056, 0.084], 0.026),
            planta([0.0, 1.51, 0.006], [0.061, 0.082], 0.024),
            planta([0.0, 1.54, -0.002], [0.052, 0.07], 0.022),
            planta([0.0, 1.562, -0.01], [0.034, 0.048], 0.018),
            planta([0.0, 1.57, -0.014], [0.016, 0.028], 0.01),
        ]),
    );
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::lado([-0.012, 1.53, 0.0]),
            &[
                [-0.07, -0.02],
                [0.083, -0.03],
                [0.082, -0.01],
                [0.045, 0.03],
                [-0.005, 0.048],
                [-0.05, 0.036],
            ],
            [0.0, 0.024],
            0.005,
        ),
    );
    // Los ojos, y la careta que baja hasta la barbilla.
    o.pon(
        q,
        Luz,
        loft(&[
            proa(1.468, 0.045, 0.044, 0.034),
            proa(1.48, 0.045, 0.046, 0.036),
        ]),
    );
    o.pon(
        q,
        Adorno,
        loft(&[
            proa(1.386, 0.02, 0.018, 0.055),
            proa(1.408, 0.02, 0.034, 0.075),
            proa(1.45, 0.02, 0.044, 0.078),
            proa(1.469, 0.02, 0.042, 0.064),
        ]),
    );
    o.fina(
        q,
        Claro,
        loft(&[
            proa(1.442, 0.07, 0.011, 0.034),
            proa(1.463, 0.07, 0.007, 0.03),
        ]),
    );
    o.fina(
        q,
        Claro,
        caja([-0.004, 0.004], [1.392, 1.43], [0.08, 0.101]),
    );
    for s in [1.0, -1.0] {
        let q = Parte { s, ..q };
        o.pon(
            q,
            Adorno,
            disco([0.034, 1.428, 0.045], [0.06, 1.424, 0.055], 0.024, 8),
        );
        // Las orejas, con su engaste dorado.
        o.pon(
            q,
            Oro,
            bloque([0.045, 0.062], [1.43, 1.5], [-0.04, 0.03], 0.008),
        );
        o.pon(
            q,
            Blindaje,
            chapa(
                &Plano::lado([0.058, 1.49, -0.025]),
                &[
                    [-0.035, -0.05],
                    [0.01, -0.055],
                    [0.028, -0.01],
                    [0.022, 0.03],
                    [-0.02, 0.04],
                    [-0.04, 0.01],
                ],
                [0.0, 0.02],
                0.005,
            ),
        );
    }
}

/// El lanzador del hombro derecho: una caja de tres pisos en un brazo que sale de la espalda.
fn lanzador(o: &mut Obra) {
    let q = Parte {
        hueso: TORSO,
        placa: DERECHA,
        s: 1.0,
    };
    let sitio = [0.31, 1.6, -0.03];
    let f = Plano::frente(sitio, 0.0);
    // Dos cuerpos con la cintura entre ellos.
    for y in [-0.055, 0.055] {
        o.pon(
            q,
            Blindaje,
            chapa(
                &f.corre([0.0, y], 0.0),
                &octo([0.118, 0.056], [0.022, 0.022]),
                [-0.085, 0.07],
                0.01,
            ),
        );
    }
    o.pon(
        q,
        Claro,
        chapa(
            &f,
            &octo([0.1, 0.09], [0.015, 0.015]),
            [-0.095, 0.075],
            0.008,
        ),
    );
    for k in -1..=1 {
        let y = 0.062 * k as f32;
        o.pon(
            q,
            Blindaje,
            chapa(
                &f.corre([0.008, y], 0.0),
                &octo([0.062, 0.027], [0.008, 0.008]),
                [0.06, 0.092],
                0.006,
            ),
        );
        o.fina(
            q,
            Claro,
            disco(f.en([-0.065, y], 0.07), f.en([-0.065, y], 0.096), 0.014, 8),
        );
        if k != 0 {
            senal(o, q, &f, [0.012, y + 0.01], [0.016, 0.003], 0.092);
        }
    }
    for x in [-0.095, 0.095] {
        for y in [-0.095, 0.095] {
            o.fina(
                q,
                Canon,
                disco(f.en([x, y], 0.068), f.en([x, y], 0.073), 0.005, 6),
            );
        }
    }
    o.fina(
        q,
        Claro,
        chapa(
            &Plano::lado([sitio[0] + 0.116, 1.655, -0.035]),
            &octo([0.045, 0.03], [0.012, 0.012]),
            [0.0, 0.008],
            0.003,
        ),
    );
    // El soporte y el brazo.
    o.pon(
        q,
        Oscuro,
        bloque([0.25, 0.37], [1.455, 1.495], [-0.08, 0.03], 0.012),
    );
    let pasos: [V3; 5] = [
        [0.22, 1.31, -0.1],
        [0.36, 1.35, -0.12],
        [0.465, 1.43, -0.1],
        [0.465, 1.52, -0.08],
        [0.43, 1.57, -0.06],
    ];
    for par in pasos.windows(2) {
        o.pon(q, Oscuro, cil(par[0], par[1], 0.026, 6));
    }
    for [x, y, z] in &pasos[1..4] {
        o.pon(
            q,
            Oscuro,
            disco([*x, *y, z - 0.03], [*x, *y, z + 0.032], 0.032, 8),
        );
        o.fina(
            q,
            Claro,
            disco([*x, *y, z + 0.03], [*x, *y, z + 0.037], 0.009, 6),
        );
    }
    o.pon(
        q,
        Oscuro,
        bloque([0.425, 0.45], [1.53, 1.67], [-0.1, 0.0], 0.012),
    );
    o.fina(
        q,
        Canon,
        caja([0.448, 0.453], [1.58, 1.65], [-0.055, -0.045]),
    );
}

fn brazo(o: &mut Obra, i: usize, s: f32) {
    let placa = [DERECHA, IZQUIERDA][i];
    // La hombrera: la caja de color, con la tapa blanca.
    let q = Parte {
        hueso: HOMBRERA + i,
        placa,
        s,
    };
    o.pon(
        q,
        Adorno,
        loft(&[
            planta([0.305, 1.205, 0.03], [0.028, 0.035], 0.012),
            planta([0.3, 1.255, 0.02], [0.072, 0.085], 0.025),
            planta([0.29, 1.365, 0.01], [0.085, 0.1], 0.025),
            planta([0.285, 1.395, 0.005], [0.07, 0.085], 0.025),
        ]),
    );
    o.pon(
        q,
        Blindaje,
        loft(&[
            planta([0.28, 1.385, 0.0], [0.09, 0.09], 0.025),
            planta([0.27, 1.415, 0.0], [0.07, 0.075], 0.025),
        ]),
    );
    for z in [-0.03, 0.0, 0.03] {
        o.fina(
            q,
            Claro,
            bloque([0.25, 0.3], [1.41, 1.423], [z - 0.01, z + 0.01], 0.004),
        );
    }
    // Un galón y un escudo blancos por delante, y una raya por fuera.
    let f = Plano::frente([0.295, 1.315, 0.112], -0.03);
    for a in [-1.0, 1.0] {
        let galon = |y: f32| {
            [
                [0.0, y - 0.014],
                [a * 0.032, y + 0.008],
                [a * 0.032, y + 0.018],
                [0.0, y - 0.003],
            ]
        };
        o.fina(q, Claro, prisma(&f, &galon(0.01), [-0.006, 0.0025]));
        o.fina(q, Claro, prisma(&f, &galon(-0.014), [-0.006, 0.0025]));
    }
    o.fina(
        q,
        Claro,
        prisma(
            &Plano::lado_torcido([0.381, 1.32, 0.01], -0.1, 0.0),
            &octo([0.05, 0.006], [0.0, 0.0]),
            [-0.01, 0.003],
        ),
    );
    // El brazo: dorado por fuera y blanco por delante.
    let q = Parte {
        hueso: BRAZO + i,
        ..q
    };
    o.pon(
        q,
        Oscuro,
        cil([0.29, 1.34, 0.0], [0.29, 1.14, 0.0], 0.04, 8),
    );
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::frente([0.285, 1.215, 0.0], 0.0),
            &[
                [-0.045, -0.055],
                [0.02, -0.06],
                [0.045, -0.02],
                [0.045, 0.05],
                [-0.05, 0.05],
                [-0.055, -0.01],
            ],
            [-0.03, 0.065],
            0.01,
        ),
    );
    o.pon(
        q,
        Oro,
        chapa(
            &Plano::lado([0.322, 1.215, -0.01]),
            &[
                [-0.045, -0.05],
                [0.03, -0.06],
                [0.045, 0.0],
                [0.04, 0.055],
                [-0.04, 0.055],
            ],
            [-0.02, 0.025],
            0.007,
        ),
    );
    // El antebrazo: largo y oscuro, con las láminas doradas y la rodela del codo.
    let q = Parte {
        hueso: ANTEBRAZO + i,
        ..q
    };
    let lado = Plano::lado([0.295, 0.995, 0.0]);
    o.pon(
        q,
        Oscuro,
        chapa(
            &lado,
            &[
                [-0.055, -0.145],
                [0.045, -0.145],
                [0.06, -0.04],
                [0.05, 0.06],
                [0.05, 0.135],
                [-0.05, 0.165],
                [-0.075, 0.1],
                [-0.075, -0.06],
            ],
            [-0.058, 0.058],
            0.016,
        ),
    );
    o.pon(
        q,
        Oscuro,
        chapa(
            &Plano::lado([0.35, 1.13, -0.02]),
            &octo([0.07, 0.085], [0.03, 0.03]),
            [-0.01, 0.03],
            0.01,
        ),
    );
    o.pon(
        q,
        Oscuro,
        chapa(
            &lado.corre([-0.02, -0.055], 0.0),
            &[
                [-0.035, -0.08],
                [0.02, -0.08],
                [0.03, 0.0],
                [0.015, 0.05],
                [-0.035, 0.06],
            ],
            [0.05, 0.074],
            0.006,
        ),
    );
    for k in 0..4 {
        let x = -0.052 + 0.027 * k as f32;
        o.pon(
            q,
            Oro,
            prisma(
                &lado,
                &[
                    [0.03, -0.13],
                    [0.078, -0.135],
                    [0.092, -0.03],
                    [0.072, 0.03],
                    [0.072, 0.1],
                    [0.03, 0.105],
                ],
                [x, x + 0.014],
            ),
        );
    }
    for [z, y] in [[-0.04, -0.12], [-0.005, -0.125], [-0.05, 0.06]] {
        o.fina(
            q,
            Canon,
            disco(lado.en([z, y], 0.05), lado.en([z, y], 0.063), 0.007, 6),
        );
    }
    // La mano, cerrada.
    o.pon(
        q,
        Claro,
        bloque([0.262, 0.328], [0.825, 0.86], [-0.03, 0.03], 0.01),
    );
    o.pon(
        q,
        Oscuro,
        bloque([0.319, 0.348], [0.765, 0.835], [-0.035, 0.035], 0.01),
    );
    o.pon(
        q,
        Blindaje,
        bloque([0.262, 0.325], [0.76, 0.828], [-0.035, 0.032], 0.01),
    );
    for k in 0..4 {
        let z = -0.034 + 0.0175 * k as f32;
        o.fina(
            q,
            Blindaje,
            bloque([0.25, 0.319], [0.728, 0.772], [z, z + 0.015], 0.005),
        );
    }
    o.fina(
        q,
        Blindaje,
        bloque([0.25, 0.272], [0.765, 0.82], [0.02, 0.045], 0.005),
    );
}

fn pierna(o: &mut Obra, i: usize, s: f32) {
    // La tapa de la cadera.
    let q = Parte {
        hueso: FALDON + i,
        placa: PIERNAS,
        s,
    };
    o.pon(
        q,
        Blindaje,
        loft(&[
            planta([0.165, 0.915, 0.01], [0.088, 0.1], 0.02),
            planta([0.165, 0.955, 0.01], [0.085, 0.1], 0.02),
            planta([0.15, 0.985, 0.005], [0.05, 0.07], 0.02),
        ]),
    );
    senal(
        o,
        q,
        &Plano::frente([0.165, 0.935, 0.11], 0.0),
        [0.04, 0.0],
        [0.005, 0.005],
        0.0,
    );
    let q = Parte {
        hueso: MUSLO + i,
        ..q
    };
    o.pon(
        q,
        Oscuro,
        loft(&[
            planta([0.145, 0.59, -0.01], [0.045, 0.05], 0.01),
            planta([0.14, 0.7, -0.01], [0.07, 0.075], 0.015),
            planta([0.14, 0.93, 0.0], [0.07, 0.075], 0.015),
        ]),
    );
    o.pon(
        q,
        Blindaje,
        loft(&[
            planta([0.165, 0.655, 0.01], [0.07, 0.08], 0.02),
            planta([0.165, 0.675, 0.01], [0.082, 0.092], 0.022),
            planta([0.17, 0.83, 0.012], [0.095, 0.105], 0.025),
            planta([0.17, 0.92, 0.01], [0.082, 0.092], 0.025),
        ]),
    );
    // La plancha de delante, y los rebajes de dentro y de fuera.
    let f = Plano::frente([0.17, 0.765, 0.108], -0.06);
    o.fina(
        q,
        Claro,
        chapa(
            &f,
            &[
                [-0.05, -0.085],
                [0.05, -0.085],
                [0.068, -0.02],
                [0.06, 0.06],
                [-0.055, 0.06],
            ],
            [-0.02, 0.008],
            0.004,
        ),
    );
    for x in [-0.06, 0.06] {
        o.fina(
            q,
            Canon,
            caja(
                [0.17 + x - 0.003, 0.17 + x + 0.003],
                [0.69, 0.715],
                [0.095, 0.106],
            ),
        );
    }
    for (y, r) in [(0.84, 0.03), (0.745, 0.034)] {
        o.fina(
            q,
            Claro,
            chapa(
                &Plano::lado([0.256, y, 0.0]),
                &octo([0.8 * r, r], [0.4 * r, 0.4 * r]),
                [-0.01, 0.014],
                0.004,
            ),
        );
    }
    // La rodillera.
    let q = Parte {
        hueso: TIBIA + i,
        ..q
    };
    o.pon(
        q,
        Oscuro,
        cil([0.08, 0.57, 0.0], [0.22, 0.57, 0.0], 0.052, 10),
    );
    o.pon(q, Oro, cil([0.076, 0.57, 0.0], [0.224, 0.57, 0.0], 0.03, 8));
    let f = Plano::frente([0.15, 0.565, 0.075], 0.05);
    o.pon(
        q,
        Blindaje,
        chapa(
            &f,
            &[
                [-0.04, -0.08],
                [0.04, -0.08],
                [0.064, -0.045],
                [0.064, 0.055],
                [0.05, 0.075],
                [-0.05, 0.075],
                [-0.064, 0.055],
                [-0.064, -0.045],
            ],
            [-0.06, 0.04],
            0.012,
        ),
    );
    let chica = f.corre([0.0, -0.035], 0.0);
    o.pon(
        q,
        Claro,
        chapa(
            &chica,
            &octo([0.034, 0.035], [0.008, 0.01]),
            [0.03, 0.055],
            0.006,
        ),
    );
    o.fina(
        q,
        Adorno,
        prisma(
            &chica,
            &[[0.0, -0.016], [0.015, 0.01], [-0.015, 0.01]],
            [0.05, 0.057],
        ),
    );
    o.fina(
        q,
        Oro,
        bloque([0.125, 0.175], [0.445, 0.49], [0.06, 0.1], 0.006),
    );
    // La espinilla: un prisma largo con su plancha.
    o.pon(
        q,
        Oscuro,
        loft(&[
            planta([0.15, 0.12, 0.0], [0.045, 0.05], 0.01),
            planta([0.15, 0.3, -0.01], [0.065, 0.07], 0.015),
            planta([0.15, 0.53, -0.01], [0.06, 0.06], 0.015),
        ]),
    );
    o.pon(
        q,
        Blindaje,
        loft(&[
            planta([0.15, 0.225, 0.035], [0.058, 0.055], 0.014),
            planta([0.15, 0.245, 0.035], [0.066, 0.062], 0.016),
            planta([0.15, 0.44, 0.03], [0.066, 0.066], 0.016),
            planta([0.15, 0.48, 0.025], [0.056, 0.055], 0.016),
        ]),
    );
    o.fina(
        q,
        Claro,
        chapa(
            &Plano::frente([0.15, 0.35, 0.096], -0.01),
            &octo([0.043, 0.085], [0.015, 0.015]),
            [-0.01, 0.009],
            0.004,
        ),
    );
    // La pantorrilla, por detrás, y la plancha grande de dentro.
    o.pon(
        q,
        Blindaje,
        loft(&[
            planta([0.15, 0.2, -0.05], [0.045, 0.03], 0.012),
            planta([0.15, 0.36, -0.07], [0.06, 0.045], 0.016),
            planta([0.15, 0.5, -0.07], [0.055, 0.045], 0.016),
            planta([0.15, 0.53, -0.06], [0.04, 0.03], 0.012),
        ]),
    );
    let dentro = Plano {
        n: [-1.0, 0.0, 0.0],
        u: [0.0, 0.0, -1.0],
        ..Plano::lado([0.082, 0.45, -0.03])
    };
    o.pon(
        q,
        Blindaje,
        chapa(
            &dentro,
            &[
                [-0.02, -0.1],
                [0.03, -0.11],
                [0.085, 0.0],
                [0.09, 0.11],
                [0.05, 0.155],
                [-0.045, 0.1],
                [-0.045, 0.0],
            ],
            [-0.01, 0.022],
            0.008,
        ),
    );
    o.pon(
        q,
        Blindaje,
        chapa(
            &dentro.corre([0.02, -0.165], 0.0),
            &[
                [-0.035, -0.08],
                [0.035, -0.075],
                [0.05, 0.06],
                [-0.03, 0.075],
            ],
            [-0.01, 0.012],
            0.006,
        ),
    );
    o.fina(
        q,
        Canon,
        prisma(
            &dentro.corre([0.045, 0.1], 0.0),
            &[
                [-0.035, -0.012],
                [-0.02, -0.02],
                [0.035, 0.018],
                [0.02, 0.026],
            ],
            [0.015, 0.025],
        ),
    );
    o.fina(
        q,
        Oro,
        cil([0.088, 0.22, 0.02], [0.084, 0.36, 0.035], 0.01, 6),
    );
    // Por fuera, tres bidones de seis lados en racimo.
    let bidon: Vec<P2> = (0..6)
        .map(|k| {
            let (s, c) = (std::f32::consts::FRAC_PI_3 * k as f32).sin_cos();
            [0.085 * s, 0.085 * c]
        })
        .collect();
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::frente([0.245, 0.56, 0.0], 0.0),
            &[
                [-0.03, -0.1],
                [0.015, -0.1],
                [0.035, -0.02],
                [0.03, 0.075],
                [-0.02, 0.06],
            ],
            [-0.06, 0.04],
            0.008,
        ),
    );
    for (sitio, dentro) in [
        ([0.3, 0.545, -0.02], 1.0),
        ([0.373, 0.418, -0.02], -1.0),
        ([0.3, 0.29, -0.02], 1.0),
    ] {
        let p = girado(sitio, 0.25, 0.0);
        o.pon(q, Blindaje, chapa(&p, &bidon, [-0.06, 0.045], 0.01));
        o.pon(
            q,
            Oscuro,
            chapa(
                &p.corre([0.05 * dentro, 0.0], 0.0),
                &octo([0.015, 0.034], [0.006, 0.006]),
                [0.03, 0.053],
                0.004,
            ),
        );
        senal(o, q, &p, [-0.006 * dentro, 0.01], [0.004, 0.011], 0.045);
    }
    o.pon(
        q,
        Oscuro,
        chapa(
            &girado([0.25, 0.425, -0.01], 0.25, 0.0),
            &octo([0.042, 0.05], [0.018, 0.018]),
            [-0.05, 0.04],
            0.008,
        ),
    );
    o.fina(
        q,
        Oro,
        cil([0.225, 0.24, 0.015], [0.228, 0.35, 0.02], 0.01, 6),
    );
    // El tobillo: la tapa blanca con su cierre y las dos tobilleras de color.
    o.pon(
        q,
        Claro,
        loft(&[
            planta([0.15, 0.15, 0.035], [0.04, 0.05], 0.014),
            planta([0.15, 0.205, 0.04], [0.06, 0.06], 0.016),
            planta([0.15, 0.24, 0.035], [0.05, 0.05], 0.016),
        ]),
    );
    o.fina(
        q,
        Oro,
        bloque([0.13, 0.17], [0.205, 0.238], [0.075, 0.106], 0.006),
    );
    o.pon(
        q,
        Oscuro,
        chapa(
            &Plano::frente([0.15, 0.15, 0.085], 0.0),
            &octo([0.027, 0.045], [0.01, 0.01]),
            [-0.03, 0.018],
            0.006,
        ),
    );
    for a in [-1.0, 1.0] {
        let p = girado([0.15 + 0.072 * a, 0.14, 0.085], 0.6 * a, -0.05);
        let pone = |c: &[P2]| -> Vec<P2> {
            let mut c: Vec<_> = c.iter().map(|[x, y]| [1.3 * a * x, 1.25 * y]).collect();
            if a < 0.0 {
                c.reverse();
            }
            c
        };
        o.pon(
            q,
            Adorno,
            chapa(
                &p,
                &pone(&[
                    [-0.03, -0.055],
                    [0.01, -0.07],
                    [0.042, -0.045],
                    [0.046, 0.02],
                    [0.015, 0.045],
                    [-0.03, 0.03],
                    [-0.042, -0.01],
                ]),
                [-0.025, 0.018],
                0.008,
            ),
        );
        o.pon(
            q,
            Adorno,
            chapa(
                &p,
                &pone(&[[-0.01, 0.02], [0.035, 0.02], [0.02, 0.085], [0.002, 0.092]]),
                [-0.02, 0.012],
                0.006,
            ),
        );
    }
    // El pie: puntera, empeine oscuro y talón.
    let q = Parte {
        hueso: PIE + i,
        ..q
    };
    o.pon(
        q,
        Oscuro,
        loft(&[
            planta([0.15, 0.03, 0.0], [0.055, 0.11], 0.015),
            planta([0.15, 0.08, 0.01], [0.05, 0.085], 0.015),
            planta([0.15, 0.14, 0.0], [0.035, 0.04], 0.012),
        ]),
    );
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::lado([0.15, 0.0, 0.0]),
            &[
                [0.075, 0.0],
                [0.19, 0.0],
                [0.195, 0.03],
                [0.15, 0.062],
                [0.075, 0.075],
            ],
            [-0.07, 0.07],
            0.01,
        ),
    );
    for x in [-0.045, 0.045] {
        o.fina(
            q,
            Canon,
            caja(
                [0.15 + x - 0.006, 0.15 + x + 0.006],
                [0.015, 0.035],
                [0.185, 0.197],
            ),
        );
    }
    for x in [-0.055, 0.055] {
        o.pon(
            q,
            Blindaje,
            bloque(
                [0.15 + x - 0.022, 0.15 + x + 0.022],
                [0.0, 0.055],
                [-0.06, 0.07],
                0.012,
            ),
        );
    }
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::lado([0.15, 0.0, 0.0]),
            &[
                [-0.155, 0.0],
                [-0.07, 0.0],
                [-0.065, 0.06],
                [-0.1, 0.09],
                [-0.15, 0.06],
            ],
            [-0.055, 0.055],
            0.01,
        ),
    );
}

/// El arma, tumbada y desde su centro: la culata, el vástago, el cuerpo con el bastidor de arriba y, delante, la boca gorda.
fn arma(o: &mut Obra) {
    let q = Parte {
        hueso: CANON,
        placa: ARMA,
        s: 1.0,
    };
    let eje = |desde: f32, perfil: &[P2]| torno([0.0, 0.0, desde], [0.0, 0.0, 1.0], perfil, 16);
    // El cuerpo.
    o.pon(
        q,
        Blindaje,
        eje(
            -0.37,
            &[
                [0.0, 0.07],
                [0.025, 0.092],
                [0.34, 0.1],
                [0.44, 0.094],
                [0.475, 0.07],
            ],
        ),
    );
    o.pon(q, Claro, eje(0.09, &[[0.0, 0.075], [0.1, 0.07]]));
    o.fina(
        q,
        Claro,
        eje(
            -0.12,
            &[[0.0, 0.1], [0.006, 0.104], [0.02, 0.104], [0.026, 0.1]],
        ),
    );
    // La empuñadura y su guarda, hacia la mano.
    let lado = Plano::lado([0.0, 0.0, 0.0]);
    o.pon(
        q,
        Oscuro,
        chapa(
            &lado,
            &[
                [-0.12, -0.14],
                [0.06, -0.15],
                [0.17, -0.1],
                [0.2, -0.05],
                [-0.14, -0.05],
            ],
            [0.0, 0.085],
            0.012,
        ),
    );
    o.pon(
        q,
        Oscuro,
        chapa(
            &lado,
            &[
                [-0.1, -0.06],
                [0.14, -0.06],
                [0.19, 0.0],
                [0.12, 0.045],
                [-0.08, 0.045],
            ],
            [0.075, 0.105],
            0.008,
        ),
    );
    for [a, b] in [
        [[0.12, -0.14, 0.05], [0.12, -0.2, 0.02]],
        [[0.12, -0.2, 0.02], [0.12, -0.2, -0.1]],
        [[0.12, -0.2, -0.1], [0.12, -0.1, -0.13]],
        [[0.12, -0.1, -0.13], [0.07, -0.09, -0.09]],
    ] {
        o.pon(q, Oscuro, cil(a, b, 0.014, 6));
    }
    o.pon(
        q,
        Oscuro,
        cil([0.12, -0.17, 0.0], [0.12, -0.03, -0.01], 0.018, 6),
    );
    o.fina(
        q,
        Oscuro,
        bloque([0.088, 0.108], [-0.02, 0.035], [-0.27, -0.17], 0.008),
    );
    // El bastidor: un asa larga por arriba, separada del cuerpo.
    let arriba = Plano::lado([0.0, 0.0, 0.0]);
    for c in [
        [
            [-0.37, 0.05],
            [-0.25, 0.05],
            [-0.2, 0.19],
            [-0.33, 0.14],
            [-0.38, 0.1],
        ],
        [
            [-0.26, 0.125],
            [-0.2, 0.125],
            [0.11, 0.155],
            [0.11, 0.19],
            [-0.24, 0.195],
        ],
        [
            [0.05, 0.155],
            [0.14, 0.085],
            [0.2, 0.06],
            [0.17, 0.15],
            [0.1, 0.195],
        ],
    ] {
        o.pon(q, Claro, chapa(&arriba, &c, [-0.032, 0.032], 0.01));
    }
    o.pon(
        q,
        Blindaje,
        bloque([-0.045, 0.045], [0.15, 0.205], [-0.27, -0.14], 0.012),
    );
    o.pon(
        q,
        Blindaje,
        bloque([-0.04, 0.04], [0.14, 0.2], [0.06, 0.12], 0.012),
    );
    // El cajón de mecanismos, con su ranura.
    o.pon(
        q,
        Blindaje,
        bloque([-0.055, 0.055], [-0.045, 0.115], [-0.52, -0.34], 0.018),
    );
    o.fina(
        q,
        Canon,
        caja([-0.012, 0.012], [0.11, 0.117], [-0.49, -0.38]),
    );
    o.fina(
        q,
        Canon,
        caja([-0.057, -0.05], [0.02, 0.045], [-0.49, -0.39]),
    );
    // El vástago, hasta la culata.
    o.pon(
        q,
        Oscuro,
        bloque([-0.04, 0.04], [-0.05, 0.05], [-0.77, -0.5], 0.014),
    );
    o.pon(
        q,
        Oscuro,
        bloque([-0.05, 0.05], [-0.085, -0.02], [-0.6, -0.33], 0.014),
    );
    o.fina(
        q,
        Canon,
        bloque([-0.043, 0.043], [-0.02, 0.02], [-0.74, -0.55], 0.006),
    );
    o.pon(
        q,
        Oscuro,
        chapa(
            &lado,
            &[
                [-0.96, -0.06],
                [-0.89, -0.12],
                [-0.77, -0.09],
                [-0.73, -0.04],
                [-0.73, 0.055],
                [-0.94, 0.065],
                [-0.97, 0.04],
            ],
            [-0.062, 0.062],
            0.014,
        ),
    );
    for k in 0..3 {
        let y = -0.07 + 0.036 * k as f32;
        for x in [-0.065, 0.058] {
            o.fina(
                q,
                Canon,
                caja([x, x + 0.007], [y, y + 0.014], [-0.9, -0.79]),
            );
        }
    }
    // La boca gorda, que retrocede.
    let q = Parte { hueso: TUBO, ..q };
    o.pon(
        q,
        Blindaje,
        eje(
            0.17,
            &[
                [0.0, 0.075],
                [0.02, 0.1],
                [0.36, 0.106],
                [0.395, 0.1],
                [0.41, 0.07],
            ],
        ),
    );
    for (x, y, z) in [
        (-0.07, 0.07, 0.22),
        (-0.07, -0.07, 0.22),
        (0.07, 0.07, 0.22),
    ] {
        o.fina(q, Canon, cil([x, y, z], [x, y, z + 0.1], 0.01, 6));
    }
    o.pon(
        q,
        Boca,
        eje(
            0.57,
            &[[0.0, 0.066], [0.04, 0.066], [0.06, 0.05], [0.085, 0.05]],
        ),
    );
    o.fina(q, Canon, eje(0.655, &[[0.0, 0.036], [0.003, 0.034]]));
}
