//! La Dagger: una cabina de burbuja entre dos hojas verticales, dos motores colgados con su blindaje encima, y un
//! cañón largo a un solo lado. Mira hacia -z, y +x es su derecha. Se dibuja maciza, como los mechas.

use super::piezas::*;
use crate::mates::*;
use crate::mecha::piezas::unir;
use crate::solido::Forma;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Los tonos, en el orden de `tonos`.
const BLANCO: usize = 0;
/// El del blindaje, que se puede cambiar.
const ACENTO: usize = 1;
const GRIS: usize = 2;
const NEGRO: usize = 3;
const CLARO: usize = 4;
const LUZ: usize = 5;
const HIERRO: usize = 6;
const PARDO: usize = 7;

/// Las placas: lo que pierde con los impactos. Las que van a pares son la de la derecha y, después, la otra.
pub const CABINA: usize = 0;
const CUERPO: usize = 1;
const HOJAS: usize = 2;
const MOTORES: usize = 4;
const COLAS: usize = 6;
const BLINDAJES: usize = 8;
const CANON_LARGO: usize = 10;
const CANON_CORTO: usize = 11;

/// Lo que mide la cabina a lo largo, a lo ancho y a lo alto, de lo que mediría en la referencia: así ocupa la
/// cuarta parte.
const ENCOGE: f32 = 0.63;
/// Media altura de la cabina sin encoger.
const MEDIA_CABINA: f32 = 0.214;
/// El centro de cada motor.
const MOTOR: [f32; 2] = [0.385, -0.25];

/// Una hoja, por alturas: su filo de delante, el de detrás y su medio grueso.
fn hoja(s: f32) -> Trozo {
    let corte = |[y, d, t, g]: [f32; 4], delante: f32| -> Vec<V3> {
        let (c, y1) = (t - d, y + delante);
        [
            [0.006, y1, d],
            [g, y + delante * 0.7, d + 0.24 * c],
            [0.55 * g, y, t],
            [-0.55 * g, y, t],
            [-g, y + delante * 0.7, d + 0.24 * c],
            [-0.006, y1, d],
        ]
        .map(|[x, y, z]| [x, s * y, z])
        .to_vec()
    };
    caras(
        BLANCO,
        unir(
            corte([0.345, -0.25, 0.37, 0.042], -0.01),
            corte([1.02, -0.37, -0.2, 0.016], 0.045),
        ),
    )
}

/// El blindaje de un motor, en su sitio: el lomo plano, sus dos faldones, el emblema y sus soportes.
fn blindaje(lado: f32) -> Vec<Trozo> {
    let abajo = [
        [-0.075, -0.255],
        [0.075, -0.255],
        [0.115, -0.1],
        [0.12, 0.09],
        [0.075, 0.215],
        [-0.075, 0.215],
        [-0.135, 0.09],
        [-0.125, -0.1],
    ];
    let arriba = [
        [-0.071, -0.252],
        [0.071, -0.252],
        [0.074, -0.1],
        [0.074, 0.1],
        [0.068, 0.2],
        [-0.068, 0.2],
        [-0.074, 0.1],
        [-0.074, -0.1],
    ];
    let en = |p: &[[f32; 2]], y: f32| p.iter().map(|[x, z]| [*x, y, *z]).collect::<Vec<V3>>();
    // El lomo baja hacia el morro.
    let cima: Vec<V3> = arriba
        .iter()
        .map(|[x, z]| {
            [
                *x,
                if *z < -0.2 {
                    0.022
                } else if *z > 0.15 {
                    0.05
                } else {
                    0.062
                },
                *z,
            ]
        })
        .collect();
    let mut p = vec![
        caras(ACENTO, unir(en(&abajo, 0.0), cima)),
        caras(
            NEGRO,
            unir(
                en(&abajo.map(|[x, z]| [x * 0.85, z * 0.85]), -0.03),
                en(&abajo.map(|[x, z]| [x * 0.9, z * 0.9]), 0.0),
            ),
        ),
    ];
    // Lo pintado, un poco por encima: un escudo, tres rayas y una placa.
    let alto = |z: f32| {
        if z < -0.1 {
            0.022 + (z + 0.252) / 0.152 * 0.04
        } else if z > 0.1 {
            0.062 - (z - 0.1) * 0.12
        } else {
            0.062
        }
    };
    let tinta = if lado > 0.0 { BLANCO } else { NEGRO };
    let mut pinta = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]| {
        let v = [a, b, c, d].map(|[x, z]| [x, alto(z) + 0.004, z]);
        for mut t in [[v[0], v[1], v[2]], [v[0], v[2], v[3]]] {
            if vectorial(resta(t[1], t[0]), resta(t[2], t[0]))[1] < 0.0 {
                t.swap(1, 2);
            }
            p.push((tinta, vec![(t, [true; 3], None)]));
        }
    };
    let escudo = [
        [-0.05, 0.03],
        [0.05, 0.03],
        [0.05, -0.05],
        [0.0, -0.095],
        [-0.05, -0.05],
    ];
    for i in 0..5 {
        let (a, b) = (escudo[i], escudo[(i + 1) % 5]);
        let d = |[x, z]: [f32; 2]| [x * 0.78, (z + 0.03) * 0.78 - 0.03];
        pinta(a, b, d(b), d(a));
    }
    pinta(
        [-0.02, 0.005],
        [-0.008, 0.012],
        [0.024, -0.05],
        [0.012, -0.057],
    );
    pinta(
        [0.02, 0.005],
        [0.008, 0.012],
        [-0.024, -0.05],
        [-0.012, -0.057],
    );
    for x in [-0.045, -0.015, 0.015, 0.045] {
        pinta(
            [x - 0.009, 0.06],
            [x + 0.009, 0.06],
            [x + 0.009, 0.068],
            [x - 0.009, 0.068],
        );
    }
    pinta([-0.05, 0.12], [0.05, 0.12], [0.05, 0.15], [-0.05, 0.15]);
    // Los soportes, en cruz.
    for [x, z] in [[-0.07, -0.21], [0.07, -0.21], [-0.07, 0.15], [0.07, 0.15]] {
        p.push(barra(CLARO, [x, 0.0, z], [x, -0.1, z], 0.0085));
        p.push(barra(
            CLARO,
            [x - 0.045, -0.055, z],
            [x + 0.045, -0.055, z],
            0.0075,
        ));
    }
    // Inclinado hacia fuera y algo hacia delante.
    let g = Giro::new([1.0, 0.0, 0.0], (-7f32).to_radians())
        .luego(Giro::new([0.0, 0.0, 1.0], (-33f32).to_radians()));
    p.iter()
        .map(|p| {
            mover(
                p,
                |v| suma([0.36, 0.055, -0.02], g.girar(v)),
                |n| g.girar(n),
            )
        })
        .collect()
}

/// Lo de un lado, como el de la derecha: la placa, si es un detalle, y sus trozos.
fn lado(signo: f32) -> Vec<(usize, bool, Vec<Trozo>)> {
    let c = MOTOR;
    let [x, y] = c;
    let aletas = (0..5).map(|i| {
        let z = -0.03 - 0.028 * i as f32;
        caja(GRIS, [x + 0.13, y - 0.1, z], [x + 0.2, y - 0.03, z + 0.016])
    });
    let deposito = redondo(
        CLARO,
        [[x + 0.165, y - 0.055, 0.25], [x + 0.165, y - 0.055, 0.0]],
        12,
        &[[0.0, 0.015], [0.12, 0.034], [0.75, 0.036], [1.0, 0.03]],
        1.0,
        [true, true],
    );
    let base = caja(
        CLARO,
        [x + 0.13, y - 0.11, -0.17],
        [x + 0.17, y - 0.03, 0.02],
    );
    let mut blindaje = blindaje(signo);
    // El blindaje y su forro; lo demás es lo pintado y los soportes.
    let pintado = blindaje.split_off(2);
    vec![
        (
            MOTORES,
            false,
            vec![
                tubo(
                    BLANCO,
                    c,
                    20,
                    &[[-0.25, 0.148], [-0.22, 0.158], [0.0, 0.163], [0.02, 0.1625]],
                ),
                tubo(
                    GRIS,
                    c,
                    20,
                    &[[-0.47, 0.078], [-0.36, 0.115], [-0.24, 0.145]],
                ),
                aro(BLANCO, [x, y, -0.4715], [0.069, 0.079]),
                tubo(NEGRO, c, 18, &[[-0.471, 0.07], [-0.465, 0.07]]),
            ],
        ),
        (
            MOTORES,
            true,
            vec![aro(BLANCO, [x, y, -0.474], [0.013, 0.021])],
        ),
        (
            COLAS,
            false,
            vec![
                tubo(BLANCO, c, 20, &[[0.02, 0.1625], [0.215, 0.157]]),
                tubo(CLARO, c, 20, &[[0.21, 0.152], [0.32, 0.145], [0.37, 0.12]]),
                tubo(HIERRO, c, 16, &[[0.37, 0.095], [0.41, 0.085]]),
                tubo(LUZ, c, 16, &[[0.41, 0.07], [0.414, 0.07]]),
                deposito,
                base,
            ],
        ),
        (
            COLAS,
            true,
            aletas
                .chain([caja(
                    HIERRO,
                    [x - 0.02, y + 0.14, 0.24],
                    [x + 0.03, y + 0.152, 0.275],
                )])
                .collect(),
        ),
        (BLINDAJES, false, blindaje),
        (BLINDAJES, true, pintado),
        (
            CUERPO,
            false,
            vec![
                // Lo que une el motor al cuerpo.
                viga(
                    NEGRO,
                    [0.08, -0.03, 0.08],
                    [0.31, -0.17, 0.08],
                    [0.055, 0.12],
                ),
                viga(NEGRO, [0.1, 0.08, 0.1], [0.33, 0.0, 0.05], [0.025, 0.09]),
                barra(HIERRO, [0.12, -0.13, -0.1], [0.28, -0.215, -0.1], 0.047),
                // La rueda de detrás de la cabina.
                tubo(
                    NEGRO,
                    [0.175, 0.105],
                    16,
                    &[[0.06, 0.055], [0.075, 0.073], [0.12, 0.073], [0.135, 0.055]],
                ),
            ],
        ),
        (
            CUERPO,
            true,
            vec![
                barra(NEGRO, [0.17, -0.155, -0.1], [0.2, -0.171, -0.1], 0.055),
                viga(
                    HIERRO,
                    [0.13, -0.07, -0.13],
                    [0.17, -0.15, -0.13],
                    [0.045, 0.03],
                ),
                barra(CLARO, [0.14, -0.02, -0.02], [0.27, -0.05, -0.04], 0.012),
                aro(HIERRO, [0.175, 0.105, 0.0585], [0.02, 0.032]),
            ],
        ),
        (
            CUERPO,
            true,
            // Los focos de lo alto.
            [
                tubo(CLARO, [0.085, 0.245], 14, &[[-0.23, 0.033], [-0.18, 0.033]]),
                aro(GRIS, [0.085, 0.245, -0.232], [0.012, 0.02]),
                tubo(CLARO, [0.105, 0.28], 14, &[[-0.03, 0.03], [0.02, 0.03]]),
                barra(NEGRO, [0.06, 0.245, -0.19], [0.06, 0.285, 0.02], 0.02),
            ]
            .iter()
            .map(|t| arrimar(t, 1.0))
            .collect(),
        ),
    ]
}

/// Lo que se dibuja, menos el cristal de la burbuja.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    // Un corte de ocho lados: medio ancho, medio alto, lo que se corta y su z.
    let ocho = |a: f32, b: f32, c: f32, z: f32| -> Vec<V3> {
        let d = a - 0.8 * c;
        [
            [a, b - c],
            [d, b],
            [-d, b],
            [-a, b - c],
            [-a, c - b],
            [-d, -b],
            [d, -b],
            [a, c - b],
        ]
        .map(|[x, y]| [x, y, z])
        .to_vec()
    };
    let mut todo: Vec<(usize, bool, Vec<Trozo>)> = Vec::new();
    let cabina = [
        // La caja blanca, que por detrás es algo más estrecha, y lo que hay tras ella.
        caras(
            BLANCO,
            unir(
                ocho(0.136, 0.214, 0.055, -0.29),
                ocho(0.142, 0.218, 0.07, -0.06),
            ),
        ),
        caras(
            BLANCO,
            unir(ocho(0.142, 0.218, 0.07, -0.06), ocho(0.15, 0.2, 0.08, 0.06)),
        ),
        // El fondo de la burbuja y su reborde.
        redondo(
            PARDO,
            [[0.0, 0.0, -0.292], [0.0, 0.0, -0.295]],
            24,
            &[[0.0, 0.124], [1.0, 0.124]],
            1.64,
            [false, true],
        ),
        redondo(
            GRIS,
            [[0.0, 0.0, -0.29], [0.0, 0.0, -0.3]],
            24,
            &[[0.0, 0.131], [1.0, 0.129]],
            1.61,
            [false, false],
        ),
    ];
    todo.push((CABINA, false, cabina.iter().map(encoger).collect()));
    todo.push((CABINA, true, piloto().iter().map(encoger).collect()));
    todo.push((
        CUERPO,
        false,
        vec![
            caras(
                NEGRO,
                unir(ocho(0.09, 0.13, 0.04, -0.16), ocho(0.12, 0.17, 0.06, 0.08)),
            ),
            caras(
                HIERRO,
                unir(ocho(0.11, 0.15, 0.06, 0.07), ocho(0.09, 0.12, 0.05, 0.3)),
            ),
            caras(
                NEGRO,
                unir(ocho(0.085, 0.11, 0.05, 0.3), ocho(0.06, 0.07, 0.03, 0.36)),
            ),
        ],
    ));
    let encima = [
        // La capota, y lo que sujeta la hoja de arriba.
        caras(
            HIERRO,
            unir(
                vec![
                    [-0.066, 0.205, -0.275],
                    [0.066, 0.205, -0.275],
                    [0.058, 0.25, -0.265],
                    [-0.058, 0.25, -0.265],
                ],
                vec![
                    [-0.045, 0.205, 0.0],
                    [0.045, 0.205, 0.0],
                    [0.036, 0.345, -0.05],
                    [-0.036, 0.345, -0.05],
                ],
            ),
        ),
        caja(NEGRO, [-0.038, 0.222, -0.279], [0.038, 0.24, -0.26]),
        caja(NEGRO, [-0.05, 0.2, -0.12], [0.05, 0.345, 0.17]),
        redondo(
            HIERRO,
            [[0.0, 0.29, 0.1], [0.0, 0.355, 0.1]],
            12,
            &[[0.0, 0.055], [1.0, 0.055]],
            1.0,
            [true, true],
        ),
    ];
    todo.push((
        CUERPO,
        false,
        encima.iter().map(|t| arrimar(t, 1.0)).collect(),
    ));
    let debajo = [
        redondo(
            NEGRO,
            [[0.0, -0.2, -0.05], [0.0, -0.36, -0.05]],
            16,
            &[[0.0, 0.075], [0.45, 0.075], [0.5, 0.066], [1.0, 0.064]],
            1.0,
            [true, true],
        ),
        caja(NEGRO, [-0.05, -0.345, 0.0], [0.05, -0.2, 0.17]),
        caja(HIERRO, [-0.055, -0.262, -0.29], [0.055, -0.212, -0.1]),
        barra(CLARO, [-0.06, -0.24, -0.297], [0.06, -0.24, -0.297], 0.01),
    ];
    todo.push((
        CUERPO,
        false,
        debajo.iter().map(|t| arrimar(t, -1.0)).collect(),
    ));
    for (i, s) in [1.0, -1.0].into_iter().enumerate() {
        todo.push((HOJAS + i, false, vec![arrimar(&hoja(s), s)]));
    }
    // El cañón corto y redondo de la derecha, y una pistola junto a la cabina.
    let corto = [0.135, -0.335];
    todo.push((
        CANON_CORTO,
        false,
        vec![
            tubo(
                NEGRO,
                corto,
                18,
                &[
                    [-0.27, 0.04],
                    [-0.255, 0.063],
                    [-0.215, 0.066],
                    [-0.18, 0.05],
                    [0.05, 0.035],
                ],
            ),
            viga(
                NEGRO,
                [0.03, -0.19, -0.08],
                [0.14, -0.29, -0.08],
                [0.05, 0.06],
            ),
        ],
    ));
    todo.push((
        CANON_CORTO,
        true,
        vec![
            aro(CLARO, [corto[0], corto[1], -0.2715], [0.018, 0.028]),
            caja(CLARO, [0.122, -0.275, -0.24], [0.148, -0.2, -0.22]),
            barra(NEGRO, [-0.09, -0.2, -0.1], [-0.11, -0.235, -0.36], 0.018),
            barra(
                CLARO,
                [-0.11, -0.235, -0.36],
                [-0.1105, -0.2355, -0.37],
                0.016,
            ),
        ],
    ));
    // El largo de la izquierda: blanco, del color del blindaje, y el tubo con sus anillos.
    let largo = [-0.2, -0.37];
    let anillo = |[z, r, l]: [f32; 3]| tubo(NEGRO, largo, 14, &[[z, r], [z + l, r]]);
    todo.push((
        CANON_LARGO,
        false,
        vec![
            tubo(
                BLANCO,
                largo,
                18,
                &[[-0.27, 0.07], [-0.02, 0.07], [0.07, 0.05]],
            ),
            tubo(
                ACENTO,
                largo,
                18,
                &[
                    [-0.45, 0.036],
                    [-0.4, 0.054],
                    [-0.34, 0.066],
                    [-0.285, 0.069],
                ],
            ),
            tubo(NEGRO, largo, 14, &[[-0.78, 0.025], [-0.45, 0.031]]),
            anillo([-0.8, 0.035, 0.045]),
            viga(
                NEGRO,
                [-0.04, -0.19, -0.1],
                [-0.2, -0.3, -0.1],
                [0.03, 0.06],
            ),
        ],
    ));
    todo.push((
        CANON_LARGO,
        true,
        vec![
            tubo(HIERRO, largo, 18, &[[-0.285, 0.0695], [-0.27, 0.0695]]),
            anillo([-0.735, 0.032, 0.025]),
            anillo([-0.6, 0.036, 0.09]),
            anillo([-0.485, 0.038, 0.03]),
            aro(CLARO, [largo[0], largo[1], -0.8015], [0.018, 0.026]),
            caja(NEGRO, [-0.23, -0.31, -0.2], [-0.17, -0.285, -0.02]),
        ],
    ));
    for (placa, fina, trozos) in lado(1.0) {
        todo.push((placa, fina, trozos));
    }
    for (placa, fina, trozos) in lado(-1.0) {
        // El cuerpo es uno para los dos lados.
        let suya = if placa == CUERPO { placa } else { placa + 1 };
        todo.push((suya, fina, trozos.iter().map(espejo).collect()));
    }
    (todo.into_iter())
        .flat_map(|(placa, fina, trozos)| {
            trozos.into_iter().map(move |(tono, triangulos)| Pieza {
                placa,
                tono,
                fina,
                triangulos,
            })
        })
        .collect()
}

/// El piloto y lo que tiene delante, dentro de la burbuja.
fn piloto() -> Vec<Trozo> {
    let trozos = [
        caja(NEGRO, [-0.06, -0.1, -0.31], [0.06, 0.13, -0.29]),
        caja(BLANCO, [-0.048, -0.045, -0.35], [0.048, 0.045, -0.3]),
        caja(NEGRO, [-0.02, -0.025, -0.356], [0.02, 0.02, -0.345]),
        caja(ACENTO, [-0.045, 0.012, -0.355], [-0.026, 0.035, -0.345]),
        barra(BLANCO, [0.058, 0.03, -0.325], [0.05, -0.06, -0.375], 0.016),
        barra(
            BLANCO,
            [-0.058, 0.03, -0.325],
            [-0.05, -0.06, -0.375],
            0.016,
        ),
        // El casco, con su visor.
        redondo(
            BLANCO,
            [[0.0, 0.05, -0.34], [0.0, 0.15, -0.34]],
            14,
            &[
                [0.0, 0.034],
                [0.35, 0.043],
                [0.7, 0.04],
                [0.92, 0.024],
                [1.0, 0.0],
            ],
            1.0,
            [true, false],
        ),
        caja(NEGRO, [-0.034, 0.088, -0.386], [0.034, 0.1, -0.36]),
        caja(NEGRO, [-0.008, 0.062, -0.386], [0.008, 0.09, -0.36]),
        caja(ACENTO, [-0.013, 0.112, -0.382], [0.013, 0.142, -0.35]),
        // Los mandos.
        caja(CLARO, [-0.01, -0.135, -0.385], [0.052, -0.075, -0.3]),
        aro(GRIS, [0.021, -0.105, -0.3865], [0.01, 0.02]),
        caja(GRIS, [-0.07, -0.155, -0.37], [0.07, -0.135, -0.3]),
    ];
    let crecer = |[x, y, z]: V3| [x * 1.18, y * 1.18 - 0.01, (z + 0.29) * 1.15 - 0.29];
    trozos.iter().map(|t| mover(t, crecer, |n| n)).collect()
}

/// La burbuja, que es de cristal.
pub fn burbuja() -> &'static [Triangulo] {
    static BURBUJA: OnceLock<Vec<Triangulo>> = OnceLock::new();
    BURBUJA.get_or_init(|| {
        let secciones: Vec<_> = (0..=5)
            .map(|i| {
                let (s, c) = (i as f32 / 5.0 * TAU / 4.0).sin_cos();
                [s, 0.128 * c]
            })
            .collect();
        let extremos = [[0.0, 0.0, -0.297], [0.0, 0.0, -0.475]];
        encoger(&redondo(
            PARDO,
            extremos,
            20,
            &secciones,
            1.62,
            [false, false],
        ))
        .1
    })
}

/// Los colores de sus tonos.
pub fn tonos(acento: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    let colores = [
        ([0.93, 0.94, 0.97], b),
        (acento, b),
        ([0.42, 0.45, 0.49], b),
        ([0.055, 0.06, 0.07], b),
        ([0.72, 0.75, 0.8], b),
        ([0.5, 0.75, 1.0], 1.4),
        ([0.19, 0.2, 0.21], b),
        ([0.66, 0.56, 0.48], b),
    ];
    juntar_tonos(colores)
}

/// De dónde salen sus llamas.
pub fn toberas() -> [V3; 2] {
    let [x, y] = MOTOR;
    [[x, y, 0.41], [-x, y, 0.41]]
}

/// Lo que cuenta para los impactos: dónde está cada placa y hacia dónde mira, en el orden de siempre.
pub fn forma() -> Forma {
    let [x, y] = MOTOR;
    let mut placas = vec![
        ([0.0, 0.0, -0.32], [0.0, 0.0, -1.0]),
        ([0.0, 0.0, 0.3], [0.0, 0.0, 1.0]),
        ([0.0, 0.65, -0.1], [0.0, 1.0, 0.0]),
        ([0.0, -0.65, -0.1], [0.0, -1.0, 0.0]),
    ];
    for (centro, normal) in [
        ([x, y, -0.25], [0.6, 0.0, -0.8]),
        ([x, y, 0.25], [0.6, 0.0, 0.8]),
        ([x, 0.07, 0.0], [0.6, 0.8, 0.0]),
    ] {
        let [a, b, c] = centro;
        let [u, v, w] = normal;
        placas.push(([a, b, c], normal));
        placas.push(([-a, b, c], [-u, v, w]));
    }
    placas.push(([-0.2, -0.37, -0.4], [-0.3, -0.5, -0.8]));
    placas.push(([0.13, -0.33, -0.15], [0.3, -0.8, -0.5]));
    de_placas(placas)
}

/// La cabina, a su tamaño.
fn encoger(t: &Trozo) -> Trozo {
    let k = ENCOGE;
    let suyo = |[x, y, z]: V3| [x * k, y * k, (z + 0.1) * k - 0.1 - 0.12 * (1.0 - k)];
    mover(t, suyo, |n| n)
}

/// Lo de encima y lo de debajo, junto a la cabina.
fn arrimar(t: &Trozo, signo: f32) -> Trozo {
    let baja = MEDIA_CABINA * (1.0 - ENCOGE) * signo;
    mover(t, |[x, y, z]| [x, y - baja, z], |n| n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_placa_tiene_algo_que_no_es_un_detalle_y_todo_cabe_en_lo_que_mide() {
        assert_eq!(forma().placas(), PLACAS);
        for placa in 0..PLACAS {
            assert!(
                piezas().iter().any(|p| p.placa == placa && !p.fina),
                "{placa}"
            );
        }
        let puntos = || (piezas().iter()).flat_map(|p| p.triangulos.iter().flat_map(|t| t.0));
        assert!(piezas().iter().all(|p| p.placa < PLACAS && p.tono < TONOS));
        let lejos = puntos().map(largo).fold(0.0, f32::max);
        assert!((0.95..1.15).contains(&lejos), "{lejos}");
        // La cabina ocupa la cuarta parte que la de la referencia.
        assert!((ENCOGE.powi(3) - 0.25).abs() < 0.001);
    }
}
