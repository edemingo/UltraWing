//! El Red Scorpion: morro caído, cubierta negra, alas rectas con una pinza en cada punta y un motor cuadrado bajo cada
//! una. Mira hacia -z, y +x es su derecha.

use super::piezas::*;
use crate::mates::*;
use crate::mecha::piezas::unir;
use crate::solido::Forma;
use std::sync::OnceLock;

/// La placa con la que se pierde, si es un detalle, y sus trozos.
type Grupo = (usize, bool, Vec<Trozo>);

/// Los tonos, en el orden de `tonos`.
const ROJO: usize = 0;
const GRANATE: usize = 1;
const GRIS: usize = 2;
const NEGRO: usize = 3;
const CLARO: usize = 4;
const LUZ: usize = 5;
const ROSA: usize = 6;
const PLATA: usize = 7;

/// Las placas. Las que van a pares son la de la derecha y, después, la otra.
const CABINA: usize = 0;
const CASCO: usize = 1;
const ALAS: usize = 2;
const MOTORES: usize = 4;
const PINZAS_ALTAS: usize = 6;
const PINZAS_BAJAS: usize = 8;
const COSTADOS: usize = 10;

/// Un tramo entre cortes con los mismos puntos: cada uno, lo que está hacia delante y sus puntos de la derecha, de
/// arriba abajo; los de la izquierda son iguales.
fn tramos(tono: usize, cortes: &[(f32, &[[f32; 2]])]) -> Vec<Trozo> {
    let entero = |(d, puntos): &(f32, &[[f32; 2]])| -> Vec<V3> {
        let derecha = puntos.iter().map(|[x, y]| [*x, *y, -d]);
        let izquierda = puntos.iter().rev().map(|[x, y]| [-x, *y, -d]);
        derecha.chain(izquierda).collect()
    };
    cortes
        .windows(2)
        .map(|p| caras(tono, unir(entero(&p[0]), entero(&p[1]))))
        .collect()
}

/// Una placa pegada a un costado: su contorno, por lo que está hacia delante y su altura, y a qué distancia del eje.
fn placa(tono: usize, contorno: &[[f32; 2]], fondo: impl Fn(f32) -> f32, grueso: f32) -> Trozo {
    let n = contorno.len() as f32;
    let medio = contorno
        .iter()
        .fold([0.0; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let en = |k: f32, x: f32| -> Vec<V3> {
        (contorno.iter())
            .map(|p| {
                let [d, y] = [0, 1].map(|i| medio[i] + (p[i] - medio[i]) * k);
                [fondo(d) + x, y, -d]
            })
            .collect()
    };
    caras(tono, unir(en(1.0, -grueso), en(0.97, 0.006)))
}

/// Una hoja de pinza, por cortes: su centro (derecha, alto, delante), lo que mide de delante atrás y su medio grueso.
fn hoja(tono: usize, cortes: &[(V3, f32, f32)]) -> Vec<Trozo> {
    let corte = |([x, y, d], cuerda, g): &(V3, f32, f32)| -> Vec<V3> {
        [
            [0.0, 0.5],
            [1.0, 0.18],
            [0.7, -0.5],
            [-0.7, -0.5],
            [-1.0, 0.18],
        ]
        .map(|[a, b]| [x + a * g, *y, -(d + b * cuerda)])
        .to_vec()
    };
    cortes
        .windows(2)
        .map(|p| caras(tono, unir(corte(&p[0]), corte(&p[1]))))
        .collect()
}

/// Una lámina pintada que mira hacia arriba, por sus esquinas: derecha, alto y delante.
fn losa(tono: usize, esquinas: [V3; 4]) -> Trozo {
    let v = esquinas.map(|[x, y, d]| [x, y, -d]);
    let t = [[v[0], v[1], v[2]], [v[0], v[2], v[3]]].map(|mut t| {
        if vectorial(resta(t[1], t[0]), resta(t[2], t[0]))[1] < 0.0 {
            t.swap(1, 2);
        }
        (t, [true; 3], None)
    });
    (tono, t.to_vec())
}

/// Lo de la derecha.
fn lado() -> Vec<Grupo> {
    // El corte de un ala, a una distancia del eje: filo de delante, filo de detrás y medio grueso.
    let corte = |x: f32, a: f32, b: f32, t: f32| -> Vec<V3> {
        let c = a - b;
        [
            [a, -0.35 * t],
            [a - 0.05 * c, t],
            [a - 0.55 * c, 1.15 * t],
            [b, 0.1 * t],
            [a - 0.55 * c, -0.7 * t],
            [a - 0.05 * c, -t],
        ]
        .map(|[d, y]| [x, y, -d])
        .to_vec()
    };
    let raya = |x0: f32, x1: f32, d0: f32, d1: f32, y0: f32, y1: f32, ancho: f32| -> Trozo {
        // Una banda pintada en lo alto del ala.
        losa(
            CLARO,
            [
                [x0, y0, d0],
                [x0 + ancho, y0, d0],
                [x1 + ancho, y1, d1],
                [x1, y1, d1],
            ],
        )
    };
    let e = 0.655;
    let motor = |x: f32| -> Vec<V3> {
        [
            [-0.015, 0.125],
            [-0.205, 0.125],
            [-0.205, 0.04],
            [-0.15, -0.12],
            [-0.015, -0.14],
        ]
        .map(|[y, d]| [x, y, -d])
        .to_vec()
    };
    let p = 0.93;
    let mut costados = vec![
        // La placa grande de cada lado del morro, en tres trozos.
        placa(
            ROJO,
            &[
                [-0.01, 0.045],
                [0.12, 0.035],
                [0.25, 0.005],
                [0.27, -0.045],
                [0.27, -0.186],
                [-0.03, -0.1],
            ],
            grueso_morro,
            0.05,
        ),
        placa(
            ROJO,
            &[
                [0.27, -0.045],
                [0.41, -0.082],
                [0.405, -0.224],
                [0.27, -0.186],
            ],
            grueso_morro,
            0.05,
        ),
        placa(
            ROJO,
            &[
                [0.41, -0.082],
                [0.57, -0.116],
                [0.59, -0.142],
                [0.41, -0.178],
            ],
            grueso_morro,
            0.04,
        ),
        // La de más abajo, metida hacia dentro.
        placa(
            GRANATE,
            &[
                [-0.02, -0.11],
                [0.40, -0.23],
                [0.45, -0.262],
                [0.25, -0.245],
                [0.0, -0.18],
            ],
            |d| grueso_morro(d) - 0.022,
            0.05,
        ),
    ];
    // El filo claro que las separa.
    costados.push(barra(
        CLARO,
        [grueso_morro(0.0) + 0.004, -0.108, 0.03],
        [grueso_morro(0.4) + 0.004, -0.226, -0.4],
        0.0028,
    ));
    vec![
        (COSTADOS, false, costados),
        (
            COSTADOS,
            true,
            vec![
                // Lo pintado: una punta, y rayas donde lleva el nombre.
                placa(
                    CLARO,
                    &[[0.035, -0.01], [0.055, -0.045], [0.02, -0.045]],
                    |d| grueso_morro(d) + 0.002,
                    0.003,
                ),
                placa(
                    CLARO,
                    &[
                        [0.13, -0.045],
                        [0.185, -0.058],
                        [0.18, -0.07],
                        [0.125, -0.057],
                    ],
                    |d| grueso_morro(d) + 0.002,
                    0.003,
                ),
                placa(
                    CLARO,
                    &[
                        [0.195, -0.062],
                        [0.33, -0.1],
                        [0.325, -0.114],
                        [0.19, -0.075],
                    ],
                    |d| grueso_morro(d) + 0.002,
                    0.003,
                ),
                placa(
                    CLARO,
                    &[
                        [0.27, -0.125],
                        [0.31, -0.136],
                        [0.308, -0.143],
                        [0.268, -0.132],
                    ],
                    |d| grueso_morro(d) + 0.002,
                    0.003,
                ),
                placa(
                    NEGRO,
                    &[
                        [0.075, 0.005],
                        [0.105, 0.0],
                        [0.105, -0.02],
                        [0.075, -0.015],
                    ],
                    |d| grueso_morro(d) + 0.002,
                    0.003,
                ),
                placa(
                    CLARO,
                    &[
                        [0.565, -0.114],
                        [0.576, -0.117],
                        [0.594, -0.141],
                        [0.584, -0.14],
                    ],
                    |d| grueso_morro(d) + 0.002,
                    0.003,
                ),
            ],
        ),
        (
            ALAS,
            false,
            vec![
                caras(
                    ROJO,
                    unir(
                        corte(0.1, 0.03, -0.36, 0.058),
                        corte(0.42, 0.015, -0.27, 0.042),
                    ),
                ),
                caras(
                    ROJO,
                    unir(
                        corte(0.42, 0.015, -0.27, 0.042),
                        corte(1.03, -0.01, -0.13, 0.017),
                    ),
                ),
                // El cuerpo que asoma bajo la raíz.
                caras(
                    GRANATE,
                    unir(
                        corte(0.12, -0.02, -0.28, 0.1),
                        corte(0.33, -0.05, -0.22, 0.05),
                    ),
                ),
            ],
        ),
        (
            ALAS,
            true,
            vec![
                // El brillo a lo largo de lo alto del ala.
                losa(
                    ROSA,
                    [
                        [0.2, 0.0565, 0.005],
                        [0.42, 0.0445, -0.002],
                        [0.42, 0.0475, -0.1],
                        [0.2, 0.0615, -0.12],
                    ],
                ),
                losa(
                    ROSA,
                    [
                        [0.42, 0.0445, -0.002],
                        [0.88, 0.0235, -0.022],
                        [0.88, 0.0245, -0.045],
                        [0.42, 0.0475, -0.1],
                    ],
                ),
                raya(0.44, 0.47, 0.0, -0.13, 0.044, 0.051, 0.03),
                raya(0.52, 0.55, -0.005, -0.12, 0.041, 0.046, 0.012),
                raya(0.3, 0.86, -0.15, -0.075, 0.0595, 0.0275, 0.05),
                // Las antenas de lo alto del ala.
                barra(ROJO, [0.79, 0.02, 0.03], [0.785, 0.1, 0.04], 0.009),
                barra(GRANATE, [0.36, 0.04, 0.2], [0.36, 0.08, 0.2], 0.007),
                barra(GRANATE, [0.33, 0.072, 0.2], [0.4, 0.066, 0.2], 0.006),
            ],
        ),
        (
            MOTORES,
            false,
            vec![
                caras(ROJO, unir(motor(e - 0.075), motor(e + 0.075))),
                caja(NEGRO, [e - 0.06, -0.192, -0.129], [e + 0.06, -0.035, -0.12]),
                caja(GRANATE, [e - 0.04, -0.035, -0.06], [e + 0.04, 0.0, 0.1]),
                caja(LUZ, [e - 0.05, -0.12, 0.132], [e + 0.05, -0.04, 0.142]),
            ],
        ),
        (
            MOTORES,
            true,
            (0..6)
                .map(|i| -0.055 - 0.025 * i as f32)
                .map(|y| {
                    caja(
                        GRANATE,
                        [e - 0.06, y, -0.133],
                        [e + 0.06, y + 0.004, -0.129],
                    )
                })
                .chain([-0.03, 0.0, 0.03].map(|x| {
                    caja(
                        GRANATE,
                        [e + x - 0.002, -0.192, -0.1325],
                        [e + x + 0.002, -0.035, -0.129],
                    )
                }))
                .collect(),
        ),
        // Las pinzas: la alta, recta y corta; la baja, larga y curva. Las dos se cierran hacia dentro y hacia delante.
        (
            PINZAS_ALTAS,
            false,
            [
                hoja(
                    ROJO,
                    &[
                        ([p + 0.01, 0.03, -0.055], 0.16, 0.024),
                        ([p - 0.055, 0.24, -0.01], 0.125, 0.019),
                        ([p - 0.105, 0.41, 0.03], 0.08, 0.012),
                    ],
                ),
                vec![redondo(
                    NEGRO,
                    [[p, 0.012, 0.11], [p, 0.012, -0.02]],
                    10,
                    &[[0.0, 0.026], [1.0, 0.026]],
                    1.0,
                    [true, true],
                )],
            ]
            .concat(),
        ),
        (
            PINZAS_ALTAS,
            true,
            vec![
                viga(
                    ROSA,
                    [p + 0.006, 0.1, 0.05],
                    [p - 0.004, 0.135, 0.045],
                    [0.02, 0.04],
                ),
                viga(
                    CLARO,
                    [p - 0.01, 0.155, 0.045],
                    [p - 0.013, 0.163, 0.045],
                    [0.019, 0.036],
                ),
            ],
        ),
        (
            PINZAS_BAJAS,
            false,
            hoja(
                ROJO,
                &[
                    ([p + 0.01, -0.012, -0.055], 0.14, 0.021),
                    ([p, -0.16, -0.04], 0.14, 0.021),
                    ([p - 0.05, -0.38, 0.015], 0.105, 0.017),
                    ([p - 0.12, -0.6, 0.095], 0.055, 0.01),
                    ([p - 0.135, -0.635, 0.12], 0.02, 0.006),
                ],
            ),
        ),
        (
            PINZAS_BAJAS,
            true,
            vec![
                // Su pistón.
                viga(
                    GRANATE,
                    [p - 0.09, -0.02, -0.0],
                    [p - 0.02, -0.06, 0.0],
                    [0.03, 0.03],
                ),
                barra(
                    GRIS,
                    [p - 0.055, -0.05, -0.01],
                    [p - 0.13, -0.245, -0.03],
                    0.006,
                ),
                barra(
                    ROJO,
                    [p - 0.13, -0.245, -0.03],
                    [p - 0.045, -0.34, 0.0],
                    0.01,
                ),
                barra(
                    ROJO,
                    [p - 0.15, -0.235, -0.045],
                    [p - 0.125, -0.265, -0.02],
                    0.009,
                ),
            ],
        ),
        (
            CASCO,
            false,
            [
                // La aleta de atrás, inclinada hacia dentro, y el panel de debajo del ala.
                hoja(
                    ROJO,
                    &[
                        ([0.255, 0.02, -0.4], 0.17, 0.016),
                        ([0.215, 0.1, -0.44], 0.12, 0.013),
                        ([0.145, 0.225, -0.49], 0.07, 0.008),
                    ],
                ),
                vec![
                    caja(NEGRO, [0.225, -0.01, 0.34], [0.28, 0.035, 0.47]),
                    placa(
                        ROJO,
                        &[
                            [-0.2, 0.0],
                            [-0.035, -0.02],
                            [-0.03, -0.205],
                            [-0.06, -0.21],
                            [-0.19, -0.14],
                        ],
                        |_| 0.178,
                        0.06,
                    ),
                    // Los ganchos de la panza.
                    viga(
                        NEGRO,
                        [0.075, -0.245, -0.22],
                        [0.085, -0.315, -0.37],
                        [0.008, 0.02],
                    ),
                    viga(
                        NEGRO,
                        [0.075, -0.25, -0.08],
                        [0.08, -0.32, -0.24],
                        [0.008, 0.02],
                    ),
                ],
            ]
            .concat(),
        ),
        (
            CASCO,
            true,
            vec![
                viga(
                    CLARO,
                    [0.262, 0.03, 0.4],
                    [0.235, 0.085, 0.42],
                    [0.003, 0.012],
                ),
                placa(
                    NEGRO,
                    &[
                        [-0.15, -0.02],
                        [-0.08, -0.028],
                        [-0.09, -0.04],
                        [-0.15, -0.035],
                    ],
                    |_| 0.181,
                    0.01,
                ),
                barra(GRIS, [0.1, -0.21, 0.02], [0.105, -0.235, -0.2], 0.012),
                barra(GRANATE, [0.12, -0.2, 0.1], [0.11, -0.25, -0.12], 0.02),
                caja(GRIS, [0.03, -0.29, 0.05], [0.09, -0.26, 0.16]),
            ],
        ),
    ]
}

/// Lo que se separa del eje el costado del morro.
fn grueso_morro(d: f32) -> f32 {
    if d < 0.3 {
        0.152
    } else {
        0.152 - (d - 0.3) * 0.14
    }
}

/// Todas sus piezas.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut todo: Vec<Grupo> = vec![
        (
            CABINA,
            false,
            [
                // La cubierta negra, que cae hacia el morro.
                tramos(
                    NEGRO,
                    &[
                        (0.1, &[[0.035, 0.078], [0.09, 0.05], [0.1, 0.0]]),
                        (0.27, &[[0.045, 0.062], [0.128, -0.018], [0.13, -0.06]]),
                        (0.5, &[[0.05, 0.005], [0.115, -0.075], [0.112, -0.12]]),
                        (0.68, &[[0.055, -0.085], [0.088, -0.122], [0.085, -0.15]]),
                        (0.77, &[[0.058, -0.142], [0.072, -0.15], [0.07, -0.165]]),
                    ],
                ),
                // La quijada.
                tramos(
                    GRIS,
                    &[
                        (0.2, &[[0.125, -0.05], [0.12, -0.2], [0.07, -0.23]]),
                        (0.5, &[[0.108, -0.115], [0.098, -0.235], [0.06, -0.262]]),
                        (0.755, &[[0.068, -0.16], [0.05, -0.262], [0.035, -0.278]]),
                    ],
                ),
                // La boca, negra, con su marco.
                tramos(
                    NEGRO,
                    &[
                        (0.755, &[[0.061, -0.165], [0.043, -0.262]]),
                        (0.762, &[[0.058, -0.168], [0.041, -0.26]]),
                    ],
                ),
                tramos(
                    ROJO,
                    &[
                        (0.3, &[[0.08, -0.232], [0.07, -0.25]]),
                        (0.6, &[[0.075, -0.262], [0.062, -0.28]]),
                    ],
                ),
            ]
            .concat(),
        ),
        (
            CABINA,
            true,
            [
                // El brillo de lo alto, la insignia y el foco de abajo.
                tramos(
                    PLATA,
                    &[
                        (0.12, &[[0.028, 0.079], [0.03, 0.07]]),
                        (0.27, &[[0.04, 0.0645], [0.042, 0.055]]),
                        (0.44, &[[0.03, 0.025], [0.032, 0.012]]),
                        (0.52, &[[0.008, 0.0], [0.01, -0.015]]),
                    ],
                ),
                tramos(
                    CLARO,
                    &[
                        (0.735, &[[0.012, -0.112], [0.012, -0.13]]),
                        (0.745, &[[0.012, -0.12], [0.012, -0.138]]),
                    ],
                ),
                tramos(
                    CLARO,
                    &[
                        (0.755, &[[0.02, -0.235], [0.02, -0.262]]),
                        (0.764, &[[0.02, -0.235], [0.02, -0.262]]),
                    ],
                ),
                tramos(
                    NEGRO,
                    &[
                        (0.755, &[[0.015, -0.24], [0.015, -0.257]]),
                        (0.7655, &[[0.015, -0.24], [0.015, -0.257]]),
                    ],
                ),
            ]
            .concat(),
        ),
        (
            CASCO,
            false,
            [
                // El lomo, desde el morro hasta la cola.
                tramos(
                    ROJO,
                    &[
                        (
                            -0.035,
                            &[[0.07, 0.088], [0.15, 0.05], [0.165, -0.03], [0.12, -0.17]],
                        ),
                        (
                            -0.2,
                            &[[0.075, 0.1], [0.17, 0.06], [0.185, -0.03], [0.12, -0.16]],
                        ),
                        (
                            -0.42,
                            &[[0.06, 0.082], [0.12, 0.05], [0.14, -0.02], [0.08, -0.1]],
                        ),
                        (
                            -0.62,
                            &[[0.03, 0.045], [0.06, 0.03], [0.065, -0.01], [0.04, -0.04]],
                        ),
                    ],
                ),
                // La junta negra entre el lomo y el morro, y lo que une la cubierta.
                tramos(
                    NEGRO,
                    &[
                        (
                            -0.035,
                            &[[0.06, 0.08], [0.145, 0.045], [0.155, -0.03], [0.11, -0.2]],
                        ),
                        (
                            0.02,
                            &[[0.06, 0.078], [0.14, 0.04], [0.15, -0.05], [0.11, -0.2]],
                        ),
                    ],
                ),
                tramos(
                    ROJO,
                    &[
                        (0.0, &[[0.05, 0.084], [0.12, 0.05], [0.13, 0.0]]),
                        (0.14, &[[0.045, 0.079], [0.1, 0.052], [0.11, 0.0]]),
                    ],
                ),
                // La panza.
                tramos(
                    GRANATE,
                    &[
                        (-0.3, &[[0.08, -0.08], [0.06, -0.14]]),
                        (-0.12, &[[0.12, -0.12], [0.085, -0.265]]),
                        (0.12, &[[0.12, -0.15], [0.09, -0.27]]),
                        (0.33, &[[0.09, -0.2], [0.05, -0.262]]),
                    ],
                ),
                // La tobera de la cola.
                vec![tubo(GRIS, [0.0, 0.0], 8, &[[0.6, 0.035], [0.66, 0.028]])],
            ]
            .concat(),
        ),
        (
            CASCO,
            true,
            vec![
                // El brillo del lomo.
                losa(
                    ROSA,
                    [
                        [-0.066, 0.0915, -0.05],
                        [0.066, 0.0915, -0.05],
                        [0.07, 0.1015, -0.195],
                        [-0.07, 0.1015, -0.195],
                    ],
                ),
                losa(
                    ROSA,
                    [
                        [-0.07, 0.1015, -0.205],
                        [0.07, 0.1015, -0.205],
                        [0.04, 0.086, -0.4],
                        [-0.04, 0.086, -0.4],
                    ],
                ),
                viga(NEGRO, [-0.02, 0.1, 0.12], [0.02, 0.1, 0.12], [0.003, 0.025]),
                redondo(
                    GRANATE,
                    [[0.0, -0.25, 0.12], [0.0, -0.29, 0.05]],
                    12,
                    &[[0.0, 0.06], [1.0, 0.05]],
                    1.0,
                    [true, true],
                ),
                aro(CLARO, [0.0, -0.19, -0.7655], [0.008, 0.012]),
            ],
        ),
    ];
    for (placa, fina, trozos) in lado() {
        let otra = if placa == CASCO { placa } else { placa + 1 };
        todo.push((otra, fina, trozos.iter().map(espejo).collect()));
        todo.push((placa, fina, trozos));
    }
    (todo.into_iter())
        .flat_map(|(placa, fina, trozos)| {
            trozos.into_iter().map(move |(tono, mut triangulos)| {
                // El morro, algo mayor que lo demás.
                if [CABINA, COSTADOS, COSTADOS + 1].contains(&placa) {
                    for (esquinas, ..) in &mut triangulos {
                        *esquinas = esquinas.map(|[x, y, z]| [x * 1.13, y * 1.06, z * 1.15]);
                    }
                }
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
    // El rojo, algo más hondo que el de los disparos.
    let hondo = [color[0] * 0.84, color[1] * 0.42, color[2] * 0.55];
    let colores = [
        (hondo, b),
        (por(hondo, 0.5), b),
        ([0.2, 0.205, 0.22], b),
        ([0.045, 0.047, 0.055], b),
        ([0.95, 0.93, 0.94], b),
        ([0.5, 0.75, 1.0], 1.4),
        ([0.95, 0.5, 0.52], b),
        ([0.72, 0.75, 0.8], b),
    ];
    juntar_tonos(colores)
}

/// De dónde salen sus llamas.
pub fn toberas() -> [V3; 2] {
    [[0.655, -0.08, 0.2], [-0.655, -0.08, 0.2]]
}

/// Lo que cuenta para los impactos: dónde está cada placa y hacia dónde mira.
pub fn forma() -> Forma {
    let mut placas = vec![
        ([0.0, -0.08, -0.6], [0.0, 0.0, -1.0]),
        ([0.0, 0.0, 0.35], [0.0, 0.0, 1.0]),
    ];
    for ([x, y, z], [u, v, w]) in [
        ([0.55, 0.03, 0.1], [0.3, 0.9, 0.3]),
        ([0.655, -0.11, 0.0], [0.4, -0.6, -0.7]),
        ([0.88, 0.25, 0.0], [0.7, 0.7, 0.0]),
        ([0.87, -0.35, 0.0], [0.7, -0.7, 0.0]),
        ([0.17, -0.1, -0.25], [0.8, -0.3, -0.5]),
    ] {
        placas.push(([x, y, z], [u, v, w]));
        placas.push(([-x, y, z], [-u, v, w]));
    }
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
