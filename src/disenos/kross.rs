//! La Kross: un fuselaje fino con el morro de cristal y, atrás, cuatro alas larguísimas en cruz. En la punta de cada
//! una hay un cañón partido en dos, unido por un rayo azul.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::sync::OnceLock;

const GRIS: usize = 0;
const MEDIO: usize = 1;
const OSCURO: usize = 2;
const NEGRO: usize = 3;
const CRISTAL: usize = 4;
const LUZ: usize = 5;
const AMBAR: usize = 6;
const BLANCO: usize = 7;

/// Lo que miden las alas de los lados, y las de arriba y abajo.
const LARGO: [f32; 2] = [1.22, 0.92];

pub const KROSS: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xB4B5BC,
    color_aristas: 0xEDEFF5,
    ancho_aristas: 1.5,
    brillo_aristas: 55.0,
    canones: &[
        [1.22, 0.0, -0.1],
        [-1.22, 0.0, -0.1],
        [0.0, 0.92, -0.1],
        [0.0, -0.92, -0.1],
    ],
    motores: &[
        ([0.036, 0.0, 0.64], 0.03),
        ([-0.036, 0.0, 0.64], 0.03),
        ([0.0, 0.036, 0.64], 0.03),
        ([0.0, -0.036, 0.64], 0.03),
    ],
    ala: [1.24, 0.0, 0.52],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    fuselaje(&mut o);
    // Dos a los lados, y las de arriba y abajo.
    let (gordo, fino) = ala(LARGO[0], [1.0, 0.0]);
    o.pares(false, gordo);
    o.pares(true, fino);
    for s in [1.0, -1.0] {
        let (gordo, fino) = ala(LARGO[1], [0.0, s]);
        o.pon(false, gordo);
        o.pon(true, fino);
    }
    o.acabar()
}

fn fuselaje(o: &mut Obra) {
    let corte = |z: f32, w: f32, alto: f32, bajo: f32| {
        let h = alto - bajo;
        medio(
            z,
            &[
                [w * 0.5, alto],
                [w * 0.88, alto - 0.18 * h],
                [w, alto - 0.5 * h],
                [w * 0.86, bajo + 0.2 * h],
                [w * 0.45, bajo],
            ],
        )
    };
    let c = [
        corte(-0.83, 0.018, -0.045, -0.068),
        corte(-0.79, 0.052, -0.025, -0.085),
        corte(-0.66, 0.086, -0.005, -0.096),
        corte(-0.46, 0.103, 0.06, -0.098),
        corte(-0.4, 0.106, 0.088, -0.098),
        corte(-0.05, 0.108, 0.09, -0.098),
        corte(0.2, 0.112, 0.096, -0.1),
        corte(0.5, 0.108, 0.096, -0.096),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 22.0, |i, j| match (i, j) {
            (4 | 5, 2 | 6) => OSCURO,
            (_, 4) => MEDIO,
            (6, TAPA) => NEGRO,
            _ => GRIS,
        }),
    );
    let fuera = |q: &[V3; 4]| resta(q[0], [0.0, 0.0, q[0][2]]);
    let pinta = |t: usize, k: f32, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&c, i, j);
        let n = por(unitario(fuera(&q)), 0.001 * k);
        pintado(t, q.map(|v| suma(v, n)), p, fuera(&q))
    };
    let mut t = vec![
        // La chapa oscura del costado, con su marca y sus cifras.
        pinta(OSCURO, 0.0, 4, 1, &tira([0.3, 0.12], [1.0, 1.0])),
        pinta(
            OSCURO,
            0.0,
            5,
            1,
            &[[0.3, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.3]],
        ),
        pinta(
            BLANCO,
            1.0,
            4,
            1,
            &[[0.45, 0.33], [0.95, 0.26], [0.85, 0.33]],
        ),
        pinta(
            BLANCO,
            1.0,
            4,
            1,
            &[[0.45, 0.33], [0.85, 0.33], [0.95, 0.4]],
        ),
        // La rejilla de luz azul de delante de las alas.
        pinta(GRIS, 1.0, 5, 1, &tira([0.35, 0.2], [1.0, 0.82])),
        pinta(NEGRO, 2.0, 5, 1, &tira([0.42, 0.24], [1.0, 0.78])),
        pinta(GRIS, 1.0, 5, 2, &tira([0.0, 0.2], [0.4, 0.82])),
        pinta(NEGRO, 2.0, 5, 2, &tira([0.0, 0.24], [0.34, 0.78])),
        // Las tapas negras del lomo.
        pinta(NEGRO, 0.0, 5, 0, &tira([0.25, 0.05], [0.8, 0.85])),
        pinta(MEDIO, 0.0, 4, 0, &tira([0.0, 0.5], [1.0, 0.512])),
        pinta(
            NEGRO,
            0.0,
            4,
            0,
            &[[0.2, 0.1], [0.7, 0.2], [0.7, 0.34], [0.2, 0.34]],
        ),
        pinta(
            CRISTAL,
            1.0,
            4,
            0,
            &[[0.28, 0.16], [0.6, 0.23], [0.6, 0.31], [0.28, 0.31]],
        ),
        pinta(MEDIO, 0.0, 6, 0, &tira([0.0, 0.2], [1.0, 0.215])),
        pinta(OSCURO, 0.0, 6, 0, &tira([0.3, 0.7], [0.8, 0.95])),
        // Las luces de abajo: la azul del morro y las dos de ámbar.
        pinta(NEGRO, 0.0, 1, 2, &tira([0.3, 0.1], [0.85, 0.98])),
        pinta(LUZ, 1.0, 1, 2, &tira([0.45, 0.2], [0.7, 0.92])),
        pinta(AMBAR, 0.0, 3, 2, &tira([0.55, 0.0], [0.8, 1.0])),
        pinta(AMBAR, 1.0, 4, 2, &tira([0.74, 0.68], [0.92, 0.94])),
        pinta(MEDIO, 1.0, 4, 2, &tira([0.0, 0.5], [0.7, 0.51])),
    ];
    for i in 0..5 {
        let v = 0.42 + 0.07 * i as f32;
        t.push(pinta(BLANCO, 1.0, 4, 2, &tira([0.1, v], [0.42, v + 0.04])));
        let v = 0.14 + 0.14 * i as f32;
        t.push(pinta(MEDIO, 1.0, 5, 0, &tira([0.32, v], [0.72, v + 0.06])));
    }
    for u in [0.5, 0.7, 0.9] {
        t.push(pinta(LUZ, 3.0, 5, 1, &tira([u, 0.32], [u + 0.09, 0.7])));
    }
    t.push(pinta(LUZ, 3.0, 5, 2, &tira([0.1, 0.32], [0.2, 0.7])));
    o.pares(true, t);
    // El morro de cristal, con el asiento y los mandos encendidos dentro.
    const N: usize = 18;
    let en = |(z, a, y, b): (f32, f32, f32, f32)| ovalo(N, [0.0, y, z], [a, b]);
    let morro = [
        (-0.825, 0.008, -0.045, 0.006),
        (-0.79, 0.042, -0.03, 0.026),
        (-0.7, 0.073, -0.01, 0.052),
        (-0.58, 0.09, 0.008, 0.07),
        (-0.47, 0.094, 0.018, 0.077),
        (-0.43, 0.092, 0.018, 0.076),
    ]
    .map(en);
    o.pon(false, casco(&morro, [false, false], 60.0, |_, _| CRISTAL));
    let dentro = |t: usize, i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&morro, i, j);
        pintado(t, q, p, resta(q[0], [0.0, 0.0, q[0][2]]))
    };
    o.pares(
        true,
        [
            dentro(LUZ, 1, 2, &tira([0.4, 0.3], [0.52, 1.0])),
            dentro(LUZ, 2, 2, &tira([0.4, 0.0], [0.52, 0.8])),
            dentro(LUZ, 2, 4, &tira([0.1, 0.1], [0.5, 0.16])),
            dentro(LUZ, 2, 4, &tira([0.1, 0.3], [0.5, 0.36])),
            dentro(NEGRO, 3, 3, &tira([0.0, 0.3], [1.0, 0.7])),
            dentro(NEGRO, 3, 2, &tira([0.3, 0.4], [1.0, 0.6])),
        ],
    );
    // El arco gris de detrás de la cabina.
    let arco = [
        (-0.44, 0.1, 0.012, 0.08),
        (-0.41, 0.103, 0.01, 0.084),
        (-0.38, 0.1, 0.008, 0.082),
    ]
    .map(en);
    o.pon(false, casco(&arco, [false, false], 0.0, |_, _| GRIS));
    // El motor: un anillo con cuatro toberas.
    let r = |t, s: &[[f32; 2]]| tubo(t, [0.0, 0.0], 20, s);
    o.pon(
        false,
        [
            r(GRIS, &[[0.49, 0.1], [0.54, 0.098]]),
            r(OSCURO, &[[0.54, 0.09], [0.56, 0.09]]),
            r(MEDIO, &[[0.56, 0.095], [0.62, 0.084]]),
        ],
    );
    o.pon(true, [r(NEGRO, &[[0.62, 0.076], [0.623, 0.076]])]);
    for [x, y] in [[0.036, 0.0], [-0.036, 0.0], [0.0, 0.036], [0.0, -0.036]] {
        o.pon(
            true,
            [tubo(LUZ, [x, y], 12, &[[0.623, 0.022], [0.627, 0.019]])],
        );
    }
}

/// Un ala y su cañón, hacia donde se diga: lo que va a la hoja de cerca y de lejos, y los detalles.
fn ala(largo: f32, [c, s]: [f32; 2]) -> (Vec<Trozo>, Vec<Trozo>) {
    let en = |[x, y, z]: V3| [x * c - y * s, x * s + y * c, z];
    let arriba = en([0.0, 1.0, 0.0]);
    let corte =
        |x: f32, z0: f32, z1: f32, t: f32| perfil(en([x, 0.0, z0]), en([x, 0.0, z1]), t, arriba);
    let k = |u: f32| 0.08 + (largo - 0.08) * u;
    let cortes = [
        corte(k(0.0), 0.2, 0.5, 0.034),
        corte(k(0.33), 0.25, 0.495, 0.025),
        corte(k(0.66), 0.3, 0.485, 0.0175),
        corte(k(1.0), 0.35, 0.475, 0.011),
    ];
    let gordo = casco(&cortes, [true, true], 14.0, |_, j| {
        if j == 3 { OSCURO } else { GRIS }
    });
    let mut fino = Vec::new();
    for (lado, encima, filo, detras) in [(1.0, 1, 0, 2), (-1.0, 5, 6, 4)] {
        let n = por(arriba, lado);
        // Por debajo, los lados van al revés.
        let da = |u: f32| if lado > 0.0 { u } else { 1.0 - u };
        for i in 0..3 {
            let q = |j: usize| cara(&cortes, i, j);
            let t = |t: usize, j: usize, u: [f32; 2], v: [f32; 2]| {
                pintado(t, q(j), &tira([da(u[0]), v[0]], [da(u[1]), v[1]]), n)
            };
            // La ranura negra del filo, las chapas oscuras de detrás y las juntas.
            fino.push(t(NEGRO, filo, [0.45, 0.6], [0.0, 1.0]));
            fino.push(t(
                OSCURO,
                detras,
                [0.1, 0.8],
                if i == 1 { [0.45, 0.8] } else { [0.12, 0.6] },
            ));
            fino.push(t(MEDIO, encima, [0.0, 1.0], [0.7, 0.715]));
            fino.push(t(MEDIO, encima, [0.5, 0.53], [0.2, 0.7]));
            if i == 0 {
                fino.push(t(OSCURO, encima, [0.2, 0.9], [0.35, 0.6]));
            }
        }
        let q = cara(&cortes, 1, filo);
        let delante = suma(n, [0.0, 0.0, -1.0]);
        fino.push(pintado(
            NEGRO,
            q.map(|p| suma(p, por(unitario(delante), 0.001))),
            &tira([0.1, 0.3], [0.95, 0.62]),
            delante,
        ));
        fino.push(pintado(
            AMBAR,
            q.map(|p| suma(p, por(unitario(delante), 0.002))),
            &tira([0.25, 0.34], [0.85, 0.58]),
            delante,
        ));
    }
    // El cañón: lo que va en la punta del ala, el rayo, y la boca suelta delante.
    let r = |t, z0: f32, z1: f32, r0: f32, r1: f32| {
        redondo(
            t,
            [en([largo, 0.0, z0]), en([largo, 0.0, z1])],
            12,
            &[[0.0, r0], [1.0, r1]],
            1.0,
            [true, true],
        )
    };
    let mut todo = gordo;
    todo.extend([
        r(GRIS, 0.3, 0.5, 0.032, 0.032),
        r(MEDIO, 0.5, 0.52, 0.027, 0.025),
        r(NEGRO, 0.27, 0.3, 0.024, 0.027),
        r(MEDIO, 0.24, 0.27, 0.015, 0.02),
        r(LUZ, 0.03, 0.24, 0.0065, 0.0065),
        r(OSCURO, 0.0, 0.04, 0.0185, 0.0185),
        r(GRIS, -0.1, 0.0, 0.0165, 0.0165),
    ]);
    fino.extend([
        r(NEGRO, -0.102, -0.1, 0.011, 0.011),
        r(AMBAR, 0.0, 0.006, 0.0195, 0.0195),
        r(OSCURO, 0.46, 0.475, 0.0335, 0.0335),
        r(OSCURO, 0.315, 0.325, 0.0335, 0.0335),
    ]);
    for g in 0..4 {
        let (se, co) = (g as f32 * std::f32::consts::FRAC_PI_2 + 0.785).sin_cos();
        let p = |z: f32| en([largo + 0.031 * se, 0.031 * co, z]);
        fino.push(redondo(
            AMBAR,
            [p(0.34), p(0.44)],
            6,
            &[[0.0, 0.006], [1.0, 0.006]],
            1.0,
            [true, true],
        ));
    }
    (todo, fino)
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        (por(color, 0.6), b),
        ([0.17, 0.175, 0.2], b),
        ([0.05, 0.053, 0.065], b),
        ([0.045, 0.14, 0.26], b),
        ([0.26, 0.68, 1.0], 1.5),
        ([1.0, 0.63, 0.14], 1.4),
        ([0.88, 0.89, 0.93], b),
    ])
}
