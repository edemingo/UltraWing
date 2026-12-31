//! La Harpoon: un caza que parece crecido más que construido, de color hueso y con luces violetas. Dos brazos en hoz
//! se cierran hacia delante a los lados de una aguja larguísima, y detrás lleva dos medias lunas en V.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::sync::OnceLock;

const HUESO: usize = 0;
const SOMBRA: usize = 1;
const NEGRO: usize = 2;
const CRISTAL: usize = 3;
const VIOLETA: usize = 4;
const LUZ: usize = 5;
const METAL: usize = 6;
const PARDO: usize = 7;

pub const HARPOON: Diseno = Diseno {
    piezas,
    tonos,
    color: 0xD6D0C6,
    color_aristas: 0x8E7A6C,
    ancho_aristas: 1.6,
    brillo_aristas: 80.0,
    canones: &[
        [0.23, -0.185, -1.0],
        [-0.23, -0.185, -1.0],
        [0.0, -0.1, -1.0],
    ],
    motores: &[([0.0, 0.0, 0.84], 0.1)],
    ala: [0.35, 0.255, 0.98],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    cuerpo(&mut o);
    aguja(
        &mut o,
        &[[0.0, -0.085, 0.16], [0.0, -0.1, -0.72], [0.0, -0.1, -1.0]],
    );
    brazo(&mut o);
    luna(&mut o);
    o.acabar()
}

fn cuerpo(o: &mut Obra) {
    const N: usize = 20;
    let en = |(z, a, b, y): (f32, f32, f32, f32)| ovalo(N, [0.0, y, z], [a, b]);
    let c = [
        (-0.1, 0.05, 0.045, -0.02),
        (-0.04, 0.09, 0.08, 0.0),
        (0.06, 0.128, 0.115, 0.012),
        (0.2, 0.152, 0.138, 0.015),
        (0.42, 0.156, 0.142, 0.01),
        (0.58, 0.142, 0.13, 0.005),
        (0.66, 0.125, 0.115, 0.0),
        (0.665, 0.108, 0.1, 0.0),
        (0.74, 0.108, 0.1, 0.0),
        (0.84, 0.085, 0.08, 0.0),
    ]
    .map(en);
    o.pon(
        false,
        casco(&c, [true, true], 50.0, |i, j| match (i, j) {
            (7, _) => METAL,
            (6.., _) => NEGRO,
            (5, _) => SOMBRA,
            _ => HUESO,
        }),
    );
    // La cabina, un huevo violeta metido en el morro.
    let huevo = [
        (-0.2, 0.004, 0.004, -0.045),
        (-0.18, 0.03, 0.032, -0.035),
        (-0.12, 0.062, 0.066, -0.012),
        (-0.03, 0.084, 0.09, 0.025),
        (0.07, 0.082, 0.082, 0.06),
        (0.15, 0.055, 0.052, 0.095),
        (0.21, 0.006, 0.006, 0.13),
    ]
    .map(en);
    o.pon(false, casco(&huevo, [false, false], 60.0, |_, _| CRISTAL));
    // Sus marcos, y lo que brilla dentro.
    for i in [2, 3] {
        for j in 0..N {
            let k = if i == 2 { [0.86, 1.0] } else { [0.94, 1.06] };
            let q = cara(&huevo, i, j);
            let fuera = resta(q[0], [0.0, 0.02, 0.0]);
            if q[0][1] > -0.03 {
                o.pon(
                    true,
                    [pintado(METAL, q, &tira([0.0, k[0]], [1.0, k[1]]), fuera)],
                );
            }
        }
    }
    let brillo = |i: usize, j: usize, p: &[[f32; 2]]| {
        let q = cara(&huevo, i, j);
        pintado(VIOLETA, q, p, resta(q[0], [0.0, 0.0, q[0][2]]))
    };
    o.pares(
        true,
        [
            brillo(1, 3, &tira([0.3, 0.1], [0.5, 0.95])),
            brillo(2, 4, &tira([0.3, 0.1], [0.45, 0.8])),
            brillo(3, 3, &tira([0.3, 0.2], [0.42, 0.9])),
        ],
    );
    // Las ranuras del costado, con sus luces, y las juntas de las placas.
    let ranura = |o: &mut Obra, j: usize, [z0, z1]: [f32; 2], encendida: bool| {
        let q = cara(&c, 3, j);
        let fuera = resta(q[0], [0.0, 0.0, q[0][2]]);
        let mut t = vec![pintado(
            NEGRO,
            q,
            &[
                [0.2, z0],
                [0.8, z0],
                [1.0, z0 + 0.06],
                [1.0, z1 - 0.06],
                [0.8, z1],
                [0.2, z1],
                [0.0, z1 - 0.06],
                [0.0, z0 + 0.06],
            ],
            fuera,
        )];
        let encima = q.map(|p| suma(p, por(unitario(fuera), 0.001)));
        for i in 0..5 {
            let z = z0 + (z1 - z0) * (0.1 + 0.17 * i as f32);
            t.push(pintado(
                if encendida { VIOLETA } else { METAL },
                encima,
                &tira([0.22, z], [0.78, z + (z1 - z0) * 0.1]),
                fuera,
            ));
        }
        o.pares(true, t);
    };
    ranura(o, 2, [0.35, 0.95], false);
    ranura(o, 4, [0.25, 1.0], true);
    ranura(o, 7, [0.3, 0.9], true);
    for (i, j, v) in [
        (2, 1, 0.5),
        (3, 3, 0.4),
        (3, 0, 0.55),
        (4, 2, 0.5),
        (4, 4, 0.3),
        (2, 3, 0.7),
        (1, 2, 0.5),
        (3, 8, 0.4),
        (4, 6, 0.6),
    ] {
        let q = cara(&c, i, j);
        o.pares(
            true,
            [pintado(
                PARDO,
                q,
                &tira([0.0, v], [1.0, v + 0.02]),
                resta(q[0], [0.0, 0.0, q[0][2]]),
            )],
        );
    }
    for j in 0..N / 2 {
        // El anillo que separa la cola, y las luces del motor.
        let q = cara(&c, 8, j);
        let fuera = resta(q[0], [0.0, 0.0, q[0][2]]);
        o.pares(
            true,
            [pintado(
                if j % 2 == 0 { VIOLETA } else { METAL },
                q,
                &tira([0.2, 0.1], [0.8, 0.8]),
                fuera,
            )],
        );
    }
    let anillo = |t, z: f32, r: f32| tubo(t, [0.0, 0.0], 20, &[[z, r], [z + 0.003, r]]);
    o.pon(
        true,
        [anillo(VIOLETA, 0.84, 0.078), anillo(LUZ, 0.843, 0.052)],
    );
}

/// Un pincho que se afila, con su collar y la punta de cristal violeta, por anillos.
fn aguja(o: &mut Obra, p: &[V3; 3]) {
    let [a, b, c] = *p;
    let r = |t, a: V3, b: V3, s: &[[f32; 2]]| redondo(t, [a, b], 10, s, 1.0, [true, true]);
    o.pon(
        false,
        [
            r(HUESO, a, b, &[[0.0, 0.03], [0.12, 0.052], [0.27, 0.05]]),
            r(NEGRO, a, b, &[[0.27, 0.043], [0.3, 0.043]]),
            r(HUESO, a, b, &[[0.3, 0.036], [0.6, 0.026], [1.0, 0.016]]),
            r(METAL, b, c, &[[-0.05, 0.02], [0.06, 0.019]]),
            r(HUESO, b, c, &[[0.06, 0.013], [1.0, 0.001]]),
        ],
    );
    o.pon(true, [r(VIOLETA, b, c, &[[0.14, 0.0135], [0.3, 0.0115]])]);
    o.pon(
        true,
        [caja(NEGRO, [-0.012, -0.068, -0.42], [0.012, -0.06, -0.26])],
    );
}

/// El brazo de la derecha: sale del costado, sube un poco, y se curva hacia delante y hacia abajo.
fn brazo(o: &mut Obra) {
    // Por dónde va, y lo que mide de medio a lo ancho y a lo grueso.
    let p: [(V3, f32, f32); 10] = [
        ([0.08, -0.01, 0.3], 0.19, 0.03),
        ([0.22, 0.04, 0.26], 0.16, 0.033),
        ([0.36, 0.065, 0.19], 0.14, 0.034),
        ([0.48, 0.06, 0.08], 0.122, 0.032),
        ([0.53, 0.04, -0.06], 0.104, 0.029),
        ([0.525, 0.0, -0.21], 0.087, 0.026),
        ([0.485, -0.045, -0.37], 0.07, 0.022),
        ([0.425, -0.09, -0.53], 0.053, 0.019),
        ([0.36, -0.13, -0.69], 0.036, 0.016),
        ([0.305, -0.155, -0.82], 0.023, 0.0145),
    ];
    let c: Vec<Vec<V3>> = (0..p.len())
        .map(|i| {
            let (a, b) = (p[i.saturating_sub(1)].0, p[(i + 1).min(p.len() - 1)].0);
            let rumbo = unitario(resta(b, a));
            // Lo de encima mira hacia fuera según se curva.
            let alto = unitario([0.1 + 1.1 * p[i].0[0].powi(2), 1.0, 0.0]);
            let lado = unitario(vectorial(rumbo, alto));
            let arriba = vectorial(lado, rumbo);
            let (sitio, ancho, grueso) = p[i];
            // De fuera adentro.
            [
                [1.0, 0.0],
                [0.72, 0.85],
                [-0.55, 0.9],
                [-1.0, 0.25],
                [-0.85, -0.8],
                [0.6, -0.8],
            ]
            .map(|[u, v]| suma(sitio, suma(por(lado, u * ancho), por(arriba, v * grueso))))
            .to_vec()
        })
        .collect();
    o.pares(
        false,
        casco(&c, [false, true], 26.0, |i, j| match j {
            3 if i > 0 => SOMBRA,
            4 | 3 => NEGRO,
            _ => HUESO,
        }),
    );
    let arriba = [0.2, 1.0, 0.0];
    let techo = |i: usize| cara(&c, i, 1);
    let mas = |q: [V3; 4], k: f32| q.map(|p| suma(p, por(unitario(arriba), k)));
    let mut t = Vec::new();
    // Las dos ventanas violetas de encima, cada una con su raya de luz.
    for (i, segunda) in [(4, false), (5, false), (5, true), (6, true)] {
        let borde = |k: f32| -> Vec<[f32; 2]> {
            match (i, segunda) {
                (4, _) => vec![
                    [0.3 + k, 0.05 + k],
                    [0.78 - k, 0.05 + k],
                    [0.84 - k, 1.0],
                    [0.16 + k, 1.0],
                ],
                (5, false) => vec![
                    [0.16 + k, 0.0],
                    [0.84 - k, 0.0],
                    [0.86 - k, 0.45 - k],
                    [0.16 + k, 0.45 - k],
                ],
                (5, true) => vec![
                    [0.16 + k, 0.62 + k],
                    [0.86 - k, 0.62 + k],
                    [0.86 - k, 1.0],
                    [0.16 + k, 1.0],
                ],
                _ => vec![[0.16 + k, 0.0], [0.86 - k, 0.0], [0.7 - k, 0.95 - k]],
            }
        };
        t.push(pintado(NEGRO, mas(techo(i), 0.0), &borde(0.0), arriba));
        t.push(pintado(CRISTAL, mas(techo(i), 0.001), &borde(0.05), arriba));
    }
    t.push(pintado(
        VIOLETA,
        mas(techo(4), 0.002),
        &tira([0.46, 0.3], [0.56, 1.0]),
        arriba,
    ));
    t.push(pintado(
        VIOLETA,
        mas(techo(5), 0.002),
        &tira([0.46, 0.0], [0.56, 0.3]),
        arriba,
    ));
    t.push(pintado(
        VIOLETA,
        mas(techo(5), 0.002),
        &tira([0.48, 0.74], [0.58, 1.0]),
        arriba,
    ));
    t.push(pintado(
        VIOLETA,
        mas(techo(6), 0.002),
        &tira([0.48, 0.0], [0.6, 0.5]),
        arriba,
    ));
    // El filo de luz de dentro.
    for i in 4..7 {
        let q = cara(&c, i, 3);
        let dentro = resta([0.0, -0.1, q[0][2]], q[0]);
        let v = if i == 6 {
            [0.0, 0.7]
        } else if i == 4 {
            [0.3, 1.0]
        } else {
            [0.0, 1.0]
        };
        t.push(pintado(
            VIOLETA,
            q,
            &tira([0.35, v[0]], [0.65, v[1]]),
            dentro,
        ));
    }
    for (i, v) in [(1, 0.5), (2, 0.6), (3, 0.5), (7, 0.4), (8, 0.3)] {
        t.push(pintado(
            PARDO,
            techo(i),
            &tira([0.0, v], [1.0, v + 0.025]),
            arriba,
        ));
        t.push(pintado(
            PARDO,
            cara(&c, i, 0),
            &tira([0.0, v], [1.0, v + 0.025]),
            [1.0, 0.6, 0.0],
        ));
    }
    t.push(pintado(
        PARDO,
        techo(3),
        &tira([0.45, 0.0], [0.47, 0.5]),
        arriba,
    ));
    t.push(pintado(
        PARDO,
        techo(2),
        &tira([0.3, 0.6], [0.32, 1.0]),
        arriba,
    ));
    // La espina del hombro.
    t.push(plancha(
        METAL,
        &[[0.47, 0.085, 0.1], [0.51, 0.085, 0.02], [0.55, 0.125, 0.11]],
        0.007,
    ));
    t.push(caja(METAL, [0.44, 0.08, 0.04], [0.52, 0.096, 0.1]));
    o.pares(true, t);
    // La punta: collares negros, y anillos violetas que se afilan.
    let (a, b) = ([0.307, -0.154, -0.815], [0.23, -0.185, -1.0]);
    let r = |t, s: &[[f32; 2]]| redondo(t, [a, b], 10, s, 1.0, [true, true]);
    let mut punta = vec![
        r(METAL, &[[0.0, 0.026], [0.07, 0.026]]),
        r(NEGRO, &[[0.07, 0.022], [0.1, 0.022]]),
        r(METAL, &[[0.1, 0.025], [0.16, 0.024]]),
        r(HUESO, &[[0.72, 0.01], [1.0, 0.0008]]),
    ];
    let gordo = |k: f32| 0.023 - 0.018 * k;
    for i in 0..7 {
        let k = 0.18 + 0.078 * i as f32;
        punta.push(r(
            VIOLETA,
            &[[k, gordo(k) * 0.9], [k + 0.05, gordo(k) * 0.87]],
        ));
        punta.push(r(METAL, &[[k + 0.05, gordo(k)], [k + 0.078, gordo(k)]]));
    }
    o.pares(false, punta);
}

/// La media luna de detrás, a la derecha: sus dos cuernos, hacia delante y hacia atrás.
fn luna(o: &mut Obra) {
    // A tanto del cuerpo, dónde está y hacia dónde mira: se va tumbando hacia fuera.
    let en = |u: f32, v: f32, z: f32| {
        let g = (44.0 - 26.0 * u / 0.42f32).to_radians();
        let sitio = [0.075 + u * 0.76, 0.095 + 0.6 * u - 0.45 * u * u, z];
        suma(sitio, por([-g.sin() * 0.7, g.cos(), 0.0], v))
    };
    let c: Vec<Vec<V3>> = [
        (-0.16, 0.36, 0.365, 0.002),
        (-0.04, 0.32, 0.395, 0.01),
        (0.06, 0.235, 0.42, 0.016),
        (0.13, 0.12, 0.435, 0.02),
        (0.18, 0.0, 0.445, 0.022),
        (0.34, 0.0, 0.45, 0.024),
        (0.5, 0.0, 0.44, 0.022),
        (0.58, 0.13, 0.43, 0.018),
        (0.68, 0.24, 0.415, 0.014),
        (0.82, 0.325, 0.395, 0.009),
        (0.98, 0.365, 0.37, 0.002),
    ]
    .into_iter()
    .map(|(z, a, b, t): (f32, f32, f32, f32)| {
        let d = b - a;
        vec![
            en(b, 0.0, z),
            en(b - 0.12 * d, t, z),
            en(a + 0.15 * d, t, z),
            en(a, 0.0, z),
            en(a + 0.15 * d, -t, z),
            en(b - 0.12 * d, -t, z),
        ]
    })
    .collect();
    o.pares(
        false,
        casco(&c, [true, true], 26.0, |i, j| match (i, j) {
            (_, 3 | 4) => SOMBRA,
            (3..=5, 2) => NEGRO,
            _ => HUESO,
        }),
    );
    let arriba = [-0.5, 1.0, 0.0];
    let techo = |i: usize| cara(&c, i, 1);
    let mas = |q: [V3; 4], k: f32| q.map(|p| suma(p, por(unitario(arriba), k)));
    let mut t = vec![
        // La tapa negra del filo, y las dos luces del borde.
        pintado(NEGRO, techo(5), &tira([0.0, 0.1], [0.16, 0.5]), arriba),
        pintado(
            METAL,
            mas(techo(5), 0.001),
            &tira([0.03, 0.15], [0.12, 0.45]),
            arriba,
        ),
        pintado(
            NEGRO,
            techo(4),
            &[[0.05, 0.2], [0.16, 0.3], [0.16, 0.95], [0.05, 0.95]],
            arriba,
        ),
        pintado(
            VIOLETA,
            mas(techo(4), 0.001),
            &tira([0.08, 0.35], [0.13, 0.9]),
            arriba,
        ),
        pintado(NEGRO, techo(7), &tira([0.06, 0.0], [0.26, 0.9]), arriba),
        pintado(
            VIOLETA,
            mas(techo(7), 0.001),
            &tira([0.11, 0.1], [0.2, 0.8]),
            arriba,
        ),
        pintado(
            VIOLETA,
            cara(&c, 4, 5),
            &tira([0.2, 0.1], [0.8, 0.9]),
            [1.0, -1.0, 0.0],
        ),
        pintado(
            VIOLETA,
            cara(&c, 5, 5),
            &tira([0.2, 0.0], [0.8, 0.6]),
            [1.0, -1.0, 0.0],
        ),
    ];
    for (i, u0, u1, v) in [
        (4, 0.2, 0.75, 0.55),
        (5, 0.2, 1.0, 0.6),
        (6, 0.0, 1.0, 0.6),
        (2, 0.0, 0.9, 0.5),
        (8, 0.0, 1.0, 0.4),
    ] {
        t.push(pintado(
            PARDO,
            techo(i),
            &tira([u0, v], [u1, v + 0.02]),
            arriba,
        ));
    }
    for i in 3..6 {
        t.push(pintado(
            PARDO,
            techo(i),
            &tira([0.5, 0.0], [0.508, 1.0]),
            arriba,
        ));
    }
    o.pares(true, t);
    // Las grapas que la sujetan al cuerpo.
    for z in [0.29, 0.42] {
        o.pares(
            true,
            [
                viga(METAL, en(-0.07, 0.03, z), en(0.0, 0.042, z), [0.012, 0.016]),
                viga(
                    METAL,
                    en(0.0, 0.042, z),
                    en(0.1, 0.034, z - 0.02),
                    [0.012, 0.016],
                ),
                barra(
                    NEGRO,
                    en(0.0, 0.04, z - 0.024),
                    en(0.0, 0.04, z + 0.024),
                    0.014,
                ),
            ],
        );
    }
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        (por(color, 0.55), b),
        ([0.055, 0.045, 0.07], b),
        ([0.13, 0.06, 0.24], b),
        ([0.56, 0.24, 1.0], 1.4),
        ([0.85, 0.68, 1.0], 1.5),
        ([0.2, 0.17, 0.22], b),
        ([color[0] * 0.5, color[1] * 0.44, color[2] * 0.4], b),
    ])
}
