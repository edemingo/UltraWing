//! El modelo de la Super Corbeta, la de nuestra flota: una cuña blanca de planchas, con el lomo realzado, las caderas
//! anchas en la popa y dos motores que asoman por detrás. Mira hacia -z y mide algo más de 2 de largo.

use super::astillero::{ADORNO, BLANCO, GRIS, LUZ, MAQUINA, NEGRO, SOMBRA, suerte};
use super::torretas::{Clase, Soporte};
use crate::caza::piezas::{Pieza, TONOS, Trozo, barra, caja, caras, juntar_tonos, redondo};
use crate::disenos::taller::{Obra, casco, medio};
use crate::mates::*;
use crate::mecha::piezas::unir;
use std::sync::OnceLock;

/// La luz de los motores.
const FUEGO: usize = super::astillero::ROJO;

/// Los motores: el centro de su boca y su radio.
pub const TOBERAS: [(V3, f32); 2] = [
    ([0.262, -0.055, 1.24], 0.07),
    ([-0.262, -0.055, 1.24], 0.07),
];

/// Lo que mide un corte: dónde está hacia atrás, el medio ancho del lomo y el del casco, y lo que sube y baja.
const CORTES: [[f32; 5]; 6] = [
    [-1.1, 0.066, 0.13, 0.085, 0.07],
    [-1.02, 0.086, 0.18, 0.125, 0.105],
    [0.3, 0.15, 0.335, 0.235, 0.19],
    [0.62, 0.17, 0.5, 0.25, 0.2],
    [0.84, 0.17, 0.5, 0.245, 0.195],
    [0.94, 0.16, 0.415, 0.215, 0.16],
];

/// Las caras de un costado, de arriba abajo: el lomo, su escalón, el hombro, el costado, el pantoque, el bajo y la quilla.
const LOMO: usize = 0;
const HOMBRO: usize = 2;
const COSTADO: usize = 3;
const PANTOQUE: usize = 4;
const BAJO: usize = 5;
const QUILLA: usize = 6;

fn perfil([_, s, w, sube, baja]: [f32; 5]) -> [[f32; 2]; 8] {
    [
        [0.0, sube],
        [s, sube],
        [s + 0.014, sube * 0.84],
        [s + 0.4 * (w - s), sube * 0.5],
        [w, -baja * 0.2],
        [w * 0.82, -baja * 0.72],
        [w * 0.45, -baja],
        [0.0, -baja],
    ]
}

/// El punto de una cara: lo que está hacia atrás y, de 0 a 1, hacia abajo.
fn en(cara: usize, [z, v]: [f32; 2]) -> V3 {
    let i = (CORTES.windows(2).position(|c| z <= c[1][0])).unwrap_or(CORTES.len() - 2);
    let k = (z - CORTES[i][0]) / (CORTES[i + 1][0] - CORTES[i][0]);
    let (a, b) = (perfil(CORTES[i]), perfil(CORTES[i + 1]));
    let p = [0, 1].map(|e| {
        let borde = |c: &[[f32; 2]; 8]| c[cara][e] + (c[cara + 1][e] - c[cara][e]) * v;
        borde(&a) + (borde(&b) - borde(&a)) * k
    });
    [p[0], p[1], z]
}

fn fuera(cara: usize, [z, v]: [f32; 2]) -> V3 {
    let alo = resta(en(cara, [z + 1e-3, v]), en(cara, [z - 1e-3, v]));
    let baja = resta(en(cara, [z, v + 0.05]), en(cara, [z, v - 0.05]));
    unitario(vectorial(alo, baja))
}

/// El trozo de un polígono que queda a un lado de un corte.
fn recortar(p: &[[f32; 2]], z: f32, detras: bool) -> Vec<[f32; 2]> {
    let lado = |q: &[f32; 2]| if detras { q[0] - z } else { z - q[0] };
    let mut r = Vec::new();
    for (i, a) in p.iter().enumerate() {
        let b = &p[(i + 1) % p.len()];
        let (da, db) = (lado(a), lado(b));
        if da >= 0.0 {
            r.push(*a);
        }
        if da * db < 0.0 {
            let k = da / (da - db);
            r.push([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]);
        }
    }
    r
}

fn cara_hacia(tono: usize, mut p: Vec<V3>, n: V3) -> Trozo {
    let c = (1..p.len() - 1).fold([0.0; 3], |s, i| {
        suma(s, vectorial(resta(p[i], p[0]), resta(p[i + 1], p[0])))
    });
    if escalar(c, n) < 0.0 {
        p.reverse();
    }
    caras(tono, vec![p])
}

/// Una plancha pegada a una cara, entre dos alturas.
fn plancha(tono: usize, cara: usize, borde: &[[f32; 2]], [desde, hasta]: [f32; 2]) -> Vec<Trozo> {
    let mut r = Vec::new();
    for c in CORTES.windows(2) {
        let trozo = recortar(&recortar(borde, c[0][0], true), c[1][0], false);
        if trozo.len() < 3 {
            continue;
        }
        let k = 1.0 / trozo.len() as f32;
        let medio = trozo
            .iter()
            .fold([0.0; 2], |s, q| [s[0] + q[0] * k, s[1] + q[1] * k]);
        let n = fuera(cara, medio);
        let sube = |q: &[f32; 2], h: f32| suma(en(cara, *q), por(n, h));
        r.push(cara_hacia(
            tono,
            trozo.iter().map(|q| sube(q, hasta)).collect(),
            n,
        ));
        if hasta - desde > 0.003 {
            for (i, a) in trozo.iter().enumerate() {
                let b = &trozo[(i + 1) % trozo.len()];
                let junta = [c[0][0], c[1][0]]
                    .iter()
                    .any(|z| (a[0] - z).abs() + (b[0] - z).abs() < 1e-5);
                if !junta {
                    let p = vec![
                        sube(a, desde),
                        sube(b, desde),
                        sube(b, hasta),
                        sube(a, hasta),
                    ];
                    let hacia = resta(suma(p[0], p[1]), por(en(cara, medio), 2.0));
                    r.push(cara_hacia(tono, p, hacia));
                }
            }
        }
    }
    r
}

fn cuadro([z0, z1]: [f32; 2], [v0, v1]: [f32; 2]) -> Vec<[f32; 2]> {
    vec![[z0, v0], [z1, v0], [z1, v1], [z0, v1]]
}

/// Un cuadro con las esquinas cortadas.
fn ochavo([z0, z1]: [f32; 2], [v0, v1]: [f32; 2], c: f32) -> Vec<[f32; 2]> {
    let (a, b) = (c * (z1 - z0), c * (v1 - v0));
    vec![
        [z0 + a, v0],
        [z1 - a, v0],
        [z1, v0 + b],
        [z1, v1 - b],
        [z1 - a, v1],
        [z0 + a, v1],
        [z0, v1 - b],
        [z0, v0 + b],
    ]
}

struct Casco(Obra);

impl Casco {
    fn placa(&mut self, tono: usize, cara: usize, borde: &[[f32; 2]], alto: f32) {
        self.0
            .pares(alto < 0.012, plancha(tono, cara, borde, [0.0, alto]));
    }

    /// Lo mismo, en medio del lomo o de la quilla: de lado a lado.
    fn centrada(&mut self, tono: usize, cara: usize, borde: &[[f32; 2]], alto: f32) {
        self.0
            .pon(alto < 0.012, plancha(tono, cara, borde, [0.0, alto]));
    }

    /// Una raya fina, de punto en punto.
    fn raya(&mut self, tono: usize, cara: usize, puntos: &[[f32; 2]], ancho: f32, alto: f32) {
        for p in puntos.windows(2) {
            let d = resta(en(cara, p[1]), en(cara, p[0]));
            let n = fuera(cara, [(p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0]);
            let lado = por(unitario(vectorial(n, d)), ancho / 2.0);
            let e = [(0, 1.0), (1, 1.0), (1, -1.0), (0, -1.0)]
                .map(|(i, s)| suma(suma(en(cara, p[i]), por(lado, s)), por(n, alto)));
            self.0.pares(true, [cara_hacia(tono, e.to_vec(), n)]);
        }
    }

    /// Un hueco de máquinas con su marco: negro, lleno de piezas y con alguna luz.
    fn hueco(
        &mut self,
        cara: usize,
        z: [f32; 2],
        v: [f32; 2],
        corte: f32,
        semilla: usize,
        luces: usize,
    ) {
        let ancho = largo(resta(en(cara, [z[0], v[0]]), en(cara, [z[0], v[1]]))).max(0.01);
        let (mz, mv) = (0.014, 0.014 / ancho * (v[1] - v[0]));
        let grande = ochavo([z[0] - mz, z[1] + mz], [v[0] - mv, v[1] + mv], corte);
        let chico = ochavo(z, v, corte);
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.placa(
                BLANCO,
                cara,
                &[grande[i], grande[j], chico[j], chico[i]],
                0.016,
            );
        }
        self.placa(NEGRO, cara, &chico, 0.0035);
        let (nz, nv) = (
            ((z[1] - z[0]) / 0.026).ceil() as usize,
            (ancho / 0.022).ceil() as usize,
        );
        for i in 0..nz {
            for j in 0..nv {
                let n = semilla * 131 + i * 17 + j;
                let a = [
                    (i as f32 + 0.12 + 0.2 * suerte(n)) / nz as f32,
                    (j as f32 + 0.14) / nv as f32,
                ];
                let b = [
                    (i as f32 + 0.9) / nz as f32,
                    (j as f32 + 0.5 + 0.38 * suerte(n + 3)) / nv as f32,
                ];
                // Nada en las esquinas cortadas.
                let (cz, cv) = (
                    ((a[0] + b[0]) / 2.0 - 0.5).abs(),
                    ((a[1] + b[1]) / 2.0 - 0.5).abs(),
                );
                if cz + cv > 0.86 - corte {
                    continue;
                }
                let p = |q: [f32; 2]| [z[0] + (z[1] - z[0]) * q[0], v[0] + (v[1] - v[0]) * q[1]];
                let (a, b) = (p(a), p(b));
                let borde = cuadro([a[0], b[0]], [a[1], b[1]]);
                let tono = [MAQUINA, SOMBRA, MAQUINA, MAQUINA][(suerte(n + 5) * 3.9) as usize];
                self.placa(tono, cara, &borde, 0.005 + 0.008 * suerte(n + 7));
            }
        }
        for i in 0..luces {
            let n = semilla * 57 + i * 5;
            let (a, b) = (
                0.2 + 0.5 * suerte(n),
                0.24 + 0.5 * (i as f32 + 0.3) / luces as f32,
            );
            let (z0, v0) = (z[0] + (z[1] - z[0]) * a, v[0] + (v[1] - v[0]) * b);
            let borde = cuadro(
                [z0, z0 + 0.016 + 0.03 * suerte(n + 1)],
                [v0, v0 + 0.006 / ancho * (v[1] - v[0])],
            );
            self.placa(LUZ, cara, &borde, 0.016);
        }
    }

    /// Un respiradero: una plancha con sus ranuras a lo ancho.
    fn respiradero(
        &mut self,
        cara: usize,
        [z0, z1]: [f32; 2],
        v: [f32; 2],
        cuantas: usize,
        centro: bool,
    ) {
        let mut mete = |tono, borde: &[[f32; 2]], alto| {
            if centro {
                self.centrada(tono, cara, borde, alto)
            } else {
                self.placa(tono, cara, borde, alto)
            }
        };
        mete(BLANCO, &ochavo([z0, z1], v, 0.1), 0.014);
        let (paso, m) = ((z1 - z0 - 0.02) / cuantas as f32, 0.1 * (v[1] - v[0]));
        for i in 0..cuantas {
            let z = z0 + 0.01 + paso * (i as f32 + 0.2);
            mete(
                NEGRO,
                &cuadro([z, z + paso * 0.55], [v[0] + m, v[1] - m]),
                0.0165,
            );
        }
    }
}

fn armar() -> Obra {
    let mut c = Casco(Obra::default());
    // La piel, con la popa negra.
    let cortes: Vec<Vec<V3>> = CORTES
        .iter()
        .map(|k| medio(k[0], &perfil(*k)[1..7]))
        .collect();
    c.0.pon(
        false,
        casco(&cortes, [true, true], 8.0, |i, lado| {
            if i == CORTES.len() - 2 && lado == crate::disenos::taller::TAPA {
                NEGRO
            } else if lado == 1 || lado == 9 {
                GRIS
            } else {
                BLANCO
            }
        }),
    );
    proa(&mut c);
    lomo(&mut c);
    costados(&mut c);
    bajos(&mut c);
    popa(&mut c);
    c.0
}

fn proa(c: &mut Casco) {
    // El frente: un visor ancho y sus luces.
    c.0.pon(
        false,
        [
            caja(GRIS, [-0.085, -0.03, -1.108], [0.085, 0.045, -1.09]),
            caja(NEGRO, [-0.075, -0.018, -1.112], [0.075, 0.034, -1.09]),
        ],
    );
    c.0.pon(
        true,
        [-0.055f32, -0.02, 0.015, 0.05]
            .map(|x| caja(LUZ, [x - 0.011, 0.012, -1.115], [x + 0.011, 0.018, -1.09])),
    );
    c.0.pon(
        true,
        (0..6).map(|i| {
            let x = -0.065 + 0.0225 * i as f32;
            caja(MAQUINA, [x, -0.014, -1.116], [x + 0.015, 0.004, -1.09])
        }),
    );
    // El puente: el bloque que sobresale del lomo cerca de la proa, con sus ventanas.
    c.centrada(GRIS, LOMO, &ochavo([-0.87, -0.6], [-0.9, 0.9], 0.12), 0.012);
    let y = en(LOMO, [-0.74, 0.0])[1];
    let corte = |h: f32, w: f32, z0: f32, z1: f32| {
        let d = 0.02;
        [
            [-w + d, z0],
            [w - d, z0],
            [w, z0 + d],
            [w, z1 - d],
            [w - d, z1],
            [d - w, z1],
            [-w, z1 - d],
            [-w, z0 + d],
        ]
        .map(|[x, z]| [x, y + h, z])
        .to_vec()
    };
    c.0.pon(
        false,
        casco(
            &[
                corte(-0.01, 0.066, -0.84, -0.63),
                corte(0.03, 0.062, -0.83, -0.64),
                corte(0.042, 0.05, -0.81, -0.655),
            ],
            [false, true],
            0.0,
            |_, _| BLANCO,
        ),
    );
    for i in 0..3 {
        let z = -0.79 + 0.045 * i as f32;
        c.0.pares(
            true,
            [caja(
                NEGRO,
                [0.008, y + 0.03, z],
                [0.04, y + 0.045, z + 0.032],
            )],
        );
        c.0.pares(
            true,
            [caja(
                LUZ,
                [0.05, y + 0.008, z],
                [0.0675, y + 0.015, z + 0.03],
            )],
        );
    }
    c.0.pon(
        true,
        [
            caja(
                NEGRO,
                [-0.045, y + 0.004, -0.8415],
                [0.045, y + 0.022, -0.8],
            ),
            caja(LUZ, [-0.038, y + 0.011, -0.843], [0.038, y + 0.016, -0.8]),
        ],
    );
}

fn lomo(c: &mut Casco) {
    // Planchas a lo largo, con sus juntas.
    for (i, [z0, z1]) in [[-1.0, -0.9], [-0.57, -0.4], [-0.39, -0.24], [0.15, 0.25]]
        .into_iter()
        .enumerate()
    {
        c.centrada(BLANCO, LOMO, &ochavo([z0, z1], [-0.86, 0.86], 0.08), 0.007);
        let z = z0 + 0.03;
        c.placa(
            SOMBRA,
            LOMO,
            &cuadro([z, z + 0.05], [0.2 + 0.1 * i as f32, 0.28 + 0.1 * i as f32]),
            0.0095,
        );
    }
    for z in [-0.96, -0.5, -0.33] {
        c.placa(
            NEGRO,
            LOMO,
            &ochavo([z, z + 0.055], [0.3, 0.68], 0.2),
            0.0095,
        );
        c.placa(
            MAQUINA,
            LOMO,
            &cuadro([z + 0.01, z + 0.024], [0.38, 0.6]),
            0.011,
        );
        c.placa(
            MAQUINA,
            LOMO,
            &cuadro([z + 0.03, z + 0.044], [0.38, 0.6]),
            0.011,
        );
    }
    for i in 0..46 {
        let n = 7000 + i * 11;
        let z = [
            -0.21 + 0.09 * suerte(n),
            0.02 + 0.12 * suerte(n),
            -0.98 + 1.2 * suerte(n),
        ][i % 3];
        let (v, l) = (0.04 + 0.78 * suerte(n + 1), 0.008 + 0.02 * suerte(n + 2));
        let tono = [GRIS, SOMBRA, GRIS, NEGRO][(suerte(n + 3) * 3.9) as usize];
        c.placa(
            tono,
            LOMO,
            &ochavo([z, z + l], [v, v + 0.06 + 0.08 * suerte(n + 4)], 0.15),
            0.0085,
        );
    }
    // El asiento de la torreta de arriba.
    c.centrada(
        GRIS,
        LOMO,
        &ochavo([-0.107, 0.007], [-0.44, 0.44], 0.28),
        0.012,
    );
    // El bloque de popa: dos escalones, sus escotillas y los respiraderos.
    c.centrada(GRIS, LOMO, &ochavo([0.27, 0.9], [-0.92, 0.92], 0.05), 0.012);
    c.centrada(
        BLANCO,
        LOMO,
        &ochavo([0.285, 0.5], [-0.84, 0.84], 0.14),
        0.032,
    );
    c.centrada(GRIS, LOMO, &ochavo([0.31, 0.44], [-0.5, 0.5], 0.18), 0.042);
    c.centrada(
        BLANCO,
        LOMO,
        &ochavo([0.33, 0.42], [-0.34, 0.34], 0.2),
        0.048,
    );
    for v in [0.56, 0.7] {
        c.placa(NEGRO, LOMO, &cuadro([0.32, 0.43], [v, v + 0.07]), 0.0345);
    }
    c.respiradero(LOMO, [0.515, 0.575], [-0.8, -0.05], 2, false);
    c.respiradero(LOMO, [0.59, 0.72], [-0.78, 0.78], 7, true);
    c.respiradero(LOMO, [0.735, 0.775], [-0.5, 0.5], 1, true);
    c.centrada(
        BLANCO,
        LOMO,
        &ochavo([0.79, 0.885], [-0.8, 0.8], 0.16),
        0.02,
    );
    c.centrada(NEGRO, LOMO, &cuadro([0.81, 0.865], [-0.45, 0.45]), 0.0225);
    for i in 0..5 {
        let v = -0.4 + 0.165 * i as f32;
        c.centrada(MAQUINA, LOMO, &cuadro([0.815, 0.86], [v, v + 0.1]), 0.026);
    }
    // La línea de luz que corre bajo el lomo.
    for i in 0..13 {
        let z = -0.9 + 0.13 * i as f32;
        c.placa(
            if i % 2 == 0 { NEGRO } else { SOMBRA },
            1,
            &cuadro([z, z + 0.11], [0.3, 0.7]),
            0.0035,
        );
        if i % 4 == 0 {
            c.placa(
                LUZ,
                1,
                &cuadro([z + 0.01, z + 0.05 + 0.04 * suerte(i)], [0.4, 0.6]),
                0.006,
            );
        }
    }
}

fn costados(c: &mut Casco) {
    // El hombro: respiraderos hundidos y rayas de luz.
    c.hueco(HOMBRO, [-0.9, -0.76], [0.22, 0.78], 0.2, 1, 1);
    c.hueco(HOMBRO, [-0.28, -0.14], [0.2, 0.72], 0.2, 2, 2);
    c.hueco(HOMBRO, [0.46, 0.72], [0.2, 0.62], 0.12, 3, 3);
    c.respiradero(HOMBRO, [-0.66, -0.56], [0.25, 0.75], 5, false);
    c.respiradero(HOMBRO, [0.2, 0.3], [0.2, 0.7], 5, false);
    for (z, v, l) in [
        (-0.45, 0.35, 0.12),
        (-0.42, 0.55, 0.06),
        (-0.04, 0.3, 0.16),
        (0.0, 0.45, 0.1),
        (0.05, 0.6, 0.11),
        (0.34, 0.35, 0.08),
        (0.36, 0.5, 0.05),
    ] {
        c.raya(
            NEGRO,
            HOMBRO,
            &[[z - 0.006, v], [z + l + 0.006, v]],
            0.014,
            0.003,
        );
        c.raya(LUZ, HOMBRO, &[[z, v], [z + l, v]], 0.006, 0.005);
    }
    // El costado: los huecos de ocho lados de la foto, de distinto tamaño.
    c.hueco(COSTADO, [-0.96, -0.86], [0.25, 0.78], 0.22, 11, 1);
    c.hueco(COSTADO, [-0.8, -0.68], [0.18, 0.8], 0.24, 12, 3);
    c.hueco(COSTADO, [-0.3, -0.21], [0.22, 0.6], 0.26, 13, 1);
    c.hueco(COSTADO, [-0.17, -0.06], [0.3, 0.85], 0.24, 14, 1);
    c.hueco(COSTADO, [0.345, 0.56], [0.1, 0.56], 0.25, 15, 4);
    c.hueco(COSTADO, [0.31, 0.43], [0.68, 0.94], 0.26, 16, 1);
    // Ventanales de luz, en diagonal.
    for (z, v) in [(-0.34, 0.7), (-0.14, 0.13), (0.62, 0.3)] {
        let p = [
            [z - 0.02, v],
            [z + 0.03, v],
            [z + 0.06, v + 0.1],
            [z + 0.11, v + 0.1],
        ];
        c.raya(NEGRO, COSTADO, &p, 0.018, 0.003);
        c.raya(LUZ, COSTADO, &p, 0.007, 0.005);
    }
    for (z, v, l) in [
        (0.62, 0.62, 0.15),
        (0.64, 0.72, 0.12),
        (0.6, 0.84, 0.05),
        (-0.64, 0.12, 0.08),
    ] {
        c.raya(
            NEGRO,
            COSTADO,
            &[[z - 0.006, v], [z + l + 0.006, v]],
            0.018,
            0.003,
        );
        c.raya(LUZ, COSTADO, &[[z, v], [z + l, v]], 0.007, 0.005);
    }
    // Las juntas de las planchas, quebradas.
    for (cara, v, semilla) in [
        (COSTADO, 0.08, 1),
        (COSTADO, 0.9, 2),
        (HOMBRO, 0.12, 3),
        (HOMBRO, 0.88, 4),
        (PANTOQUE, 0.5, 5),
    ] {
        let mut p = vec![[-1.0, v]];
        for i in 0..9 {
            let z = -0.86 + 0.19 * i as f32;
            let w = v + 0.09 * (suerte(semilla * 31 + i) - 0.5);
            let antes: [f32; 2] = p[p.len() - 1];
            p.extend([[z - 0.02, antes[1]], [z, w]]);
        }
        p.push([0.83, p[p.len() - 1][1]]);
        c.raya(SOMBRA, cara, &p, 0.0045, 0.002);
    }
    for (i, z) in [
        -0.98, -0.83, -0.655, -0.35, -0.19, -0.035, 0.27, 0.315, 0.585, 0.8,
    ]
    .into_iter()
    .enumerate()
    {
        let d = 0.03 * (suerte(i + 90) - 0.5);
        c.raya(
            SOMBRA,
            COSTADO,
            &[[z, 0.0], [z, 0.45], [z + d, 0.55], [z + d, 1.0]],
            0.0045,
            0.002,
        );
        c.raya(
            SOMBRA,
            HOMBRO,
            &[[z + 0.03, 0.0], [z + 0.03, 1.0]],
            0.0045,
            0.002,
        );
        c.raya(
            SOMBRA,
            PANTOQUE,
            &[[z + d, 0.0], [z + d, 1.0]],
            0.0045,
            0.002,
        );
        c.raya(SOMBRA, BAJO, &[[z, 0.0], [z, 1.0]], 0.0045, 0.002);
    }
    // Planchas algo realzadas y trampillas.
    for i in 0..26 {
        let n = 700 + i * 9;
        let z = -0.98 + 1.72 * (i as f32 + 0.4 * suerte(n)) / 26.0;
        let v = 0.06 + 0.72 * suerte(n + 1);
        let cara = [COSTADO, HOMBRO, PANTOQUE][i % 3];
        let l = 0.02 + 0.05 * suerte(n + 2);
        c.placa(
            [GRIS, BLANCO, SOMBRA][(suerte(n + 3) * 2.9) as usize],
            cara,
            &ochavo([z, z + l], [v, v + 0.1 + 0.08 * suerte(n + 4)], 0.15),
            0.005,
        );
    }
    // Filas de ventanas menudas y trampillas pequeñas: lo que da idea de su tamaño.
    for (k, (cara, v, [z0, z1])) in [
        (COSTADO, 0.05, [-0.95, 0.28]),
        (COSTADO, 0.945, [-0.95, 0.28]),
        (COSTADO, 0.62, [-0.64, -0.56]),
        (COSTADO, 0.14, [-0.44, -0.33]),
        (COSTADO, 0.5, [-0.02, 0.07]),
        (COSTADO, 0.56, [-0.02, 0.07]),
        (COSTADO, 0.16, [0.2, 0.3]),
        (COSTADO, 0.2, [0.2, 0.3]),
        (COSTADO, 0.5, [0.6, 0.8]),
        (COSTADO, 0.55, [0.6, 0.8]),
        (HOMBRO, 0.07, [-0.95, 0.8]),
        (HOMBRO, 0.93, [-0.95, 0.8]),
        (PANTOQUE, 0.12, [-0.95, 0.8]),
        (PANTOQUE, 0.88, [-0.95, 0.8]),
        (BAJO, 0.1, [-0.9, 0.8]),
        (BAJO, 0.9, [-0.9, 0.8]),
    ]
    .into_iter()
    .enumerate()
    {
        let mut z = z0;
        let mut i = 0;
        while z < z1 {
            let n = 3000 + k * 211 + i * 3;
            let ancho = largo(resta(en(cara, [z, 1.0]), en(cara, [z, 0.0])));
            if suerte(n) < 0.62 {
                let tono = if suerte(n + 1) < 0.4 { LUZ } else { NEGRO };
                c.placa(
                    tono,
                    cara,
                    &cuadro([z, z + 0.009], [v, v + 0.0045 / ancho]),
                    0.0045,
                );
            }
            z += if suerte(n + 2) < 0.1 { 0.05 } else { 0.0145 };
            i += 1;
        }
    }
    for i in 0..110 {
        let n = 5000 + i * 11;
        let z = -0.98 + 1.78 * suerte(n);
        let (v, l) = (0.05 + 0.85 * suerte(n + 1), 0.008 + 0.022 * suerte(n + 2));
        let cara = [COSTADO, HOMBRO, PANTOQUE, BAJO, COSTADO][i % 5];
        let tono = [GRIS, SOMBRA, BLANCO, GRIS][(suerte(n + 3) * 3.9) as usize];
        c.placa(
            tono,
            cara,
            &ochavo([z, z + l], [v, v + 0.03 + 0.04 * suerte(n + 4)], 0.12),
            0.0045,
        );
    }
}

fn bajos(c: &mut Casco) {
    // El pantoque: una franja de máquinas con luces sueltas.
    for (i, [z0, z1]) in [[-0.9, -0.66], [-0.36, -0.06], [0.36, 0.58]]
        .into_iter()
        .enumerate()
    {
        c.hueco(PANTOQUE, [z0, z1], [0.24, 0.76], 0.1, 21 + i, 2);
    }
    c.hueco(BAJO, [-0.8, -0.5], [0.2, 0.75], 0.14, 31, 1);
    c.hueco(BAJO, [0.3, 0.6], [0.2, 0.75], 0.14, 32, 2);
    // La quilla: el asiento de la torreta de abajo, la bodega y los respiraderos.
    c.centrada(
        GRIS,
        QUILLA,
        &ochavo([-0.107, 0.007], [0.4, 1.6], 0.28),
        0.012,
    );
    for [z0, z1] in [[-0.92, -0.62], [0.2, 0.52]] {
        c.centrada(BLANCO, QUILLA, &ochavo([z0, z1], [0.3, 1.7], 0.12), 0.014);
        c.centrada(
            SOMBRA,
            QUILLA,
            &cuadro([z0 + 0.03, z1 - 0.03], [0.985, 1.015]),
            0.0165,
        );
        for k in 0..3 {
            let z = z0 + 0.05 + 0.08 * k as f32;
            c.centrada(NEGRO, QUILLA, &cuadro([z, z + 0.012], [0.45, 1.55]), 0.0165);
        }
    }
    c.respiradero(QUILLA, [-0.5, -0.26], [0.5, 1.5], 9, true);
    c.respiradero(QUILLA, [0.58, 0.8], [0.4, 1.6], 8, true);
}

fn popa(c: &mut Casco) {
    // El chaflán de las caderas: negro, con sus luces.
    for (cara, v) in [
        (COSTADO, [0.08, 0.92]),
        (PANTOQUE, [0.1, 0.9]),
        (HOMBRO, [0.12, 0.88]),
        (BAJO, [0.1, 0.9]),
    ] {
        c.placa(NEGRO, cara, &cuadro([0.85, 0.93], v), 0.0035);
        for i in 0..6 {
            let a = v[0] + (v[1] - v[0]) * (i as f32 + 0.15) / 6.0;
            let tono = [MAQUINA, SOMBRA, GRIS][(suerte(i * 7 + cara) * 2.9) as usize];
            c.placa(tono, cara, &cuadro([0.895, 0.925], [a, a + 0.08]), 0.01);
            if i % 2 == cara % 2 {
                c.placa(LUZ, cara, &cuadro([0.868, 0.876], [a, a + 0.12]), 0.006);
            }
        }
    }
    // La cara de atrás: máquinas, y las luces de la sala de motores.
    let z = 0.94;
    for i in 0..44 {
        let n = 1300 + i * 7;
        let (x, y) = (0.3 * suerte(n), -0.125 + 0.29 * suerte(n + 1));
        if x > 0.3 - 0.9 * (y - 0.02).max(0.0) {
            continue;
        }
        let (w, h) = (0.012 + 0.03 * suerte(n + 2), 0.008 + 0.022 * suerte(n + 3));
        let tono = [MAQUINA, SOMBRA, MAQUINA, GRIS][(suerte(n + 4) * 3.9) as usize];
        c.0.pares(
            true,
            [caja(
                tono,
                [x, y, z - 0.02],
                [x + w, y + h, z + 0.003 + 0.009 * suerte(n + 5)],
            )],
        );
    }
    c.0.pon(
        false,
        [
            caja(BLANCO, [-0.12, 0.125, z - 0.03], [0.12, 0.185, z + 0.012]),
            caja(NEGRO, [-0.1, 0.137, z], [0.1, 0.173, z + 0.014]),
        ],
    );
    c.0.pon(
        true,
        [0.147, 0.159].map(|y| caja(LUZ, [-0.088, y, z], [0.088, y + 0.005, z + 0.016])),
    );
    for (x, y, w) in [
        (0.05, 0.085, 0.05),
        (0.06, 0.07, 0.03),
        (0.13, 0.095, 0.04),
        (0.04, -0.02, 0.04),
        (0.05, -0.04, 0.05),
    ] {
        c.0.pares(true, [caja(LUZ, [x, y, z], [x + w, y + 0.006, z + 0.014])]);
    }
    // Los motores: tambores de máquinas, un cuello de costillas y la boca encendida.
    let (boca, r) = TOBERAS[0];
    let [x, y, _] = boca;
    let eje = [[x, y, 0.0], [x, y, 1.0]];
    let anillo = |tono, s: &[[f32; 2]]| redondo(tono, eje, 24, s, 1.0, [true, true]);
    c.0.pares(
        false,
        [
            anillo(GRIS, &[[0.8, 0.098], [0.95, 0.098]]),
            anillo(MAQUINA, &[[0.94, 0.088], [1.0, 0.086]]),
            anillo(
                BLANCO,
                &[[0.98, 0.09], [0.99, 0.096], [1.04, 0.094], [1.05, 0.086]],
            ),
            anillo(NEGRO, &[[1.03, 0.07], [1.11, 0.07]]),
            anillo(
                BLANCO,
                &[[1.095, 0.08], [1.105, 0.088], [1.17, 0.086], [1.18, 0.08]],
            ),
            anillo(MAQUINA, &[[1.17, 0.078], [1.2, 0.078]]),
            redondo(
                BLANCO,
                eje,
                24,
                &[[1.19, 0.083], [1.235, 0.078], [1.24, r], [1.2, 0.055]],
                1.0,
                [false, false],
            ),
            anillo(FUEGO, &[[1.2, 0.066], [1.226, 0.066]]),
        ],
    );
    c.0.pares(true, [anillo(LUZ, &[[1.2, 0.03], [1.229, 0.03]])]);
    for i in 0..10 {
        let (s, k) = (i as f32 * 0.6283).sin_cos();
        let en = |r: f32, z: f32| [x + r * k, y + r * s, z];
        c.0.pares(
            true,
            [
                barra(GRIS, en(0.074, 1.045), en(0.074, 1.1), 0.008),
                barra(NEGRO, en(0.094, 1.0), en(0.094, 1.032), 0.0055),
                barra(NEGRO, en(0.087, 1.115), en(0.086, 1.16), 0.0055),
                barra(LUZ, en(0.034, 1.2265), en(0.063, 1.2265), 0.003),
            ],
        );
    }
    for i in [1, 2, 3, 7] {
        let (s, k) = (i as f32 * 0.6283 + 0.3).sin_cos();
        let en = |r: f32, z: f32| [x + r * k, y + r * s, z];
        c.0.pares(
            true,
            [barra(LUZ, en(0.0905, 1.12), en(0.0895, 1.155), 0.004)],
        );
    }
    // El brazo que los une al casco.
    c.0.pares(false, [caja(SOMBRA, [0.1, -0.09, 0.9], [0.2, -0.03, 1.0])]);
    // La cola: una cuña que baja hacia atrás entre los dos.
    let cola = |z: f32, y: f32, w: f32, h: f32| -> Vec<V3> {
        vec![
            [-w, y - h * 0.5, z],
            [-w * 0.55, y - h, z],
            [w * 0.55, y - h, z],
            [w, y - h * 0.5, z],
            [w * 0.6, y + h, z],
            [-w * 0.6, y + h, z],
        ]
    };
    let pala = [
        cola(0.88, -0.07, 0.085, 0.05),
        cola(1.08, -0.125, 0.055, 0.032),
        cola(1.24, -0.17, 0.018, 0.012),
    ];
    c.0.pon(
        false,
        casco(&pala, [true, true], 0.0, |_, lado| {
            if lado == 4 {
                NEGRO
            } else if lado < 3 {
                SOMBRA
            } else {
                GRIS
            }
        }),
    );
    for i in 0..6 {
        let k = i as f32 / 6.0;
        let (z, y, w) = (0.96 + 0.25 * k, -0.06 - 0.097 * k, 0.03 - 0.02 * k);
        let t = if i % 2 == 0 { MAQUINA } else { GRIS };
        c.0.pon(
            true,
            [caras(
                t,
                unir(
                    vec![
                        [-w, y - 0.03, z],
                        [w, y - 0.03, z],
                        [w, y + 0.047, z],
                        [-w, y + 0.047, z],
                    ],
                    vec![
                        [-w, y - 0.045, z + 0.022],
                        [w, y - 0.045, z + 0.022],
                        [w, y + 0.037, z + 0.022],
                        [-w, y + 0.037, z + 0.022],
                    ],
                ),
            )],
        );
    }
    c.0.pares(
        true,
        [barra(
            LUZ,
            [0.053, -0.085, 1.0],
            [0.036, -0.125, 1.12],
            0.004,
        )],
    );
    c.0.pares(
        true,
        [barra(
            ADORNO,
            [0.03, 0.205, 0.93],
            [0.06, 0.205, 0.93],
            0.006,
        )],
    );
}

/// Dónde se apoyan las dos torretas de la derecha.
const LATERALES: [V3; 2] = [[0.21, 0.026, -0.5], [0.279, 0.026, 0.14]];

pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| armar().acabar())
}

/// Las seis torretas: las de la derecha, las de la izquierda, la de arriba y la de abajo.
pub fn soportes() -> &'static [Soporte; 6] {
    static TODOS: OnceLock<[Soporte; 6]> = OnceLock::new();
    TODOS.get_or_init(|| {
        let lateral = |i: usize, lado: f32| {
            let [x, y, z] = LATERALES[i];
            Soporte::new(
                Clase::Cuadruple,
                [lado * x, y, z],
                [lado, 0.0, 0.0],
                piezas(),
            )
        };
        let centro = |cara: usize, lado: f32| {
            let y = en(cara, [-0.05, 0.0])[1] + lado * 0.012;
            Soporte::new(Clase::Tumbada, [0.0, y, -0.05], [0.0, lado, 0.0], piezas())
        };
        [
            lateral(0, 1.0),
            lateral(1, 1.0),
            lateral(0, -1.0),
            lateral(1, -1.0),
            centro(LOMO, 1.0),
            centro(QUILLA, -1.0),
        ]
    })
}

pub fn tonos(color: V3, luces: V3, motores: V3) -> [f32; 4 * TONOS] {
    juntar_tonos([
        (color, 1.0),
        (por(color, 0.78), 1.0),
        (por(color, 0.45), 1.0),
        ([0.045, 0.05, 0.06], 1.0),
        ([0.17, 0.18, 0.2], 1.0),
        ([0.95, 0.6, 0.2], 1.4),
        (motores, 1.4),
        (luces, 1.4),
    ])
}
