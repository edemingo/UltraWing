//! La Libélula: un casco de ballena, con la cabina a ras del morro, la panza blanca que acaba en un escalón, un motor
//! metido en cada costado y la aleta redonda de la cola. Mira hacia -z, y +x es su derecha.

use super::lamina::*;
use crate::caza::piezas::*;
use crate::mates::*;
use crate::solido::Forma;
use std::f32::consts::TAU;
use std::sync::OnceLock;

const PINTURA: usize = 0;
const HONDO: usize = 1;
const GRIS: usize = 2;
const NEGRO: usize = 3;
const CLARO: usize = 4;
const LUZ: usize = 5;
const VERDE: usize = 6;
const PLOMO: usize = 7;

const DELANTE: usize = 0;
const COLA: usize = 1;
const LADOS: [usize; 2] = [3, 2];

const L: Lamina = Lamina {
    centro: [620.0, 745.0],
    unidad: 525.0,
};

/// Todas sus piezas.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let casco = Casco::new(
        L,
        &[
            (
                60.0,
                [
                    [0.006, 758.0],
                    [0.014, 761.0],
                    [0.018, 764.0],
                    [0.014, 767.0],
                    [0.006, 770.0],
                ],
            ),
            (
                100.0,
                [
                    [0.03, 727.0],
                    [0.085, 748.0],
                    [0.105, 771.0],
                    [0.085, 791.0],
                    [0.035, 797.0],
                ],
            ),
            (
                170.0,
                [
                    [0.045, 702.0],
                    [0.115, 727.0],
                    [0.16, 749.0],
                    [0.145, 793.0],
                    [0.07, 814.0],
                ],
            ),
            (
                300.0,
                [
                    [0.05, 686.0],
                    [0.13, 706.0],
                    [0.21, 754.0],
                    [0.195, 790.0],
                    [0.1, 826.0],
                ],
            ),
            (
                400.0,
                [
                    [0.055, 673.0],
                    [0.14, 695.0],
                    [0.225, 740.0],
                    [0.215, 764.0],
                    [0.12, 830.0],
                ],
            ),
            (
                470.0,
                [
                    [0.06, 658.0],
                    [0.14, 687.0],
                    [0.225, 735.0],
                    [0.215, 759.0],
                    [0.125, 831.0],
                ],
            ),
            (
                560.0,
                [
                    [0.06, 656.0],
                    [0.14, 684.0],
                    [0.215, 732.0],
                    [0.205, 757.0],
                    [0.125, 832.0],
                ],
            ),
            (
                621.0,
                [
                    [0.058, 660.0],
                    [0.135, 686.0],
                    [0.205, 731.0],
                    [0.195, 757.0],
                    [0.12, 832.0],
                ],
            ),
        ],
    );
    // Detrás del escalón de la panza.
    let cola = Casco::new(
        L,
        &[
            (
                621.0,
                [
                    [0.058, 660.0],
                    [0.135, 686.0],
                    [0.205, 731.0],
                    [0.195, 757.0],
                    [0.12, 776.0],
                ],
            ),
            (
                740.0,
                [
                    [0.05, 672.0],
                    [0.11, 692.0],
                    [0.155, 727.0],
                    [0.14, 754.0],
                    [0.07, 763.0],
                ],
            ),
            (
                860.0,
                [
                    [0.042, 684.0],
                    [0.08, 700.0],
                    [0.105, 725.0],
                    [0.092, 748.0],
                    [0.045, 757.0],
                ],
            ),
            (
                980.0,
                [
                    [0.03, 699.0],
                    [0.055, 710.0],
                    [0.068, 724.0],
                    [0.058, 740.0],
                    [0.028, 750.0],
                ],
            ),
            (
                1090.0,
                [
                    [0.018, 711.0],
                    [0.032, 716.0],
                    [0.038, 724.0],
                    [0.032, 736.0],
                    [0.014, 743.0],
                ],
            ),
            (
                1178.0,
                [
                    [0.004, 720.0],
                    [0.007, 721.0],
                    [0.008, 722.0],
                    [0.007, 723.0],
                    [0.004, 724.0],
                ],
            ),
        ],
    );
    let x = 0.165;
    let lado = Casco::new(
        L,
        &[
            (
                432.0,
                [
                    [0.03, 703.0],
                    [0.06, 706.0],
                    [0.075, 720.0],
                    [0.07, 736.0],
                    [0.03, 741.0],
                ],
            ),
            (
                480.0,
                [
                    [0.03, 702.0],
                    [0.062, 706.0],
                    [0.08, 721.0],
                    [0.075, 742.0],
                    [0.03, 748.0],
                ],
            ),
            (
                640.0,
                [
                    [0.028, 709.0],
                    [0.055, 713.0],
                    [0.07, 727.0],
                    [0.065, 745.0],
                    [0.028, 751.0],
                ],
            ),
            (
                850.0,
                [
                    [0.018, 726.0],
                    [0.035, 728.0],
                    [0.042, 735.0],
                    [0.036, 743.0],
                    [0.016, 746.0],
                ],
            ),
        ],
    );
    let tobera = Casco::new(
        L,
        &[
            (
                846.0,
                [
                    [0.02, 725.0],
                    [0.036, 727.0],
                    [0.044, 735.0],
                    [0.036, 743.0],
                    [0.016, 746.0],
                ],
            ),
            (
                908.0,
                [
                    [0.018, 727.0],
                    [0.032, 729.0],
                    [0.04, 736.0],
                    [0.032, 743.0],
                    [0.014, 745.0],
                ],
            ),
        ],
    );
    let aleta: &[[f32; 2]] = &[
        [1000.0, 716.0],
        [1030.0, 692.0],
        [1062.0, 675.0],
        [1106.0, 671.0],
        [1140.0, 691.0],
        [1180.0, 721.0],
        [1120.0, 730.0],
    ];
    let menor: Vec<[f32; 2]> = aleta
        .iter()
        .map(|[a, b]| [1095.0 + (a - 1095.0) * 0.94, 712.0 + (b - 712.0) * 0.92])
        .collect();
    let aleron: &[[f32; 2]] = &[
        [1026.0, 671.0],
        [1066.0, 663.0],
        [1160.0, 665.0],
        [1160.0, 674.0],
        [1066.0, 676.0],
    ];
    let enteros: Vec<Grupo> = vec![
        (
            DELANTE,
            false,
            [
                vec![casco.tapa(NEGRO, true)],
                casco.trozo([60.0, 100.0], NEGRO, [NEGRO, NEGRO, PINTURA, CLARO], CLARO),
                casco.trozo([100.0, 170.0], NEGRO, [NEGRO, NEGRO, PINTURA, CLARO], CLARO),
                casco.trozo(
                    [170.0, 300.0],
                    NEGRO,
                    [NEGRO, PINTURA, PINTURA, CLARO],
                    CLARO,
                ),
                casco.trozo(
                    [300.0, 400.0],
                    PINTURA,
                    [PINTURA, PINTURA, PINTURA, CLARO],
                    CLARO,
                ),
            ]
            .concat(),
        ),
        (
            COLA,
            false,
            [
                casco.trozo(
                    [400.0, 621.0],
                    PINTURA,
                    [PINTURA, PINTURA, PINTURA, CLARO],
                    CLARO,
                ),
                vec![casco.tapa(GRIS, false)],
                cola.trozo(
                    [621.0, 1178.0],
                    PINTURA,
                    [PINTURA, PINTURA, PINTURA, CLARO],
                    CLARO,
                ),
                // La aleta de la cola, más fina en los bordes, y el borde de la panza.
                vec![
                    // El alerón de encima de la aleta, de lado a lado.
                    chapa(PINTURA, L, (aleron, -0.24), (aleron, 0.24)),
                    chapa(PINTURA, L, (aleta, 0.0), (&menor, 0.014)),
                    espejo(&chapa(PINTURA, L, (aleta, 0.0), (&menor, 0.014))),
                    chapa(
                        GRIS,
                        L,
                        (
                            &[
                                [560.0, 828.0],
                                [640.0, 829.0],
                                [640.0, 833.0],
                                [560.0, 834.0],
                            ],
                            -0.125,
                        ),
                        (
                            &[
                                [560.0, 828.0],
                                [640.0, 829.0],
                                [640.0, 833.0],
                                [560.0, 834.0],
                            ],
                            0.125,
                        ),
                    ),
                ],
            ]
            .concat(),
        ),
    ];
    let motorcito = |t: Vec<Trozo>| correr(t, x);
    let soporte = |a: f32, b: f32| {
        casco.mancha(
            GRIS,
            [
                [a + 10.0, b],
                [a + 40.0, b - 2.0],
                [a + 45.0, b + 14.0],
                [a, b + 16.0],
            ],
            0.008,
        )
    };
    let derecha = vec![
        (
            [DELANTE; 2],
            true,
            vec![
                casco.linea(
                    CLARO,
                    &[
                        [75.0, 770.0],
                        [100.0, 771.0],
                        [135.0, 760.0],
                        [170.0, 749.0],
                        [173.0, 727.0],
                        [235.0, 714.0],
                        [299.0, 706.0],
                        [302.0, 690.0],
                    ],
                    3.0,
                ),
                casco.linea(GRIS, &[[205.0, 696.0], [196.0, 720.0]], 2.5),
                casco.linea(GRIS, &[[258.0, 690.0], [252.0, 710.0]], 2.5),
                casco.linea(
                    CLARO,
                    &[[110.0, 733.0], [150.0, 716.0], [190.0, 706.0]],
                    1.8,
                ),
                casco.aro(PLOMO, [255.0, 731.0], 15.0, 6.0, [0.0, TAU]),
                casco.mancha(
                    PLOMO,
                    [
                        [249.0, 726.0],
                        [261.0, 726.0],
                        [261.0, 736.0],
                        [249.0, 736.0],
                    ],
                    0.005,
                ),
                casco.linea(CLARO, &[[212.0, 739.0], [226.0, 738.0]], 4.0),
                casco.linea(CLARO, &[[279.0, 727.0], [293.0, 726.0]], 4.0),
                casco.mancha(
                    GRIS,
                    [
                        [168.0, 772.0],
                        [181.0, 770.0],
                        [166.0, 791.0],
                        [142.0, 792.0],
                    ],
                    0.006,
                ),
                casco.mancha(
                    PLOMO,
                    [
                        [275.0, 778.0],
                        [295.0, 774.0],
                        [280.0, 792.0],
                        [256.0, 793.0],
                    ],
                    0.006,
                ),
                soporte(398.0, 748.0),
            ],
        ),
        (
            [COLA; 2],
            true,
            vec![
                soporte(515.0, 742.0),
                // Los arcos de la panza y su sombra.
                casco.mancha(
                    GRIS,
                    [
                        [530.0, 772.0],
                        [612.0, 766.0],
                        [585.0, 800.0],
                        [560.0, 812.0],
                    ],
                    0.005,
                ),
                casco.linea(
                    PLOMO,
                    &[
                        [372.0, 826.0],
                        [400.0, 800.0],
                        [440.0, 783.0],
                        [520.0, 768.0],
                    ],
                    2.4,
                ),
                casco.linea(
                    PLOMO,
                    &[
                        [420.0, 822.0],
                        [445.0, 800.0],
                        [490.0, 783.0],
                        [555.0, 770.0],
                    ],
                    2.4,
                ),
                casco.linea(
                    PLOMO,
                    &[
                        [545.0, 824.0],
                        [565.0, 797.0],
                        [590.0, 778.0],
                        [618.0, 768.0],
                    ],
                    2.4,
                ),
                casco.linea(GRIS, &[[400.0, 692.0], [460.0, 686.0], [530.0, 681.0]], 3.0),
                // La raya verde y su aro.
                cola.linea(VERDE, &[[938.0, 696.0], [938.0, 717.0]], 5.0),
                cola.linea(VERDE, &[[938.0, 739.0], [938.0, 752.0]], 5.0),
                cola.aro(VERDE, [938.0, 728.0], 10.5, 4.0, [0.0, TAU]),
                cola.aro(NEGRO, [938.0, 728.0], 4.0, 7.0, [0.0, TAU]),
                barra(
                    PINTURA,
                    L.en([884.0, 690.0], 0.0),
                    L.en([896.0, 678.0], 0.0),
                    0.006,
                ),
                chapa(
                    NEGRO,
                    L,
                    (
                        &[
                            [1056.0, 690.0],
                            [1080.0, 688.0],
                            [1078.0, 698.0],
                            [1052.0, 700.0],
                        ],
                        0.013,
                    ),
                    (
                        &[
                            [1056.0, 690.0],
                            [1080.0, 688.0],
                            [1078.0, 698.0],
                            [1052.0, 700.0],
                        ],
                        0.0165,
                    ),
                ),
            ],
        ),
        (
            LADOS,
            false,
            [
                motorcito(lado.trozo([432.0, 480.0], CLARO, [CLARO; 4], CLARO)),
                motorcito(lado.trozo(
                    [480.0, 850.0],
                    PINTURA,
                    [PINTURA, HONDO, HONDO, HONDO],
                    HONDO,
                )),
                motorcito(vec![lado.tapa(NEGRO, true), tobera.tapa(LUZ, false)]),
                motorcito(tobera.trozo([846.0, 908.0], NEGRO, [NEGRO; 4], NEGRO)),
                // Su cañón.
                canon(
                    L,
                    [[165.0, 786.0], [421.0, 783.0]],
                    [0.208, 0.15],
                    [CLARO, NEGRO, PINTURA],
                ),
            ]
            .concat(),
        ),
        (
            LADOS,
            true,
            motorcito(vec![
                lado.linea(CLARO, &[[438.0, 708.0], [446.0, 736.0]], 2.0),
                lado.linea(CLARO, &[[700.0, 738.0], [716.0, 739.0]], 4.0),
            ]),
        ),
    ];
    reunir(enteros, derecha)
}

/// Sus colores, con el de su casco.
pub fn tonos(p: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (p, b),
        ([p[0] * 0.72, p[1] * 0.55, p[2] * 0.7], b),
        ([0.66, 0.67, 0.68], b),
        ([0.07, 0.075, 0.085], b),
        ([1.0, 1.0, 0.97], 1.09 * b),
        ([0.5, 0.75, 1.0], 1.4),
        ([0.5, 0.75, 0.25], b),
        ([0.38, 0.42, 0.46], b),
    ])
}

/// De dónde salen sus llamas.
pub fn toberas() -> [V3; 2] {
    [L.en([920.0, 736.0], 0.165), L.en([920.0, 736.0], -0.165)]
}

/// La boca del cañón de la derecha.
pub fn boca() -> V3 {
    L.en([161.0, 786.0], 0.208)
}

/// Lo que cuenta para los impactos: dónde está cada placa y hacia dónde mira.
pub fn forma() -> Forma {
    let [x, y, z] = [0.2, 0.02, 0.1];
    de_placas(vec![
        ([0.0, 0.0, -0.65], [0.0, 0.2, -1.0]),
        ([0.0, 0.05, 0.4], [0.0, 0.3, 1.0]),
        ([-x, y, z], [-1.0, 0.0, 0.0]),
        ([x, y, z], [1.0, 0.0, 0.0]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aerodeslizador::PLACAS;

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
        assert!((0.95..1.2).contains(&lejos), "{lejos}");
    }
}
