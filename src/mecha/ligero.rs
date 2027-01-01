//! Las piezas del mecha ligero: un andador de dos patas, con la cabina en cuña, un cañón largo a cada lado, dos cajas de
//! visores en el techo, un disco detrás y un depósito en cada costado. Lleva los mismos colores que el grande.
use super::piezas::{Tono::*, *};
use super::taller::*;
use super::{Ejes, Hueso};
use crate::mates::*;
use std::sync::OnceLock;

/// Las articulaciones de la derecha, con las patas estiradas. Aquí +z es hacia delante.
const CADERA: V3 = [0.36, 0.95, 0.0];
const RODILLA: V3 = [0.36, 0.56, 0.0];
const TOBILLO: V3 = [0.36, 0.17, 0.0];
/// El eje de los cañones, el derecho, y la base de la antena.
const EJE: V3 = [0.285, 1.18, 0.05];
const ANTENITA: V3 = [0.06, 1.66, -0.5];

/// Lo que mide, frente a como está dibujado.
pub const TAMANO: f32 = 0.95;
/// Lo que se alargan el muslo y la espinilla: con las rodillas dobladas, le queda pata para la zancada.
const LARGA: f32 = 1.25;
/// Los largos de los huesos de una pata, del tobillo a la suela, y lo que se separan del centro la cadera y el pie.
pub const PATA: [f32; 2] = [
    (CADERA[1] - RODILLA[1]) * LARGA * TAMANO,
    (RODILLA[1] - TOBILLO[1]) * LARGA * TAMANO,
];
pub const SUELA: f32 = TOBILLO[1] * TAMANO;
pub const LADOS: [f32; 2] = [CADERA[0] * TAMANO, 0.39];
/// Lo demás, desde el centro de la cadera, mirando hacia -z y como está dibujado.
pub const EJE_DEL_CANON: V3 = [0.0, EJE[1] - CADERA[1], -EJE[2]];
pub const BASE_DE_ANTENA: V3 = [ANTENITA[0], ANTENITA[1] - CADERA[1], -ANTENITA[2]];
pub const TOBERA: V3 = [0.1, 0.05, 0.47];
/// Lo que se separa del centro cada cañón, y su boca, desde el eje.
pub const AL_LADO: f32 = EJE[0];
pub const BOCA: f32 = -1.0;

/// Las placas: lo que pierde con los impactos.
const FRENTE: usize = 0;
const DERECHA: usize = 1;
const IZQUIERDA: usize = 2;
const ATRAS: usize = 3;

/// Todas las piezas. Solo se hacen una vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        // Las patas, algo más gordas y más largas de como están dibujadas.
        let gordo = |hueso: usize, [x, y, z]: V3| {
            let retoques = [
                (MUSLO, [1.2, LARGA, 1.12], CADERA),
                (TIBIA, [1.22, LARGA, 1.15], RODILLA),
                (PIE, [1.18, 1.0, 1.18], TOBILLO),
            ];
            let suyo = (retoques.iter()).find(|r| hueso == r.0 || hueso == r.0 + 1);
            let Some((_, [a, larga, b], desde)) = suyo else {
                return [x, y, z];
            };
            [
                desde[0] + (x - desde[0]) * a,
                desde[1] + (y - desde[1]) * larga,
                z * b,
            ]
        };
        let mut o = Obra::con_huesos(estirado(), CADERA[1], 1.0, &gordo);
        casco(&mut o);
        cabina(&mut o);
        disco_de_arriba(&mut o);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            techo(&mut o, i, s);
            deposito(&mut o, i, s);
            canon(&mut o, i, s);
            pata(&mut o, i, s);
            pie(&mut o, i, s);
        }
        o.piezas
    })
}

/// Los huesos con las patas estiradas, como está dibujado.
fn estirado() -> [Hueso; HUESOS] {
    let en = |p: V3, s: f32| {
        let sitio = [s * p[0], p[1] - CADERA[1], -p[2]];
        (Ejes::rumbo(0.0), sitio)
    };
    let centro = [0.0, CADERA[1], 0.0];
    let mut huesos = [en(centro, 1.0); HUESOS];
    huesos[ANTENA] = en(ANTENITA, 1.0);
    for (i, s) in [1.0, -1.0].into_iter().enumerate() {
        for (hueso, punto) in [
            (FALDON, CADERA),
            (MUSLO, CADERA),
            (TIBIA, RODILLA),
            (PIE, TOBILLO),
            (BRAZO, EJE),
            (ANTEBRAZO, EJE),
        ] {
            huesos[hueso + i] = en(punto, s);
        }
    }
    huesos
}

/// Una sección de frente, a lo largo de z: medio ancho arriba y abajo, y las alturas.
fn corte(z: f32, [arriba, abajo]: P2, [y0, y1]: P2, k: f32) -> Vec<V3> {
    [
        [-abajo + k, y0],
        [abajo - k, y0],
        [abajo, y0 + k],
        [arriba, y1 - k],
        [arriba - k, y1],
        [-arriba + k, y1],
        [-arriba, y1 - k],
        [-abajo, y0 + k],
    ]
    .map(|[x, y]| [x, y, z])
    .to_vec()
}

/// El cuerpo: el casco inclinado, la panza con sus barras y sus faros, y la cadera.
fn casco(o: &mut Obra) {
    let q = Parte {
        hueso: TORSO,
        placa: FRENTE,
        s: 1.0,
    };
    let lado = Plano::lado([0.0; 3]);
    // La espina, oscura, que asoma entre las planchas.
    o.pon(
        q,
        Oscuro,
        chapa(
            &lado,
            &[
                [-0.36, 0.98],
                [0.34, 0.92],
                [0.44, 1.0],
                [0.22, 1.38],
                [-0.38, 1.4],
                [-0.44, 1.2],
            ],
            [-0.14, 0.14],
            0.015,
        ),
    );
    // La panza.
    o.pon(
        q,
        Blindaje,
        loft(&[
            Plano::arriba([0.0, 0.67, 0.02]).seccion(&octo([0.1, 0.13], [0.03, 0.03]), 0.0),
            Plano::arriba([0.0, 0.76, 0.03]).seccion(&octo([0.15, 0.2], [0.04, 0.04]), 0.0),
            Plano::arriba([0.0, 0.95, 0.02]).seccion(&octo([0.16, 0.25], [0.04, 0.04]), 0.0),
            Plano::arriba([0.0, 1.03, 0.0]).seccion(&octo([0.14, 0.24], [0.04, 0.04]), 0.0),
        ]),
    );
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::frente([0.0, 0.85, 0.255], -0.14),
            &octo([0.055, 0.07], [0.015, 0.015]),
            [-0.03, 0.012],
            0.006,
        ),
    );
    // El émbolo gordo de la barbilla.
    o.pon(
        q,
        Oscuro,
        cil([-0.1, 0.9, 0.36], [0.1, 0.9, 0.36], 0.05, 10),
    );
    o.fina(
        q,
        Oro,
        cil([-0.108, 0.9, 0.36], [0.108, 0.9, 0.36], 0.026, 8),
    );
    for y in [0.72, 0.86] {
        let z = 0.315;
        o.fina(q, Claro, cil([-0.09, y, z], [0.09, y, z], 0.009, 6));
    }
    // La trasera, con las toberas.
    o.pon(
        Parte { placa: ATRAS, ..q },
        Blindaje,
        chapa(
            &Plano::frente([0.0, 1.17, -0.41], -0.12),
            &octo([0.13, 0.13], [0.035, 0.035]),
            [-0.05, 0.05],
            0.012,
        ),
    );
    for k in 0..3 {
        let y = 1.13 + 0.035 * k as f32;
        o.fina(
            Parte { placa: ATRAS, ..q },
            Canon,
            caja([-0.07, 0.07], [y, y + 0.015], [-0.468, -0.45]),
        );
    }
    for s in [1.0, -1.0] {
        let q = Parte { s, ..q };
        // Las planchas de los costados, echadas hacia atrás, con una franja de color.
        o.pon(
            q,
            Blindaje,
            chapa(
                &lado,
                &[
                    [-0.1, 0.98],
                    [0.3, 0.95],
                    [0.35, 1.0],
                    [0.15, 1.34],
                    [-0.3, 1.36],
                    [-0.34, 1.2],
                ],
                [0.12, 0.17],
                0.012,
            ),
        );
        o.pon(
            q,
            Adorno,
            chapa(
                &lado,
                &[[0.0, 1.0], [0.07, 1.0], [-0.1, 1.33], [-0.17, 1.33]],
                [0.16, 0.18],
                0.005,
            ),
        );
        o.fina(
            q,
            Canon,
            chapa(
                &Plano::lado([0.168, 1.03, 0.19]),
                &octo([0.05, 0.02], [0.005, 0.005]),
                [0.0, 0.006],
                0.002,
            ),
        );
        // La chapa con ojal que sujeta la cabina.
        o.pon(
            q,
            Claro,
            chapa(
                &Plano::lado([0.17, 1.26, 0.2]),
                &[
                    [-0.05, -0.02],
                    [0.0, -0.075],
                    [0.065, 0.02],
                    [0.06, 0.055],
                    [-0.04, 0.05],
                ],
                [0.0, 0.018],
                0.005,
            ),
        );
        o.fina(
            q,
            Canon,
            disco([0.186, 1.27, 0.2], [0.191, 1.27, 0.2], 0.018, 8),
        );
        // El tambor del que sale la pata, y las aletas de detrás.
        o.pon(
            q,
            Oscuro,
            disco([0.14, 0.93, 0.0], [0.195, 0.93, 0.0], 0.12, 14),
        );
        o.pon(
            q,
            Blindaje,
            chapa(
                &Plano::lado([0.15, 1.02, -0.13]),
                &[
                    [-0.17, 0.0],
                    [-0.05, -0.06],
                    [0.14, 0.04],
                    [0.11, 0.09],
                    [-0.17, 0.09],
                ],
                [0.0, 0.05],
                0.01,
            ),
        );
        // Las barras de la panza y los faros.
        let barra: [V3; 4] = [
            [0.065, 0.97, 0.33],
            [0.065, 0.84, 0.32],
            [0.065, 0.7, 0.31],
            [0.045, 0.625, 0.17],
        ];
        for par in barra.windows(2) {
            o.pon(q, Claro, cil(par[0], par[1], 0.014, 6));
        }
        o.pon(
            q,
            Blindaje,
            bloque([0.08, 0.17], [0.6, 0.655], [0.05, 0.19], 0.008),
        );
        o.fina(q, Luz, caja([0.09, 0.16], [0.61, 0.645], [0.18, 0.194]));
        o.pon(
            Parte { placa: ATRAS, ..q },
            Oscuro,
            cil([0.1, 0.72, -0.1], [0.1, 0.7, -0.26], 0.026, 8),
        );
        o.pon(
            Parte { placa: ATRAS, ..q },
            Oscuro,
            torno(
                [0.1, 1.07, -0.36],
                [0.0, -0.8, -0.6],
                &[[0.0, 0.035], [0.04, 0.038], [0.11, 0.055]],
                10,
            ),
        );
        o.fina(
            Parte { placa: ATRAS, ..q },
            Canon,
            torno(
                [0.1, 1.07, -0.36],
                [0.0, -0.8, -0.6],
                &[[0.105, 0.045], [0.113, 0.044]],
                10,
            ),
        );
        // Lo que va de la cadera a la pata: no gira con el cuerpo.
        let q = Parte { hueso: PELVIS, ..q };
        o.pon(q, Oscuro, cil([0.0, 0.93, 0.0], [0.33, 0.95, 0.0], 0.05, 8));
        for z in [-0.06, 0.06] {
            o.fina(
                q,
                Oro,
                cil([0.18, 1.0, z], [0.31, 0.965, 0.8 * z], 0.016, 6),
            );
        }
        o.pon(
            q,
            Claro,
            bloque([0.2, 0.265], [0.86, 0.95], [-0.045, 0.045], 0.012),
        );
    }
}

/// La cabina: una cuña alta y estrecha, con la plancha de color delante y dos mirillas.
fn cabina(o: &mut Obra) {
    let q = Parte {
        hueso: TORSO,
        placa: FRENTE,
        s: 1.0,
    };
    o.pon(
        q,
        Blindaje,
        loft(&[
            corte(0.14, [0.1, 0.13], [1.02, 1.44], 0.02),
            corte(0.34, [0.1, 0.125], [1.03, 1.42], 0.02),
            corte(0.53, [0.085, 0.1], [1.04, 1.34], 0.02),
        ]),
    );
    let f = Plano::frente([0.0, 1.195, 0.535], 0.1);
    o.pon(
        q,
        Adorno,
        chapa(
            &f,
            &[
                [-0.082, -0.135],
                [0.082, -0.135],
                [0.088, 0.09],
                [0.06, 0.14],
                [-0.06, 0.14],
                [-0.088, 0.09],
            ],
            [-0.03, 0.022],
            0.008,
        ),
    );
    for y in [0.055, 0.02] {
        o.fina(
            q,
            Luz,
            disco(f.en([0.045, y], 0.018), f.en([0.045, y], 0.027), 0.012, 8),
        );
    }
    for x in [-0.03, 0.03] {
        o.fina(
            q,
            Claro,
            caja([x - 0.01, x + 0.01], [1.335, 1.35], [0.47, 0.525]),
        );
    }
    // El labio de abajo.
    o.pon(
        q,
        Claro,
        loft(&[
            corte(0.3, [0.13, 0.11], [0.93, 1.04], 0.015),
            corte(0.5, [0.125, 0.1], [0.955, 1.045], 0.015),
            corte(0.6, [0.1, 0.085], [0.99, 1.04], 0.012),
        ]),
    );
    o.fina(
        q,
        Oscuro,
        cil([-0.07, 1.05, 0.585], [0.07, 1.05, 0.585], 0.008, 6),
    );
    // La trampilla del techo y su asa.
    o.pon(
        q,
        Claro,
        bloque([-0.065, 0.065], [1.42, 1.455], [0.05, 0.33], 0.01),
    );
    o.fina(
        q,
        Adorno,
        bloque([-0.03, 0.03], [1.45, 1.462], [0.08, 0.28], 0.004),
    );
    for s in [1.0, -1.0] {
        let q = Parte { s, ..q };
        // El marco en diagonal, con la ventanilla detrás.
        for c in [
            [[0.5, 1.05], [0.5, 1.09], [0.34, 1.25], [0.3, 1.22]],
            [[0.34, 1.2], [0.34, 1.38], [0.3, 1.38], [0.3, 1.2]],
        ] {
            o.pon(
                q,
                Claro,
                chapa(&Plano::lado([0.0; 3]), &c, [0.09, 0.138], 0.006),
            );
        }
        o.fina(
            q,
            Canon,
            prisma(
                &Plano::lado_torcido([0.112, 1.29, 0.41], 0.05, 0.0),
                &[[-0.05, -0.03], [0.05, 0.03], [-0.045, 0.045]],
                [-0.03, 0.004],
            ),
        );
        // Los faros de las esquinas.
        o.pon(
            q,
            Oscuro,
            bloque([0.07, 0.115], [1.05, 1.095], [0.5, 0.565], 0.006),
        );
        o.fina(q, Luz, caja([0.078, 0.107], [1.058, 1.087], [0.56, 0.57]));
    }
}

/// El disco de detrás, sobre su cuello.
fn disco_de_arriba(o: &mut Obra) {
    let q = Parte {
        hueso: TORSO,
        placa: ATRAS,
        s: 1.0,
    };
    o.pon(
        q,
        Blindaje,
        bola([0.0, 1.4, -0.3], 0.1, [0.0, 1.0, 0.0], 12),
    );
    o.pon(
        q,
        Oscuro,
        cil([0.0, 1.42, -0.3], [0.0, 1.64, -0.38], 0.042, 10),
    );
    let n = unitario([0.0, 1.0, -0.28]);
    let en = |c: f32| suma([0.0, 1.65, -0.39], por(n, c));
    o.pon(q, Oscuro, disco(en(-0.03), en(0.03), 0.165, 20));
    o.pon(q, Blindaje, disco(en(0.012), en(0.05), 0.172, 20));
    o.pon(q, Blindaje, disco(en(-0.045), en(-0.014), 0.172, 20));
    o.fina(q, Adorno, disco(en(0.048), en(0.056), 0.09, 16));
    // El visor de delante.
    o.pon(
        q,
        Blindaje,
        bloque([-0.065, 0.065], [1.645, 1.765], [-0.28, -0.16], 0.02),
    );
    o.pon(
        q,
        Adorno,
        bloque([-0.045, 0.045], [1.665, 1.745], [-0.19, -0.145], 0.012),
    );
    o.fina(
        Parte { hueso: ANTENA, ..q },
        Claro,
        cil(ANTENITA, suma(ANTENITA, [0.0, 0.13, -0.02]), 0.007, 6),
    );
    o.fina(
        Parte { hueso: ANTENA, ..q },
        Oscuro,
        cil(ANTENITA, suma(ANTENITA, [0.0, 0.05, -0.008]), 0.013, 6),
    );
}

/// El carril y la caja de dos visores, a cada lado del techo.
fn techo(o: &mut Obra, i: usize, s: f32) {
    let q = Parte {
        hueso: TORSO,
        placa: [DERECHA, IZQUIERDA][i],
        s,
    };
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::lado([0.0; 3]),
            &[[0.2, 1.3], [0.2, 1.42], [-0.34, 1.49], [-0.36, 1.33]],
            [0.19, 0.23],
            0.008,
        ),
    );
    o.pon(
        q,
        Oscuro,
        chapa(
            &Plano::lado([0.0; 3]),
            &[[0.17, 1.33], [0.17, 1.39], [-0.33, 1.45], [-0.34, 1.33]],
            [0.09, 0.2],
            0.006,
        ),
    );
    o.pon(
        q,
        Claro,
        bloque([0.1, 0.235], [1.31, 1.425], [0.16, 0.22], 0.01),
    );
    o.fina(q, Adorno, caja([0.15, 0.19], [1.35, 1.385], [0.218, 0.224]));
    // La caja.
    o.pon(
        q,
        Oscuro,
        bloque([0.095, 0.235], [1.44, 1.615], [-0.24, 0.1], 0.01),
    );
    o.pon(
        q,
        Blindaje,
        bloque([0.08, 0.25], [1.61, 1.635], [-0.26, 0.13], 0.008),
    );
    o.fina(
        q,
        Claro,
        bloque([0.12, 0.21], [1.63, 1.643], [-0.18, 0.06], 0.004),
    );
    for k in 0..3 {
        let z = -0.15 + 0.08 * k as f32;
        o.fina(q, Canon, caja([0.234, 0.24], [1.45, 1.605], [z, z + 0.008]));
    }
    for y in [1.487, 1.567] {
        o.fina(
            q,
            Claro,
            disco([0.165, y, 0.09], [0.165, y, 0.112], 0.037, 12),
        );
        o.fina(
            q,
            Canon,
            disco([0.165, y, 0.1], [0.165, y, 0.116], 0.029, 12),
        );
    }
}

/// El depósito de un costado, con su cuna, y la ametralladora que lleva encima del brazo. Es de adorno.
fn deposito(o: &mut Obra, i: usize, s: f32) {
    let q = Parte {
        hueso: TORSO,
        placa: [DERECHA, IZQUIERDA][i],
        s,
    };
    // El brazo que lo sujeta.
    o.pon(
        q,
        Blindaje,
        bloque([0.2, 0.34], [1.3, 1.375], [-0.5, -0.08], 0.014),
    );
    o.pon(
        q,
        Oscuro,
        bloque([0.15, 0.4], [1.22, 1.32], [-0.38, -0.2], 0.014),
    );
    let eje = |z: f32, perfil: &[P2]| torno([0.47, 1.3, z], [0.0, 0.0, 1.0], perfil, 20);
    o.pon(
        q,
        Blindaje,
        eje(
            -0.54,
            &[
                [0.0, 0.1],
                [0.02, 0.135],
                [0.05, 0.145],
                [0.39, 0.145],
                [0.42, 0.13],
            ],
        ),
    );
    // La tapa de delante, de color, con su boca y sus nervios.
    o.pon(
        q,
        Adorno,
        eje(-0.135, &[[0.0, 0.146], [0.02, 0.146], [0.04, 0.12]]),
    );
    o.fina(q, Oro, eje(-0.1, &[[0.0, 0.034], [0.015, 0.03]]));
    o.fina(q, Canon, eje(-0.088, &[[0.0, 0.018], [0.006, 0.018]]));
    for k in 0..4 {
        let (sn, c) = (std::f32::consts::FRAC_PI_4 * (2 * k + 1) as f32).sin_cos();
        let en = |r: f32| [0.47 + r * c, 1.3 + r * sn, -0.096];
        o.fina(q, Adorno, cil(en(0.035), en(0.11), 0.007, 4));
    }
    for z in [-0.44, -0.34, -0.24] {
        o.fina(
            q,
            Claro,
            eje(
                z,
                &[[0.0, 0.145], [0.004, 0.151], [0.014, 0.151], [0.018, 0.145]],
            ),
        );
    }
    // La cuna, por debajo y por fuera.
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::lado_torcido([0.57, 1.2, -0.33], -0.75, 0.0),
            &octo([0.2, 0.06], [0.015, 0.03]),
            [0.0, 0.022],
            0.006,
        ),
    );
    for z in [-0.48, -0.18] {
        let p = Plano::lado_torcido([0.57, 1.2, z], -0.75, 0.0);
        o.fina(
            q,
            Oscuro,
            disco(p.en([0.0, 0.0], 0.02), p.en([0.0, 0.0], 0.028), 0.012, 6),
        );
    }
    // La ametralladora.
    o.pon(
        q,
        Oscuro,
        bloque([0.255, 0.305], [1.37, 1.43], [-0.3, 0.06], 0.01),
    );
    o.pon(
        q,
        Claro,
        bloque([0.25, 0.31], [1.37, 1.42], [0.0, 0.1], 0.01),
    );
    o.pon(
        q,
        Oscuro,
        cil([0.28, 1.395, 0.09], [0.28, 1.395, 0.18], 0.017, 8),
    );
}

/// Un cañón largo, con su cuerpo, su cargador y su freno de boca. El tubo va aparte, que retrocede.
fn canon(o: &mut Obra, i: usize, s: f32) {
    let q = Parte {
        hueso: BRAZO + i,
        placa: [DERECHA, IZQUIERDA][i],
        s,
    };
    let [x, y, _] = EJE;
    o.pon(q, Oscuro, cil([0.15, y, 0.03], [x, y, 0.03], 0.04, 10));
    // El cuerpo, en dos planchas con el cerrojo en medio.
    o.pon(
        q,
        Oscuro,
        bloque(
            [x - 0.03, x + 0.03],
            [y - 0.03, y + 0.045],
            [-0.14, 0.42],
            0.01,
        ),
    );
    o.pon(
        q,
        Blindaje,
        chapa(
            &Plano::lado([x, y, 0.0]),
            &[
                [-0.12, -0.02],
                [0.0, -0.04],
                [0.39, -0.03],
                [0.39, 0.03],
                [0.33, 0.055],
                [-0.12, 0.045],
            ],
            [-0.042, 0.042],
            0.008,
        ),
    );
    o.fina(
        q,
        Claro,
        bloque(
            [x - 0.02, x + 0.02],
            [y + 0.05, y + 0.068],
            [-0.05, 0.32],
            0.005,
        ),
    );
    o.fina(
        q,
        Adorno,
        chapa(
            &Plano::lado([x + 0.04, y + 0.008, 0.15]),
            &octo([0.12, 0.018], [0.012, 0.012]),
            [0.0, 0.01],
            0.003,
        ),
    );
    // El motor y el cargador, por debajo.
    o.pon(
        q,
        Blindaje,
        cil([x, y - 0.07, -0.02], [x, y - 0.07, 0.25], 0.04, 10),
    );
    o.pon(
        q,
        Oscuro,
        disco([x, y - 0.07, -0.07], [x, y - 0.07, -0.01], 0.042, 10),
    );
    o.pon(
        q,
        Claro,
        bloque(
            [x - 0.045, x + 0.045],
            [y - 0.15, y - 0.06],
            [0.16, 0.32],
            0.01,
        ),
    );
    o.pon(
        q,
        Oscuro,
        bloque(
            [x - 0.035, x + 0.035],
            [y - 0.13, y + 0.04],
            [0.38, 0.44],
            0.012,
        ),
    );
    o.pon(
        q,
        Oro,
        disco([x, y - 0.095, 0.42], [x, y - 0.095, 0.475], 0.032, 10),
    );
    o.fina(
        q,
        Oscuro,
        cil([x, y - 0.035, 0.42], [x, y - 0.035, 0.72], 0.011, 6),
    );
    // El tubo.
    let q = Parte {
        hueso: ANTEBRAZO + i,
        ..q
    };
    let eje = |z: f32, perfil: &[P2]| torno([x, y, z], [0.0, 0.0, 1.0], perfil, 12);
    o.pon(q, Oscuro, eje(0.36, &[[0.0, 0.026], [0.52, 0.022]]));
    o.pon(
        q,
        Oscuro,
        eje(
            0.6,
            &[[0.0, 0.026], [0.015, 0.034], [0.17, 0.034], [0.18, 0.026]],
        ),
    );
    o.pon(
        q,
        Boca,
        bloque(
            [x - 0.036, x + 0.036],
            [y - 0.036, y + 0.036],
            [0.86, 1.01],
            0.014,
        ),
    );
    for lado in [-1.0, 1.0] {
        let x = x + 0.036 * lado;
        o.fina(
            q,
            Canon,
            caja([x - 0.003, x + 0.003], [y - 0.01, y + 0.01], [0.89, 0.97]),
        );
    }
    o.pon(q, Boca, eje(1.0, &[[0.0, 0.026], [0.05, 0.026]]));
    o.fina(q, Canon, eje(1.045, &[[0.0, 0.016], [0.007, 0.016]]));
}

fn pata(o: &mut Obra, i: usize, s: f32) {
    let q = Parte {
        hueso: MUSLO + i,
        placa: [DERECHA, IZQUIERDA][i],
        s,
    };
    let [x, ..] = CADERA;
    // El muslo: un cajón facetado, con la tapa redonda por dentro y una celosía por fuera.
    o.pon(
        q,
        Blindaje,
        disco([0.285, 0.95, 0.0], [0.325, 0.95, 0.0], 0.09, 14),
    );
    o.pon(
        q,
        Oscuro,
        cil([x + 0.01, 0.95, 0.0], [x, 0.56, 0.0], 0.045, 8),
    );
    let lado = Plano::lado([x, 0.0, 0.0]);
    o.pon(
        q,
        Blindaje,
        chapa(
            &lado,
            &[
                [-0.09, 0.69],
                [0.05, 0.71],
                [0.115, 0.83],
                [0.115, 0.97],
                [0.06, 1.05],
                [-0.05, 1.05],
                [-0.15, 0.89],
                [-0.15, 0.76],
            ],
            [-0.05, 0.1],
            0.022,
        ),
    );
    let f = Plano::frente([x + 0.025, 0.905, 0.112], 0.0);
    o.pon(
        q,
        Adorno,
        chapa(
            &f,
            &octo([0.06, 0.062], [0.012, 0.012]),
            [-0.02, 0.014],
            0.006,
        ),
    );
    for a in [-0.045, 0.045] {
        for b in [-0.047, 0.047] {
            o.fina(
                q,
                Claro,
                disco(f.en([a, b], 0.01), f.en([a, b], 0.018), 0.007, 6),
            );
        }
    }
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::frente([x + 0.025, 0.755, 0.085], -0.48),
            &octo([0.05, 0.05], [0.01, 0.014]),
            [-0.03, 0.014],
            0.006,
        ),
    );
    for c in [
        [[-0.1, 0.77], [0.0, 0.77], [-0.1, 0.86]],
        [[0.03, 0.79], [0.03, 0.88], [-0.07, 0.88]],
    ] {
        o.fina(q, Canon, prisma(&lado, &c, [0.08, 0.103]));
    }
    for k in 0..3 {
        let z = -0.02 + 0.022 * k as f32;
        o.fina(
            q,
            Canon,
            prisma(
                &lado,
                &[
                    [z, 0.93],
                    [z + 0.006, 0.93],
                    [z + 0.026, 0.985],
                    [z + 0.02, 0.985],
                ],
                [0.09, 0.102],
            ),
        );
    }
    for x in [x - 0.02, x + 0.05] {
        o.fina(q, Canon, caja([x, x + 0.016], [1.0, 1.054], [0.03, 0.075]));
    }
    // La tapa de detrás y los émbolos.
    o.pon(
        q,
        Claro,
        disco(
            [x - 0.02, 0.69, -0.085],
            [x + 0.07, 0.69, -0.085],
            0.055,
            12,
        ),
    );
    o.pon(
        q,
        Oscuro,
        cil([x + 0.02, 0.76, 0.06], [x + 0.005, 0.64, 0.055], 0.027, 8),
    );
    o.pon(
        q,
        Oro,
        cil([x + 0.005, 0.66, 0.055], [x, 0.56, 0.05], 0.016, 8),
    );

    // La rodilla y la espinilla: dos largueros con la plancha delante.
    let q = Parte {
        hueso: TIBIA + i,
        ..q
    };
    o.pon(
        q,
        Oscuro,
        disco([x - 0.07, 0.56, 0.0], [x + 0.07, 0.56, 0.0], 0.06, 12),
    );
    o.fina(
        q,
        Oro,
        disco([x - 0.078, 0.56, 0.0], [x + 0.078, 0.56, 0.0], 0.028, 8),
    );
    o.pon(
        q,
        Oscuro,
        loft(&[
            Plano::arriba([x, 0.17, 0.0]).seccion(&octo([0.03, 0.035], [0.008, 0.008]), 0.0),
            Plano::arriba([x, 0.34, -0.01]).seccion(&octo([0.045, 0.05], [0.01, 0.01]), 0.0),
            Plano::arriba([x, 0.55, -0.005]).seccion(&octo([0.045, 0.045], [0.01, 0.01]), 0.0),
        ]),
    );
    for a in [-1.0, 1.0] {
        let c = x + 0.062 * a;
        o.pon(
            q,
            Blindaje,
            chapa(
                &Plano::lado([c, 0.0, 0.0]),
                &[
                    [-0.01, 0.23],
                    [0.05, 0.24],
                    [0.075, 0.32],
                    [0.07, 0.43],
                    [-0.01, 0.55],
                    [-0.07, 0.55],
                    [-0.075, 0.4],
                ],
                [-0.016, 0.016],
                0.006,
            ),
        );
        o.fina(
            q,
            Canon,
            prisma(
                &Plano::lado([c, 0.0, 0.0]),
                &[[-0.06, 0.42], [-0.02, 0.42], [-0.05, 0.5]],
                [-0.0175, 0.0175],
            ),
        );
        o.fina(
            q,
            Claro,
            disco([c - 0.02, 0.29, 0.03], [c + 0.02, 0.29, 0.03], 0.02, 8),
        );
    }
    o.pon(
        q,
        Claro,
        chapa(
            &Plano::frente([x, 0.39, 0.075], 0.12),
            &octo([0.046, 0.07], [0.01, 0.01]),
            [-0.03, 0.014],
            0.006,
        ),
    );
    o.fina(
        q,
        Adorno,
        chapa(
            &Plano::frente([x, 0.445, 0.07], 0.12),
            &octo([0.032, 0.01], [0.003, 0.003]),
            [0.0, 0.017],
            0.002,
        ),
    );
    // Los eslabones de debajo.
    for k in 0..3 {
        let y = 0.215 + 0.034 * k as f32;
        o.fina(
            q,
            if k == 1 { Oro } else { Claro },
            bloque([x - 0.028, x + 0.028], [y, y + 0.028], [0.02, 0.066], 0.005),
        );
    }
    o.fina(
        q,
        Oscuro,
        cil([x - 0.06, 0.305, 0.07], [x + 0.06, 0.305, 0.07], 0.01, 6),
    );
}

/// El pie: una plancha con la puntera articulada y tres garras, a los lados y detrás.
fn pie(o: &mut Obra, i: usize, s: f32) {
    let q = Parte {
        hueso: PIE + i,
        placa: [DERECHA, IZQUIERDA][i],
        s,
    };
    let [x, ..] = TOBILLO;
    o.pon(
        q,
        Oscuro,
        disco([x - 0.055, 0.17, 0.0], [x + 0.055, 0.17, 0.0], 0.045, 10),
    );
    o.pon(
        q,
        Oscuro,
        loft(&[
            Plano::arriba([x, 0.025, 0.0]).seccion(&octo([0.085, 0.085], [0.03, 0.03]), 0.0),
            Plano::arriba([x, 0.08, 0.0]).seccion(&octo([0.075, 0.075], [0.03, 0.03]), 0.0),
            Plano::arriba([x, 0.16, 0.0]).seccion(&octo([0.035, 0.035], [0.01, 0.01]), 0.0),
        ]),
    );
    // La suela y la puntera, con la plancha de color por encima.
    o.pon(
        q,
        Oscuro,
        chapa(
            &Plano::arriba([x, 0.0, 0.0]),
            &[
                [-0.05, 0.22],
                [-0.095, 0.1],
                [-0.08, -0.08],
                [0.08, -0.08],
                [0.095, 0.1],
                [0.05, 0.22],
            ],
            [0.0, 0.03],
            0.008,
        ),
    );
    let f = Plano::frente([x, 0.095, 0.115], 0.75);
    o.pon(
        q,
        Adorno,
        chapa(
            &f,
            &[
                [-0.055, -0.075],
                [0.055, -0.075],
                [0.05, -0.04],
                [0.03, 0.08],
                [-0.03, 0.08],
                [-0.05, -0.04],
            ],
            [-0.018, 0.012],
            0.006,
        ),
    );
    o.pon(
        q,
        Oscuro,
        cil([x - 0.06, 0.05, 0.165], [x + 0.06, 0.05, 0.165], 0.022, 8),
    );
    for a in [-0.032, 0.032] {
        o.fina(
            q,
            Claro,
            disco([x + a, 0.028, 0.195], [x + a, 0.044, 0.195], 0.014, 8),
        );
    }
    // Las garras: se dibujan hacia delante y se giran.
    for giro in [1.35, -1.35, std::f32::consts::PI] {
        let (sn, c) = f32::sin_cos(giro);
        let gira = |cara: Vec<V3>| -> Vec<V3> {
            (cara.iter())
                .map(|[a, y, z]| [x + a * c + z * sn, *y, z * c - a * sn])
                .collect()
        };
        let pon = |o: &mut Obra, tono, trozo: Poligonos, fina: bool| {
            let trozo = trozo.into_iter().map(gira).collect();
            if fina {
                o.fina(q, tono, trozo)
            } else {
                o.pon(q, tono, trozo)
            }
        };
        let perfil = [
            [0.05, 0.05],
            [0.17, 0.0],
            [0.185, 0.0],
            [0.18, 0.05],
            [0.1, 0.1],
            [0.05, 0.1],
        ];
        for a in [-0.03, 0.03] {
            pon(
                o,
                Oscuro,
                chapa(&Plano::lado([a, 0.0, 0.0]), &perfil, [-0.017, 0.017], 0.005),
                false,
            );
        }
        pon(
            o,
            Claro,
            cil([-0.052, 0.07, 0.085], [0.052, 0.07, 0.085], 0.015, 8),
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_piezas_del_ligero_miden_lo_que_dicen_y_no_son_demasiadas() {
        let (mut todos, mut de_lejos, mut punta) = (0, 0, 0f32);
        let mut vistas = [false; 4];
        for pieza in piezas() {
            let hay = pieza.triangulos.len();
            todos += hay;
            de_lejos += if pieza.fina { 0 } else { hay };
            assert!(pieza.hueso < HUESOS);
            vistas[pieza.placa] = true;
            for p in pieza.triangulos.iter().flat_map(|t| t.0) {
                assert!(p.iter().all(|n| n.is_finite()));
                if pieza.hueso == ANTEBRAZO || pieza.hueso == ANTEBRAZO + 1 {
                    punta = punta.min(p[2]);
                }
            }
        }
        assert!(todos < 17_000 && de_lejos < 11_000, "{todos} {de_lejos}");
        assert_eq!(vistas, [true; 4]);
        assert!((punta - BOCA).abs() < 0.01, "{punta}");
    }
}
