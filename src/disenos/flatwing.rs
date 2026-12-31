//! La FlatWing: un ala volante ancha y baja, de planchas grises con el canto claro. La cabina es de cristales planos,
//! con dos cañones juntos debajo, y los motores van dentro, con sus tomas de aire encima.

use super::Diseno;
use super::taller::*;
use crate::caza::piezas::*;
use crate::mates::*;
use std::sync::OnceLock;

const GRIS: usize = 0;
const CLARO: usize = 1;
const OSCURO: usize = 2;
const NEGRO: usize = 3;
const CRISTAL: usize = 4;
const LUZ: usize = 5;
const COBRE: usize = 6;
const BLANCO: usize = 7;

pub const FLATWING: Diseno = Diseno {
    piezas,
    tonos,
    color: 0x7E808B,
    color_aristas: 0xC2C4CE,
    ancho_aristas: 2.0,
    brillo_aristas: 70.0,
    canones: &[[0.035, -0.055, -0.8], [-0.035, -0.055, -0.8]],
    motores: &[([0.2, 0.01, 0.66], 0.07), ([-0.2, 0.01, 0.66], 0.07)],
    ala: [1.25, 0.0, 0.32],
};

fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(armar)
}

fn armar() -> Vec<Pieza> {
    let mut o = Obra::default();
    cuerpo(&mut o);
    ala(&mut o);
    toma(&mut o);
    o.acabar()
}

fn cuerpo(o: &mut Obra) {
    let c = [
        medio(
            -0.72,
            &[
                [0.045, -0.015],
                [0.08, -0.035],
                [0.08, -0.075],
                [0.04, -0.095],
            ],
        ),
        medio(
            -0.6,
            &[[0.085, 0.01], [0.14, -0.025], [0.145, -0.07], [0.06, -0.11]],
        ),
        medio(
            -0.42,
            &[[0.13, 0.08], [0.2, 0.01], [0.22, -0.055], [0.09, -0.12]],
        ),
        medio(
            -0.2,
            &[[0.125, 0.15], [0.21, 0.07], [0.27, -0.045], [0.12, -0.12]],
        ),
        medio(
            0.1,
            &[[0.1, 0.17], [0.18, 0.09], [0.28, -0.04], [0.14, -0.115]],
        ),
        medio(
            0.42,
            &[[0.085, 0.145], [0.16, 0.08], [0.26, -0.035], [0.13, -0.105]],
        ),
        medio(
            0.66,
            &[[0.05, 0.07], [0.11, 0.035], [0.17, -0.03], [0.1, -0.07]],
        ),
    ];
    o.pon(
        false,
        casco(&c, [true, true], 0.0, |i, j| match (i, j) {
            (0, TAPA) => OSCURO,
            (_, 2..=4) => OSCURO,
            (0 | 1, 0 | 6) => CLARO,
            _ => GRIS,
        }),
    );
    let (arriba, fuera) = ([0.0, 1.0, 0.0], [1.0, 0.8, 0.0]);
    // Las planchas del lomo, oscuras entre costillas grises, y el cobre que asoma por las juntas.
    let mut t = Vec::new();
    for i in 3..6 {
        for [v0, v1] in [[0.06, 0.46], [0.54, 0.95]] {
            t.push(pintado(
                OSCURO,
                cara(&c, i, 7),
                &tira([0.5, v0], [0.86, v1]),
                arriba,
            ));
            t.push(pintado(
                OSCURO,
                cara(&c, i, 0),
                &tira([0.12, v0], [0.86, v1]),
                fuera,
            ));
        }
        t.push(pintado(
            COBRE,
            cara(&c, i, 0),
            &tira([0.1, 0.33], [0.5, 0.345]),
            fuera,
        ));
    }
    t.push(pintado(
        COBRE,
        cara(&c, 3, 7),
        &tira([0.52, 0.02], [0.6, 0.035]),
        arriba,
    ));
    t.push(pintado(
        OSCURO,
        cara(&c, 2, 1),
        &tira([0.1, 0.1], [0.85, 0.9]),
        fuera,
    ));
    // Las luces de las mejillas.
    let mejilla = cara(&c, 1, 1);
    let mas = |q: [V3; 4], k: f32| q.map(|p| suma(p, por(unitario([1.0, 0.7, -0.6]), k)));
    t.push(pintado(
        NEGRO,
        mejilla,
        &[[0.25, 0.2], [0.8, 0.2], [0.8, 0.95], [0.25, 0.85]],
        fuera,
    ));
    t.push(pintado(
        LUZ,
        mas(mejilla, 0.001),
        &tira([0.45, 0.28], [0.65, 0.82]),
        fuera,
    ));
    o.pares(true, t);
    // La cabina: el marco claro y, un poco más arriba, los cristales.
    let cabina = |w: f32, alto: f32| {
        [
            medio(
                -0.65 + alto,
                &[[w * 0.4, -0.012 + alto], [w * 0.62, -0.03 + alto]],
            ),
            medio(-0.55, &[[w * 0.62, 0.05 + alto], [w * 1.0, 0.0 + alto]]),
            medio(-0.38, &[[w * 0.66, 0.135 + alto], [w * 1.12, 0.05 + alto]]),
            medio(-0.22, &[[w * 0.52, 0.178 + alto], [w * 0.9, 0.12 + alto]]),
            medio(
                -0.08 - 2.0 * alto,
                &[[w * 0.25, 0.176 + alto], [w * 0.4, 0.15 + alto]],
            ),
        ]
    };
    o.pon(
        false,
        casco(&cabina(0.155, 0.0), [true, true], 0.0, |_, _| CLARO),
    );
    let cristal = cabina(0.132, 0.009);
    o.pon(false, casco(&cristal, [true, true], 0.0, |_, _| CRISTAL));
    let brilla = |i: usize, j: usize, p: &[[f32; 2]]| {
        pintado(
            LUZ,
            cara(&cristal, i, j),
            p,
            [if j == 0 { 1.0 } else { 0.0 }, 1.0, -0.5],
        )
    };
    o.pares(
        true,
        [
            brilla(1, 0, &tira([0.3, 0.7], [0.9, 0.74])),
            brilla(1, 3, &tira([0.55, 0.3], [0.85, 0.33])),
            brilla(1, 3, &tira([0.55, 0.6], [0.7, 0.63])),
            brilla(2, 0, &tira([0.3, 0.2], [0.35, 0.8])),
            brilla(2, 3, &tira([0.6, 0.85], [0.9, 0.88])),
            brilla(3, 3, &tira([0.55, 0.3], [0.75, 0.36])),
        ],
    );
    // Los dos cañones, juntos bajo el morro.
    let r = |t, z0: f32, z1: f32, r: f32| barra(t, [0.035, -0.055, z0], [0.035, -0.055, z1], r);
    o.pares(
        false,
        [
            r(OSCURO, -0.62, -0.735, 0.03),
            r(NEGRO, -0.735, -0.78, 0.019),
            r(OSCURO, -0.77, -0.8, 0.023),
        ],
    );
    o.pares(
        true,
        [
            r(CLARO, -0.728, -0.737, 0.0315),
            r(CLARO, -0.75, -0.757, 0.0225),
            r(NEGRO, -0.8, -0.802, 0.014),
            r(COBRE, -0.798, -0.8, 0.0235),
        ],
    );
    // Los motores, que asoman por detrás.
    let m = |t, s: &[[f32; 2]]| tubo(t, [0.2, 0.01], 18, s);
    o.pares(
        false,
        [m(OSCURO, &[[0.4, 0.07], [0.6, 0.09], [0.66, 0.08]])],
    );
    o.pares(
        true,
        [
            m(NEGRO, &[[0.66, 0.072], [0.663, 0.072]]),
            m(LUZ, &[[0.663, 0.062], [0.667, 0.056]]),
        ],
    );
}

fn ala(o: &mut Obra) {
    let arriba = [0.0, 1.0, 0.0];
    let c = [
        perfil([0.13, -0.03, -0.5], [0.13, -0.01, 0.62], 0.075, arriba),
        perfil([0.34, -0.03, -0.32], [0.34, -0.005, 0.6], 0.06, arriba),
        perfil([0.66, -0.02, -0.115], [0.66, 0.0, 0.52], 0.04, arriba),
        perfil([1.0, -0.01, 0.105], [1.0, 0.0, 0.43], 0.024, arriba),
        perfil([1.16, -0.005, 0.21], [1.16, 0.0, 0.385], 0.016, arriba),
        perfil([1.26, 0.0, 0.29], [1.26, 0.0, 0.33], 0.006, arriba),
    ];
    o.pares(
        false,
        casco(&c, [true, true], 10.0, |i, j| match (i, j) {
            (_, 4 | 5) => OSCURO,
            (_, 3) => NEGRO,
            (4, _) => CLARO,
            _ => GRIS,
        }),
    );
    let techo = |i: usize, j: usize| cara(&c, i, j);
    let mas = |q: [V3; 4], v: V3, k: f32| q.map(|p| suma(p, por(unitario(v), k)));
    let mut t = Vec::new();
    // Las planchas oscuras, dentro de un borde claro.
    for i in 1..4 {
        for j in [1, 2] {
            let (u0, u1) = if j == 1 { (0.1, 1.0) } else { (0.0, 0.86) };
            let fin = if i == 3 { 0.86 } else { 1.0 };
            t.push(pintado(
                OSCURO,
                techo(i, j),
                &tira([u0, 0.0], [u1, fin]),
                arriba,
            ));
        }
        // Las juntas.
        let encima = |j: usize| mas(techo(i, j), arriba, 0.001);
        t.push(pintado(
            GRIS,
            encima(1),
            &tira([0.1, 0.5], [1.0, 0.512]),
            arriba,
        ));
        t.push(pintado(
            GRIS,
            encima(2),
            &tira([0.0, 0.3], [0.86, 0.312]),
            arriba,
        ));
        t.push(pintado(
            GRIS,
            encima(2),
            &tira([0.5, 0.312], [0.515, 1.0]),
            arriba,
        ));
        t.push(pintado(
            COBRE,
            encima(1),
            &tira([0.12, 0.62], [0.15, 0.86]),
            arriba,
        ));
        t.push(pintado(
            COBRE,
            encima(2),
            &tira([0.8, 0.1], [0.84, 0.3]),
            arriba,
        ));
    }
    // La marca del ala: una punta de flecha sobre una raya.
    let q = mas(techo(2, 1), arriba, 0.0015);
    t.push(pintado(BLANCO, q, &tira([0.9, 0.24], [0.96, 0.44]), arriba));
    t.push(pintado(
        BLANCO,
        q,
        &[[0.5, 0.34], [0.85, 0.24], [0.76, 0.34]],
        arriba,
    ));
    t.push(pintado(
        BLANCO,
        q,
        &[[0.5, 0.34], [0.76, 0.34], [0.85, 0.44]],
        arriba,
    ));
    // El canto de delante: claro por encima, con una ranura negra, y las luces.
    let delante = [0.5, 0.0, -1.0];
    let filo = |t: usize, i: usize, j: usize, k: f32, p: &[[f32; 2]]| {
        pintado(t, mas(techo(i, j), delante, k), p, delante)
    };
    for i in 0..4 {
        t.push(filo(CLARO, i, 0, 0.0, &tira([0.55, 0.0], [1.0, 1.0])));
        t.push(filo(NEGRO, i, 0, 0.0, &tira([0.1, 0.05], [0.42, 0.95])));
        t.push(filo(OSCURO, i, 0, 0.001, &tira([0.1, 0.5], [0.42, 0.53])));
        t.push(pintado(
            COBRE,
            techo(i, 0),
            &tira([0.55, 0.7], [0.62, 0.85]),
            delante,
        ));
    }
    t.push(filo(LUZ, 0, 0, 0.0015, &tira([0.14, 0.25], [0.32, 0.9])));
    t.push(filo(LUZ, 3, 0, 0.0015, &tira([0.12, 0.1], [0.36, 0.9])));
    t.push(filo(LUZ, 2, 0, 0.0015, &tira([0.14, 0.75], [0.34, 1.0])));
    o.pares(true, t);
}

/// La toma de aire de la derecha: un bulto con la boca hacia delante, que se aplana hacia atrás.
fn toma(o: &mut Obra) {
    let en = |z: f32, x0: f32, x1: f32, alto: f32, bajo: f32| {
        vec![
            [x0, alto, z],
            [x1 - 0.05, alto, z],
            [x1, (alto + bajo) / 2.0, z],
            [x1 + 0.02, bajo, z],
            [x0, bajo, z],
        ]
    };
    let c = [
        en(-0.13, 0.2, 0.42, 0.045, 0.0),
        en(-0.02, 0.18, 0.43, 0.115, 0.0),
        en(0.16, 0.17, 0.42, 0.122, 0.0),
        en(0.5, 0.15, 0.36, 0.085, 0.0),
        en(0.62, 0.15, 0.31, 0.05, 0.0),
    ];
    o.pares(
        false,
        casco(&c, [true, true], 0.0, |i, j| match (i, j) {
            (0, 0) => NEGRO,
            (3, _) => OSCURO,
            _ => GRIS,
        }),
    );
    let arriba = [0.0, 1.0, 0.0];
    let (boca, lomo) = (cara(&c, 0, 0), cara(&c, 1, 0));
    let mut t = Vec::new();
    // El marco claro de la boca, y las lamas de dentro.
    for p in [
        tira([0.0, 0.0], [0.08, 1.0]),
        tira([0.92, 0.0], [1.0, 1.0]),
        tira([0.0, 0.92], [1.0, 1.0]),
        tira([0.0, 0.0], [1.0, 0.08]),
    ] {
        t.push(pintado(CLARO, boca, &p, arriba));
    }
    for v in [0.35, 0.6] {
        t.push(pintado(
            OSCURO,
            boca,
            &tira([0.15, v], [0.85, v + 0.07]),
            arriba,
        ));
    }
    t.push(pintado(OSCURO, lomo, &tira([0.1, 0.1], [0.5, 0.9]), arriba));
    t.push(pintado(
        OSCURO,
        lomo,
        &tira([0.56, 0.1], [0.92, 0.9]),
        arriba,
    ));
    t.push(pintado(
        OSCURO,
        cara(&c, 2, 0),
        &tira([0.1, 0.08], [0.9, 0.42]),
        arriba,
    ));
    t.push(pintado(
        NEGRO,
        cara(&c, 2, 0),
        &tira([0.2, 0.52], [0.8, 0.72]),
        arriba,
    ));
    t.push(pintado(
        OSCURO,
        cara(&c, 2, 0),
        &tira([0.1, 0.8], [0.9, 0.95]),
        arriba,
    ));
    t.push(pintado(
        OSCURO,
        cara(&c, 1, 1),
        &tira([0.15, 0.1], [0.85, 0.9]),
        [1.0, 1.0, 0.0],
    ));
    t.push(pintado(
        OSCURO,
        cara(&c, 2, 1),
        &tira([0.15, 0.06], [0.85, 0.9]),
        [1.0, 1.0, 0.0],
    ));
    o.pares(true, t);
}

fn tonos(color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let b = 0.7 + 0.3 * brillo.min(1.0);
    juntar_tonos([
        (color, b),
        (color.map(|c| (c * 1.38).min(1.0)), b),
        (color.map(|c| c * 0.56), b),
        ([0.045, 0.048, 0.06], b),
        ([0.04, 0.1, 0.19], b),
        ([0.2, 0.62, 1.0], 1.5),
        ([0.72, 0.42, 0.22], b),
        ([0.9, 0.91, 0.94], b),
    ])
}
