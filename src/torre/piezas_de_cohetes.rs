//! Las piezas de una torre de cohetes: la plataforma de ocho lados, la mesa que gira con sus dos pilares y, entre ellos, la
//! caja de los tubos, que sube y baja. Como las de la otra: miran hacia +z y se miden desde el eje de la caja.

use super::cohetes::{FILAS, MEDIOS, TUBOS, Z, tubo};
use super::piezas::{
    BASE, CABINA, CANONES, HUNDIDA, Obra, P2, Pieza, Tono, bola, caja, loft, ocho, placa, rodillo,
    torno,
};
use super::{EJE_DE_COHETES, RADIO_DE_COHETES};
use crate::mates::*;
use std::f32::consts::PI;
use std::sync::OnceLock;

/// Del centro a la cara de dentro de cada pilar, donde se apoyan en la mesa y lo gruesos que son.
const PILAR: f32 = 0.8;
const PIE: f32 = -1.75;
const GORDO: f32 = 0.46;

/// Todas, una sola vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut obra = Obra {
            hueso: BASE,
            ..Obra::default()
        };
        plataforma(&mut obra);
        obra.hueso = CABINA;
        pilares(&mut obra);
        obra.hueso = CANONES;
        lanzadera(&mut obra);
        obra.piezas
    })
}

/// La caja de los tubos: el cuello liso de delante, las costillas de los costados y la bandeja de debajo.
fn lanzadera(obra: &mut Obra) {
    let [a, b] = MEDIOS;
    let [z0, z1] = Z;
    let zc = z1 - 0.3 * (z1 - z0);
    // El corte: arriba, las esquinas muy cortadas; abajo, poco.
    let sec = |z: f32, k: f32| -> Vec<V3> {
        let (a, b) = (a * k, b * k);
        let c = 0.42 * a.min(b);
        let d = 0.16 * a.min(b);
        vec![
            [-a + d, -b, z],
            [a - d, -b, z],
            [a, -b + d, z],
            [a, b - 1.25 * c, z],
            [a - c, b, z],
            [-a + c, b, z],
            [-a, b - 1.25 * c, z],
            [-a, -b + d, z],
        ]
    };
    obra.pon(loft(
        Tono::Cuerpo,
        &[
            sec(zc, 0.97),
            sec(zc + 0.05, 1.0),
            sec(z1 - 0.03, 1.0),
            sec(z1, 0.975),
        ],
        true,
        false,
        &[],
    ));
    obra.pon(loft(
        Tono::Cuerpo,
        &[sec(z0, 0.82), sec(z0 + 0.12, 0.9), sec(zc, 0.9)],
        true,
        false,
        &[],
    ));
    // La cara de los tubos, y los cohetes que asoman.
    obra.pon(loft(
        Tono::Claro,
        &[sec(z1 - 0.01, 0.93), sec(z1 + 0.012, 0.92)],
        true,
        false,
        &[],
    ));
    let r = 0.33 * (2.0 * b * 0.86 / FILAS.len() as f32);
    for cual in 0..TUBOS {
        let sitio = tubo(cual);
        obra.pon(bola(
            Tono::Cuerpo,
            sitio,
            12,
            &[
                [z1, r * 1.16],
                [z1 + 0.02, r * 1.16],
                [z1 + 0.02, r],
                [z1 + 0.014, r],
            ],
            &[],
        ));
        obra.pon(bola(
            Tono::Negro,
            sitio,
            12,
            &[[z1, r], [z1 + 0.0205, r]],
            &[],
        ));
        // El cohete, que se ve mientras no ha salido.
        let desde = obra.cuantas();
        obra.fino(bola(
            Tono::Cuerpo,
            sitio,
            10,
            &[
                [z1, 0.042],
                [z1 + 0.05, 0.042],
                [z1 + 0.075, 0.03],
                [z1 + 0.085, 0.01],
            ],
            &[],
        ));
        obra.fino(bola(
            Tono::Naranja,
            sitio,
            10,
            &[[z1 + 0.026, 0.044], [z1 + 0.036, 0.044]],
            &[],
        ));
        for pieza in &mut obra.piezas[desde..] {
            pieza.cohete = Some(cual);
        }
    }
    for s in [1.0f32, -1.0] {
        // El costado de costillas: el fondo oscuro y la rejilla encima.
        let (y0, y1) = (-0.72 * b, b - 0.66 * a.min(b));
        let (c0, c1) = (z0 + 0.2, zc - 0.03);
        let x = s * 0.9 * a;
        obra.pon(caja(
            Tono::Diente,
            [x - s * 0.02, x + s * 0.008],
            [y0, y1],
            [c0, c1],
        ));
        for k in 0..6 {
            let z = c0 + (c1 - c0 - 0.03) * k as f32 / 5.0;
            obra.pon(caja(
                Tono::Claro,
                [x, x + s * 0.1 * a],
                [y0, y1],
                [z, z + 0.03],
            ));
        }
        for k in 0..6 {
            let y = y0 + (y1 - y0 - 0.03) * k as f32 / 5.0;
            obra.pon(caja(
                Tono::Claro,
                [x, x + s * 0.08 * a],
                [y, y + 0.03],
                [c0, c1],
            ));
        }
        // Los enganches del borde de delante, y el tubo de abajo.
        for y in [0.42 * b, -0.35 * b] {
            obra.pon(caja(
                Tono::Acero,
                [s * a * 0.98, s * (a + 0.05)],
                [y - 0.025, y + 0.025],
                [z1 - 0.12, z1 + 0.03],
            ));
            obra.fino(caja(
                Tono::Diente,
                [s * a * 0.98, s * (a + 0.075)],
                [y - 0.05, y + 0.05],
                [z1 - 0.07, z1 - 0.03],
            ));
        }
        obra.pon(bola(
            Tono::Claro,
            [s * 0.86 * a, -b - 0.01],
            12,
            &[
                [z0 + 0.25, 0.03],
                [z0 + 0.28, 0.055],
                [z1 - 0.42, 0.055],
                [z1 - 0.38, 0.03],
            ],
            &[],
        ));
    }
    // La bandeja, con sus ranuras.
    obra.pon(loft(
        Tono::Claro,
        &[
            ocho(
                [-0.72 * a, 0.72 * a],
                [-b - 0.16, -b + 0.02],
                0.04,
                z0 + 0.1,
            ),
            ocho(
                [-0.72 * a, 0.72 * a],
                [-b - 0.16, -b + 0.02],
                0.04,
                z1 - 0.5,
            ),
            ocho([-0.6 * a, 0.6 * a], [-b - 0.05, -b + 0.02], 0.02, z1 - 0.12),
        ],
        true,
        false,
        &[],
    ));
    for k in 0..4 {
        let x = (k as f32 - 1.5) * 0.3 * a;
        obra.fino(caja(
            Tono::Negro,
            [x - 0.03 * a, x + 0.03 * a],
            [-b - 0.166, -b - 0.15],
            [z0 + 0.3, z1 - 0.62],
        ));
    }
    for (x, y) in [(-0.4, 0.4), (0.4, 0.4), (-0.4, -0.35), (0.4, -0.35)] {
        obra.fino(bola(
            Tono::Acero,
            [x * a, y * b],
            14,
            &[[z0 - 0.06, 0.13 * a], [z0 + 0.02, 0.16 * a]],
            &[],
        ));
    }
}

/// Una placa atornillada del costado de un pilar, con su asa.
fn tapa(obra: &mut Obra, x: f32, s: f32, z: P2, y: P2) {
    obra.pon(placa(Tono::Claro, x, s * 0.022, z, y, 0.025));
    let (zm, ym) = ((z[0] + z[1]) / 2.0, (y[0] + y[1]) / 2.0);
    obra.fino(caja(
        Tono::Diente,
        [x, x + s * 0.045],
        [ym - 0.06, ym + 0.06],
        [zm - 0.02, zm + 0.02],
    ));
    for zz in [z[0] + 0.03, zm, z[1] - 0.03] {
        for yy in [y[0] + 0.03, y[1] - 0.03] {
            obra.fino(caja(
                Tono::Acero,
                [x, x + s * 0.032],
                [yy - 0.009, yy + 0.009],
                [zz - 0.009, zz + 0.009],
            ));
        }
    }
}

/// Los dos pilares, entre los que sube y baja la caja, y la mesa que gira.
fn pilares(obra: &mut Obra) {
    let (x, pie, g) = (PILAR, PIE, GORDO);
    for s in [1.0f32, -1.0] {
        let sec = |y: f32, z0: f32, z1: f32, e: f32, c: f32| -> Vec<V3> {
            let (a, b) = (x + g / 2.0 - e / 2.0, x + g / 2.0 + e / 2.0);
            vec![
                [s * a, y, z0],
                [s * (b - c), y, z0],
                [s * b, y, z0 + c],
                [s * b, y, z1 - c],
                [s * (b - c), y, z1],
                [s * a, y, z1],
            ]
        };
        let h = -pie;
        obra.pon(loft(
            Tono::Cuerpo,
            &[
                sec(pie, -0.5, 0.5, g, 0.1),
                sec(pie + 0.3 * h, -0.62, 0.6, g, 0.13),
                sec(-0.05 * h, -0.56, 0.5, g, 0.13),
                sec(0.28, -0.42, 0.36, g, 0.12),
                sec(0.38, -0.34, 0.3, g * 0.9, 0.1),
            ],
            true,
            false,
            &[],
        ));
        // La falda, más ancha.
        obra.pon(loft(
            Tono::Gris,
            &[
                sec(pie, -0.56, 0.68, g + 0.05, 0.14),
                sec(pie + 0.3 * h, -0.67, 0.58, g + 0.06, 0.16),
            ],
            true,
            false,
            &[],
        ));
        let f = x + g;
        tapa(obra, s * f, s, [-0.26, 0.2], [-0.16, 0.22]);
        tapa(obra, s * f, s, [-0.16, 0.12], [-0.2 - 0.3 * h, -0.26]);
        tapa(
            obra,
            s * f,
            s,
            [-0.16, 0.12],
            [pie + 0.38 * h, pie + 0.52 * h],
        );
        tapa(
            obra,
            s * (f + 0.03),
            s,
            [-0.16, 0.14],
            [pie + 0.05 * h, pie + 0.25 * h],
        );
        // Las orejas de delante, y el muñón por dentro.
        for y in [pie + 0.12 * h, pie + 0.45 * h] {
            obra.pon(rodillo(
                Tono::Claro,
                [[s * (x + 0.1), y, 0.66], [s * (x + 0.24), y, 0.66]],
                14,
                &[[0.0, 0.07], [1.0, 0.07]],
            ));
            obra.pon(caja(
                Tono::Claro,
                [s * (x + 0.12), s * (x + 0.22)],
                [y - 0.06, y + 0.06],
                [0.45, 0.66],
            ));
            obra.fino(rodillo(
                Tono::Negro,
                [[s * (x + 0.09), y, 0.66], [s * (x + 0.25), y, 0.66]],
                10,
                &[[0.0, 0.03], [1.0, 0.03]],
            ));
        }
        obra.pon(rodillo(
            Tono::Acero,
            [[s * (x - 0.1), 0.0, 0.0], [s * (x + 0.03), 0.0, 0.0]],
            20,
            &[[0.0, 0.16], [1.0, 0.2]],
        ));
    }
    let r = x + g + 0.22;
    obra.pon(torno(
        Tono::Cuerpo,
        56,
        &[
            [r + 0.1, pie - 0.2],
            [r + 0.1, pie - 0.1],
            [r, pie - 0.08],
            [r, pie],
            [r - 0.04, pie + 0.02],
        ],
        false,
    ));
}

/// La plataforma de ocho lados, con las bridas oscuras de las esquinas.
fn plataforma(obra: &mut Obra) {
    let (r, y0, y1) = (RADIO_DE_COHETES, -EJE_DE_COHETES, PIE - 0.18);
    obra.pon(torno(
        Tono::Cuerpo,
        8,
        &[
            [r + 0.1, y0 - HUNDIDA],
            [r + 0.1, y0 + 0.5 * (y1 - y0)],
            [r, y1],
        ],
        false,
    ));
    for i in 0..4 {
        let g = PI / 4.0 + i as f32 * PI / 2.0;
        let d = obra.cuantas();
        let z = 0.93 * r;
        obra.pon(caja(
            Tono::Claro,
            [-0.42, 0.42],
            [y0, y1 + 0.06],
            [z - 0.2, z + 0.16],
        ));
        for k in 0..9 {
            let x = -0.36 + 0.09 * k as f32;
            obra.pon(rodillo(
                Tono::Diente,
                [
                    [x - 0.028, y1 - 0.06, z + 0.12],
                    [x + 0.028, y1 - 0.06, z + 0.12],
                ],
                14,
                &[[0.0, 0.15], [1.0, 0.15]],
            ));
        }
        obra.pon(caja(
            Tono::Acero,
            [-0.5, 0.5],
            [y1 + 0.02, y1 + 0.1],
            [z - 0.14, z - 0.02],
        ));
        for x in [-0.3, 0.0, 0.3] {
            obra.fino(caja(
                Tono::Diente,
                [x - 0.05, x + 0.05],
                [y1 + 0.05, y1 + 0.15],
                [z - 0.12, z + 0.06],
            ));
        }
        obra.gira(d, g);
    }
    for i in 0..4 {
        let g = i as f32 * PI / 2.0;
        let d = obra.cuantas();
        for x in [-0.3, -0.1, 0.1, 0.3] {
            obra.fino(torno(
                Tono::Acero,
                8,
                &[[0.03, y1 - 0.01], [0.03, y1 + 0.02]],
                false,
            ));
            let k = obra.cuantas() - 1;
            obra.corre(k, |[a, b, e]| [a + x, b, e + 0.86 * r]);
        }
        obra.gira(d, g);
    }
}

#[cfg(test)]
mod tests {
    use super::super::cohetes::BOCA;
    use super::super::piezas::tests::{mide, son_macizas};
    use super::*;

    #[test]
    fn las_piezas_son_macizas_y_miran_hacia_fuera() {
        let total = son_macizas(piezas());
        assert!((5000..13000).contains(&total), "{total}");
    }

    #[test]
    fn la_caja_lleva_un_cohete_en_cada_tubo_y_cabe_entre_los_pilares() {
        let mut cohetes: Vec<_> = piezas().iter().filter_map(|p| p.cohete).collect();
        cohetes.dedup();
        assert_eq!(cohetes, (0..TUBOS).collect::<Vec<_>>());
        let [abajo, arriba] = mide(piezas(), CANONES);
        assert!(arriba[0] < PILAR && abajo[0] > -PILAR, "{arriba:?}");
        assert!((arriba[2] - BOCA).abs() < 0.1 && (abajo[2] - Z[0]).abs() < 0.1);
        // Mire adonde mire, no toca la mesa.
        let lejos = (piezas().iter().filter(|p| p.hueso == CANONES))
            .flat_map(|p| &p.triangulos)
            .flat_map(|t| t.0)
            .fold(0.0, |m: f32, [_, y, z]| m.max(y.hypot(z)));
        assert!(lejos < -PIE, "{lejos}");
        let [abajo, arriba] = mide(piezas(), BASE);
        assert!((abajo[1] + EJE_DE_COHETES + HUNDIDA).abs() < 0.01);
        assert!((arriba[0] - RADIO_DE_COHETES).abs() < 0.2, "{arriba:?}");
    }
}
