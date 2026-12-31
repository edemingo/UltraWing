//! La Gunner: en Y, con un cuerpo estrecho de visor rojo, dos alas que suben hasta dos motores muy redondos, cada uno
//! con su cañón debajo, y una quilla honda que acaba en un cañón doble. Lleva las aristas negras, como a tinta.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::f32::consts::TAU;
use std::sync::OnceLock;

const BLANCO: usize = 0;
const GRIS: usize = 1;
const VERDE: usize = 2;
const NEGRO: usize = 3;
const ROJO: usize = 4;
const LUZ: usize = 5;
const PARDO: usize = 6;
const HUECO: usize = 7;

/// El centro de cada motor.
const MOTOR: [f32; 2] = [0.56, 0.3];

pub const GUNNER: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xE4E5EE,
    color_aristas: 0x0E1220,
    ancho_aristas: 3.5,
    brillo_aristas: 100.0,
    canones: &[
        [0.5, 0.1, -0.6],
        [-0.5, 0.1, -0.6],
        [0.036, -0.63, -0.68],
        [-0.036, -0.63, -0.68],
    ],
    motores: &[([0.56, 0.3, 0.44], 0.1), ([-0.56, 0.3, 0.44], 0.1)],
    ala: [0.77, 0.45, 0.5],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    cuerpo(&mut o);
    ala(&mut o);
    motor(&mut o);
    quilla(&mut o);
    o.acabar()
}

fn cuerpo(o: &mut Obra) {
    // Alto y estrecho: la cara de delante cae a plomo, y el lomo sube hacia atrás.
    let c = [
        medio(
            -0.37,
            &[
                [0.045, -0.005],
                [0.075, -0.05],
                [0.08, -0.17],
                [0.06, -0.21],
            ],
        ),
        medio(
            -0.33,
            &[
                [0.065, 0.02],
                [0.1, -0.035],
                [0.105, -0.18],
                [0.075, -0.225],
            ],
        ),
        medio(
            -0.1,
            &[[0.07, 0.075], [0.115, 0.01], [0.11, -0.16], [0.08, -0.21]],
        ),
        medio(
            0.24,
            &[[0.065, 0.075], [0.11, 0.02], [0.1, -0.14], [0.075, -0.18]],
        ),
        medio(
            0.36,
            &[[0.04, 0.03], [0.07, 0.0], [0.07, -0.1], [0.05, -0.13]],
        ),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 0.0, |i, j| match (i, j) {
            (2, 1 | 5) => GRIS,
            (_, 2..=4) => VERDE,
            (3, _) => GRIS,
            _ => BLANCO,
        }),
    );
    let (arriba, frente, fuera) = ([0.0, 1.0, 0.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]);
    // El visor rojo, con su marco, que dobla por encima.
    let cara_de_delante = [
        [-0.06, -0.005, -0.3705],
        [0.06, -0.005, -0.3705],
        [0.06, -0.205, -0.3705],
        [-0.06, -0.205, -0.3705],
    ];
    let techo = cara(&c, 0, 7);
    o.pon(
        true,
        [
            pintado(
                HUECO,
                cara_de_delante,
                &tira([0.28, 0.02], [0.72, 0.84]),
                frente,
            ),
            pintado(HUECO, techo, &tira([0.12, 0.1], [0.88, 0.92]), arriba),
            pintado(
                ROJO,
                techo.map(|p| suma(p, [0.0, 0.001, -0.001])),
                &[[0.3, 0.2], [0.7, 0.2], [0.8, 0.8], [0.2, 0.8]],
                arriba,
            ),
            pintado(
                ROJO,
                cara_de_delante.map(|p| suma(p, [0.0, 0.0, -0.001])),
                &tira([0.37, 0.08], [0.63, 0.77]),
                frente,
            ),
        ],
    );
    o.pares(
        true,
        [
            // Las dos puntas verdes de la cara, y lo que baja hacia atrás por el costado.
            pintado(
                VERDE,
                cara_de_delante,
                &[[0.72, 0.62], [1.0, 0.84], [1.0, 1.0], [0.72, 1.0]],
                frente,
            ),
            pintado(
                VERDE,
                cara(&c, 0, 1),
                &[[0.72, 0.0], [0.6, 1.0], [1.0, 1.0], [1.0, 0.0]],
                [1.0, 0.0, -1.0],
            ),
            pintado(
                VERDE,
                cara(&c, 1, 1),
                &[[0.6, 0.0], [0.35, 1.0], [1.0, 1.0], [1.0, 0.0]],
                fuera,
            ),
            pintado(
                VERDE,
                cara(&c, 2, 1),
                &[
                    [0.35, 0.0],
                    [0.05, 0.6],
                    [0.05, 1.0],
                    [1.0, 1.0],
                    [1.0, 0.0],
                ],
                fuera,
            ),
            pintado(
                NEGRO,
                cara(&c, 1, 1),
                &tira([0.18, 0.35], [0.4, 0.44]),
                fuera,
            ),
            pintado(
                NEGRO,
                cara(&c, 1, 1),
                &[[0.1, 0.12], [0.22, 0.12], [0.22, 0.24]],
                fuera,
            ),
        ],
    );
    // El radiador de encima, con sus raíles.
    let bloque = |t, x0: f32, x1: f32, alto: f32, [z0, z1]: [f32; 2]| {
        casco(
            &[
                medio(z0 - 0.02, &[[x1, 0.055], [x1, 0.05]]),
                medio(z0, &[[x1, alto], [x1, 0.05]]),
                medio(z1, &[[x1, alto], [x1, 0.05]]),
                medio(z1 + 0.03, &[[x1 - x0, alto - 0.02], [x1, 0.05]]),
            ],
            [true, true],
            0.0,
            move |_, _| t,
        )
    };
    o.pon(false, bloque(BLANCO, 0.01, 0.085, 0.105, [-0.08, 0.2]));
    o.pares(
        false,
        [
            caja(GRIS, [0.05, 0.1, -0.09], [0.066, 0.122, 0.22]),
            caja(BLANCO, [0.074, 0.09, -0.07], [0.09, 0.114, 0.2]),
        ],
    );
    o.pon(true, [caja(GRIS, [-0.05, 0.1, -0.07], [0.05, 0.108, 0.13])]);
    o.pon(true, [caja(BLANCO, [-0.04, 0.1, 0.15], [0.04, 0.118, 0.2])]);
    o.pon(
        true,
        [caja(GRIS, [-0.022, 0.045, -0.2], [0.022, 0.068, -0.12])],
    );
    // El tubo de debajo, donde se une la quilla.
    o.pares(
        true,
        [
            barra(VERDE, [0.1, -0.155, -0.12], [0.1, -0.15, 0.04], 0.017),
            barra(GRIS, [0.115, -0.06, -0.02], [0.115, -0.15, -0.02], 0.007),
            barra(GRIS, [0.113, -0.06, 0.02], [0.113, -0.15, 0.02], 0.007),
        ],
    );
}

fn ala(o: &mut Obra) {
    // Una viga ancha que sube del cuerpo al motor.
    let a = unitario([-0.5, 0.87, 0.0]);
    let en = |x: f32, y: f32, z0: f32, z1: f32, t: f32| {
        [
            [z0, 0.0],
            [z0 + 0.05, 1.0],
            [z1 - 0.03, 1.0],
            [z1, 0.0],
            [z1 - 0.03, -1.0],
            [z0 + 0.05, -1.0],
        ]
        .map(|[z, v]| suma([x, y, z], por(a, v * t)))
        .to_vec()
    };
    let c = [
        en(0.07, 0.0, -0.24, 0.24, 0.045),
        en(0.27, 0.115, -0.13, 0.27, 0.036),
        en(0.48, 0.24, -0.02, 0.29, 0.03),
    ];
    o.pares(
        false,
        casco(&c, [false, false], 12.0, |_, j| {
            if [3, 4].contains(&j) { GRIS } else { BLANCO }
        }),
    );
    let encima = [c[0][1], c[0][2], c[2][2], c[2][1]];
    let abajo = [c[0][5], c[0][4], c[2][4], c[2][5]];
    let junta = |u: f32, v: f32| pintado(NEGRO, encima, &tira([u, v], [u + 0.012, v + 0.34]), a);
    o.pares(
        true,
        [
            // La banda verde, que se abre hacia el motor.
            pintado(
                VERDE,
                encima,
                &[
                    [0.42, 0.1],
                    [0.72, 0.1],
                    [0.72, 1.0],
                    [0.12, 1.0],
                    [0.2, 0.72],
                ],
                a,
            ),
            pintado(
                VERDE,
                abajo,
                &[[0.42, 0.1], [0.72, 0.1], [0.72, 1.0], [0.12, 1.0]],
                por(a, -1.0),
            ),
            junta(0.86, 0.12),
            junta(0.86, 0.55),
            pintado(GRIS, encima, &tira([0.78, 0.2], [0.83, 0.75]), a),
            pintado(GRIS, encima, &tira([0.2, 0.18], [0.215, 0.6]), a),
        ],
    );
}

fn motor(o: &mut Obra) {
    let [x, y] = MOTOR;
    let en = |[z, r]: [f32; 2]| ovalo(24, [x, y, z], [r, r]);
    // El morro blanco, que se mete hacia la boca azul, la banda verde y lo de detrás.
    let secciones = [
        [-0.3, 0.1],
        [-0.31, 0.112],
        [-0.29, 0.128],
        [-0.24, 0.146],
        [-0.17, 0.157],
        [-0.1, 0.161],
        [0.12, 0.161],
        [0.17, 0.159],
        [0.172, 0.15],
        [0.29, 0.146],
        [0.292, 0.152],
        [0.37, 0.124],
        [0.372, 0.108],
        [0.44, 0.096],
    ];
    o.pares(
        false,
        casco(&secciones.map(en), [false, true], 50.0, |i, _| match i {
            5 => VERDE,
            7..=9 | 11.. => GRIS,
            _ => BLANCO,
        }),
    );
    // Por dentro de la boca.
    let n = 24;
    let borde = |r: f32, z: f32, i: usize| {
        let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
        [x + r * s, y + r * c, z]
    };
    let dentro = (0..n).flat_map(|i| {
        let (a, b, c, d) = (
            borde(0.1, -0.3, i),
            borde(0.1, -0.3, i + 1),
            borde(0.08, -0.12, i + 1),
            borde(0.08, -0.12, i),
        );
        let fondo = [x, y, -0.12];
        [[a, b, c], [a, c, d], [d, c, fondo]].map(|t| (t, [true; 3], None))
    });
    let mirando = |t: [V3; 3]| {
        // Hacia el eje y hacia delante.
        let n = vectorial(resta(t[1], t[0]), resta(t[2], t[0]));
        let hacia = resta([x, y, -0.6], t[0]);
        if escalar(n, hacia) < 0.0 {
            [t[0], t[2], t[1]]
        } else {
            t
        }
    };
    o.pares(
        false,
        [(HUECO, dentro.map(|(t, l, m)| (mirando(t), l, m)).collect())],
    );
    o.pares(
        true,
        [
            tubo(NEGRO, MOTOR, 20, &[[0.44, 0.086], [0.442, 0.086]]),
            tubo(LUZ, MOTOR, 20, &[[0.442, 0.074], [0.445, 0.07]]),
        ],
    );
    // Las chapas del costado: una por aquí y otra por allá.
    let chapa = |t: usize, g: f32, ancho: f32, [z0, z1]: [f32; 2], r: f32| {
        let en = |g: f32, z: f32| {
            let (s, c) = g.to_radians().sin_cos();
            [x + r * s, y + r * c, z]
        };
        let (s, c) = (g + ancho / 2.0).to_radians().sin_cos();
        pintado(
            t,
            [en(g, z0), en(g + ancho, z0), en(g + ancho, z1), en(g, z1)],
            &tira([0.0, 0.0], [1.0, 1.0]),
            [s, c, 0.0],
        )
    };
    for g in [30.0, 105.0, 290.0] {
        o.pares(
            true,
            [
                chapa(HUECO, g, 12.0, [-0.2, -0.17], 0.162),
                chapa(BLANCO, g + 3.0, 6.0, [-0.195, -0.175], 0.1625),
            ],
        );
        o.pares(
            true,
            [
                chapa(NEGRO, g + 8.0, 1.4, [-0.06, 0.09], 0.161),
                chapa(NEGRO, g + 28.0, 1.4, [-0.06, 0.09], 0.161),
            ],
        );
        o.pares(
            true,
            [
                chapa(BLANCO, g - 12.0, 20.0, [0.19, 0.27], 0.151),
                chapa(NEGRO, g - 8.0, 8.0, [0.2, 0.225], 0.1525),
            ],
        );
    }
    // Las dos aletas de detrás, gordas y con pico.
    for (s, g) in [(1.0, 0.0), (-1.0, 0.0f32)] {
        let u = |a: f32, r: f32, z: f32| {
            let (se, co) = ((s * a + g).to_radians()).sin_cos();
            [x + r * se, y + r * co, z]
        };
        let base = vec![
            u(35.0, 0.135, 0.2),
            u(62.0, 0.135, 0.26),
            u(62.0, 0.12, 0.44),
            u(35.0, 0.12, 0.42),
        ];
        let punta = vec![
            u(33.0, 0.25, 0.37),
            u(58.0, 0.25, 0.42),
            u(56.0, 0.25, 0.53),
            u(36.0, 0.23, 0.5),
        ];
        o.pares(
            false,
            casco(&[base, punta], [false, true], 0.0, |_, j| match j {
                TAPA => GRIS,
                _ => BLANCO,
            }),
        );
    }
    // El cañón que cuelga debajo.
    o.pares(
        false,
        [
            barra(BLANCO, [0.5, 0.1, -0.12], [0.5, 0.1, 0.14], 0.036),
            barra(GRIS, [0.5, 0.1, -0.16], [0.5, 0.1, -0.12], 0.028),
            barra(BLANCO, [0.5, 0.1, -0.49], [0.5, 0.1, -0.14], 0.0145),
            barra(BLANCO, [0.5, 0.1, -0.6], [0.5, 0.1, -0.49], 0.027),
        ],
    );
    o.pares(
        true,
        [
            barra(HUECO, [0.5, 0.1, -0.602], [0.5, 0.1, -0.6], 0.018),
            barra(GRIS, [0.5, 0.1, -0.5], [0.5, 0.1, -0.48], 0.03),
            barra(NEGRO, [0.52, 0.19, 0.0], [0.5, 0.1, -0.02], 0.02),
            barra(NEGRO, [0.52, 0.19, 0.08], [0.5, 0.1, 0.08], 0.02),
        ],
    );
}

fn quilla(o: &mut Obra) {
    // Baja del cuerpo y se estrecha; por delante es un marco blanco con una tira verde en medio.
    let corte = |y: f32, w: f32, z0: f32, z1: f32| -> Vec<V3> {
        vec![
            [-w * 0.8, y, z0],
            [w * 0.8, y, z0],
            [w, y, z0 + 0.035],
            [w, y, z1],
            [-w, y, z1],
            [-w, y, z0 + 0.035],
        ]
    };
    let c = [
        corte(-0.17, 0.09, -0.27, 0.2),
        corte(-0.27, 0.1, -0.27, 0.22),
        corte(-0.53, 0.072, -0.235, 0.18),
        corte(-0.605, 0.05, -0.215, 0.1),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 0.0, |i, j| match (i, j) {
            (0, 2 | 4) => VERDE,
            (_, 3) => VERDE,
            _ => BLANCO,
        }),
    );
    let frente = [0.0, 0.0, -1.0];
    let delante = [
        [-0.075, -0.225, -0.2705],
        [0.075, -0.225, -0.2705],
        [0.044, -0.6, -0.2265],
        [-0.044, -0.6, -0.2265],
    ];
    o.pon(
        true,
        [pintado(
            GRIS,
            delante,
            &[[0.06, 0.0], [0.94, 0.0], [0.92, 0.95], [0.08, 0.95]],
            frente,
        )],
    );
    // La tira verde, que sobresale, con su escalera negra.
    let tirilla = |x: f32, dz: f32| {
        let en = |y: f32, z: f32| {
            vec![
                [-x, y, z + dz],
                [x, y, z + dz],
                [x, y, z + 0.03],
                [-x, y, z + 0.03],
            ]
        };
        [en(-0.2, -0.272), en(-0.615, -0.225)]
    };
    o.pon(
        false,
        casco(&tirilla(0.021, -0.02), [true, true], 0.0, |_, _| VERDE),
    );
    o.pon(
        true,
        casco(&tirilla(0.0085, -0.0225), [true, true], 0.0, |_, _| NEGRO),
    );
    for i in 0..21 {
        let k = i as f32 / 21.0;
        let (y, z) = (-0.225 - 0.38 * k, -0.272 + 0.042 * k);
        o.pon(
            true,
            [caja(
                GRIS,
                [-0.0075, y, z - 0.026],
                [0.0075, y + 0.008, z - 0.02],
            )],
        );
    }
    o.pares(
        true,
        [
            caja(BLANCO, [0.032, -0.315, -0.3], [0.066, -0.265, -0.25]),
            caja(BLANCO, [0.034, -0.54, -0.27], [0.046, -0.42, -0.235]),
            caja(GRIS, [0.03, -0.47, -0.28], [0.05, -0.455, -0.235]),
        ],
    );
    o.pon(
        false,
        [caja(BLANCO, [-0.02, -0.235, -0.35], [0.02, -0.2, -0.26])],
    );
    o.pares(
        true,
        [caja(BLANCO, [0.036, -0.23, -0.31], [0.07, -0.2, -0.25])],
    );
    // El panel pardo del costado, entre lo blanco de delante y el verde de encima.
    let costado = [
        [0.1005, -0.275, -0.12],
        [0.1005, -0.275, 0.2],
        [0.0725, -0.53, 0.165],
        [0.0725, -0.53, -0.105],
    ];
    let fuera = [1.0, -0.15, 0.0];
    o.pares(
        true,
        [
            pintado(PARDO, costado, &tira([0.02, 0.02], [0.98, 0.98]), fuera),
            pintado(
                NEGRO,
                costado.map(|p| suma(p, [0.001, 0.0, 0.0])),
                &tira([0.15, 0.15], [0.85, 0.165]),
                fuera,
            ),
            pintado(
                NEGRO,
                costado.map(|p| suma(p, [0.001, 0.0, 0.0])),
                &tira([0.15, 0.15], [0.16, 0.6]),
                fuera,
            ),
            pintado(
                NEGRO,
                costado.map(|p| suma(p, [0.001, 0.0, 0.0])),
                &tira([0.84, 0.15], [0.85, 0.75]),
                fuera,
            ),
            pintado(
                NEGRO,
                costado.map(|p| suma(p, [0.001, 0.0, 0.0])),
                &[[0.15, 0.6], [0.85, 0.75], [0.85, 0.765], [0.15, 0.615]],
                fuera,
            ),
        ],
    );
    // El cañón de debajo, que es doble.
    let (y, x) = (-0.63, 0.036);
    o.pon(
        false,
        [caja(
            BLANCO,
            [-0.058, y - 0.028, -0.2],
            [0.058, y + 0.036, 0.04],
        )],
    );
    o.pares(
        false,
        [
            barra(GRIS, [x, y, -0.26], [x, y, -0.18], 0.03),
            barra(BLANCO, [x, y, -0.55], [x, y, -0.25], 0.0145),
            barra(BLANCO, [x, y, -0.68], [x, y, -0.55], 0.0255),
        ],
    );
    o.pares(
        true,
        [
            barra(HUECO, [x, y, -0.682], [x, y, -0.68], 0.017),
            barra(GRIS, [x, y, -0.565], [x, y, -0.55], 0.0285),
        ],
    );
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        ([color[0] * 0.72, color[1] * 0.73, color[2] * 0.8], b),
        ([0.13, 0.58, 0.33], b),
        ([0.07, 0.08, 0.12], b),
        ([0.95, 0.17, 0.27], b),
        ([0.55, 0.8, 1.0], 1.5),
        ([0.5, 0.42, 0.22], b),
        ([0.06, 0.05, 0.27], b),
    ])
}
