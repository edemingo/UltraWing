//! La Falcon: gris y azul marino con rayas rojas, una burbuja azul muy grande, dos motores redondos detrás de ella y
//! un cañón largo en cada ala, que es en delta.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::sync::OnceLock;

const GRIS: usize = 0;
const MARINO: usize = 1;
const NEGRO: usize = 2;
const ROJO: usize = 3;
const CRISTAL: usize = 4;
const LUZ: usize = 5;
const AMBAR: usize = 6;
const MEDIO: usize = 7;

/// El centro de cada motor.
const MOTOR: [f32; 2] = [0.155, 0.055];

pub const FALCON: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xC9C7CA,
    color_aristas: 0xF4F4F6,
    ancho_aristas: 1.6,
    brillo_aristas: 55.0,
    canones: &[[0.38, -0.055, -0.42], [-0.38, -0.055, -0.42]],
    motores: &[
        ([0.155, 0.055, 0.98], 0.085),
        ([-0.155, 0.055, 0.98], 0.085),
    ],
    ala: [0.8, 0.0, 0.7],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    fuselaje(&mut o);
    ala(&mut o);
    motor(&mut o);
    canon(&mut o);
    o.acabar()
}

fn fuselaje(o: &mut Obra) {
    let corte = |z: f32, w: f32, alto: f32, bajo: f32| {
        let h = alto - bajo;
        medio(
            z,
            &[
                [w * 0.42, alto],
                [w * 0.82, alto - 0.2 * h],
                [w, alto - 0.52 * h],
                [w * 0.82, bajo + 0.17 * h],
                [w * 0.4, bajo],
            ],
        )
    };
    let c = [
        corte(-1.0, 0.03, -0.035, -0.08),
        corte(-0.965, 0.058, -0.02, -0.098),
        corte(-0.85, 0.088, 0.008, -0.113),
        corte(-0.66, 0.124, 0.043, -0.123),
        corte(-0.42, 0.16, 0.08, -0.13),
        corte(-0.12, 0.19, 0.105, -0.13),
        corte(0.2, 0.2, 0.14, -0.125),
        corte(0.52, 0.15, 0.14, -0.11),
        corte(0.8, 0.1, 0.1, -0.085),
        corte(0.9, 0.06, 0.07, -0.05),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 24.0, |i, j| match (i, j) {
            (0, TAPA) => GRIS,
            (8, _) => NEGRO,
            (7, 0 | 8 | 9) => MARINO,
            (_, 3..=5) => MEDIO,
            _ => GRIS,
        }),
    );
    let fuera = |q: &[V3; 4]| resta(q[0], [0.0, 0.0, q[0][2]]);
    let pinta = |t: usize, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&c, i, j);
        pintado(t, q, p, fuera(&q))
    };
    let alzado = |t: usize, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&c, i, j);
        let n = por(unitario(fuera(&q)), 0.0012);
        pintado(t, q.map(|v| suma(v, n)), p, n)
    };
    o.pares(
        true,
        [
            // La luz del morro, y las de los costados.
            pinta(NEGRO, 1, 2, &tira([0.1, 0.0], [0.95, 0.5])),
            alzado(LUZ, 1, 2, &tira([0.3, 0.0], [0.7, 0.42])),
            pinta(NEGRO, 2, 2, &tira([0.05, 0.3], [0.7, 0.98])),
            alzado(LUZ, 2, 2, &tira([0.22, 0.36], [0.5, 0.92])),
            // La raya roja de la mejilla, que baja hacia delante.
            pinta(
                ROJO,
                3,
                1,
                &[[0.0, 0.66], [1.0, 0.36], [1.0, 0.86], [0.0, 1.0]],
            ),
            pinta(
                ROJO,
                3,
                2,
                &[[0.0, 0.36], [0.62, 0.2], [0.62, 0.66], [0.0, 0.86]],
            ),
            pinta(
                NEGRO,
                3,
                2,
                &[[0.66, 0.2], [0.9, 0.14], [0.9, 0.6], [0.66, 0.66]],
            ),
            pinta(
                ROJO,
                4,
                0,
                &[[0.4, 0.0], [1.0, 0.0], [1.0, 0.2], [0.4, 0.1]],
            ),
            // Las juntas.
            pinta(MARINO, 2, 0, &tira([0.0, 0.94], [1.0, 1.0])),
            pinta(MARINO, 2, 1, &tira([0.0, 0.96], [1.0, 1.0])),
            pinta(MARINO, 1, 9, &tira([0.55, 0.5], [0.8, 0.9])),
            pinta(MARINO, 3, 1, &tira([0.0, 0.1], [1.0, 0.13])),
            pinta(MARINO, 4, 1, &tira([0.0, 0.45], [1.0, 0.47])),
            pinta(MARINO, 4, 1, &tira([0.4, 0.47], [0.44, 1.0])),
            // El lomo, con su raya roja y sus tapas negras.
            pinta(
                MARINO,
                6,
                0,
                &[[0.1, 0.1], [1.0, 0.0], [1.0, 1.0], [0.1, 1.0]],
            ),
            pinta(
                ROJO,
                6,
                9,
                &[[0.72, 0.12], [0.92, 0.12], [0.86, 0.75], [0.72, 0.75]],
            ),
            pinta(NEGRO, 6, 9, &tira([0.55, 0.05], [0.66, 0.3])),
        ],
    );
    // La burbuja, dentro de su marco negro.
    const N: usize = 20;
    let en = |(z, a, y, b): (f32, f32, f32, f32)| ovalo(N, [0.0, y, z], [a, b]);
    let burbuja = [
        (-0.7, 0.004, 0.035, 0.004),
        (-0.66, 0.036, 0.045, 0.024),
        (-0.56, 0.072, 0.062, 0.054),
        (-0.4, 0.1, 0.088, 0.082),
        (-0.2, 0.112, 0.11, 0.096),
        (-0.02, 0.1, 0.128, 0.084),
        (0.11, 0.066, 0.142, 0.05),
        (0.18, 0.004, 0.15, 0.004),
    ];
    let marco = burbuja.map(|(z, a, y, b)| {
        (
            z * 1.05 + 0.012,
            a * 1.13 + 0.004,
            y - 0.022,
            b * 0.86 + 0.003,
        )
    });
    o.pon(
        false,
        casco(&marco.map(en), [false, false], 60.0, |_, _| NEGRO),
    );
    let burbuja = burbuja.map(en);
    o.pon(false, casco(&burbuja, [false, false], 60.0, |_, _| CRISTAL));
    let dentro = |t: usize, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&burbuja, i, j);
        pintado(t, q, p, resta(q[0], [0.0, 0.05, q[0][2]]))
    };
    // El reflejo largo del cristal, y las luces de los mandos.
    o.pares(
        true,
        [
            dentro(LUZ, 1, 2, &tira([0.4, 0.3], [0.55, 1.0])),
            dentro(LUZ, 2, 2, &tira([0.4, 0.0], [0.55, 1.0])),
            dentro(LUZ, 3, 2, &tira([0.42, 0.0], [0.53, 0.6])),
            dentro(LUZ, 2, 4, &tira([0.2, 0.5], [0.7, 0.58])),
            dentro(LUZ, 2, 4, &tira([0.2, 0.8], [0.7, 0.88])),
            dentro(LUZ, 3, 3, &tira([0.1, 0.72], [0.9, 0.76])),
            dentro(LUZ, 4, 3, &tira([0.1, 0.2], [0.9, 0.24])),
            dentro(LUZ, 4, 3, &tira([0.1, 0.24], [0.16, 0.7])),
        ],
    );
    o.pon(
        false,
        [caja(GRIS, [-0.03, 0.14, 0.17], [0.03, 0.166, 0.42])],
    );
    o.pon(
        true,
        [caja(MARINO, [-0.018, 0.15, 0.2], [0.018, 0.172, 0.3])],
    );
}

fn ala(o: &mut Obra) {
    let arriba = [0.0, 1.0, 0.0];
    // El encastre de delante, y el ala, que se va hacia atrás.
    let c = [
        perfil([0.12, 0.0, -0.4], [0.12, 0.0, 0.76], 0.06, arriba),
        perfil([0.25, -0.005, -0.16], [0.25, -0.005, 0.76], 0.045, arriba),
        perfil([0.42, -0.005, 0.08], [0.42, -0.005, 0.75], 0.03, arriba),
        perfil([0.69, 0.0, 0.385], [0.69, 0.0, 0.725], 0.018, arriba),
        perfil([0.78, 0.0, 0.485], [0.78, 0.0, 0.715], 0.014, arriba),
        perfil([0.81, 0.0, 0.56], [0.81, 0.0, 0.7], 0.009, arriba),
    ];
    o.pares(
        false,
        casco(&c, [true, true], 14.0, |i, j| match (i, j) {
            (3, 0..=2) => ROJO,
            (_, 4 | 5) => MEDIO,
            (1 | 2, 2) => MARINO,
            _ => GRIS,
        }),
    );
    let techo = |i: usize, j: usize| cara(&c, i, j);
    let mas = |q: [V3; 4], k: f32| q.map(|p| suma(p, [0.0, k, 0.0]));
    // En estas caras, el primer número va del filo hacia atrás, y el segundo, hacia la punta.
    o.pares(
        true,
        [
            // Lo de detrás de la raya roja es oscuro.
            pintado(
                MARINO,
                techo(2, 1),
                &[[0.55, 0.0], [1.0, 0.0], [1.0, 1.0], [0.55, 1.0]],
                arriba,
            ),
            pintado(ROJO, techo(2, 1), &tira([0.47, 0.0], [0.55, 1.0]), arriba),
            pintado(
                MARINO,
                techo(1, 1),
                &[[0.72, 0.1], [1.0, 0.1], [1.0, 1.0], [0.62, 1.0]],
                arriba,
            ),
            pintado(
                ROJO,
                techo(1, 1),
                &[[0.55, 0.55], [0.62, 0.5], [0.62, 1.0], [0.53, 1.0]],
                arriba,
            ),
            pintado(GRIS, techo(2, 2), &tira([0.86, 0.0], [1.0, 1.0]), arriba),
            pintado(
                GRIS,
                mas(techo(2, 2), 0.0),
                &tira([0.05, 0.3], [0.86, 0.306]),
                arriba,
            ),
            pintado(
                MEDIO,
                mas(techo(2, 1), 0.001),
                &tira([0.55, 0.62], [1.0, 0.63]),
                arriba,
            ),
            // La marca: una punta de flecha.
            pintado(
                GRIS,
                mas(techo(2, 2), 0.001),
                &[[0.1, 0.62], [0.5, 0.44], [0.42, 0.62]],
                arriba,
            ),
            pintado(
                GRIS,
                mas(techo(2, 2), 0.001),
                &[[0.1, 0.62], [0.42, 0.62], [0.5, 0.8]],
                arriba,
            ),
        ],
    );
    let delante = [0.5, 0.2, -1.0];
    let filo = |t: usize, i: usize, j: usize, k: f32, p: &[[f32; 2]]| {
        let q = cara(&c, i, j).map(|v| suma(v, por(unitario(delante), k)));
        pintado(t, q, p, delante)
    };
    o.pares(
        true,
        [
            // Las luces del filo: azules, y ámbar junto al fuselaje y en la punta.
            filo(NEGRO, 2, 0, 0.0, &tira([0.1, 0.3], [0.75, 0.75])),
            filo(LUZ, 2, 0, 0.001, &tira([0.25, 0.35], [0.6, 0.7])),
            filo(NEGRO, 1, 0, 0.0, &tira([0.1, 0.05], [0.8, 0.6])),
            filo(AMBAR, 1, 0, 0.001, &tira([0.25, 0.12], [0.65, 0.52])),
            filo(NEGRO, 0, 0, 0.0, &tira([0.05, 0.25], [0.95, 0.9])),
            filo(LUZ, 0, 0, 0.001, &tira([0.1, 0.5], [0.25, 0.85])),
            filo(MARINO, 0, 0, 0.001, &tira([0.45, 0.35], [0.6, 0.85])),
            filo(NEGRO, 4, 0, 0.0, &tira([0.1, 0.0], [0.8, 0.9])),
            filo(AMBAR, 4, 0, 0.001, &tira([0.25, 0.1], [0.65, 0.8])),
        ],
    );
    // Las aletas, por fuera de los motores.
    let aleta = [
        [0.27, 0.05, 0.42],
        [0.27, 0.05, 0.8],
        [0.34, 0.33, 0.94],
        [0.34, 0.33, 0.79],
    ];
    o.pares(false, [plancha(GRIS, &aleta, 0.01)]);
    let n = unitario([0.97, -0.24, 0.0]);
    for s in [1.0, -1.0] {
        let q = |k: f32| aleta.map(|p| suma(p, por(n, k * s)));
        o.pares(
            true,
            [
                pintado(
                    MARINO,
                    q(0.0105),
                    &tira([0.4, 0.05], [0.97, 0.94]),
                    por(n, s),
                ),
                pintado(ROJO, q(0.0105), &tira([0.27, 0.0], [0.4, 0.94]), por(n, s)),
                pintado(
                    MEDIO,
                    q(0.0115),
                    &tira([0.4, 0.42], [0.97, 0.43]),
                    por(n, s),
                ),
            ],
        );
    }
}

fn motor(o: &mut Obra) {
    const N: usize = 20;
    let [x, y] = MOTOR;
    let en = |[z, r]: [f32; 2]| ovalo(N, [x, y, z], [r, r]);
    let c = [
        [0.44, 0.075],
        [0.46, 0.096],
        [0.6, 0.106],
        [0.78, 0.104],
        [0.8, 0.098],
        [0.86, 0.1],
        [0.88, 0.094],
        [0.98, 0.086],
    ]
    .map(en);
    o.pares(
        false,
        casco(&c, [true, true], 40.0, |i, _| match i {
            0..=2 => GRIS,
            3 | 5 => MEDIO,
            _ => NEGRO,
        }),
    );
    // El hueco de delante, oscuro, con sus tubos, y el arco gris que lo cruza.
    let toma = |z: f32, a: f32, b: f32| cajon([x + 0.01, 0.06, z], [a, b], 0.04);
    let hueco = [
        toma(-0.02, 0.07, 0.05),
        toma(0.1, 0.09, 0.065),
        toma(0.46, 0.085, 0.07),
    ];
    o.pares(
        false,
        casco(&hueco, [true, true], 0.0, |_, j| {
            if j == TAPA { NEGRO } else { MARINO }
        }),
    );
    let arco = [
        toma(0.12, 0.108, 0.076),
        toma(0.14, 0.114, 0.088),
        toma(0.22, 0.112, 0.092),
        toma(0.24, 0.1, 0.085),
    ];
    o.pares(false, casco(&arco, [true, true], 0.0, |_, _| GRIS));
    let mut t = vec![
        barra(
            NEGRO,
            [x - 0.03, 0.128, 0.22],
            [x - 0.02, 0.14, 0.47],
            0.016,
        ),
        barra(
            MEDIO,
            [x + 0.02, 0.13, 0.22],
            [x + 0.02, 0.138, 0.47],
            0.014,
        ),
        barra(
            NEGRO,
            [x + 0.06, 0.112, 0.22],
            [x + 0.055, 0.12, 0.47],
            0.014,
        ),
        barra(
            NEGRO,
            [x - 0.02, 0.112, -0.04],
            [x - 0.01, 0.13, 0.14],
            0.012,
        ),
        barra(
            MEDIO,
            [x + 0.03, 0.112, -0.02],
            [x + 0.03, 0.13, 0.14],
            0.01,
        ),
        tubo(NEGRO, MOTOR, N, &[[0.98, 0.076], [0.983, 0.076]]),
        tubo(LUZ, MOTOR, N, &[[0.983, 0.068], [0.987, 0.062]]),
    ];
    for j in 0..N {
        // Las ranuras del anillo de cola.
        let q = cara(&c, 6, j);
        t.push(pintado(
            MEDIO,
            q,
            &tira([0.35, 0.1], [0.65, 0.9]),
            resta(q[0], [x, y, q[0][2]]),
        ));
    }
    for j in [2, 18] {
        let q = cara(&c, 1, j);
        let fuera = resta(q[0], [x, y, q[0][2]]);
        t.push(pintado(MARINO, q, &tira([0.0, 0.7], [1.0, 0.74]), fuera));
        t.push(pintado(
            ROJO,
            cara(&c, 2, j),
            &tira([0.2, 0.3], [0.7, 0.42]),
            fuera,
        ));
    }
    o.pares(true, t);
}

fn canon(o: &mut Obra) {
    let r = |t, z0: f32, z1: f32, r0: f32, r1: f32| {
        redondo(
            t,
            [[0.38, -0.055, z0], [0.38, -0.055, z1]],
            14,
            &[[0.0, r0], [1.0, r1]],
            1.0,
            [true, true],
        )
    };
    o.pares(
        false,
        [
            r(MARINO, 0.32, 0.08, 0.02, 0.044),
            r(NEGRO, 0.08, -0.03, 0.046, 0.046),
            r(GRIS, -0.03, -0.12, 0.04, 0.034),
            r(NEGRO, -0.12, -0.36, 0.019, 0.017),
            r(GRIS, -0.36, -0.42, 0.024, 0.022),
            caja(GRIS, [0.355, -0.05, 0.02], [0.405, -0.004, 0.2]),
        ],
    );
    o.pares(
        true,
        [
            r(MEDIO, 0.0, -0.012, 0.0475, 0.0475),
            r(MEDIO, 0.05, 0.038, 0.0475, 0.0475),
            r(NEGRO, -0.42, -0.422, 0.014, 0.014),
            r(MARINO, -0.07, -0.08, 0.0385, 0.0385),
            caja(LUZ, [0.374, -0.0385, -0.34], [0.386, -0.034, -0.14]),
            caja(LUZ, [0.397, -0.06, -0.34], [0.4005, -0.05, -0.14]),
        ],
    );
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        ([0.17, 0.19, 0.25], b),
        ([0.05, 0.055, 0.07], b),
        ([0.82, 0.13, 0.09], b),
        ([0.05, 0.2, 0.36], b),
        ([0.3, 0.72, 1.0], 1.5),
        ([1.0, 0.62, 0.16], 1.4),
        (por(color, 0.6), b),
    ])
}
