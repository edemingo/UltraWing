//! La Claw: una cabina de cristales entre dos brazos larguísimos hacia delante, con dos cañones en cada uno, uno
//! encima de otro. Detrás, los motores a la vista, y las planchas y las aletas verdes.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::sync::OnceLock;

const GRIS: usize = 0;
const MEDIO: usize = 1;
const VERDE: usize = 2;
const NEGRO: usize = 3;
const OXIDO: usize = 4;
const LUZ: usize = 5;
const NARANJA: usize = 6;
const CRISTAL: usize = 7;

pub const CLAW: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xB9BBC6,
    color_aristas: 0xE9ECF4,
    ancho_aristas: 1.8,
    brillo_aristas: 60.0,
    canones: &[
        [0.46, 0.07, -1.0],
        [-0.46, 0.07, -1.0],
        [0.5, -0.09, -0.95],
        [-0.5, -0.09, -0.95],
    ],
    motores: &[([0.095, 0.1, 0.8], 0.07), ([-0.095, 0.1, 0.8], 0.07)],
    ala: [0.7, 0.44, 0.24],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    cabina(&mut o);
    brazo(&mut o);
    trasera(&mut o);
    o.acabar()
}

fn cabina(o: &mut Obra) {
    let c = [
        medio(
            -0.33,
            &[[0.07, 0.01], [0.12, -0.015], [0.12, -0.05], [0.07, -0.08]],
        ),
        medio(
            -0.17,
            &[[0.1, 0.13], [0.19, 0.03], [0.2, -0.03], [0.12, -0.1]],
        ),
        medio(
            0.06,
            &[[0.115, 0.185], [0.215, 0.07], [0.23, -0.02], [0.15, -0.12]],
        ),
        medio(
            0.34,
            &[[0.12, 0.185], [0.21, 0.085], [0.23, -0.01], [0.15, -0.12]],
        ),
        medio(
            0.55,
            &[[0.09, 0.12], [0.17, 0.05], [0.2, -0.02], [0.15, -0.1]],
        ),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 0.0, |i, j| match j {
            2..=4 => MEDIO,
            _ if i == 3 => MEDIO,
            _ => GRIS,
        }),
    );
    let arriba = [0.0, 1.0, 0.0];
    let fuera = [1.0, 0.8, -0.3];
    // Los cristales, con sus marcos: el parabrisas, los de los lados y los de encima.
    let frente = cara(&c, 0, 7);
    o.pares(
        true,
        [
            pintado(
                CRISTAL,
                frente,
                &[[0.53, 0.1], [0.92, 0.12], [0.93, 0.9], [0.53, 0.9]],
                arriba,
            ),
            pintado(
                CRISTAL,
                cara(&c, 0, 0),
                &[[0.1, 0.1], [0.88, 0.15], [0.9, 0.86], [0.1, 0.9]],
                fuera,
            ),
            pintado(
                CRISTAL,
                cara(&c, 0, 1),
                &[[0.12, 0.2], [0.8, 0.3], [0.8, 0.85], [0.12, 0.85]],
                fuera,
            ),
            pintado(
                CRISTAL,
                cara(&c, 1, 7),
                &[[0.55, 0.14], [0.9, 0.14], [0.8, 0.52], [0.55, 0.42]],
                arriba,
            ),
            pintado(
                CRISTAL,
                cara(&c, 1, 7),
                &[[0.55, 0.52], [0.79, 0.62], [0.72, 0.9], [0.55, 0.9]],
                arriba,
            ),
            pintado(
                CRISTAL,
                cara(&c, 1, 0),
                &[[0.12, 0.08], [0.85, 0.08], [0.85, 0.34], [0.12, 0.5]],
                fuera,
            ),
            pintado(
                CRISTAL,
                cara(&c, 1, 0),
                &[[0.12, 0.6], [0.85, 0.42], [0.85, 0.66], [0.3, 0.86]],
                fuera,
            ),
            pintado(
                CRISTAL,
                cara(&c, 1, 0),
                &[[0.45, 0.9], [0.86, 0.74], [0.86, 0.94]],
                fuera,
            ),
            pintado(
                CRISTAL,
                cara(&c, 1, 1),
                &[[0.15, 0.1], [0.7, 0.12], [0.5, 0.5], [0.15, 0.6]],
                fuera,
            ),
            pintado(
                CRISTAL,
                cara(&c, 2, 7),
                &[[0.6, 0.06], [0.85, 0.06], [0.85, 0.26], [0.66, 0.26]],
                arriba,
            ),
            // Las juntas de las planchas de detrás.
            pintado(
                MEDIO,
                cara(&c, 2, 7),
                &tira([0.5, 0.42], [0.95, 0.45]),
                arriba,
            ),
            pintado(
                MEDIO,
                cara(&c, 2, 7),
                &tira([0.76, 0.45], [0.79, 1.0]),
                arriba,
            ),
            pintado(
                MEDIO,
                cara(&c, 2, 0),
                &tira([0.1, 0.3], [0.95, 0.33]),
                fuera,
            ),
            pintado(NEGRO, cara(&c, 2, 0), &tira([0.3, 0.55], [0.4, 0.8]), fuera),
            pintado(NEGRO, cara(&c, 2, 1), &tira([0.2, 0.2], [0.5, 0.6]), fuera),
            pintado(
                NARANJA,
                cara(&c, 2, 1),
                &tira([0.62, 0.2], [0.8, 0.32]),
                fuera,
            ),
        ],
    );
    o.pares(
        true,
        [
            caja(MEDIO, [0.06, 0.185, 0.1], [0.085, 0.2, 0.15]),
            caja(NEGRO, [0.03, 0.18, 0.25], [0.08, 0.196, 0.28]),
        ],
    );
    // Los dos motores redondos de encima, con sus aros y sus rejillas.
    let motor = |t, s: &[[f32; 2]]| tubo(t, [0.095, 0.1], 16, s);
    o.pares(
        false,
        [
            motor(MEDIO, &[[0.36, 0.07], [0.42, 0.09], [0.56, 0.092]]),
            motor(NEGRO, &[[0.56, 0.084], [0.58, 0.084]]),
            motor(GRIS, &[[0.58, 0.092], [0.69, 0.09]]),
            motor(MEDIO, &[[0.69, 0.084], [0.8, 0.07]]),
        ],
    );
    o.pares(
        true,
        [
            motor(NEGRO, &[[0.8, 0.06], [0.803, 0.06]]),
            motor(LUZ, &[[0.803, 0.05], [0.806, 0.046]]),
        ],
    );
    for i in 0..5 {
        let a = 0.2 + 0.32 * i as f32;
        let en = |r: f32, z: f32, a: f32| [0.095 + r * a.sin(), 0.1 + r * a.cos(), z];
        o.pares(
            true,
            [pintado(
                NEGRO,
                [
                    en(0.0925, 0.6, a),
                    en(0.0925, 0.6, a + 0.12),
                    en(0.092, 0.66, a + 0.12),
                    en(0.092, 0.66, a),
                ],
                &tira([0.0, 0.0], [1.0, 1.0]),
                [a.sin(), a.cos(), 0.0],
            )],
        );
    }
}

/// El brazo de la derecha: el cañón gordo debajo y el fino, que llega más lejos, encima.
fn brazo(o: &mut Obra) {
    let gordo = |z: f32, a: f32, b: f32| cajon([0.5, -0.1, z], [a, b], 0.045);
    let abajo = [
        gordo(0.17, 0.085, 0.075),
        gordo(0.06, 0.12, 0.108),
        gordo(-0.78, 0.12, 0.108),
        gordo(-0.785, 0.108, 0.097),
        gordo(-0.92, 0.108, 0.097),
        gordo(-0.95, 0.09, 0.08),
    ];
    o.pares(
        false,
        casco(&abajo, [true, true], 0.0, |i, j| match (i, j) {
            (0, _) => MEDIO,
            (1, 3..=5) => MEDIO,
            (3.., _) => NEGRO,
            _ => GRIS,
        }),
    );
    let fino = |z: f32, a: f32, b: f32| cajon([0.46, 0.07, z], [a, b], 0.032);
    let encima = [
        fino(0.2, 0.05, 0.05),
        fino(0.12, 0.082, 0.072),
        fino(-0.7, 0.082, 0.072),
        fino(-0.74, 0.07, 0.062),
        fino(-0.9, 0.07, 0.062),
        fino(-0.94, 0.062, 0.055),
        fino(-0.99, 0.058, 0.05),
    ];
    o.pares(
        false,
        casco(&encima, [true, true], 0.0, |i, j| match (i, j) {
            (0, _) => OXIDO,
            (3, 3..=5) => MEDIO,
            (5, _) => OXIDO,
            _ => GRIS,
        }),
    );
    let (arriba, fuera, dentro) = ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    // La tapa larga de encima, con su marco oxidado, y el raíl entre los dos.
    let tapa = [
        cajon([0.46, 0.142, 0.06], [0.04, 0.008], 0.006),
        cajon([0.46, 0.142, -0.6], [0.04, 0.008], 0.006),
        cajon([0.46, 0.138, -0.66], [0.026, 0.004], 0.003),
    ];
    o.pares(false, casco(&tapa, [true, true], 0.0, |_, _| MEDIO));
    let techo = cara(&encima, 1, 0);
    o.pares(
        true,
        [
            pintado(OXIDO, techo, &tira([0.0, 0.05], [1.0, 0.95]), arriba),
            pintado(
                OXIDO,
                cara(&encima, 1, 1),
                &tira([0.0, 0.05], [0.16, 0.95]),
                [1.0, 1.0, 0.0],
            ),
            pintado(
                OXIDO,
                cara(&encima, 1, 7),
                &tira([0.84, 0.05], [1.0, 0.95]),
                [-1.0, 1.0, 0.0],
            ),
            pintado(
                MEDIO,
                cara(&encima, 1, 2),
                &tira([0.5, 0.0], [0.56, 0.96]),
                fuera,
            ),
            pintado(
                NARANJA,
                cara(&encima, 1, 2),
                &tira([0.1, 0.13], [0.45, 0.145]),
                fuera,
            ),
            pintado(
                NARANJA,
                cara(&encima, 1, 2),
                &tira([0.1, 0.16], [0.45, 0.175]),
                fuera,
            ),
            pintado(
                NARANJA,
                cara(&abajo, 1, 6),
                &tira([0.1, 0.3], [0.45, 0.32]),
                dentro,
            ),
            pintado(
                NARANJA,
                cara(&abajo, 1, 6),
                &tira([0.1, 0.335], [0.45, 0.355]),
                dentro,
            ),
            pintado(
                NARANJA,
                cara(&abajo, 1, 6),
                &tira([0.1, 0.37], [0.45, 0.39]),
                dentro,
            ),
            // Las rejillas de la boca.
            pintado(
                NEGRO,
                cara(&encima, 3, 1),
                &tira([0.2, 0.15], [0.8, 0.3]),
                [1.0, 1.0, 0.0],
            ),
            pintado(
                NEGRO,
                cara(&encima, 3, 1),
                &tira([0.2, 0.4], [0.8, 0.55]),
                [1.0, 1.0, 0.0],
            ),
            pintado(
                NEGRO,
                cara(&encima, 3, 7),
                &tira([0.2, 0.15], [0.8, 0.3]),
                [-1.0, 1.0, 0.0],
            ),
            pintado(
                NEGRO,
                cara(&encima, 3, 7),
                &tira([0.2, 0.4], [0.8, 0.55]),
                [-1.0, 1.0, 0.0],
            ),
            // Las planchas del cañón gordo, y su óxido.
            pintado(
                MEDIO,
                cara(&abajo, 1, 2),
                &tira([0.0, 0.18], [1.0, 0.187]),
                fuera,
            ),
            pintado(
                MEDIO,
                cara(&abajo, 1, 2),
                &tira([0.0, 0.62], [1.0, 0.626]),
                fuera,
            ),
            pintado(
                OXIDO,
                cara(&abajo, 1, 3),
                &[[0.0, 1.0], [0.0, 0.93], [1.0, 0.78], [1.0, 1.0]],
                [1.0, -1.0, 0.0],
            ),
            pintado(
                OXIDO,
                cara(&abajo, 1, 5),
                &[[1.0, 1.0], [1.0, 0.93], [0.0, 0.78], [0.0, 1.0]],
                [-1.0, -1.0, 0.0],
            ),
            pintado(
                NEGRO,
                cara(&abajo, 1, 2),
                &[[0.3, 0.06], [0.42, 0.06], [0.7, 0.12], [0.58, 0.12]],
                fuera,
            ),
            pintado(
                NEGRO,
                cara(&abajo, 1, 2),
                &[[0.58, 0.06], [0.7, 0.06], [0.42, 0.12], [0.3, 0.12]],
                fuera,
            ),
        ],
    );
    // Las bocas.
    let boca = |t, p: V3, [a, b]: [f32; 2], c: f32| {
        let mut q = p;
        q[2] -= 0.003;
        casco(
            &[cajon(p, [a, b], c), cajon(q, [a, b], c)],
            [false, true],
            0.0,
            move |_, _| t,
        )
    };
    o.pares(true, boca(MEDIO, [0.5, -0.1, -0.95], [0.062, 0.052], 0.03));
    o.pares(true, boca(NEGRO, [0.5, -0.1, -0.953], [0.05, 0.042], 0.025));
    o.pares(true, boca(NEGRO, [0.46, 0.07, -0.99], [0.044, 0.038], 0.02));
    for i in 0..4 {
        let y = 0.047 + 0.0155 * i as f32;
        o.pares(
            true,
            [caja(MEDIO, [0.425, y, -0.998], [0.495, y + 0.005, -0.992])],
        );
    }
    // El raíl entre los dos cañones, y el lomo de fuera, que va de punta a punta.
    o.pares(
        false,
        [
            caja(MEDIO, [0.42, -0.01, -0.74], [0.53, 0.012, 0.14]),
            caja(GRIS, [0.53, -0.006, -0.72], [0.585, 0.024, 0.02]),
            caja(OXIDO, [0.53, -0.005, -0.745], [0.583, 0.022, -0.72]),
        ],
    );
}

/// Lo que une los brazos y la cabina, y lo que llevan detrás.
fn trasera(o: &mut Obra) {
    let hombro = |z: f32, x1: f32, alto: f32, bajo: f32| -> Vec<V3> {
        vec![
            [0.12, alto, z],
            [x1 - 0.04, alto, z],
            [x1, alto - 0.03, z],
            [x1, bajo + 0.03, z],
            [x1 - 0.05, bajo, z],
            [0.12, bajo, z],
        ]
    };
    o.pares(
        false,
        casco(
            &[
                hombro(0.0, 0.42, 0.02, -0.05),
                hombro(0.1, 0.52, 0.06, -0.1),
                hombro(0.34, 0.54, 0.06, -0.12),
                hombro(0.46, 0.48, 0.03, -0.1),
            ],
            [true, true],
            0.0,
            |i, j| if j == 2 && i == 1 { MEDIO } else { NEGRO },
        ),
    );
    // La panza verde.
    o.pon(
        false,
        casco(
            &[
                medio(-0.12, &[[0.1, -0.08], [0.16, -0.1], [0.08, -0.13]]),
                medio(0.05, &[[0.2, -0.08], [0.34, -0.12], [0.18, -0.19]]),
                medio(0.4, &[[0.2, -0.08], [0.38, -0.12], [0.2, -0.2]]),
                medio(0.62, &[[0.15, -0.07], [0.24, -0.09], [0.14, -0.14]]),
            ],
            [true, true],
            0.0,
            |_, _| VERDE,
        ),
    );
    // Los puntales que sujetan los brazos, y el disco de fuera.
    o.pares(
        false,
        [
            barra(GRIS, [0.15, -0.04, -0.2], [0.4, 0.02, -0.02], 0.014),
            barra(GRIS, [0.19, 0.0, -0.08], [0.4, 0.05, 0.06], 0.014),
            barra(MEDIO, [0.14, -0.08, -0.16], [0.42, -0.1, -0.12], 0.012),
            redondo(
                GRIS,
                [[0.53, -0.06, 0.2], [0.6, -0.06, 0.2]],
                14,
                &[[0.0, 0.062], [0.8, 0.062], [1.0, 0.05]],
                1.0,
                [true, true],
            ),
        ],
    );
    o.pares(
        true,
        [
            redondo(
                MEDIO,
                [[0.6, -0.06, 0.2], [0.604, -0.06, 0.2]],
                12,
                &[[0.0, 0.032], [1.0, 0.032]],
                1.0,
                [false, true],
            ),
            redondo(
                NARANJA,
                [[0.604, -0.06, 0.2], [0.607, -0.06, 0.2]],
                8,
                &[[0.0, 0.01], [1.0, 0.01]],
                1.0,
                [false, true],
            ),
            // Los tubos y los cables al aire.
            barra(GRIS, [0.53, 0.03, 0.18], [0.5, 0.05, 0.42], 0.011),
            barra(MEDIO, [0.55, -0.0, 0.22], [0.52, 0.0, 0.5], 0.013),
            barra(OXIDO, [0.545, -0.02, 0.2], [0.55, -0.045, 0.4], 0.006),
            barra(OXIDO, [0.55, -0.045, 0.4], [0.5, -0.03, 0.55], 0.006),
            barra(OXIDO, [0.4, 0.062, 0.1], [0.45, 0.07, 0.38], 0.006),
            barra(GRIS, [0.3, 0.062, 0.08], [0.34, 0.066, 0.4], 0.01),
            barra(OXIDO, [0.24, 0.05, 0.02], [0.3, 0.07, 0.3], 0.005),
        ],
    );
    // Los bloques largos de detrás: el verde, el negro con su caja gris, y el verde de abajo.
    let bloque = |t: usize, y: f32, [a, b]: [f32; 2], [z0, z1]: [f32; 2]| {
        casco(
            &[
                cajon([0.44, y, z0], [a * 0.8, b * 0.7], 0.012),
                cajon([0.44, y, z0 + 0.06], [a, b], 0.018),
                cajon([0.44, y, z1 - 0.05], [a, b], 0.018),
                cajon([0.44, y, z1], [a * 0.75, b * 0.7], 0.012),
            ],
            [true, true],
            0.0,
            move |_, _| t,
        )
    };
    o.pares(false, bloque(VERDE, 0.105, [0.052, 0.034], [0.3, 0.92]));
    o.pares(false, bloque(NEGRO, 0.02, [0.06, 0.042], [0.4, 0.97]));
    o.pares(false, bloque(VERDE, -0.07, [0.05, 0.04], [0.42, 0.93]));
    o.pares(
        false,
        [
            caja(GRIS, [0.41, 0.03, 0.55], [0.515, 0.065, 0.74]),
            caja(MEDIO, [0.24, -0.05, 0.44], [0.4, 0.04, 0.6]),
            barra(MEDIO, [0.41, -0.125, 0.5], [0.41, -0.13, 0.78], 0.024),
            barra(MEDIO, [0.47, -0.125, 0.5], [0.47, -0.13, 0.78], 0.024),
        ],
    );
    o.pares(
        true,
        [
            barra(LUZ, [0.41, -0.13, 0.78], [0.41, -0.13, 0.784], 0.017),
            barra(LUZ, [0.47, -0.13, 0.78], [0.47, -0.13, 0.784], 0.017),
            barra(NEGRO, [0.41, -0.129, 0.68], [0.41, -0.129, 0.7], 0.027),
            barra(NEGRO, [0.47, -0.129, 0.68], [0.47, -0.129, 0.7], 0.027),
            caja(NEGRO, [0.42, 0.064, 0.58], [0.44, 0.068, 0.71]),
            caja(NEGRO, [0.46, 0.064, 0.58], [0.48, 0.068, 0.71]),
            caja(GRIS, [0.41, 0.137, 0.86], [0.47, 0.142, 0.9]),
            caja(GRIS, [0.4, 0.137, 0.42], [0.41, 0.141, 0.84]),
            barra(GRIS, [0.36, 0.1, 0.45], [0.36, 0.16, 0.45], 0.014),
        ],
    );
    // Las aletas: las de arriba se echan hacia delante, y las de abajo llevan la punta naranja.
    let aleta = [
        [0.42, 0.12, 0.6],
        [0.42, 0.12, 0.3],
        [0.5, 0.2, 0.25],
        [0.69, 0.44, 0.2],
        [0.7, 0.44, 0.27],
    ];
    o.pares(false, [plancha(VERDE, &aleta, 0.009)]);
    let quilla = [
        [0.5, -0.1, 0.44],
        [0.5, -0.1, 0.62],
        [0.6, -0.3, 0.7],
        [0.6, -0.3, 0.6],
    ];
    o.pares(false, [plancha(VERDE, &quilla, 0.009)]);
    let punta = [
        [0.6, -0.3, 0.6],
        [0.6, -0.3, 0.7],
        [0.62, -0.34, 0.7],
        [0.62, -0.34, 0.64],
    ];
    o.pares(false, [plancha(NARANJA, &punta, 0.009)]);
    let n = unitario([0.78, -0.62, 0.0]);
    for s in [1.0, -1.0] {
        let cara = [aleta[1], aleta[0], aleta[4], aleta[3]].map(|p| suma(p, por(n, 0.0095 * s)));
        o.pares(
            true,
            [
                pintado(GRIS, cara, &tira([0.12, 0.3], [0.8, 0.312]), por(n, s)),
                pintado(GRIS, cara, &tira([0.1, 0.62], [0.9, 0.635]), por(n, s)),
                pintado(GRIS, cara, &tira([0.5, 0.05], [0.52, 0.3]), por(n, s)),
            ],
        );
    }
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        (por(color, 0.55), b),
        ([0.12, 0.27, 0.235], b),
        ([0.095, 0.095, 0.105], b),
        ([0.36, 0.16, 0.115], b),
        ([1.0, 0.62, 0.3], 1.5),
        ([0.92, 0.38, 0.1], b),
        ([0.07, 0.11, 0.2], b),
    ])
}
