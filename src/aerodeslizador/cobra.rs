//! La Cobra: cabina larga de cristal en el morro, motor sobre el lomo, dos más a los lados y la cola fina con las
//! aletas hacia abajo. Mira hacia -z, y +x es su derecha.

use super::lamina::*;
use crate::caza::piezas::*;
use crate::mates::*;
use crate::solido::Forma;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

const PINTURA: usize = 0;
const GRIS: usize = 1;
const PLOMO: usize = 2;
const NEGRO: usize = 3;
const CLARO: usize = 4;
const LUZ: usize = 5;
const NARANJA: usize = 6;
const ROJO: usize = 7;

const DELANTE: usize = 0;
const COLA: usize = 1;
const LADOS: [usize; 2] = [3, 2];

const L: Lamina = Lamina {
    centro: [600.0, 262.0],
    unidad: 500.0,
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
                70.0,
                [
                    [0.004, 328.0],
                    [0.008, 329.0],
                    [0.01, 330.0],
                    [0.008, 331.0],
                    [0.004, 332.0],
                ],
            ),
            (
                110.0,
                [
                    [0.025, 291.0],
                    [0.06, 313.0],
                    [0.075, 337.0],
                    [0.062, 344.0],
                    [0.03, 349.0],
                ],
            ),
            (
                185.0,
                [
                    [0.05, 252.0],
                    [0.122, 289.0],
                    [0.148, 313.0],
                    [0.13, 345.0],
                    [0.06, 357.0],
                ],
            ),
            (
                285.0,
                [
                    [0.055, 232.0],
                    [0.12, 260.0],
                    [0.18, 317.0],
                    [0.16, 344.0],
                    [0.07, 358.0],
                ],
            ),
            (
                380.0,
                [
                    [0.055, 208.0],
                    [0.135, 240.0],
                    [0.198, 315.0],
                    [0.17, 330.0],
                    [0.075, 357.0],
                ],
            ),
            (
                450.0,
                [
                    [0.055, 190.0],
                    [0.14, 230.0],
                    [0.2, 311.0],
                    [0.175, 321.0],
                    [0.075, 354.0],
                ],
            ),
            (
                560.0,
                [
                    [0.07, 205.0],
                    [0.14, 225.0],
                    [0.19, 299.0],
                    [0.165, 309.0],
                    [0.07, 335.0],
                ],
            ),
            (
                700.0,
                [
                    [0.07, 207.0],
                    [0.115, 221.0],
                    [0.15, 280.0],
                    [0.13, 292.0],
                    [0.055, 306.0],
                ],
            ),
            (
                810.0,
                [
                    [0.055, 201.0],
                    [0.085, 212.0],
                    [0.095, 240.0],
                    [0.08, 262.0],
                    [0.04, 274.0],
                ],
            ),
            (
                900.0,
                [
                    [0.045, 195.0],
                    [0.065, 208.0],
                    [0.068, 217.0],
                    [0.055, 232.0],
                    [0.025, 241.0],
                ],
            ),
            (
                1010.0,
                [
                    [0.035, 200.0],
                    [0.05, 208.0],
                    [0.052, 215.0],
                    [0.04, 230.0],
                    [0.018, 239.0],
                ],
            ),
            (
                1100.0,
                [
                    [0.02, 207.0],
                    [0.028, 209.0],
                    [0.028, 211.0],
                    [0.022, 213.0],
                    [0.01, 215.0],
                ],
            ),
        ],
    );
    let motor = Casco::new(
        L,
        &[
            (
                455.0,
                [
                    [0.035, 158.0],
                    [0.068, 163.0],
                    [0.082, 180.0],
                    [0.082, 205.0],
                    [0.06, 212.0],
                ],
            ),
            (
                490.0,
                [
                    [0.045, 150.0],
                    [0.082, 157.0],
                    [0.095, 180.0],
                    [0.095, 206.0],
                    [0.07, 213.0],
                ],
            ),
            (
                567.0,
                [
                    [0.045, 148.0],
                    [0.085, 156.0],
                    [0.1, 180.0],
                    [0.1, 206.0],
                    [0.07, 213.0],
                ],
            ),
            (
                660.0,
                [
                    [0.045, 146.0],
                    [0.085, 154.0],
                    [0.1, 178.0],
                    [0.1, 204.0],
                    [0.07, 212.0],
                ],
            ),
            (
                780.0,
                [
                    [0.04, 150.0],
                    [0.075, 157.0],
                    [0.088, 175.0],
                    [0.085, 196.0],
                    [0.06, 206.0],
                ],
            ),
            (
                874.0,
                [
                    [0.03, 157.0],
                    [0.06, 161.0],
                    [0.07, 172.0],
                    [0.066, 187.0],
                    [0.04, 193.0],
                ],
            ),
        ],
    );
    // Un motor de un lado, a la distancia del eje a la que va.
    let x = 0.17;
    let lado = Casco::new(
        L,
        &[
            (
                420.0,
                [
                    [0.005, 238.0],
                    [0.008, 239.0],
                    [0.01, 240.0],
                    [0.008, 241.0],
                    [0.005, 242.0],
                ],
            ),
            (
                520.0,
                [
                    [0.025, 227.0],
                    [0.05, 233.0],
                    [0.062, 243.0],
                    [0.055, 252.0],
                    [0.02, 257.0],
                ],
            ),
            (
                640.0,
                [
                    [0.035, 226.0],
                    [0.07, 235.0],
                    [0.088, 255.0],
                    [0.075, 278.0],
                    [0.03, 287.0],
                ],
            ),
            (
                760.0,
                [
                    [0.035, 231.0],
                    [0.066, 239.0],
                    [0.082, 256.0],
                    [0.07, 276.0],
                    [0.03, 284.0],
                ],
            ),
            (
                850.0,
                [
                    [0.025, 240.0],
                    [0.05, 245.0],
                    [0.06, 258.0],
                    [0.05, 272.0],
                    [0.02, 278.0],
                ],
            ),
        ],
    );
    let tobera = Casco::new(
        L,
        &[
            (
                850.0,
                [
                    [0.02, 243.0],
                    [0.042, 247.0],
                    [0.05, 258.0],
                    [0.042, 269.0],
                    [0.018, 274.0],
                ],
            ),
            (
                902.0,
                [
                    [0.018, 245.0],
                    [0.038, 248.0],
                    [0.045, 258.0],
                    [0.038, 267.0],
                    [0.016, 271.0],
                ],
            ),
        ],
    );
    let enteros: Vec<Grupo> = vec![
        (
            DELANTE,
            false,
            [
                vec![casco.tapa(NEGRO, true)],
                casco.trozo([70.0, 110.0], NEGRO, [NEGRO; 4], NEGRO),
                casco.trozo(
                    [110.0, 185.0],
                    NEGRO,
                    [NEGRO, NEGRO, PINTURA, PINTURA],
                    PINTURA,
                ),
                casco.trozo(
                    [185.0, 285.0],
                    NEGRO,
                    [NEGRO, GRIS, PINTURA, PINTURA],
                    CLARO,
                ),
                casco.trozo(
                    [285.0, 450.0],
                    PINTURA,
                    [PINTURA, GRIS, PINTURA, CLARO],
                    CLARO,
                ),
                // La sonda de debajo del morro.
                vec![barra(
                    CLARO,
                    L.en([131.0, 350.0], 0.0),
                    L.en([131.0, 366.0], 0.0),
                    0.014,
                )],
            ]
            .concat(),
        ),
        (
            COLA,
            false,
            [
                casco.trozo(
                    [450.0, 560.0],
                    PINTURA,
                    [PINTURA, GRIS, PINTURA, CLARO],
                    CLARO,
                ),
                casco.trozo(
                    [560.0, 810.0],
                    PINTURA,
                    [PINTURA, PLOMO, PINTURA, PLOMO],
                    CLARO,
                ),
                casco.trozo(
                    [810.0, 1100.0],
                    PINTURA,
                    [PINTURA, CLARO, CLARO, CLARO],
                    CLARO,
                ),
                vec![casco.tapa(GRIS, false)],
                motor.trozo([455.0, 490.0], GRIS, [GRIS; 4], GRIS),
                motor.trozo([490.0, 567.0], NARANJA, [NARANJA; 4], NARANJA),
                motor.trozo([567.0, 874.0], PLOMO, [PLOMO, PLOMO, PLOMO, NEGRO], PLOMO),
                vec![motor.tapa(NEGRO, true), motor.tapa(LUZ, false)],
                // El plano de lo alto de la cola.
                vec![chapa(
                    PINTURA,
                    L,
                    (
                        &[
                            [1000.0, 194.0],
                            [1040.0, 186.0],
                            [1133.0, 188.0],
                            [1133.0, 197.0],
                            [1040.0, 199.0],
                        ],
                        -0.24,
                    ),
                    (
                        &[
                            [1000.0, 194.0],
                            [1040.0, 186.0],
                            [1133.0, 188.0],
                            [1133.0, 197.0],
                            [1040.0, 199.0],
                        ],
                        0.24,
                    ),
                )],
            ]
            .concat(),
        ),
    ];
    let motorcito = |t: Vec<Trozo>| correr(t, x);
    let derecha = vec![
        (
            [DELANTE; 2],
            true,
            vec![
                // El marco naranja de la cabina, los brillos del cristal y los montantes.
                casco.linea(
                    NARANJA,
                    &[
                        [110.0, 339.0],
                        [150.0, 325.0],
                        [186.0, 314.0],
                        [188.0, 290.0],
                        [235.0, 272.0],
                        [286.0, 260.0],
                        [289.0, 236.0],
                    ],
                    8.0,
                ),
                casco.linea(
                    CLARO,
                    &[[118.0, 300.0], [150.0, 280.0], [205.0, 260.0]],
                    1.8,
                ),
                casco.linea(GRIS, &[[206.0, 246.0], [196.0, 284.0]], 2.5),
                casco.linea(GRIS, &[[250.0, 238.0], [243.0, 270.0]], 2.5),
                // El emblema y las rayas.
                casco.aro(ROJO, [332.0, 285.0], 19.0, 5.0, [PI * 0.62, PI * 1.38]),
                casco.aro(CLARO, [364.0, 279.0], 6.0, 1.8, [0.0, TAU]),
                casco.linea(NEGRO, &[[330.0, 282.0], [352.0, 281.0]], 7.0),
                casco.linea(ROJO, &[[398.0, 275.0], [446.0, 272.0]], 3.0),
                casco.linea(
                    CLARO,
                    &[
                        [200.0, 291.0],
                        [290.0, 260.0],
                        [380.0, 241.0],
                        [440.0, 233.0],
                    ],
                    1.8,
                ),
                casco.mancha(
                    PLOMO,
                    [
                        [301.0, 228.0],
                        [317.0, 226.0],
                        [309.0, 243.0],
                        [303.0, 242.0],
                    ],
                    0.005,
                ),
                casco.mancha(
                    PLOMO,
                    [
                        [332.0, 222.0],
                        [348.0, 220.0],
                        [341.0, 236.0],
                        [335.0, 236.0],
                    ],
                    0.005,
                ),
                casco.mancha(
                    PLOMO,
                    [
                        [365.0, 214.0],
                        [382.0, 212.0],
                        [374.0, 230.0],
                        [366.0, 230.0],
                    ],
                    0.005,
                ),
                barra(
                    CLARO,
                    L.en([271.0, 356.0], 0.05),
                    L.en([263.0, 373.0], 0.06),
                    0.007,
                ),
                barra(
                    CLARO,
                    L.en([435.0, 352.0], 0.05),
                    L.en([425.0, 375.0], 0.06),
                    0.007,
                ),
            ],
        ),
        (
            [COLA; 2],
            true,
            vec![
                casco.linea(ROJO, &[[476.0, 271.0], [530.0, 270.0]], 3.0),
                casco.aro(NEGRO, [440.0, 254.0], 6.0, 2.2, [0.0, TAU]),
                casco.aro(NEGRO, [470.0, 253.0], 6.0, 2.2, [0.0, TAU]),
                motor.linea(
                    CLARO,
                    &[[460.0, 165.0], [560.0, 160.0], [850.0, 164.0]],
                    1.8,
                ),
                motor.aro(CLARO, [676.0, 173.0], 13.0, 2.2, [0.0, TAU]),
                motor.mancha(
                    NEGRO,
                    [
                        [700.0, 206.0],
                        [820.0, 183.0],
                        [868.0, 178.0],
                        [866.0, 190.0],
                    ],
                    0.005,
                ),
                motor.mancha(
                    NEGRO,
                    [
                        [628.0, 147.0],
                        [642.0, 146.5],
                        [640.0, 152.0],
                        [633.0, 152.0],
                    ],
                    0.005,
                ),
                motor.mancha(
                    NEGRO,
                    [
                        [653.0, 147.0],
                        [667.0, 146.5],
                        [665.0, 152.0],
                        [658.0, 152.0],
                    ],
                    0.005,
                ),
                casco.linea(GRIS, &[[880.0, 212.0], [1080.0, 211.0]], 2.0),
            ],
        ),
        (
            [COLA; 2],
            false,
            vec![
                // Las aletas de la cola, hacia abajo y hacia fuera, con el borde gris.
                chapa(
                    PINTURA,
                    L,
                    (&[[1015.0, 232.0], [1085.0, 212.0], [1090.0, 236.0]], 0.02),
                    (&[[1097.0, 322.0], [1124.0, 322.0], [1124.0, 327.0]], 0.15),
                ),
                chapa(
                    GRIS,
                    L,
                    (
                        &[
                            [1066.0, 211.0],
                            [1099.0, 209.0],
                            [1099.0, 214.0],
                            [1088.0, 236.0],
                        ],
                        0.024,
                    ),
                    (
                        &[
                            [1122.0, 322.0],
                            [1140.0, 330.0],
                            [1140.0, 334.0],
                            [1122.0, 328.0],
                        ],
                        0.154,
                    ),
                ),
            ],
        ),
        (
            LADOS,
            false,
            [
                motorcito(lado.trozo([420.0, 850.0], PINTURA, [PINTURA; 4], PLOMO)),
                motorcito(tobera.trozo([850.0, 902.0], NEGRO, [NEGRO; 4], NEGRO)),
                motorcito(vec![lado.tapa(PLOMO, false), tobera.tapa(LUZ, false)]),
                // La aleta que cuelga de él.
                vec![chapa(
                    PINTURA,
                    L,
                    (
                        &[
                            [790.0, 270.0],
                            [846.0, 262.0],
                            [852.0, 275.0],
                            [812.0, 284.0],
                        ],
                        x + 0.03,
                    ),
                    (
                        &[
                            [838.0, 318.0],
                            [866.0, 316.0],
                            [866.0, 321.0],
                            [842.0, 322.0],
                        ],
                        x + 0.13,
                    ),
                )],
                // Su cañón.
                canon(
                    L,
                    [[190.0, 322.0], [434.0, 319.0]],
                    [0.204, 0.12],
                    [PLOMO, NEGRO, NARANJA],
                ),
            ]
            .concat(),
        ),
        (
            LADOS,
            true,
            motorcito(vec![lado.linea(
                NARANJA,
                &[
                    [560.0, 258.0],
                    [640.0, 249.0],
                    [740.0, 244.0],
                    [840.0, 248.0],
                ],
                5.0,
            )]),
        ),
    ];
    reunir(enteros, derecha)
}

/// Sus colores, con el de su casco.
pub fn tonos(pintura: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (pintura, b),
        ([0.62, 0.63, 0.63], b),
        ([0.36, 0.37, 0.4], b),
        ([0.07, 0.075, 0.085], b),
        ([1.0, 1.0, 0.97], 1.09 * b),
        ([0.5, 0.75, 1.0], 1.4),
        ([0.95, 0.6, 0.12], b),
        ([0.72, 0.13, 0.08], b),
    ])
}

/// De dónde salen sus llamas.
pub fn toberas() -> [V3; 2] {
    [L.en([915.0, 258.0], 0.17), L.en([915.0, 258.0], -0.17)]
}

/// La boca del cañón de la derecha.
pub fn boca() -> V3 {
    L.en([186.0, 322.0], 0.204)
}

/// Lo que cuenta para los impactos: dónde está cada placa y hacia dónde mira.
pub fn forma() -> Forma {
    let [x, y, z] = [0.2, 0.0, 0.1];
    de_placas(vec![
        ([0.0, 0.0, -0.62], [0.0, 0.2, -1.0]),
        ([0.0, 0.08, 0.4], [0.0, 0.3, 1.0]),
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
