//! Los cohetes de las torres y de las corbetas: un tubo estrecho de cabeza redonda. Miran hacia -z y miden en huecos.

use crate::caza::piezas::{Pieza, TONOS, Trozo, caras, juntar_tonos, tubo};
use crate::mates::*;
use crate::mecha::piezas::unir;
use std::sync::OnceLock;

const CUERPO: usize = 0;
const CABEZA: usize = 1;
const JUNTA: usize = 2;
const NEGRO: usize = 3;
const ACERO: usize = 4;
const ACENTO: usize = 5;
const LUZ: usize = 6;
const FUEGO: usize = 7;

/// El radio del tubo, donde empieza la cabeza y donde acaba la cola.
pub const RADIO: f32 = 0.04;
const MORRO: f32 = -0.5;
pub const COLA: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Bolt,
    Dart,
    Lance,
    DeAntes,
}
pub const MODELOS: [Modelo; 4] = [Modelo::Bolt, Modelo::Dart, Modelo::Lance, Modelo::DeAntes];

impl Modelo {
    pub fn tonos(self) -> [f32; 4 * TONOS] {
        let (cuerpo, cabeza, acento): (V3, V3, V3) = match self {
            Self::Bolt => ([0.88, 0.9, 0.93], [0.88, 0.9, 0.93], [0.9, 0.4, 0.1]),
            Self::Dart => ([0.4, 0.43, 0.48], [0.2, 0.21, 0.24], [0.85, 0.87, 0.9]),
            Self::Lance => ([0.72, 0.75, 0.8], [0.1, 0.105, 0.12], [0.3, 0.33, 0.38]),
            Self::DeAntes => ([0.82, 0.84, 0.88], [0.9, 0.25, 0.15], [0.5, 0.5, 0.53]),
        };
        juntar_tonos([
            (cuerpo, 1.0),
            (cabeza, 1.0),
            (por(cuerpo, 0.45), 1.0),
            ([0.04, 0.043, 0.05], 1.0),
            ([0.3, 0.32, 0.36], 1.0),
            (acento, 1.0),
            ([1.0, 0.32, 0.16], 1.4),
            ([1.0, 0.72, 0.4], 1.4),
        ])
    }

    pub fn piezas(self) -> &'static [Pieza] {
        static TODAS: [OnceLock<Vec<Pieza>>; 4] = [const { OnceLock::new() }; 4];
        TODAS[self as usize].get_or_init(|| {
            let trozos = match self {
                Self::Bolt => bolt(),
                Self::Dart => dart(),
                Self::Lance => lance(),
                Self::DeAntes => de_antes(),
            };
            let pieza = |(tono, triangulos)| Pieza { placa: 0, tono, fina: false, triangulos };
            trozos.into_iter().map(pieza).collect()
        })
    }
}

fn c(tono: usize, s: &[[f32; 2]]) -> Trozo {
    tubo(tono, [0.0; 2], 20, s)
}

/// Media esfera en la punta, tan ancha como el tubo, desde cierta parte de ella.
fn cabeza(tono: usize, desde: f32, hasta: f32) -> Trozo {
    let s: Vec<[f32; 2]> = (0..=10)
        .map(|i| {
            let a = (desde + (hasta - desde) * i as f32 / 10.0) * std::f32::consts::FRAC_PI_2;
            [MORRO - RADIO * 1.15 * a.cos(), (RADIO * a.sin()).max(5e-4)]
        })
        .collect();
    // Redonda de verdad: sin aristas.
    let (tono, mut triangulos) = c(tono, &s);
    triangulos.iter_mut().for_each(|t| t.1 = [true; 3]);
    (tono, triangulos)
}

/// La cola: un anillo de acero y el hueco encendido, a ras del tubo.
fn propulsor() -> Vec<Trozo> {
    vec![
        c(ACERO, &[[COLA - 0.045, RADIO], [COLA, 0.9 * RADIO]]),
        c(NEGRO, &[[COLA - 0.01, 0.8 * RADIO], [COLA + 0.001, 0.8 * RADIO]]),
        c(FUEGO, &[[COLA - 0.01, 0.62 * RADIO], [COLA + 0.002, 0.62 * RADIO]]),
    ]
}

/// Liso: todo blanco, con un solo aro fino de color detrás de la cabeza.
fn bolt() -> Vec<Trozo> {
    let mut t = propulsor();
    t.extend([
        cabeza(CABEZA, 0.0, 1.0),
        c(CUERPO, &[[MORRO, RADIO], [-0.43, RADIO]]),
        c(ACENTO, &[[-0.43, RADIO], [-0.41, RADIO]]),
        c(CUERPO, &[[-0.41, RADIO], [COLA - 0.045, RADIO]]),
    ]);
    t
}

/// Gris metálico y cabeza oscura, con cuatro aletas muy bajas en la cola.
fn dart() -> Vec<Trozo> {
    let mut t = propulsor();
    t.extend([
        cabeza(CABEZA, 0.0, 1.0),
        c(CABEZA, &[[MORRO, RADIO], [-0.44, RADIO]]),
        c(ACENTO, &[[-0.44, RADIO], [-0.43, RADIO]]),
        c(CUERPO, &[[-0.43, RADIO], [0.1, RADIO]]),
        c(JUNTA, &[[0.1, 0.97 * RADIO], [0.108, 0.97 * RADIO]]),
        c(CUERPO, &[[0.108, RADIO], [COLA - 0.045, RADIO]]),
    ]);
    for i in 0..4 {
        let (s, c) = (45.0f32 + 90.0 * i as f32).to_radians().sin_cos();
        let cara = |g: f32| -> Vec<V3> {
            [[0.3, 0.035], [0.37, 0.066], [0.46, 0.066], [0.46, 0.035]]
                .map(|[z, r]| [r * c - g * s, r * s + g * c, z])
                .to_vec()
        };
        t.push(caras(CUERPO, unir(cara(-0.0025), cara(0.0025))));
    }
    t
}

/// Por tramos, con la cabeza de cristal negro y su sensor encendido en la punta.
fn lance() -> Vec<Trozo> {
    let mut t = propulsor();
    t.extend([
        cabeza(LUZ, 0.0, 0.3),
        cabeza(CABEZA, 0.3, 1.0),
        c(CABEZA, &[[MORRO, RADIO], [-0.47, RADIO]]),
    ]);
    // Los tramos, separados por juntas a ras.
    let cortes = [-0.47, -0.3, 0.02, 0.28, COLA - 0.045];
    for (i, p) in cortes.windows(2).enumerate() {
        let tono = [ACENTO, CUERPO, CUERPO, ACENTO][i];
        t.push(c(JUNTA, &[[p[0], 0.96 * RADIO], [p[0] + 0.008, 0.96 * RADIO]]));
        t.push(c(tono, &[[p[0] + 0.008, RADIO], [p[1], RADIO]]));
    }
    t
}

/// El de ahora, para comparar.
fn de_antes() -> Vec<Trozo> {
    let mut t = vec![
        tubo(CABEZA, [0.0; 2], 8, &[[-0.68, 0.001], [-0.34, 0.0935]]),
        tubo(CUERPO, [0.0; 2], 8, &[[-0.34, 0.0935], [0.44, 0.0935]]),
    ];
    for i in 0..4 {
        let (s, c) = (45.0f32 + 90.0 * i as f32).to_radians().sin_cos();
        let cara = |g: f32| -> Vec<V3> {
            [[0.085, 0.0935], [0.476, 0.289], [0.44, 0.0935]]
                .map(|[z, r]| [r * c - g * s, r * s + g * c, z])
                .to_vec()
        };
        t.push(caras(ACENTO, unir(cara(-0.002), cara(0.002))));
    }
    t
}
