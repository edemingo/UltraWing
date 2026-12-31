//! La Arrow: una aguja gris larguísima, dos alas que bajan en curva hacia atrás y acaban en dos puntas negras hacia
//! arriba, y una cola negra con dos aletas de raya roja.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::sync::OnceLock;

const GRIS: usize = 0;
const MEDIO: usize = 1;
const NEGRO: usize = 2;
const CARBON: usize = 3;
const ROJO: usize = 4;
const LUZ: usize = 5;
const HUECO: usize = 6;
const CRISTAL: usize = 7;

pub const ARROW: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xBDBEC6,
    color_aristas: 0xE6E9F0,
    ancho_aristas: 1.5,
    brillo_aristas: 45.0,
    canones: &[[0.17, -0.062, -0.3], [-0.17, -0.062, -0.3]],
    motores: &[
        ([0.085, -0.03, 0.78], 0.045),
        ([-0.085, -0.03, 0.78], 0.045),
    ],
    ala: [0.86, 0.063, 0.96],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    // La aguja: lo de encima oscuro hasta la mitad, el costado claro y la panza gris.
    let corte = |z: f32, w: f32, alto: f32, bajo: f32| {
        let h = alto - bajo;
        medio(
            z,
            &[
                [w * 0.32, alto],
                [w * 0.78, alto - 0.16 * h],
                [w, bajo + 0.36 * h],
                [w * 0.86, bajo + 0.16 * h],
                [w * 0.4, bajo],
            ],
        )
    };
    let mut cola = corte(0.08, 0.1, 0.088, 0.0);
    // Por detrás está cortada en dos picos.
    for (i, z) in [0.16, 0.15, 0.06, 0.02, 0.0].into_iter().enumerate() {
        cola[i][2] = z;
        cola[9 - i][2] = z;
    }
    let aguja = [
        corte(-1.0, 0.002, 0.022, 0.018),
        corte(-0.92, 0.018, 0.043, 0.012),
        corte(-0.8, 0.034, 0.064, 0.008),
        corte(-0.6, 0.053, 0.081, 0.005),
        corte(-0.35, 0.072, 0.09, 0.003),
        corte(-0.12, 0.088, 0.092, 0.001),
        cola,
    ];
    o.pon(
        false,
        casco(&aguja, [false, true], 24.0, |i, j| match j {
            TAPA => NEGRO,
            0 | 8 | 9 if i < 4 => CARBON,
            0 | 8 | 9 => GRIS,
            2..=6 => MEDIO,
            _ => GRIS,
        }),
    );
    // La cabina, casi a ras del morro.
    let cabina = [
        medio(-0.72, &[[0.004, 0.076], [0.014, 0.068]]),
        medio(-0.62, &[[0.012, 0.096], [0.03, 0.074]]),
        medio(-0.48, &[[0.012, 0.102], [0.034, 0.08]]),
        medio(-0.32, &[[0.005, 0.094], [0.02, 0.086]]),
    ];
    o.pon(false, casco(&cabina, [true, true], 0.0, |_, _| CRISTAL));
    // El costado: la rejilla gris con sus puntos, las marcas y la quilla de abajo.
    let lado = |z0: f32, z1: f32| {
        // El plano del costado, entre dos alturas de z.
        let en = |z: f32| -> [V3; 2] {
            let i = (1..aguja.len() - 2)
                .find(|i| z <= aguja[i + 1][0][2])
                .unwrap_or(4);
            let (a, b) = (&aguja[i], &aguja[i + 1]);
            let k = (z - a[0][2]) / (b[0][2] - a[0][2]);
            [1, 2].map(|j| suma(a[j], por(resta(b[j], a[j]), k)))
        };
        let ([a, d], [b, c]) = (en(z0), en(z1));
        [a, b, c, d]
    };
    let fuera = [1.0, 0.3, 0.0];
    let rejilla = lado(-0.34, -0.13);
    let mut marcas = vec![
        pintado(
            MEDIO,
            rejilla,
            &[[0.18, 0.28], [0.8, 0.28], [1.0, 0.95], [0.0, 0.95]],
            fuera,
        ),
        pintado(
            ROJO,
            lado(-0.76, -0.7),
            &tira([0.0, 0.45], [1.0, 0.62]),
            fuera,
        ),
        pintado(
            NEGRO,
            lado(-0.65, -0.57),
            &tira([0.0, 0.4], [0.7, 0.52]),
            fuera,
        ),
        pintado(
            NEGRO,
            lado(-0.65, -0.57),
            &tira([0.1, 0.6], [1.0, 0.7]),
            fuera,
        ),
    ];
    for fila in 0..3 {
        for i in 0..14 {
            let u = 0.12 + 0.055 * i as f32 + 0.02 * fila as f32;
            let v = 0.38 + 0.18 * fila as f32;
            marcas.push(pintado(
                NEGRO,
                rejilla,
                &tira([u, v], [u + 0.022, v + 0.09]),
                fuera,
            ));
        }
    }
    o.pares(true, marcas);
    let bulto = |z0: f32, z1: f32, y: f32, w: f32| caja(NEGRO, [-w, y, z0], [w, 0.012, z1]);
    o.pon(
        true,
        [
            bulto(-0.8, -0.72, -0.002, 0.012),
            bulto(-0.4, -0.355, -0.018, 0.016),
            bulto(-0.23, -0.1, -0.012, 0.03),
        ],
    );

    // El ala: baja y se va hacia atrás, y en la punta vuelve a subir.
    let arriba = [0.1, 1.0, 0.0];
    let ala = [
        perfil([0.05, 0.05, -0.2], [0.05, 0.05, 0.13], 0.022, arriba),
        perfil([0.13, 0.024, -0.03], [0.13, 0.02, 0.23], 0.02, arriba),
        perfil([0.25, -0.03, 0.13], [0.25, -0.037, 0.36], 0.018, arriba),
        perfil([0.4, -0.072, 0.31], [0.4, -0.08, 0.52], 0.015, arriba),
        perfil([0.56, -0.092, 0.47], [0.56, -0.098, 0.67], 0.013, arriba),
        perfil([0.68, -0.098, 0.59], [0.68, -0.103, 0.8], 0.012, arriba),
    ];
    o.pares(
        false,
        casco(&ala, [true, false], 28.0, |i, j| match (i, j) {
            (_, 0 | 6) if i > 1 => NEGRO,
            (_, 4 | 5) => CARBON,
            (4, 2 | 3) => CARBON,
            _ => GRIS,
        }),
    );
    let canto = [-0.75, 0.66, 0.0];
    let punta = [
        perfil([0.68, -0.098, 0.59], [0.68, -0.103, 0.8], 0.012, arriba),
        perfil([0.72, -0.076, 0.645], [0.72, -0.082, 0.845], 0.012, canto),
        perfil([0.86, 0.063, 0.91], [0.86, 0.063, 1.0], 0.008, canto),
    ];
    o.pares(
        false,
        casco(&punta, [false, true], 20.0, |_, j| {
            if [0, 6].contains(&j) { NEGRO } else { CARBON }
        }),
    );
    let cara = [
        [0.722, -0.075, 0.7],
        [0.722, -0.079, 0.835],
        [0.852, 0.052, 0.982],
        [0.852, 0.052, 0.935],
    ];
    o.pares(
        true,
        [pintado(
            NEGRO,
            cara.map(|p| suma(p, por(unitario(canto), 0.012))),
            &tira([0.2, 0.08], [0.9, 0.7]),
            canto,
        )],
    );

    // La cola negra, con sus lamas escalonadas.
    let cola = [
        medio(-0.02, &[[0.05, 0.03], [0.085, 0.02], [0.06, -0.02]]),
        medio(0.2, &[[0.07, 0.03], [0.15, -0.005], [0.12, -0.055]]),
        medio(0.45, &[[0.08, 0.016], [0.19, -0.01], [0.15, -0.068]]),
        medio(0.7, &[[0.08, 0.004], [0.18, -0.014], [0.14, -0.066]]),
        medio(0.76, &[[0.07, -0.002], [0.15, -0.016], [0.13, -0.058]]),
    ];
    o.pon(
        false,
        casco(&cola, [false, true], 0.0, |i, j| {
            if i == 1 && j == 5 { CARBON } else { NEGRO }
        }),
    );
    for (i, z) in [0.22, 0.32, 0.42, 0.52, 0.62].into_iter().enumerate() {
        let y = 0.034 - 0.006 * i as f32;
        let w = 0.075 + 0.012 * i as f32;
        o.pon(
            i % 2 == 1,
            casco(
                &[
                    medio(z, &[[w, y - 0.014], [w, y - 0.02]]),
                    medio(z + 0.09, &[[w + 0.02, y + 0.004], [w + 0.02, y - 0.03]]),
                ],
                [true, true],
                0.0,
                |_, _| CARBON,
            ),
        );
        // Lo mismo sobre el ala, más baja.
        o.pares(
            false,
            [plancha(
                NEGRO,
                &[
                    [0.12 + 0.02 * i as f32, 0.0 - 0.004 * i as f32, z],
                    [0.2 + 0.055 * i as f32, -0.04 - 0.008 * i as f32, z + 0.07],
                    [0.2 + 0.055 * i as f32, -0.04 - 0.008 * i as f32, z + 0.13],
                    [0.12 + 0.02 * i as f32, 0.0 - 0.004 * i as f32, z + 0.11],
                ],
                0.006,
            )],
        );
    }
    // Las aletas, grises con dos rayas rojas.
    let aleta = [
        [0.15, -0.005, 0.5],
        [0.15, -0.005, 0.66],
        [0.225, 0.094, 0.72],
        [0.225, 0.094, 0.65],
    ];
    o.pares(false, [plancha(GRIS, &aleta, 0.006)]);
    let n = unitario([0.8, -0.6, 0.0]);
    for s in [1.0, -1.0] {
        let cara = aleta.map(|p| suma(p, por(n, 0.0062 * s)));
        o.pares(
            true,
            [
                pintado(ROJO, cara, &tira([0.0, 0.06], [1.0, 0.27]), por(n, s)),
                pintado(ROJO, cara, &tira([0.0, 0.31], [1.0, 0.36]), por(n, s)),
                pintado(NEGRO, cara, &tira([0.88, 0.36], [1.0, 1.0]), por(n, s)),
            ],
        );
    }

    // Las tomas de aire de debajo, con el labio hacia delante y un cañón en cada una.
    let toma = |z: f32, w: f32, alto: f32, bajo: f32| -> Vec<V3> {
        [
            [-1.0, 0.4],
            [-0.5, 1.0],
            [0.6, 1.0],
            [1.0, 0.3],
            [0.7, 0.0],
            [-0.7, 0.0],
        ]
        .map(|[u, v]| [0.16 + w * u, bajo + (alto - bajo) * v, z])
        .to_vec()
    };
    o.pares(
        false,
        casco(
            &[
                toma(-0.2, 0.036, -0.056, -0.072),
                toma(-0.17, 0.045, -0.05, -0.077),
                toma(-0.05, 0.055, -0.018, -0.078),
                toma(0.1, 0.06, 0.0, -0.077),
                toma(0.3, 0.05, -0.02, -0.07),
            ],
            [true, true],
            0.0,
            |i, j| {
                if j == TAPA && i == 0 {
                    HUECO
                } else if j == 2 {
                    CARBON
                } else {
                    NEGRO
                }
            },
        ),
    );
    o.pares(
        false,
        [barra(
            CARBON,
            [0.17, -0.062, -0.16],
            [0.17, -0.062, -0.27],
            0.007,
        )],
    );
    o.pares(
        true,
        [
            barra(NEGRO, [0.17, -0.062, -0.26], [0.17, -0.062, -0.3], 0.0095),
            barra(HUECO, [0.17, -0.062, -0.3], [0.17, -0.062, -0.302], 0.005),
            barra(ROJO, [0.17, -0.062, -0.2], [0.17, -0.062, -0.215], 0.0085),
        ],
    );
    // Los dos motores.
    o.pares(
        false,
        [tubo(
            CARBON,
            [0.085, -0.03],
            14,
            &[[0.7, 0.04], [0.78, 0.046]],
        )],
    );
    o.pares(
        true,
        [
            tubo(NEGRO, [0.085, -0.03], 14, &[[0.78, 0.038], [0.782, 0.038]]),
            tubo(LUZ, [0.085, -0.03], 14, &[[0.782, 0.03], [0.784, 0.028]]),
        ],
    );
    o.acabar()
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        (por(color, 0.62), b),
        ([0.05, 0.05, 0.058], b),
        ([0.15, 0.15, 0.165], b),
        ([0.86, 0.07, 0.12], b),
        ([1.0, 0.55, 0.42], 1.5),
        ([0.015, 0.015, 0.02], b),
        ([0.07, 0.09, 0.13], b),
    ])
}
