//! El Aguijón: un morro larguísimo como una aguja, dos motores inclinados que abren en V, alas finas que suben hacia
//! la punta y dos varillas que sujetan el morro. Mira hacia -z, y +x es su derecha.

use super::piezas::*;
use crate::mates::*;
use crate::mecha::piezas::unir;
use crate::solido::Forma;
use std::sync::OnceLock;

/// Los tonos, en el orden de `tonos`.
const AMARILLO: usize = 0;
const OCRE: usize = 1;
const PLOMO: usize = 2;
const NEGRO: usize = 3;
const CLARO: usize = 4;
const LUZ: usize = 5;
const NARANJA: usize = 6;
const GRAFITO: usize = 7;

/// Las placas. Las que van a pares son la de la derecha y, después, la otra.
const MORRO: usize = 0;
const CUERPO: usize = 1;
const ALAS: usize = 2;
const MOTORES: usize = 4;
const VARILLAS: usize = 6;
const HOMBROS: usize = 8;
const CUBIERTA: usize = 10;
const PUNTA: usize = 11;

/// Lo que se retrasa todo, para que el centro quede en medio, y la inclinación de los motores: su seno y su coseno.
const ATRAS: f32 = 0.3;
const VUELCO: [f32; 2] = [0.545, 0.839];
/// Lo que mide el morro, de lo que se le ha dibujado, desde donde sale del cuerpo.
const LARGO: f32 = 0.76;
const SALE: f32 = -0.1;
/// El centro de cada motor.
const MOTOR: [f32; 2] = [0.262, 0.055];

/// Un prisma entre dos cortes: cada uno, lo que está hacia delante y sus puntos.
fn prisma(tono: usize, d: [f32; 2], a: &[[f32; 2]], b: &[[f32; 2]]) -> Trozo {
    let en = |p: &[[f32; 2]], d: f32| -> Vec<V3> { p.iter().map(|[x, y]| [*x, *y, -d]).collect() };
    caras(tono, unir(en(a, d[0]), en(b, d[1])))
}

/// De como se ve un motor sin inclinar (hacia fuera, hacia arriba, y z) a su sitio.
fn volcar([u, v, z]: V3) -> V3 {
    let ([s, c], [x, y]) = (VUELCO, MOTOR);
    [x + u * c - v * s, y + u * s + v * c, z]
}

/// El contorno de un motor, con las esquinas cortadas; `k` lo encoge hacia dentro.
fn boca(k: f32) -> [[f32; 2]; 8] {
    let (a, b, c) = (0.17 - k, 0.068 - k, 0.04);
    [
        [-a, -b + c * 0.4],
        [-a + c * 0.4, -b],
        [a - c, -b],
        [a, -b + c],
        [a, b - c],
        [a - c, b],
        [-a + c * 0.4, b],
        [-a, b - c * 0.4],
    ]
}

fn motor() -> [Vec<Trozo>; 2] {
    let b = |k: f32| boca(k).to_vec();
    let mut gordo = vec![
        // El cajón amarillo, su marco gris de delante y la parte oscura de detrás.
        prisma(AMARILLO, [-0.13, 0.17], &b(0.0), &b(0.0)),
        prisma(PLOMO, [0.17, 0.2], &b(-0.003), &b(0.008)),
        prisma(NEGRO, [0.2, 0.203], &b(0.018), &b(0.02)),
        prisma(GRAFITO, [-0.24, -0.13], &b(0.014), &b(0.006)),
        prisma(NEGRO, [-0.245, -0.24], &b(0.022), &b(0.018)),
        // El carenado de fuera y su aleta.
        prisma(
            GRAFITO,
            [-0.12, 0.13],
            &[
                [0.165, -0.035],
                [0.19, -0.03],
                [0.19, 0.035],
                [0.165, 0.045],
            ],
            &[
                [0.165, -0.035],
                [0.182, -0.03],
                [0.182, 0.03],
                [0.165, 0.04],
            ],
        ),
        prisma(
            AMARILLO,
            [-0.2, -0.06],
            &[[0.19, -0.02], [0.2, -0.02], [0.215, 0.085], [0.207, 0.085]],
            &[[0.19, -0.03], [0.2, -0.03], [0.2, 0.045], [0.192, 0.045]],
        ),
    ];
    // Lo que arde detrás.
    gordo.push(prisma(
        LUZ,
        [-0.25, -0.245],
        &[
            [-0.06, -0.022],
            [0.11, -0.022],
            [0.128, 0.0],
            [0.11, 0.022],
            [-0.06, 0.022],
        ],
        &[
            [-0.06, -0.022],
            [0.11, -0.022],
            [0.128, 0.0],
            [0.11, 0.022],
            [-0.06, 0.022],
        ],
    ));
    let alto = 0.0705;
    let en = |p: &[[f32; 2]]| -> Vec<V3> { p.iter().map(|[u, d]| [*u, alto, *d]).collect() };
    let mut fino = vec![
        // La rejilla de delante, con su marco.
        prisma(
            GRAFITO,
            [0.203, 0.206],
            &boca(0.03).map(|[u, v]| [u, v]),
            &boca(0.032),
        ),
        prisma(NEGRO, [0.206, 0.208], &boca(0.037), &boca(0.038)),
        // Lo pintado encima: una flecha blanca y sus rayas, y el desconchado de los bordes.
        losa(
            CLARO,
            &en(&[[-0.09, 0.13], [-0.045, 0.13], [0.02, 0.02], [-0.025, 0.02]]),
        ),
        losa(
            CLARO,
            &en(&[
                [0.02, 0.02],
                [-0.025, 0.02],
                [-0.09, -0.07],
                [-0.045, -0.07],
            ]),
        ),
        losa(
            CLARO,
            &en(&[[0.0, 0.13], [0.02, 0.13], [0.085, 0.02], [0.065, 0.02]]),
        ),
        losa(
            CLARO,
            &en(&[[0.085, 0.02], [0.065, 0.02], [0.0, -0.07], [0.02, -0.07]]),
        ),
        losa(
            PLOMO,
            &en(&[[0.115, 0.17], [0.13, 0.17], [0.13, -0.13], [0.122, -0.13]]),
        ),
        losa(
            PLOMO,
            &en(&[[-0.15, 0.17], [0.12, 0.17], [0.12, 0.157], [-0.15, 0.16]]),
        ),
        losa(
            PLOMO,
            &en(&[[-0.15, 0.0], [-0.142, 0.0], [-0.146, -0.13], [-0.15, -0.13]]),
        ),
        losa(
            NEGRO,
            &en(&[
                [0.085, -0.075],
                [0.105, -0.085],
                [0.09, -0.105],
                [0.07, -0.095],
            ]),
        ),
    ];
    for i in 0..5 {
        let v = -0.022 + 0.011 * i as f32;
        fino.push(prisma(
            PLOMO,
            [0.208, 0.21],
            &[
                [-0.115, v - 0.0016],
                [0.115, v - 0.0016],
                [0.115, v + 0.0016],
                [-0.115, v + 0.0016],
            ],
            &[
                [-0.115, v - 0.0016],
                [0.115, v - 0.0016],
                [0.115, v + 0.0016],
                [-0.115, v + 0.0016],
            ],
        ));
    }
    for i in 0..5 {
        // Los dientes de la tobera.
        let u = -0.03 + 0.03 * i as f32;
        fino.push(prisma(
            NEGRO,
            [-0.254, -0.25],
            &[[u, 0.0], [u + 0.005, 0.0], [u + 0.005, 0.024], [u, 0.024]],
            &[[u, 0.0], [u + 0.005, 0.0], [u + 0.005, 0.024], [u, 0.024]],
        ));
    }
    let quieto = |n: V3| n;
    [gordo, fino].map(|g| g.iter().map(|t| mover(t, volcar, quieto)).collect())
}

/// Lo de la derecha.
fn lado() -> Vec<Grupo> {
    // El corte de un ala: a una distancia del eje, su altura, sus filos de delante y de detrás y su medio grueso.
    let corte = |x: f32, y: f32, a: f32, b: f32, t: f32| -> Vec<V3> {
        let c = a - b;
        [
            [a, 0.0],
            [a - 0.12 * c, t],
            [a - 0.6 * c, t * 0.9],
            [b, 0.1 * t],
            [a - 0.6 * c, -0.8 * t],
            [a - 0.12 * c, -t],
        ]
        .map(|[d, v]| [x, y + v, -d])
        .to_vec()
    };
    let ala = |x: f32| -> f32 { -0.115 + (x - 0.08) * 0.222 };
    let [gordo, fino] = motor();
    vec![
        (
            ALAS,
            false,
            vec![
                caras(
                    AMARILLO,
                    unir(
                        corte(0.08, ala(0.08), 0.24, -0.2, 0.03),
                        corte(0.84, ala(0.84), 0.075, -0.095, 0.012),
                    ),
                ),
                caras(
                    NARANJA,
                    unir(
                        corte(0.84, ala(0.84), 0.08, -0.095, 0.013),
                        corte(0.95, ala(0.95), 0.05, -0.09, 0.009),
                    ),
                ),
                // El filo oscuro de delante, metido en el ala.
                caras(
                    NEGRO,
                    unir(
                        corte(0.26, ala(0.26) + 0.005, 0.193, 0.1, 0.0255),
                        corte(0.83, ala(0.83) + 0.003, 0.07, 0.035, 0.011),
                    ),
                ),
            ],
        ),
        (
            ALAS,
            true,
            vec![
                // La varilla de lo alto del ala, y la aguja de la punta.
                barra(
                    GRAFITO,
                    [0.4, ala(0.4) + 0.075, 0.0],
                    [0.82, ala(0.82) + 0.022, 0.0],
                    0.0055,
                ),
                barra(
                    AMARILLO,
                    [0.41, ala(0.41) + 0.074, 0.0],
                    [0.56, ala(0.56) + 0.055, 0.0],
                    0.01,
                ),
                barra(
                    NEGRO,
                    [0.36, ala(0.36) + 0.08, 0.0],
                    [0.41, ala(0.41) + 0.074, 0.0],
                    0.008,
                ),
                barra(
                    NEGRO,
                    [0.948, ala(0.95), -0.045],
                    [0.952, ala(0.95) + 0.004, -0.09],
                    0.006,
                ),
                barra(
                    NEGRO,
                    [0.952, ala(0.95) + 0.004, -0.09],
                    [0.975, ala(0.95) + 0.05, -0.2],
                    0.0022,
                ),
            ],
        ),
        (MOTORES, false, gordo),
        (MOTORES, true, fino),
        (
            VARILLAS,
            false,
            vec![
                barra(AMARILLO, [0.135, 0.045, -0.15], [0.122, 0.034, -0.3], 0.018),
                barra(
                    GRAFITO,
                    [0.122, 0.034, -0.29],
                    [0.075, -0.004, -0.83],
                    0.0115,
                ),
            ],
        ),
        (
            VARILLAS,
            true,
            vec![
                barra(NEGRO, [0.128, 0.05, -0.1], [0.135, 0.045, -0.16], 0.022),
                barra(
                    AMARILLO,
                    [0.137, 0.045, -0.125],
                    [0.14, 0.045, -0.135],
                    0.024,
                ),
                barra(NEGRO, [0.055, -0.006, -0.835], [0.09, -0.004, -0.83], 0.015),
            ],
        ),
        (
            HOMBROS,
            false,
            vec![
                // El bloque oscuro entre el cuerpo y el motor, y el tubo con luz de debajo.
                prisma(
                    GRAFITO,
                    [-0.12, 0.05],
                    &[
                        [0.03, 0.115],
                        [0.1, 0.11],
                        [0.155, 0.06],
                        [0.13, -0.04],
                        [0.04, -0.06],
                    ],
                    &[
                        [0.03, 0.12],
                        [0.11, 0.115],
                        [0.165, 0.065],
                        [0.14, -0.045],
                        [0.04, -0.06],
                    ],
                ),
                prisma(
                    GRAFITO,
                    [0.05, 0.12],
                    &[
                        [0.03, 0.12],
                        [0.11, 0.115],
                        [0.165, 0.065],
                        [0.14, -0.045],
                        [0.04, -0.06],
                    ],
                    &[
                        [0.05, 0.095],
                        [0.1, 0.09],
                        [0.14, 0.055],
                        [0.125, -0.03],
                        [0.05, -0.05],
                    ],
                ),
                barra(GRAFITO, [0.1, -0.13, 0.24], [0.1, -0.13, -0.27], 0.02),
            ],
        ),
        (
            HOMBROS,
            true,
            vec![
                prisma(
                    NEGRO,
                    [0.12, 0.123],
                    &[
                        [0.065, 0.075],
                        [0.1, 0.072],
                        [0.125, 0.045],
                        [0.112, -0.015],
                        [0.065, -0.03],
                    ],
                    &[
                        [0.067, 0.073],
                        [0.098, 0.07],
                        [0.122, 0.044],
                        [0.11, -0.013],
                        [0.067, -0.028],
                    ],
                ),
                losa(
                    NEGRO,
                    &[
                        [0.05, 0.121, 0.03],
                        [0.095, 0.1185, 0.02],
                        [0.06, 0.118, -0.045],
                    ],
                ),
                losa(
                    PLOMO,
                    &[
                        [0.057, 0.1215, 0.018],
                        [0.082, 0.1205, 0.012],
                        [0.063, 0.1195, -0.028],
                    ],
                ),
                barra(LUZ, [0.1, -0.13, -0.268], [0.1, -0.13, -0.274], 0.0155),
                barra(LUZ, [0.1, -0.13, 0.238], [0.1, -0.13, 0.246], 0.0155),
                barra(NEGRO, [0.1, -0.13, -0.235], [0.1, -0.13, -0.255], 0.0235),
                barra(NEGRO, [0.09, -0.06, 0.05], [0.1, -0.12, 0.05], 0.014),
            ],
        ),
        (
            MORRO,
            true,
            vec![
                // El borde gris, desconchado, entre lo de encima y el costado.
                barra(PLOMO, [0.0745, 0.1, -0.13], [0.0605, 0.086, -0.44], 0.003),
                barra(
                    PLOMO,
                    [0.0605, 0.086, -0.44],
                    [0.0525, 0.0705, -0.72],
                    0.0025,
                ),
                barra(
                    PLOMO,
                    [0.0495, 0.0645, -0.85],
                    [0.036, 0.0395, -1.22],
                    0.0025,
                ),
                losa(
                    OCRE,
                    &[
                        [0.012, 0.0635, 0.88],
                        [0.0, 0.0625, 0.9],
                        [-0.001, 0.0635, 0.88],
                        [0.0, 0.0645, 0.86],
                    ],
                ),
            ],
        ),
        (
            CUBIERTA,
            true,
            vec![
                // Las conducciones que corren por el lomo.
                barra(AMARILLO, [0.022, 0.145, 0.17], [0.03, 0.137, -0.02], 0.007),
                barra(NEGRO, [0.03, 0.14, 0.12], [0.04, 0.128, -0.03], 0.009),
                barra(AMARILLO, [0.045, 0.12, 0.0], [0.052, 0.112, -0.17], 0.007),
                barra(NEGRO, [0.053, 0.117, -0.05], [0.058, 0.107, -0.15], 0.01),
            ],
        ),
    ]
}

/// Todas sus piezas.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let morro: &[(f32, &[[f32; 2]])] = &[
        (0.08, &[[0.075, 0.102], [0.098, 0.03], [0.065, -0.1]]),
        (0.45, &[[0.06, 0.085], [0.082, 0.015], [0.045, -0.09]]),
        (0.82, &[[0.05, 0.066], [0.066, 0.01], [0.034, -0.068]]),
        (1.42, &[[0.03, 0.027], [0.037, 0.005], [0.024, -0.03]]),
        (1.55, &[[0.025, 0.017], [0.031, 0.0], [0.021, -0.02]]),
    ];
    let mut todo: Vec<Grupo> = vec![
        (MORRO, false, tramos(AMARILLO, &morro[..3])),
        (
            PUNTA,
            false,
            [tramos(AMARILLO, &morro[2..4]), tramos(NARANJA, &morro[3..])].concat(),
        ),
        (
            CUBIERTA,
            false,
            [
                // La cubierta negra, que se afila hacia el morro.
                tramos(
                    GRAFITO,
                    &[
                        (0.16, &[[0.04, 0.118], [0.05, 0.095]]),
                        (0.24, &[[0.044, 0.114], [0.052, 0.09]]),
                        (0.5, &[[0.033, 0.095], [0.038, 0.075]]),
                        (0.84, &[[0.009, 0.07], [0.012, 0.055]]),
                    ],
                ),
                tramos(
                    NEGRO,
                    &[
                        (-0.2, &[[0.03, 0.135], [0.04, 0.08]]),
                        (0.05, &[[0.032, 0.13], [0.05, 0.08]]),
                        (0.17, &[[0.034, 0.115], [0.05, 0.08]]),
                    ],
                ),
            ]
            .concat(),
        ),
        (
            CUBIERTA,
            true,
            vec![losa(
                AMARILLO,
                &[
                    [-0.01, 0.1175, 0.2],
                    [0.01, 0.1175, 0.2],
                    [0.0, 0.1145, 0.225],
                ],
            )],
        ),
        (
            CUERPO,
            false,
            [
                // El cuerpo oscuro, que acaba detrás en una tobera de ocho lados.
                tramos(
                    GRAFITO,
                    &[
                        (
                            -0.27,
                            &[
                                [0.03, 0.075],
                                [0.062, 0.035],
                                [0.062, -0.035],
                                [0.03, -0.075],
                            ],
                        ),
                        (
                            -0.1,
                            &[[0.045, 0.125], [0.08, 0.07], [0.08, -0.05], [0.04, -0.095]],
                        ),
                        (
                            0.1,
                            &[[0.05, 0.11], [0.085, 0.06], [0.08, -0.05], [0.05, -0.1]],
                        ),
                    ],
                ),
                tramos(
                    NEGRO,
                    &[
                        (
                            -0.275,
                            &[
                                [0.022, 0.055],
                                [0.048, 0.025],
                                [0.048, -0.028],
                                [0.022, -0.058],
                            ],
                        ),
                        (
                            -0.27,
                            &[
                                [0.024, 0.06],
                                [0.052, 0.028],
                                [0.052, -0.03],
                                [0.024, -0.062],
                            ],
                        ),
                    ],
                ),
                // Las dos puntas de detrás.
                tramos(
                    GRAFITO,
                    &[
                        (-0.38, &[[0.004, 0.128], [0.006, 0.118]]),
                        (-0.2, &[[0.024, 0.13], [0.03, 0.09]]),
                    ],
                ),
            ]
            .concat(),
        ),
        (
            CUERPO,
            true,
            vec![
                aro(PLOMO, [0.0, -0.001, 0.276], [0.03, 0.036]),
                barra(CLARO, [0.0, -0.02, 0.27], [0.0, -0.04, 0.33], 0.0025),
                losa(
                    AMARILLO,
                    &[
                        [-0.006, 0.1305, -0.3],
                        [0.006, 0.1305, -0.3],
                        [0.0, 0.13, -0.27],
                    ],
                ),
                viga(
                    PLOMO,
                    [-0.03, 0.09, 0.262],
                    [0.03, 0.09, 0.262],
                    [0.006, 0.012],
                ),
            ],
        ),
    ];
    for (placa, fina, trozos) in lado() {
        let otra = if [MORRO, CUBIERTA].contains(&placa) {
            placa
        } else {
            placa + 1
        };
        todo.push((otra, fina, trozos.iter().map(espejo).collect()));
        todo.push((placa, fina, trozos));
    }
    (todo.into_iter())
        .flat_map(|(placa, fina, trozos)| {
            let del_morro = [MORRO, PUNTA, CUBIERTA, VARILLAS, VARILLAS + 1].contains(&placa);
            let atras = move |[x, y, z]: V3| {
                let z = if del_morro && z < SALE {
                    SALE + (z - SALE) * LARGO
                } else {
                    z
                };
                [x, y, z + ATRAS]
            };
            trozos.into_iter().map(move |t| {
                let (tono, triangulos) = mover(&t, atras, |n| n);
                Pieza {
                    placa,
                    tono,
                    fina,
                    triangulos,
                }
            })
        })
        .collect()
}

/// Los colores de sus tonos: el suyo manda en el casco.
pub fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    let naranja = [color[0] * 0.93, color[1] * 0.8, color[2] * 1.2];
    juntar_tonos([
        (color, b),
        (por(color, 0.5), b),
        ([0.5, 0.51, 0.52], b),
        ([0.045, 0.047, 0.052], b),
        ([0.93, 0.91, 0.88], b),
        ([0.75, 0.93, 1.0], 1.5),
        (naranja, b),
        ([0.17, 0.17, 0.18], b),
    ])
}

/// De dónde salen sus llamas.
pub fn toberas() -> [V3; 2] {
    let [x, y, z] = volcar([0.03, 0.0, 0.27 + ATRAS]);
    [[x, y, z], [-x, y, z]]
}

/// Lo que cuenta para los impactos: dónde está cada placa y hacia dónde mira.
pub fn forma() -> Forma {
    let mut placas = vec![
        ([0.0, 0.0, -0.2], [0.0, 0.3, -1.0]),
        ([0.0, 0.0, 0.53], [0.0, 0.0, 1.0]),
    ];
    for ([x, y, z], [u, v, w]) in [
        ([0.65, 0.01, 0.28], [0.6, -0.8, 0.0]),
        ([0.3, 0.1, 0.28], [0.5, 0.8, 0.0]),
        ([0.11, 0.02, -0.05], [0.9, 0.0, -0.4]),
        ([0.12, -0.05, 0.28], [0.5, -0.8, 0.0]),
    ] {
        placas.push(([x, y, z], [u, v, w]));
        placas.push(([-x, y, z], [-u, v, w]));
    }
    placas.push(([0.0, 0.1, 0.05], [0.0, 1.0, 0.0]));
    placas.push(([0.0, 0.0, -0.7], [0.0, -0.2, -1.0]));
    de_placas(placas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_placa_tiene_algo_que_no_es_un_detalle_y_todo_cabe_en_lo_que_mide() {
        assert_eq!(forma().placas(), PLACAS);
        for placa in 0..PLACAS {
            let suyas = || piezas().iter().filter(|p| p.placa == placa);
            assert!(suyas().any(|p| !p.fina), "{placa}");
        }
        assert!(piezas().iter().all(|p| p.placa < PLACAS && p.tono < TONOS));
        let puntos = (piezas().iter()).flat_map(|p| p.triangulos.iter().flat_map(|t| t.0));
        let lejos = puntos.map(largo).fold(0.0, f32::max);
        assert!((0.95..1.15).contains(&lejos), "{lejos}");
    }
}
