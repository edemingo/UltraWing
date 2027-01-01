//! Las piezas del tanque bípedo: una torreta larga con un cañón cuadrado enorme, sobre dos patas de pájaro con losas de blindaje.
use super::piezas::{Tono::*, *};
use super::taller::*;
use crate::mates::*;
use std::sync::OnceLock;

/// Las articulaciones de la derecha, de pie; el eje del cañón y donde empieza el torso. Aquí +z es hacia delante.
const CADERA: V3 = [0.33, 0.855, 0.0];
const RODILLA: V3 = [0.33, 0.53, -0.11];
const TOBILLO: V3 = [0.33, 0.12, 0.07];
const EJE: V3 = [0.0, 1.185, 0.12];
const TORRE: V3 = [0.0, 1.0, 0.0];

/// Los largos del muslo y de la espinilla, lo que hay del tobillo a la suela y lo que se separan del centro y se adelantan los pies.
pub const PATA: [f32; 2] = [0.3431, 0.4478];
pub const SUELA: f32 = TOBILLO[1];
pub const LADO: f32 = CADERA[0];
pub const DELANTE: f32 = TOBILLO[2];
/// Desde donde empieza el torso, mirando hacia -z: los ejes del cañón y de la antena, la boca de la ráfaga y las toberas.
pub const TORSO_SOBRE_LA_CADERA: f32 = TORRE[1] - CADERA[1];
pub const EJE_DEL_CANON: V3 = [0.0, EJE[1] - TORRE[1], -EJE[2]];
pub const BASE_DE_ANTENA: V3 = [-0.25, 0.31, 0.3];
pub const RAFAGA: V3 = [0.1, 0.335, -0.12];
pub const TOBERA: V3 = [0.21, 0.185, 0.475];
/// La boca del cañón, desde su eje.
pub const BOCA: f32 = -1.271 + EJE[2];

/// Todas las piezas. Solo se hacen una vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut o = Obra::new(&super::BIPEDO, &|_, p| p);
        cintura(&mut o);
        torreta(&mut o);
        canon(&mut o);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            pata(&mut o, i, s);
        }
        o.piezas
    })
}

fn cintura(o: &mut Obra) {
    let p = Parte {
        hueso: PELVIS,
        placa: 0,
        s: 1.0,
    };
    // El cono bajo la torreta.
    o.pon(
        p,
        Oscuro,
        torno(
            [0.0, 0.86, 0.0],
            [0.0, 1.0, 0.0],
            &[
                [0.0, 0.12],
                [0.06, 0.16],
                [0.11, 0.17],
                [0.125, 0.15],
                [0.15, 0.15],
            ],
            12,
        ),
    );
    // El pecho: un trozo liso que baja hacia delante.
    o.pon(
        p,
        Blindaje,
        loft(&[
            Plano::arriba([0.0, 0.76, 0.03]).seccion(&octo([0.13, 0.12], [0.03, 0.03]), 0.0),
            Plano::arriba([0.0, 0.9, 0.05]).seccion(&octo([0.155, 0.15], [0.04, 0.04]), 0.0),
            Plano::arriba([0.0, 0.97, 0.03]).seccion(&octo([0.13, 0.13], [0.05, 0.05]), 0.0),
        ]),
    );
    // La placa de delante.
    let f = Plano::frente([0.0, 0.825, 0.215], -0.32);
    o.pon(
        p,
        Claro,
        chapa(
            &f,
            &octo([0.115, 0.085], [0.012, 0.035]),
            [-0.05, 0.03],
            0.012,
        ),
    );
    for x in [-0.075, 0.075] {
        o.pon(
            p,
            Claro,
            chapa(
                &f.corre([x, 0.1], 0.0),
                &octo([0.035, 0.03], [0.02, 0.0]),
                [-0.05, 0.03],
                0.008,
            ),
        )
    }
    o.pon(
        p,
        Oscuro,
        bloque([-0.045, 0.045], [0.9, 0.945], [0.17, 0.235], 0.01),
    );
    o.fina(
        p,
        Canon,
        prisma(
            &f,
            &octo([0.1, 0.006], [0.0, 0.0])
                .iter()
                .map(|q| [q[0], q[1] + 0.06])
                .collect::<Vec<_>>(),
            [0.0, 0.032],
        ),
    );
    // Por debajo.
    o.pon(
        p,
        Oscuro,
        chapa(
            &Plano::frente([0.0, 0.745, 0.05], 0.0),
            &octo([0.13, 0.035], [0.0, 0.03]),
            [-0.14, 0.14],
            0.01,
        ),
    );
    for k in 0..5 {
        let z = -0.08 + 0.045 * k as f32;
        o.fina(p, Canon, caja([-0.09, 0.09], [0.703, 0.715], [z, z + 0.02]))
    }
    // La trasera.
    o.pon(
        p,
        Blindaje,
        chapa(
            &Plano::frente([0.0, 0.85, -0.13], 0.15),
            &octo([0.11, 0.09], [0.03, 0.03]),
            [-0.05, 0.03],
            0.012,
        ),
    );
    o.pon(
        p,
        Oscuro,
        cil([-0.24, 0.855, -0.02], [0.24, 0.855, -0.02], 0.085, 12),
    );
    for s in [1.0, -1.0] {
        let p = Parte { s, ..p };
        o.pon(
            p,
            Blindaje,
            disco([0.15, 0.855, -0.02], [0.2, 0.855, -0.02], 0.115, 14),
        );
        o.fina(
            p,
            Oscuro,
            disco([0.1, 0.945, 0.175], [0.13, 0.945, 0.175], 0.022, 8),
        );
        // Las mangueras.
        o.fina(
            p,
            Canon,
            cil([0.1, 0.77, -0.1], [0.24, 0.72, -0.07], 0.014, 6),
        );
    }
}

fn torreta(o: &mut Obra) {
    let c = Parte {
        hueso: TORSO,
        placa: 0,
        s: 1.0,
    };
    o.pon(
        c,
        Oscuro,
        torno(
            [0.0, 1.005, 0.0],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.19], [0.02, 0.2], [0.035, 0.2]],
            14,
        ),
    );
    // La panza y lo de en medio, entre las dos mejillas.
    o.pon(
        c,
        Oscuro,
        chapa(
            &Plano::frente([0.0, 1.06, -0.06], 0.0),
            &octo([0.2, 0.035], [0.0, 0.03]),
            [-0.3, 0.3],
            0.02,
        ),
    );
    o.pon(
        c,
        Blindaje,
        loft(
            &[
                (-0.44, 1.07, 1.235, 0.1),
                (-0.36, 1.06, 1.295, 0.12),
                (0.0, 1.06, 1.3, 0.12),
                (0.1, 1.07, 1.27, 0.12),
            ]
            .map(|(z, a, b, w)| {
                Plano::frente([0.0, (a + b) / 2.0, z], 0.0)
                    .seccion(&octo([w, (b - a) / 2.0], [0.02, 0.02]), 0.0)
            }),
        ),
    );
    o.fina(c, Canon, caja([-0.07, 0.07], [1.1, 1.2], [-0.455, -0.43]));
    for k in 0..4 {
        let y = 1.11 + 0.024 * k as f32;
        o.fina(
            c,
            Oscuro,
            caja([-0.065, 0.065], [y, y + 0.01], [-0.462, -0.44]),
        )
    }
    for (i, s) in [1.0, -1.0].into_iter().enumerate() {
        let p = Parte {
            hueso: TORSO,
            placa: 1 + i,
            s,
        };
        // La mejilla: plana por el costado, con los cantos cortados y la punta hacia dentro.
        let corte = |[z, x0, x1, y0, y1]: [f32; 5], [a, b]: P2| {
            vec![
                [x0, y0, z],
                [x1 - b, y0, z],
                [x1, y0 + b, z],
                [x1, y1 - a, z],
                [x1 - a, y1, z],
                [x0, y1, z],
            ]
        };
        o.pon(
            p,
            Blindaje,
            loft(&[
                corte([-0.43, 0.09, 0.27, 1.1, 1.245], [0.035, 0.03]),
                corte([-0.36, 0.09, 0.325, 1.055, 1.295], [0.055, 0.05]),
                corte([-0.02, 0.09, 0.335, 1.05, 1.3], [0.06, 0.055]),
            ]),
        );
        // La faceta grande de delante.
        o.pon(
            p,
            Claro,
            loft(&[
                corte([-0.02, 0.09, 0.335, 1.05, 1.3], [0.06, 0.055]),
                corte([0.02, 0.09, 0.325, 1.06, 1.295], [0.06, 0.055]),
                corte([0.21, 0.09, 0.19, 1.105, 1.25], [0.03, 0.03]),
                corte([0.235, 0.09, 0.165, 1.12, 1.235], [0.025, 0.02]),
            ]),
        );
        // Las juntas de las chapas y sus tornillos.
        let l = Plano::lado([0.331, 1.175, -0.2]);
        o.fina(
            p,
            Canon,
            prisma(&l, &octo([0.003, 0.075], [0.0; 2]), [-0.01, 0.003]),
        );
        o.fina(
            p,
            Canon,
            prisma(
                &l.corre([0.085, -0.045], 0.0),
                &octo([0.08, 0.0025], [0.0; 2]),
                [-0.01, 0.005],
            ),
        );
        for (z, y) in [
            (-0.2, 0.06),
            (-0.2, -0.06),
            (-0.08, 0.06),
            (-0.08, -0.06),
            (-0.04, 0.06),
            (0.1, 0.06),
            (0.1, -0.06),
        ] {
            let q = l.corre([z + 0.06, y], 0.0);
            o.fina(p, Oscuro, prisma(&q, &circulo(0.006, 6), [-0.01, 0.007]));
        }
        // El morral de atrás.
        o.pon(
            p,
            Blindaje,
            bloque([0.12, 0.3], [1.105, 1.27], [-0.475, -0.4], 0.02),
        );
        o.fina(
            p,
            Oscuro,
            bloque([0.22, 0.31], [1.15, 1.22], [-0.45, -0.38], 0.01),
        );
        // La caída de la panza.
        o.pon(
            p,
            Oscuro,
            loft(&[
                corte([-0.38, 0.12, 0.27, 1.02, 1.1], [0.0, 0.03]),
                corte([-0.28, 0.1, 0.25, 0.995, 1.08], [0.0, 0.03]),
                corte([0.12, 0.1, 0.25, 1.01, 1.08], [0.0, 0.03]),
                corte([0.24, 0.1, 0.17, 1.05, 1.1], [0.0, 0.02]),
            ]),
        );
        // Las trampillas del techo.
        o.fina(
            p,
            Claro,
            chapa(
                &Plano::arriba([0.19, 1.297, -0.12]),
                &octo([0.055, 0.1], [0.02, 0.02]),
                [0.0, 0.014],
                0.004,
            ),
        );
        o.fina(
            p,
            Oscuro,
            bloque([0.24, 0.29], [1.27, 1.305], [-0.32, -0.26], 0.008),
        );
    }
    // El visor de atrás a la derecha, y el carril largo con su cilindro.
    let p = Parte {
        hueso: TORSO,
        placa: 1,
        s: 1.0,
    };
    o.pon(
        p,
        Oscuro,
        torno(
            [0.19, 1.295, -0.29],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.06], [0.015, 0.06], [0.02, 0.035], [0.04, 0.035]],
            10,
        ),
    );
    o.pon(
        p,
        Blindaje,
        bloque([0.135, 0.245], [1.33, 1.41], [-0.36, -0.245], 0.014),
    );
    o.pon(
        p,
        Claro,
        bloque([0.145, 0.235], [1.337, 1.403], [-0.25, -0.225], 0.01),
    );
    o.fina(
        p,
        Canon,
        cil([0.17, 1.375, -0.23], [0.17, 1.375, -0.22], 0.016, 8),
    );
    o.fina(
        p,
        Ojo,
        cil([0.17, 1.375, -0.222], [0.17, 1.375, -0.216], 0.009, 8),
    );
    o.fina(
        p,
        Canon,
        caja([0.19, 0.228], [1.355, 1.39], [-0.226, -0.219]),
    );
    o.pon(
        p,
        Blindaje,
        chapa(
            &Plano::arriba([0.1, 1.355, -0.06]),
            &octo([0.035, 0.15], [0.012, 0.012]),
            [0.0, 0.02],
            0.005,
        ),
    );
    for z in [-0.17, 0.05] {
        o.fina(
            p,
            Oscuro,
            caja([0.075, 0.125], [1.295, 1.358], [z - 0.015, z + 0.015]),
        )
    }
    o.fina(
        p,
        Oscuro,
        disco([0.1, 1.335, 0.02], [0.1, 1.335, 0.11], 0.022, 8),
    );
    o.fina(
        p,
        Canon,
        cil([0.1, 1.335, 0.105], [0.1, 1.335, 0.114], 0.014, 8),
    );
    // Lo que asoma al otro lado.
    let p = Parte {
        hueso: TORSO,
        placa: 2,
        s: -1.0,
    };
    for (k, z) in [-0.2, -0.13, -0.05].into_iter().enumerate() {
        let h = [0.03, 0.045, 0.025][k];
        o.fina(
            p,
            Oscuro,
            bloque([0.15, 0.2], [1.29, 1.3 + h], [z, z + 0.05], 0.006),
        )
    }
    let a = Parte {
        hueso: ANTENA,
        placa: 0,
        s: -1.0,
    };
    o.fina(
        p,
        Oscuro,
        cil([0.25, 1.29, -0.3], [0.25, 1.32, -0.3], 0.014, 6),
    );
    o.pon(
        a,
        Oscuro,
        torno(
            [0.25, 1.31, -0.3],
            [0.0, 1.0, -0.12],
            &[[0.0, 0.006], [0.3, 0.003]],
            4,
        ),
    );
}

fn canon(o: &mut Obra) {
    let (c, t) = (
        Parte {
            hueso: CANON,
            placa: 0,
            s: 1.0,
        },
        Parte {
            hueso: TUBO,
            placa: 0,
            s: 1.0,
        },
    );
    let y = EJE[1];
    let f = |z: f32| Plano::frente([0.0, y, z], 0.0);
    // La cuna, con los muñones.
    o.pon(
        c,
        Oscuro,
        chapa(
            &f(0.16),
            &octo([0.082, 0.085], [0.02, 0.03]),
            [-0.08, 0.13],
            0.014,
        ),
    );
    for s in [1.0, -1.0] {
        let c = Parte { s, ..c };
        o.pon(
            c,
            Blindaje,
            disco([0.075, y + 0.02, 0.19], [0.1, y + 0.02, 0.19], 0.045, 12),
        );
        o.fina(
            c,
            Oscuro,
            disco([0.095, y + 0.02, 0.19], [0.106, y + 0.02, 0.19], 0.02, 8),
        );
        o.fina(
            c,
            Oscuro,
            bloque([0.06, 0.088], [y - 0.07, y - 0.035], [0.22, 0.27], 0.006),
        );
    }
    // El émbolo que lo levanta.
    o.pon(
        c,
        Blindaje,
        cil([0.0, y - 0.18, 0.2], [0.0, y - 0.115, 0.36], 0.026, 8),
    );
    o.pon(
        c,
        Claro,
        cil([0.0, y - 0.13, 0.325], [0.0, y - 0.085, 0.435], 0.016, 8),
    );
    o.pon(
        c,
        Oscuro,
        disco([-0.032, y - 0.18, 0.2], [0.032, y - 0.18, 0.2], 0.034, 10),
    );
    o.pon(
        t,
        Oscuro,
        chapa(
            &Plano::lado([0.0, y - 0.075, 0.46]),
            &[
                [-0.05, 0.025],
                [-0.03, -0.025],
                [0.0, -0.025],
                [0.06, 0.025],
            ],
            [-0.03, 0.03],
            0.006,
        ),
    );
    // El cañón, cuadrado: un tramo, la abrazadera y el largo, que se afina por debajo.
    let sec = |z: f32, w: f32, a: f32, b: f32| {
        Plano::frente([0.0, y + (a - b) / 2.0, z], 0.0)
            .seccion(&octo([w, (a + b) / 2.0], [0.014, 0.014]), 0.0)
    };
    o.pon(
        t,
        Blindaje,
        loft(&[
            sec(0.24, 0.052, 0.058, 0.058),
            sec(0.56, 0.052, 0.058, 0.058),
        ]),
    );
    o.pon(
        t,
        Claro,
        loft(&[
            sec(0.545, 0.064, 0.068, 0.07),
            sec(0.555, 0.07, 0.076, 0.078),
            sec(0.6, 0.07, 0.076, 0.078),
            sec(0.61, 0.064, 0.068, 0.07),
        ]),
    );
    o.pon(
        t,
        Blindaje,
        loft(&[
            sec(0.6, 0.052, 0.062, 0.062),
            sec(0.86, 0.048, 0.056, 0.062),
            sec(1.17, 0.043, 0.05, 0.046),
        ]),
    );
    o.pon(
        t,
        Boca,
        loft(&[
            sec(1.17, 0.044, 0.051, 0.047),
            sec(1.25, 0.042, 0.049, 0.044),
        ]),
    );
    o.pon(
        t,
        Claro,
        loft(&[
            sec(1.25, 0.048, 0.054, 0.05),
            sec(1.268, 0.048, 0.054, 0.05),
        ]),
    );
    o.fina(
        t,
        Canon,
        loft(&[
            sec(1.266, 0.026, 0.03, 0.028),
            sec(1.271, 0.026, 0.03, 0.028),
        ]),
    );
    for s in [1.0, -1.0] {
        let t = Parte { s, ..t };
        // La ranura de los costados, de punta a punta.
        let r = |z: f32, x: f32| {
            vec![
                [0.0, y + 0.002, z],
                [x, y + 0.002, z],
                [x, y + 0.012, z],
                [0.0, y + 0.012, z],
            ]
        };
        o.fina(t, Canon, unir(r(0.3, 0.0545), r(0.545, 0.0545)));
        o.fina(t, Canon, unir(r(0.61, 0.0545), r(1.15, 0.0452)));
        o.fina(
            t,
            Oscuro,
            bloque([0.05, 0.075], [y - 0.03, y + 0.03], [0.565, 0.59], 0.006),
        );
    }
}

fn pata(o: &mut Obra, i: usize, s: f32) {
    let x = CADERA[0];
    let placa = 1 + i;
    // ---- El muslo ----
    let p = Parte {
        hueso: MUSLO + i,
        placa,
        s,
    };
    let l = |dx: f32| Plano::lado([x + dx, 0.0, 0.0]);
    o.pon(
        p,
        Oscuro,
        chapa(
            &l(0.0),
            &[
                [-0.15, 0.94],
                [-0.12, 0.985],
                [0.08, 0.985],
                [0.1, 0.95],
                [0.1, 0.6],
                [0.02, 0.5],
                [-0.08, 0.5],
                [-0.15, 0.62],
            ],
            [-0.085, 0.085],
            0.012,
        ),
    );
    // Las chapas de los costados, con la curva de abajo.
    for d in [1.0, -1.0] {
        let q = Plano {
            n: [d, 0.0, 0.0],
            ..l(0.0)
        };
        o.pon(
            p,
            Blindaje,
            chapa(
                &q,
                &[
                    [-0.115, 0.955],
                    [-0.1, 0.975],
                    [0.075, 0.975],
                    [0.095, 0.95],
                    [0.095, 0.69],
                    [0.055, 0.62],
                    [-0.02, 0.655],
                    [-0.115, 0.72],
                ],
                [0.06, 0.112],
                0.012,
            ),
        );
        o.pon(
            p,
            Blindaje,
            chapa(
                &q,
                &[
                    [-0.115, 0.71],
                    [-0.02, 0.645],
                    [0.03, 0.6],
                    [0.0, 0.52],
                    [-0.05, 0.49],
                    [-0.1, 0.5],
                    [-0.13, 0.57],
                ],
                [0.05, 0.1],
                0.012,
            ),
        );
        o.fina(
            p,
            Oscuro,
            prisma(
                &q.corre([-0.07, 0.83], 0.0),
                &octo([0.022, 0.028], [0.0; 2]),
                [0.1, 0.1145],
            ),
        );
        o.fina(
            p,
            Claro,
            prisma(
                &q.corre([-0.07, 0.83], 0.0),
                &octo([0.018, 0.024], [0.0; 2]),
                [0.1, 0.1155],
            ),
        );
        for k in 0..3 {
            o.fina(
                p,
                Canon,
                prisma(
                    &q.corre([-0.085 + 0.012 * k as f32, 0.775], 0.0),
                    &[
                        [-0.004, -0.011],
                        [0.0, -0.011],
                        [0.005, 0.011],
                        [0.001, 0.011],
                    ],
                    [0.1, 0.115],
                ),
            )
        }
        o.fina(
            p,
            Canon,
            bloque(
                [x + d * 0.1 - 0.014, x + d * 0.1 + 0.014],
                [0.9, 0.93],
                [-0.06, -0.02],
                0.004,
            ),
        );
        for (z, y) in [
            (0.07, 0.94),
            (0.07, 0.71),
            (-0.09, 0.94),
            (-0.085, 0.69),
            (-0.1, 0.63),
        ] {
            o.fina(
                p,
                Oscuro,
                prisma(&q.corre([z, y], 0.0), &circulo(0.006, 6), [0.1, 0.1165]),
            );
        }
    }
    // La losa grande de delante.
    let f = Plano::frente([x, 0.805, 0.1], 0.0);
    o.pon(
        p,
        Claro,
        chapa(
            &f,
            &octo([0.128, 0.172], [0.03, 0.022]),
            [-0.01, 0.058],
            0.016,
        ),
    );
    o.fina(
        p,
        Oscuro,
        prisma(
            &f.corre([0.0, 0.145], 0.0),
            &octo([0.032, 0.006], [0.003, 0.003]),
            [0.05, 0.062],
        ),
    );
    for (a, b) in [
        (-0.1, 0.12),
        (0.1, 0.12),
        (-0.1, -0.13),
        (0.1, -0.13),
        (-0.112, 0.0),
        (0.112, 0.0),
    ] {
        o.fina(
            p,
            Oscuro,
            prisma(&f.corre([a, b], 0.0), &circulo(0.005, 6), [0.05, 0.061]),
        )
    }
    // La rodillera, que se mete hacia dentro.
    let corte = |y: f32, z: f32, w: f32, g: f32| {
        vec![
            [x - w, y, z],
            [x + w, y, z],
            [x + 0.8 * w, y, z - g],
            [x - 0.8 * w, y, z - g],
        ]
    };
    o.pon(
        p,
        Claro,
        loft(&[
            corte(0.655, 0.135, 0.068, 0.05),
            corte(0.6, 0.13, 0.066, 0.05),
            corte(0.525, 0.085, 0.056, 0.05),
            corte(0.5, 0.06, 0.05, 0.045),
        ]),
    );
    for d in [1.0, -1.0] {
        let q = Plano {
            n: [d, 0.0, 0.0],
            ..l(0.0)
        };
        o.pon(
            p,
            Blindaje,
            chapa(
                &q,
                &[
                    [0.02, 0.64],
                    [0.105, 0.65],
                    [0.115, 0.6],
                    [0.07, 0.515],
                    [0.0, 0.495],
                ],
                [0.05, 0.1],
                0.012,
            ),
        );
    }
    // Lo de encima.
    o.fina(
        p,
        Oscuro,
        bloque([x - 0.06, x - 0.01], [0.98, 1.0], [0.0, 0.07], 0.006),
    );
    o.fina(
        p,
        Oscuro,
        bloque([x + 0.02, x + 0.07], [0.98, 1.005], [-0.06, 0.03], 0.006),
    );
    o.fina(
        p,
        Blindaje,
        bloque([x - 0.05, x + 0.05], [0.98, 0.995], [-0.11, -0.03], 0.005),
    );
    // La caja de fuera, con su lente.
    o.pon(
        p,
        Oscuro,
        bloque([x + 0.1, x + 0.14], [0.84, 0.91], [-0.1, -0.03], 0.01),
    );
    o.pon(
        p,
        Blindaje,
        bloque([x + 0.128, x + 0.2], [0.805, 0.94], [-0.13, 0.0], 0.014),
    );
    o.pon(
        p,
        Claro,
        bloque([x + 0.133, x + 0.195], [0.812, 0.932], [-0.01, 0.014], 0.01),
    );
    o.pon(
        p,
        Blindaje,
        bloque([x + 0.13, x + 0.185], [0.735, 0.81], [-0.1, -0.01], 0.01),
    );
    o.fina(
        p,
        Canon,
        cil([x + 0.16, 0.765, -0.012], [x + 0.16, 0.765, 0.0], 0.02, 10),
    );
    o.fina(
        p,
        Ojo,
        cil(
            [x + 0.16, 0.765, -0.002],
            [x + 0.16, 0.765, 0.004],
            0.011,
            8,
        ),
    );
    // ---- La rodilla ----
    let [_, ky, kz] = RODILLA;
    let t = Parte {
        hueso: TIBIA + i,
        placa: 3,
        s,
    };
    o.pon(
        t,
        Oscuro,
        cil([x - 0.1, ky, kz], [x + 0.1, ky, kz], 0.055, 12),
    );
    for d in [1.0, -1.0] {
        o.pon(
            t,
            Blindaje,
            disco([x + d * 0.085, ky, kz], [x + d * 0.125, ky, kz], 0.07, 16),
        );
        o.fina(
            t,
            Oscuro,
            disco([x + d * 0.118, ky, kz], [x + d * 0.13, ky, kz], 0.046, 14),
        );
        o.fina(
            t,
            Claro,
            disco([x + d * 0.125, ky, kz], [x + d * 0.136, ky, kz], 0.03, 12),
        );
    }
    // ---- La espinilla ----
    for d in [1.0, -1.0] {
        let q = Plano {
            n: [d, 0.0, 0.0],
            ..l(0.0)
        };
        o.pon(
            t,
            Blindaje,
            chapa(
                &q,
                &[
                    [-0.215, 0.475],
                    [-0.2, 0.505],
                    [-0.165, 0.515],
                    [-0.06, 0.47],
                    [0.005, 0.37],
                    [0.02, 0.27],
                    [-0.03, 0.235],
                    [-0.09, 0.27],
                    [-0.16, 0.39],
                ],
                [0.025, 0.09],
                0.014,
            ),
        );
        o.fina(
            t,
            Oscuro,
            prisma(
                &q,
                &[
                    [-0.06, 0.44],
                    [-0.05, 0.445],
                    [0.0, 0.35],
                    [0.01, 0.28],
                    [0.0, 0.28],
                    [-0.01, 0.345],
                ],
                [0.08, 0.0925],
            ),
        );
        o.fina(
            t,
            Oscuro,
            prisma(
                &q.corre([-0.1, 0.33], 0.0),
                &circulo(0.008, 6),
                [0.08, 0.0935],
            ),
        );
    }
    o.pon(
        t,
        Oscuro,
        chapa(
            &l(0.0),
            &[
                [-0.16, 0.5],
                [-0.05, 0.48],
                [0.03, 0.36],
                [0.05, 0.25],
                [-0.03, 0.24],
                [-0.13, 0.38],
            ],
            [-0.04, 0.04],
            0.006,
        ),
    );
    // La chapa de delante.
    let f = Plano::frente([x, 0.355, 0.035], 0.33);
    o.pon(
        t,
        Claro,
        chapa(
            &f,
            &octo([0.07, 0.1], [0.022, 0.026]),
            [-0.025, 0.035],
            0.012,
        ),
    );
    o.fina(
        t,
        Oscuro,
        prisma(
            &f.corre([0.0, 0.075], 0.0),
            &octo([0.04, 0.004], [0.0; 2]),
            [0.02, 0.0375],
        ),
    );
    // La caña, hasta el tobillo.
    o.pon(
        t,
        Blindaje,
        loft(
            &[
                (0.28, -0.015, 0.05, 0.05),
                (0.2, 0.025, 0.045, 0.045),
                (0.13, 0.055, 0.04, 0.04),
            ]
            .map(|(y, z, w, g)| {
                Plano::arriba([x, y, z]).seccion(&octo([w, g], [0.012, 0.012]), 0.0)
            }),
        ),
    );
    o.pon(
        t,
        Claro,
        chapa(
            &Plano::frente([x, 0.205, 0.07], 0.35),
            &octo([0.03, 0.055], [0.008, 0.008]),
            [-0.01, 0.016],
            0.005,
        ),
    );
    o.pon(
        t,
        Blindaje,
        disco(
            [x - 0.062, 0.265, -0.005],
            [x + 0.062, 0.265, -0.005],
            0.03,
            10,
        ),
    );
    // ---- El pie ----
    let q = Parte {
        hueso: PIE + i,
        placa: 3,
        s,
    };
    let [_, ty, tz] = TOBILLO;
    o.pon(
        q,
        Oscuro,
        disco([x - 0.066, ty, tz], [x + 0.066, ty, tz], 0.04, 12),
    );
    o.fina(
        q,
        Claro,
        disco([x - 0.072, ty, tz], [x + 0.072, ty, tz], 0.022, 10),
    );
    o.pon(
        q,
        Blindaje,
        chapa(
            &l(0.0),
            &[
                [-0.02, 0.0],
                [0.17, 0.0],
                [0.2, 0.03],
                [0.14, 0.075],
                [0.09, 0.115],
                [0.02, 0.1],
                [-0.03, 0.05],
            ],
            [-0.058, 0.058],
            0.01,
        ),
    );
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::frente([x, 0.05, 0.185], 0.9),
            &octo([0.048, 0.05], [0.01, 0.01]),
            [-0.03, 0.014],
            0.007,
        ),
    );
    for d in [0.034, -0.034] {
        o.pon(
            q,
            Claro,
            loft(
                &[
                    (0.17, 0.028, 0.055),
                    (0.235, 0.024, 0.038),
                    (0.255, 0.02, 0.02),
                ]
                .map(|(z, w, h)| {
                    vec![
                        [x + d - w, 0.0, z],
                        [x + d + w, 0.0, z],
                        [x + d + w, h, z],
                        [x + d - w, h, z],
                    ]
                }),
            ),
        );
        o.fina(
            q,
            Oscuro,
            disco(
                [x + d - 0.03, 0.026, 0.215],
                [x + d + 0.03, 0.026, 0.215],
                0.014,
                8,
            ),
        );
    }
    // El espolón, hacia atrás, con sus émbolos.
    o.pon(
        q,
        Oscuro,
        bola([x, 0.06, -0.06], 0.055, [1.0, 0.0, 0.0], 10),
    );
    o.pon(
        q,
        Blindaje,
        disco(
            [x - 0.055, 0.06, -0.06],
            [x + 0.055, 0.06, -0.06],
            0.036,
            10,
        ),
    );
    o.pon(
        q,
        Blindaje,
        loft(
            &[
                (-0.06, 0.03, 0.02, 0.075),
                (-0.2, 0.026, 0.018, 0.06),
                (-0.27, 0.022, 0.012, 0.052),
            ]
            .map(|(z, w, a, b)| vec![[x - w, a, z], [x + w, a, z], [x + w, b, z], [x - w, b, z]]),
        ),
    );
    o.pon(
        q,
        Oscuro,
        bloque([x - 0.036, x + 0.036], [0.0, 0.062], [-0.31, -0.26], 0.01),
    );
    for d in [0.04, -0.04] {
        o.pon(
            t,
            Blindaje,
            cil([x + d, 0.275, -0.075], [x + d, 0.17, -0.1], 0.016, 8),
        );
        o.pon(
            t,
            Claro,
            cil([x + d, 0.18, -0.097], [x + d, 0.07, -0.123], 0.009, 6),
        );
        o.fina(
            q,
            Oscuro,
            disco(
                [x + d - 0.016, 0.065, -0.124],
                [x + d + 0.016, 0.065, -0.124],
                0.018,
                8,
            ),
        );
    }
}
