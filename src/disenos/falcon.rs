//! La Falcon: un ala en delta muy ancha, gris por los bordes y azul marino por dentro, con una franja roja en cada punta.
//! Una burbuja azul en el morro, un blindaje a cada lado, dos motores redondos detrás y un cañón largo debajo de cada ala.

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

const ARRIBA: V3 = [0.0, 1.0, 0.0];
/// El centro de cada motor y de cada cañón.
const MOTOR: [f32; 2] = [0.14, 0.03];
const CANON: [f32; 2] = [0.445, -0.058];

pub const FALCON: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xC9C7CA,
    color_aristas: 0xF4F4F6,
    ancho_aristas: 1.6,
    brillo_aristas: 55.0,
    canones: &[[0.445, -0.058, -0.5], [-0.445, -0.058, -0.5]],
    motores: &[([0.14, 0.03, 0.67], 0.09), ([-0.14, 0.03, 0.67], 0.09)],
    ala: [1.12, 0.0, 0.06],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    ala(&mut o);
    fuselaje(&mut o);
    blindaje(&mut o);
    motor(&mut o);
    canon(&mut o);
    o.acabar()
}

/// Los cortes del ala, del fuselaje a la punta: dónde está, sus filos de delante y de detrás, lo alto del de delante, del
/// lomo y de la panza, y lo ancho de sus bandas grises.
const CORTES: [[f32; 8]; 10] = [
    [0.02, -0.64, 0.56, -0.06, 0.05, -0.11, 0.2, 0.05],
    [0.15, -0.474, 0.56, -0.045, 0.04, -0.1, 0.17, 0.05],
    [0.281, -0.331, 0.52, -0.032, 0.04, -0.085, 0.15, 0.06],
    [0.4, -0.212, 0.461, -0.02, 0.038, -0.062, 0.12, 0.065],
    [0.45, -0.197, 0.436, -0.018, 0.034, -0.054, 0.085, 0.065],
    [0.9, -0.052, 0.21, -0.004, 0.013, -0.02, 0.062, 0.05],
    [0.959, -0.033, 0.18, -0.002, 0.011, -0.018, 0.06, 0.045],
    [1.026, -0.012, 0.15, 0.0, 0.009, -0.014, 0.05, 0.04],
    [1.09, 0.012, 0.11, 0.0, 0.007, -0.01, 0.03, 0.025],
    [1.128, 0.034, 0.07, 0.0, 0.003, -0.004, 0.012, 0.01],
];

fn ala(o: &mut Obra) {
    let c = CORTES.map(|[x, de, a, filo, lomo, panza, b1, b2]| {
        let largo = a - de;
        let cresta = de + (0.34 * largo).max(b1 + 0.02);
        vec![
            [x, filo, de],
            [x, filo + 0.6 * (lomo - filo), de + b1],
            [x, lomo, cresta],
            [x, 0.45 * lomo, a - b2],
            [x, 0.005, a],
            [x, -0.005, a],
            [x, panza, de + 0.5 * largo],
            [x, filo + 0.55 * (panza - filo), de + 0.004],
        ]
    });
    o.pares(
        false,
        casco(&c, [false, true], 9.0, |i, j| match (i, j) {
            (6, 0..=3) => ROJO,
            (5 | 7 | 8, 0..=3) => GRIS,
            (_, 1 | 2) => MARINO,
            (_, 0 | 3) => GRIS,
            _ => MEDIO,
        }),
    );
    // Un dibujo sobre una cara de arriba, por dónde está visto desde encima: x y z de sus cuatro esquinas.
    let marca = |t: usize, i: usize, j: usize, alto: f32, p: [[f32; 2]; 4]| {
        let [a, b, _, d] = cara(&c, i, j);
        let mut n = vectorial(resta(b, a), resta(d, a));
        if n[1] < 0.0 {
            n = por(n, -1.0);
        }
        let en = |[x, z]: [f32; 2]| {
            let y = a[1] - (n[0] * (x - a[0]) + n[2] * (z - a[2])) / n[1];
            [x, y + 0.001 + alto, z]
        };
        pintado(t, p.map(en), &tira([0.0, 0.0], [1.0, 1.0]), ARRIBA)
    };
    // Una raya de un punto a otro.
    let raya = |t: usize, i: usize, j: usize, a: [f32; 2], b: [f32; 2], r: f32| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let k = r / dx.hypot(dz);
        let (nx, nz) = (-dz * k, dx * k);
        let p = [
            [a[0] - nx, a[1] - nz],
            [b[0] - nx, b[1] - nz],
            [b[0] + nx, b[1] + nz],
            [a[0] + nx, a[1] + nz],
        ];
        marca(t, i, j, 0.001, p)
    };
    let mut t = vec![];
    // El emblema: un triángulo con una punta de flecha dentro.
    let [a, b, d] = [[0.505, 0.075], [0.685, 0.075], [0.595, 0.195]];
    t.extend([
        raya(GRIS, 4, 2, a, b, 0.007),
        raya(GRIS, 4, 2, b, d, 0.007),
        raya(GRIS, 4, 2, d, a, 0.007),
        marca(
            GRIS,
            4,
            2,
            0.001,
            [
                [0.595, 0.165],
                [0.555, 0.098],
                [0.595, 0.115],
                [0.635, 0.098],
            ],
        ),
    ]);
    // El borde del panel oscuro, y sus juntas.
    let junta = |i, j, a, b| raya(NEGRO, i, j, a, b, 0.0025);
    t.extend([
        junta(4, 2, [0.47, 0.03], [0.47, 0.35]),
        junta(4, 2, [0.47, 0.315], [0.88, 0.115]),
        junta(4, 2, [0.75, 0.05], [0.75, 0.2]),
        junta(4, 1, [0.47, -0.095], [0.47, 0.01]),
        junta(4, 1, [0.66, -0.045], [0.66, 0.02]),
        junta(2, 2, [0.33, 0.0], [0.36, 0.4]),
        junta(3, 2, [0.425, 0.03], [0.425, 0.38]),
        junta(1, 2, [0.2, 0.32], [0.275, 0.3]),
        marca(
            NEGRO,
            2,
            2,
            0.0,
            [[0.345, 0.29], [0.39, 0.27], [0.392, 0.35], [0.355, 0.37]],
        ),
        // Las de las bandas grises.
        junta(4, 0, [0.56, -0.155], [0.575, -0.09]),
        junta(4, 0, [0.72, -0.105], [0.735, -0.035]),
        junta(4, 3, [0.55, 0.38], [0.53, 0.33]),
        junta(4, 3, [0.7, 0.3], [0.68, 0.25]),
        junta(1, 0, [0.175, -0.385], [0.26, -0.285]),
        junta(1, 0, [0.26, -0.285], [0.255, -0.24]),
        junta(2, 0, [0.31, -0.25], [0.375, -0.175]),
        junta(6, 1, [0.96, 0.03], [1.025, 0.035]),
        junta(6, 2, [0.96, 0.09], [1.025, 0.085]),
        junta(7, 1, [1.06, 0.03], [1.06, 0.05]),
    ]);
    // Las luces ámbar del codo.
    for k in 0..3 {
        let x = 0.35 + 0.021 * k as f32;
        let z = -0.262 + 0.05 + (x - 0.35) * 0.75;
        t.push(marca(
            AMBAR,
            2,
            0,
            0.001,
            [
                [x, z - 0.004],
                [x + 0.014, z + 0.006],
                [x + 0.01, z + 0.026],
                [x - 0.004, z + 0.016],
            ],
        ));
    }
    // El canto de delante: sus luces azules, dentro de sus huecos.
    let canto = [0.4, -0.3, -1.0];
    let filo = |t: usize, i: usize, k: f32, p: [[f32; 2]; 2]| {
        let q = cara(&c, i, 7).map(|v| suma(v, por(unitario(canto), k)));
        pintado(t, q, &tira(p[0], p[1]), canto)
    };
    t.extend([
        filo(NEGRO, 4, 0.0, [[0.12, 0.3], [0.9, 0.8]]),
        filo(LUZ, 4, 0.0015, [[0.28, 0.34], [0.78, 0.74]]),
        filo(NEGRO, 1, 0.0, [[0.1, 0.02], [0.92, 0.98]]),
        filo(LUZ, 1, 0.0015, [[0.28, 0.1], [0.78, 0.9]]),
        filo(NEGRO, 2, 0.0, [[0.15, 0.1], [0.85, 0.95]]),
        filo(MARINO, 2, 0.0015, [[0.3, 0.2], [0.7, 0.5]]),
        filo(AMBAR, 2, 0.0015, [[0.3, 0.62], [0.75, 0.88]]),
    ]);
    // La panza: una plancha oscura y sus juntas.
    let abajo = |t: usize, i: usize, j: usize, k: f32, p: [[f32; 2]; 2]| {
        let q = cara(&c, i, j).map(|v| suma(v, [0.0, -k, 0.0]));
        pintado(t, q, &tira(p[0], p[1]), [0.0, -1.0, 0.0])
    };
    t.extend([
        abajo(MARINO, 4, 5, 0.0, [[0.25, 0.05], [0.95, 0.9]]),
        abajo(MARINO, 4, 6, 0.0, [[0.05, 0.05], [0.7, 0.9]]),
        abajo(NEGRO, 1, 6, 0.0, [[0.1, 0.1], [0.7, 0.9]]),
        abajo(NEGRO, 2, 5, 0.0, [[0.3, 0.1], [0.8, 0.8]]),
        abajo(ROJO, 6, 5, 0.0, [[0.0, 0.0], [1.0, 1.0]]),
        abajo(ROJO, 6, 6, 0.0, [[0.0, 0.0], [1.0, 1.0]]),
    ]);
    o.pares(true, t);
}

fn fuselaje(o: &mut Obra) {
    let corte = |z: f32, w: f32, alto: f32, bajo: f32| {
        let h = alto - bajo;
        medio(
            z,
            &[
                [w * 0.45, alto],
                [w * 0.84, alto - 0.18 * h],
                [w, alto - 0.55 * h],
                [w * 0.8, bajo + 0.15 * h],
                [w * 0.35, bajo],
            ],
        )
    };
    let c = [
        corte(-0.669, 0.006, -0.062, -0.072),
        corte(-0.61, 0.045, -0.032, -0.098),
        corte(-0.5, 0.088, 0.012, -0.115),
        corte(-0.36, 0.115, 0.06, -0.122),
        corte(-0.2, 0.115, 0.1, -0.122),
        corte(-0.07, 0.092, 0.122, -0.118),
        corte(0.1, 0.066, 0.126, -0.112),
        corte(0.3, 0.052, 0.118, -0.1),
        corte(0.5, 0.045, 0.092, -0.08),
        corte(0.575, 0.034, 0.066, -0.05),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 20.0, |i, j| match (i, j) {
            (_, TAPA) => NEGRO,
            (_, 3..=5) => MEDIO,
            (0 | 1, _) => GRIS,
            (2.., 1 | 2 | 6 | 7) => MARINO,
            (6.., _) => MARINO,
            _ => GRIS,
        }),
    );
    let pinta = |t: usize, i: usize, j: usize, k: f32, p: &[[f32; 2]]| {
        let q = cara(&c, i, j);
        let fuera = resta(q[0], [0.0, 0.0, q[0][2]]);
        let n = por(unitario(fuera), k);
        pintado(t, q.map(|v| suma(v, n)), p, fuera)
    };
    o.pares(
        true,
        [
            // El panel oscuro de cada lado, detrás de la burbuja, y las juntas del lomo.
            pinta(NEGRO, 4, 0, 0.0, &tira([0.25, 0.0], [1.0, 0.75])),
            pinta(MARINO, 4, 0, 0.001, &tira([0.35, 0.1], [0.95, 0.65])),
            pinta(MARINO, 5, 0, 0.0, &tira([0.0, 0.3], [1.0, 0.33])),
            pinta(GRIS, 6, 0, 0.0, &tira([0.0, 0.0], [0.5, 0.4])),
            pinta(NEGRO, 7, 0, 0.0, &tira([0.1, 0.1], [0.8, 0.35])),
            pinta(NEGRO, 7, 0, 0.0, &tira([0.1, 0.55], [0.8, 0.8])),
            pinta(NEGRO, 1, 1, 0.0, &tira([0.0, 0.93], [1.0, 1.0])),
            pinta(NEGRO, 1, 0, 0.0, &tira([0.0, 0.0], [1.0, 0.05])),
        ],
    );
    o.pon(
        true,
        [
            pinta(GRIS, 6, 9, 0.0, &tira([0.0, 0.0], [1.0, 0.5])),
            pinta(NEGRO, 5, 9, 0.0, &tira([0.0, 0.62], [1.0, 0.65])),
            pinta(NEGRO, 6, 9, 0.001, &tira([0.0, 0.46], [1.0, 0.5])),
            pinta(MEDIO, 6, 9, 0.001, &tira([0.3, 0.12], [0.7, 0.36])),
            pinta(AMBAR, 6, 9, 0.001, &tira([0.4, 0.7], [0.6, 0.76])),
            pinta(GRIS, 7, 9, 0.0, &tira([0.2, 0.2], [0.8, 0.7])),
        ],
    );
    // La burbuja, dentro de su marco gris.
    const N: usize = 24;
    let en = |(z, a, y, b): (f32, f32, f32, f32)| ovalo(N, [0.0, y, z], [a, b]);
    let burbuja = [
        (-0.552, 0.004, 0.0, 0.004),
        (-0.525, 0.032, 0.012, 0.02),
        (-0.46, 0.066, 0.034, 0.044),
        (-0.37, 0.088, 0.062, 0.062),
        (-0.28, 0.09, 0.085, 0.064),
        (-0.2, 0.072, 0.102, 0.05),
        (-0.15, 0.044, 0.112, 0.03),
        (-0.124, 0.004, 0.118, 0.004),
    ];
    // Por debajo, su hueco negro; y en el borde, un aro que tapa la junta.
    let hueco = burbuja.map(|(z, a, y, b)| {
        let z = -0.338 + (z + 0.338) * 1.08;
        (z, a * 1.12 + 0.003, y - 0.026, b * 0.95 + 0.002)
    });
    o.pon(
        false,
        casco(&hueco.map(en), [false, false], 60.0, |_, _| NEGRO),
    );
    let orilla = burbuja.map(|(z, a, y, b)| {
        let z = -0.338 + (z + 0.338) * 1.03;
        [a + 0.002, y - 0.22 * b, z]
    });
    o.pares(
        false,
        (orilla.windows(2)).map(|p| barra(GRIS, p[0], p[1], 0.011)),
    );
    let burbuja = burbuja.map(en);
    o.pon(false, casco(&burbuja, [false, false], 60.0, |_, _| CRISTAL));
    let dentro = |t: usize, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&burbuja, i, j);
        pintado(t, q, p, resta(q[0], [0.0, 0.05, q[0][2]]))
    };
    // El reflejo del cristal, y las luces de los mandos.
    o.pares(
        true,
        [
            dentro(LUZ, 2, 2, &tira([0.4, 0.2], [0.52, 1.0])),
            dentro(LUZ, 3, 2, &tira([0.4, 0.0], [0.52, 1.0])),
            dentro(LUZ, 4, 2, &tira([0.42, 0.0], [0.5, 0.6])),
            dentro(LUZ, 2, 4, &tira([0.2, 0.5], [0.7, 0.57])),
            dentro(LUZ, 2, 4, &tira([0.2, 0.8], [0.7, 0.87])),
            dentro(LUZ, 3, 3, &tira([0.1, 0.72], [0.9, 0.76])),
        ],
    );
}

/// El blindaje que hay a cada lado, entre la burbuja y el motor: unas placas que sobresalen por encima de sus tomas de aire.
fn blindaje(o: &mut Obra) {
    const CIMA: V3 = [0.178, 0.158, 0.03];
    let borde = [
        [0.112, 0.105, -0.145],
        [0.165, 0.102, -0.115],
        [0.292, 0.092, -0.02],
        [0.308, 0.07, 0.085],
        [0.24, 0.072, 0.2],
        [0.165, 0.09, 0.25],
        [0.105, 0.125, 0.16],
        [0.1, 0.135, 0.0],
    ];
    // De la cima al borde, y lo que baja.
    let anillo = |k: f32, baja: f32| -> Vec<V3> {
        let en = |p: &V3| {
            let q = suma(CIMA, por(resta(*p, CIMA), k));
            [q[0], if k < 0.5 { CIMA[1] } else { p[1] } - baja, q[2]]
        };
        borde.iter().map(en).collect()
    };
    let suelo = |k: f32| -> Vec<V3> { anillo(k, 0.0).iter().map(|p| [p[0], 0.0, p[2]]).collect() };
    let c = [
        suelo(0.84),
        anillo(0.8, 0.026),
        anillo(1.0, 0.024),
        anillo(1.0, 0.0),
        anillo(0.34, 0.004),
    ];
    o.pares(
        false,
        casco(&c, [false, true], 0.0, |i, j| match (i, j) {
            (0 | 1, _) => NEGRO,
            (3, 4 | 5) => MARINO,
            _ => GRIS,
        }),
    );
    let placa = |t: usize, j: usize, p: &[[f32; 2]]| pintado(t, cara(&c, 3, j), p, ARRIBA);
    // El costado rojo, delante y hacia dentro, que baja por delante de la toma.
    let rojo = [
        [0.108, 0.104, -0.152],
        [0.17, 0.1, -0.12],
        [0.182, 0.03, -0.142],
        [0.128, 0.03, -0.17],
    ];
    o.pares(false, [plancha(GRIS, &rojo, 0.008)]);
    let delante = [0.45, 0.3, -1.0];
    let q = rojo.map(|p| suma(p, por(unitario(delante), 0.0095)));
    o.pares(
        true,
        [
            pintado(ROJO, q, &tira([0.1, 0.06], [0.9, 0.95]), delante),
            pintado(
                NEGRO,
                q.map(|p| suma(p, por(unitario(delante), 0.001))),
                &tira([0.3, 0.3], [0.7, 0.35]),
                delante,
            ),
            placa(MEDIO, 2, &tira([0.48, 0.0], [0.52, 1.0])),
            placa(MEDIO, 7, &tira([0.3, 0.2], [0.34, 1.0])),
            placa(NEGRO, 3, &tira([0.3, 0.3], [0.7, 0.6])),
            // Las rejillas de la toma, y los tubos que van al motor.
            barra(MEDIO, [0.18, 0.055, -0.075], [0.27, 0.055, -0.01], 0.006),
            barra(MARINO, [0.105, 0.075, 0.1], [0.1, 0.085, 0.4], 0.016),
            barra(MARINO, [0.285, 0.035, 0.1], [0.255, 0.03, 0.34], 0.014),
        ],
    );
}

fn motor(o: &mut Obra) {
    const N: usize = 20;
    let [x, y] = MOTOR;
    // El carenado, con la boca hacia delante y el labio de arriba por encima de ella.
    let corte = |z: f32, [a, b]: [f32; 2], alto: f32, vuela: f32| -> Vec<V3> {
        let puntos = cajon([x, alto, z], [a, b], 0.045).into_iter();
        puntos
            .map(|[x, y, z]| [x, y, z - vuela * (y - alto) / b])
            .collect()
    };
    let c = [
        corte(0.33, [0.09, 0.062], 0.085, 0.045),
        corte(0.38, [0.106, 0.085], 0.062, 0.02),
        corte(0.5, [0.112, 0.106], y + 0.006, 0.0),
        corte(0.535, [0.108, 0.103], y + 0.003, 0.0),
    ];
    o.pares(
        false,
        casco(&c, [true, true], 0.0, |_, j| match j {
            TAPA => NEGRO,
            3..=5 => MEDIO,
            _ => GRIS,
        }),
    );
    let en = |[z, r]: [f32; 2]| ovalo(N, [x, y, z], [r, r]);
    let cola = [
        [0.4, 0.1],
        [0.54, 0.104],
        [0.55, 0.108],
        [0.625, 0.108],
        [0.63, 0.103],
        [0.636, 0.109],
        [0.66, 0.107],
        [0.669, 0.099],
    ]
    .map(en);
    o.pares(
        false,
        casco(&cola, [true, true], 40.0, |i, _| match i {
            0..=2 => MARINO,
            3 | 4 => NEGRO,
            5 => MEDIO,
            _ => GRIS,
        }),
    );
    // La cuña de fuera, que lo une con el ala.
    let cuna = [
        cajon([0.268, 0.035, 0.27], [0.008, 0.012], 0.003),
        cajon([0.268, 0.035, 0.37], [0.045, 0.04], 0.014),
        cajon([0.262, 0.025, 0.51], [0.036, 0.03], 0.012),
    ];
    o.pares(
        false,
        casco(
            &cuna,
            [true, true],
            0.0,
            |_, j| {
                if j == 0 { GRIS } else { MARINO }
            },
        ),
    );
    let pinta = |t: usize, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&c, i, j);
        pintado(t, q, p, resta(q[0], [x, y, q[0][2]]))
    };
    let mut t = vec![
        // La tapa del lomo y sus juntas.
        pinta(NEGRO, 1, 0, &tira([0.22, 0.3], [0.78, 0.34])),
        pinta(NEGRO, 1, 0, &tira([0.22, 0.76], [0.78, 0.8])),
        pinta(NEGRO, 1, 0, &tira([0.22, 0.34], [0.27, 0.76])),
        pinta(NEGRO, 1, 0, &tira([0.73, 0.34], [0.78, 0.76])),
        pinta(NEGRO, 1, 1, &tira([0.0, 0.5], [1.0, 0.53])),
        pinta(NEGRO, 1, 7, &tira([0.0, 0.5], [1.0, 0.53])),
        barra(
            MARINO,
            [x - 0.06, 0.07, 0.34],
            [x + 0.06, 0.07, 0.34],
            0.006,
        ),
        barra(MARINO, [x - 0.06, 0.1, 0.32], [x + 0.06, 0.1, 0.32], 0.006),
        tubo(NEGRO, MOTOR, N, &[[0.669, 0.09], [0.672, 0.09]]),
        tubo(LUZ, MOTOR, N, &[[0.672, 0.082], [0.676, 0.074]]),
    ];
    for j in 0..N {
        // Las costillas de la cola.
        let q = cara(&cola, 2, j);
        let fuera = resta(q[0], [x, y, q[0][2]]);
        if j % 2 == 0 {
            t.push(pintado(NEGRO, q, &tira([0.1, 0.15], [0.9, 0.85]), fuera));
        }
        let q = cara(&cola, 5, j);
        t.push(pintado(GRIS, q, &tira([0.0, 0.6], [1.0, 0.8]), fuera));
    }
    o.pares(true, t);
}

fn canon(o: &mut Obra) {
    let [x, y] = CANON;
    let r = |t, z0: f32, z1: f32, r0: f32, r1: f32| {
        redondo(
            t,
            [[x, y, z0], [x, y, z1]],
            14,
            &[[0.0, r0], [1.0, r1]],
            1.0,
            [true, true],
        )
    };
    o.pares(
        false,
        [
            r(MARINO, 0.06, -0.19, 0.02, 0.037),
            r(GRIS, -0.19, -0.235, 0.039, 0.037),
            r(NEGRO, -0.235, -0.25, 0.032, 0.032),
            r(GRIS, -0.25, -0.31, 0.031, 0.028),
            r(NEGRO, -0.31, -0.44, 0.02, 0.018),
            r(GRIS, -0.44, -0.5, 0.024, 0.022),
            caja(MARINO, [x - 0.022, y, -0.16], [x + 0.022, -0.01, 0.06]),
        ],
    );
    o.pares(
        true,
        [
            r(NEGRO, -0.5, -0.502, 0.015, 0.015),
            r(MEDIO, -0.37, -0.385, 0.0215, 0.0215),
            r(NEGRO, -0.275, -0.281, 0.0305, 0.0305),
            r(NEGRO, -0.455, -0.46, 0.0246, 0.0246),
            caja(
                LUZ,
                [x - 0.005, y + 0.015, -0.43],
                [x + 0.005, y + 0.0215, -0.32],
            ),
            caja(
                LUZ,
                [x + 0.015, y - 0.005, -0.43],
                [x + 0.0215, y + 0.005, -0.32],
            ),
        ],
    );
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        ([0.2, 0.22, 0.28], b),
        ([0.05, 0.055, 0.07], b),
        ([0.8, 0.12, 0.1], b),
        ([0.03, 0.13, 0.3], b),
        ([0.2, 0.6, 1.0], 1.5),
        ([1.0, 0.62, 0.16], 1.4),
        (por(color, 0.6), b),
    ])
}
