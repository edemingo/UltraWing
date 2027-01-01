//! Los cohetes de las torres y de las corbetas: cinco modelos. Miran hacia -z, con el centro en medio, y miden en huecos.

use crate::caza::piezas::{Pieza, TONOS, Trozo, barra, caras, juntar_tonos, redondo, tubo};
use crate::mates::*;
use crate::mecha::piezas::unir;
use std::f32::consts::TAU;
use std::sync::OnceLock;

const CLARO: usize = 0;
const MEDIO: usize = 1;
const OSCURO: usize = 2;
const NEGRO: usize = 3;
const ACERO: usize = 4;
const ACENTO: usize = 5;
const LUZ: usize = 6;
const FUEGO: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Stiletto,
    Hammerhead,
    Triad,
    Specter,
    Halo,
}

pub const MODELOS: [Modelo; 5] = [
    Modelo::Stiletto,
    Modelo::Hammerhead,
    Modelo::Triad,
    Modelo::Specter,
    Modelo::Halo,
];

impl Modelo {
    pub fn nombre(self) -> &'static str {
        ["Stiletto", "Hammerhead", "Triad", "Specter", "Halo"][self as usize]
    }

    /// Sus toberas: dónde están y su radio.
    pub fn toberas(self) -> &'static [(V3, f32)] {
        match self {
            Self::Stiletto => &[([0.0, 0.0, 0.6], 0.06)],
            Self::Hammerhead => &[
                ([0.055, 0.055, 0.56], 0.042),
                ([-0.055, 0.055, 0.56], 0.042),
                ([0.055, -0.055, 0.56], 0.042),
                ([-0.055, -0.055, 0.56], 0.042),
            ],
            Self::Triad => &[
                ([0.0, 0.15, 0.58], 0.05),
                ([0.13, -0.075, 0.58], 0.05),
                ([-0.13, -0.075, 0.58], 0.05),
            ],
            Self::Specter => &[([0.06, 0.0, 0.5], 0.045), ([-0.06, 0.0, 0.5], 0.045)],
            Self::Halo => &[([0.0, 0.0, 0.5], 0.07)],
        }
    }

    /// El color de su llama.
    pub fn llama(self) -> V3 {
        match self {
            Self::Stiletto => [1.0, 0.55, 0.18],
            Self::Hammerhead => [1.0, 0.72, 0.2],
            Self::Triad => [1.0, 0.38, 0.14],
            Self::Specter => [1.0, 0.2, 0.3],
            Self::Halo => [0.25, 0.75, 1.0],
        }
    }

    pub fn tonos(self) -> [f32; 4 * TONOS] {
        let (claro, acento, luz): (V3, V3, V3) = match self {
            Self::Stiletto => ([0.93, 0.94, 0.96], [0.95, 0.42, 0.08], [1.0, 0.35, 0.1]),
            Self::Hammerhead => ([0.36, 0.39, 0.44], [0.98, 0.76, 0.1], [0.3, 0.9, 1.0]),
            Self::Triad => ([0.9, 0.91, 0.94], [0.82, 0.12, 0.1], [1.0, 0.25, 0.15]),
            Self::Specter => ([0.3, 0.32, 0.38], [0.66, 0.06, 0.12], [1.0, 0.12, 0.2]),
            Self::Halo => ([0.8, 0.84, 0.9], [0.1, 0.32, 0.72], [0.35, 0.85, 1.0]),
        };
        juntar_tonos([
            (claro, 1.0),
            (por(claro, 0.72), 1.0),
            (por(claro, 0.42), 1.0),
            ([0.045, 0.048, 0.055], 1.0),
            ([0.36, 0.39, 0.44], 1.0),
            (acento, 1.0),
            (luz, 1.4),
            (self.llama(), 1.4),
        ])
    }

    pub fn piezas(self) -> &'static [Pieza] {
        static TODAS: [OnceLock<Vec<Pieza>>; 5] = [const { OnceLock::new() }; 5];
        TODAS[self as usize].get_or_init(|| {
            let mut t = Taller::default();
            match self {
                Self::Stiletto => stiletto(&mut t),
                Self::Hammerhead => hammerhead(&mut t),
                Self::Triad => triad(&mut t),
                Self::Specter => specter(&mut t),
                Self::Halo => halo(&mut t),
            }
            for ([x, y, z], r) in self.toberas() {
                tobera(&mut t, [*x, *y], *z, *r);
            }
            let pieza = |(fina, (tono, triangulos))| Pieza {
                placa: 0,
                tono,
                fina,
                triangulos,
            };
            t.0.into_iter().map(pieza).collect()
        })
    }
}

#[derive(Default)]
struct Taller(Vec<(bool, Trozo)>);

impl Taller {
    fn pon(&mut self, trozos: impl IntoIterator<Item = Trozo>) {
        self.0.extend(trozos.into_iter().map(|t| (false, t)));
    }

    /// Lo que de lejos no se distingue.
    fn fino(&mut self, trozos: impl IntoIterator<Item = Trozo>) {
        self.0.extend(trozos.into_iter().map(|t| (true, t)));
    }
}

/// La campana de una tobera, con el fuego dentro.
fn tobera(t: &mut Taller, sitio: [f32; 2], z: f32, r: f32) {
    t.pon([
        tubo(
            ACERO,
            sitio,
            16,
            &[[z - 0.07, 0.72 * r], [z - 0.045, 0.72 * r], [z, r]],
        ),
        tubo(NEGRO, sitio, 16, &[[z - 0.01, 0.9 * r], [z + 0.002, 0.9 * r]]),
        tubo(FUEGO, sitio, 12, &[[z - 0.01, 0.62 * r], [z + 0.004, 0.62 * r]]),
    ]);
}

/// Lo que va de canto alrededor del eje: por puntos, su z y su radio, con el grueso de la raíz y el de la punta, y a
/// cuántos grados.
fn aleta(tono: usize, perfil: &[[f32; 2]], [raiz, punta]: [f32; 2], grados: f32) -> Trozo {
    let (s, c) = grados.to_radians().sin_cos();
    let min = perfil.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    let max = perfil.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    let cara = |lado: f32| -> Vec<V3> {
        let en = |[z, r]: &[f32; 2]| {
            let k = (r - min) / (max - min).max(1e-4);
            let g = lado * (raiz + (punta - raiz) * k) / 2.0;
            [r * c - g * s, r * s + g * c, *z]
        };
        perfil.iter().map(en).collect()
    };
    caras(tono, unir(cara(-1.0), cara(1.0)))
}

/// Un taco pegado al cuerpo: de dónde a dónde va y su radio, lo ancho que es y a cuántos grados.
fn taco(tono: usize, [z0, z1]: [f32; 2], [r0, r1]: [f32; 2], ancho: f32, grados: f32) -> Trozo {
    aleta(tono, &[[z0, r0], [z0, r1], [z1, r1], [z1, r0]], [ancho; 2], grados)
}

/// Un tramo de ocho caras planas: por secciones, su z y su radio.
fn ochavado(tono: usize, secciones: &[[f32; 2]]) -> Vec<Trozo> {
    let en = |[z, r]: [f32; 2]| -> Vec<V3> {
        (0..8)
            .map(|i| {
                let (s, c) = ((i as f32 + 0.5) * TAU / 8.0).sin_cos();
                [r * c, r * s, z]
            })
            .collect()
    };
    (secciones.windows(2))
        .map(|p| caras(tono, unir(en(p[0]), en(p[1]))))
        .collect()
}

/// Un ala en anillo, hueca: el tono de fuera y el de dentro, sus dos radios y de dónde a dónde va.
fn anillo([fuera, dentro]: [usize; 2], [r0, r1]: [f32; 2], [z0, z1]: [f32; 2]) -> Vec<Trozo> {
    const N: usize = 32;
    let medio = (r0 + r1) / 2.0;
    let z = z0 + 0.25 * (z1 - z0);
    // El borde de delante, afilado; la cara de fuera, el canto de detrás y la de dentro. De cada una, hacia dónde mira.
    let bandas = [
        (fuera, [[z0, medio], [z, r1]], 1.0),
        (fuera, [[z, r1], [z1, r1]], 1.0),
        (ACERO, [[z1, r1], [z1, r0]], 0.0),
        (dentro, [[z, r0], [z1, r0]], -1.0),
        (dentro, [[z0, medio], [z, r0]], -1.0),
    ];
    let banda = |(tono, [a, b], mira): (usize, [[f32; 2]; 2], f32)| {
        let mut t = Vec::new();
        for i in 0..N {
            let en = |i: usize, [z, r]: [f32; 2]| {
                let (s, c) = (i as f32 * TAU / N as f32).sin_cos();
                [r * c, r * s, z]
            };
            let q = [en(i, a), en(i, b), en(i + 1, b), en(i + 1, a)];
            let hacia = if mira == 0.0 {
                [0.0, 0.0, 1.0]
            } else {
                por([q[0][0], q[0][1], 0.0], mira)
            };
            // Las uniones entre gajos no son aristas: los lados 0-1 y 2-3.
            let (mut uno, mut otro) = (
                ([q[0], q[1], q[2]], [false, true, true], None),
                ([q[0], q[2], q[3]], [true, false, true], None),
            );
            if escalar(vectorial(resta(q[1], q[0]), resta(q[2], q[0])), hacia) < 0.0 {
                for t in [&mut uno, &mut otro] {
                    t.0.swap(1, 2);
                    t.1.swap(1, 2);
                }
            }
            t.extend([uno, otro]);
        }
        (tono, t)
    };
    bandas.into_iter().map(banda).collect()
}

/// Fino y largo, de punta de aguja, con nervios a lo largo y cuatro alas en flecha.
fn stiletto(t: &mut Taller) {
    let c = |tono, s: &[[f32; 2]]| tubo(tono, [0.0; 2], 24, s);
    t.pon([
        c(ACERO, &[[-0.68, 0.003], [-0.52, 0.028]]),
        c(CLARO, &[[-0.52, 0.03], [-0.36, 0.066], [-0.24, 0.08]]),
        c(LUZ, &[[-0.385, 0.0635], [-0.365, 0.068]]),
        c(ACENTO, &[[-0.24, 0.082], [-0.2, 0.083]]),
        c(CLARO, &[[-0.2, 0.08], [0.3, 0.08]]),
        c(OSCURO, &[[0.3, 0.083], [0.34, 0.083]]),
        c(MEDIO, &[[0.34, 0.08], [0.5, 0.078], [0.55, 0.062]]),
    ]);
    for i in 0..4 {
        let g = 45.0 + 90.0 * i as f32;
        t.pon([
            // El nervio, el ala, el remate de su punta y el timón de delante.
            aleta(
                MEDIO,
                &[[-0.14, 0.07], [-0.06, 0.103], [0.5, 0.103], [0.5, 0.07]],
                [0.02; 2],
                g,
            ),
            aleta(
                CLARO,
                &[[0.12, 0.08], [0.42, 0.25], [0.52, 0.25], [0.46, 0.08]],
                [0.022, 0.01],
                g,
            ),
            aleta(
                ACENTO,
                &[[0.395, 0.236], [0.42, 0.256], [0.53, 0.256], [0.522, 0.236]],
                [0.016; 2],
                g,
            ),
            aleta(
                MEDIO,
                &[[-0.19, 0.075], [-0.1, 0.135], [-0.075, 0.135], [-0.11, 0.075]],
                [0.014, 0.008],
                g,
            ),
        ]);
        t.fino([0.0, 1.0, 2.0].map(|k| {
            let z = -0.02 + 0.045 * k;
            taco(NEGRO, [z, z + 0.02], [0.07, 0.0835], 0.05, g + 45.0)
        }));
    }
}

/// Un torpedo pesado de caras planas, con la cabeza ancha, su ojo y cuatro motores.
fn hammerhead(t: &mut Taller) {
    t.pon(ochavado(ACERO, &[[-0.6, 0.07], [-0.55, 0.115]]));
    t.pon(ochavado(
        CLARO,
        &[[-0.55, 0.12], [-0.48, 0.155], [-0.32, 0.155], [-0.27, 0.125]],
    ));
    t.pon(ochavado(NEGRO, &[[-0.27, 0.11], [-0.2, 0.11]]));
    t.pon(ochavado(CLARO, &[[-0.2, 0.125], [-0.17, 0.14], [0.2, 0.14]]));
    t.pon(ochavado(ACENTO, &[[0.2, 0.143], [0.25, 0.143]]));
    t.pon(ochavado(MEDIO, &[[0.25, 0.14], [0.42, 0.14], [0.5, 0.115]]));
    t.pon([tubo(LUZ, [0.0; 2], 16, &[[-0.615, 0.045], [-0.59, 0.055]])]);
    for i in 0..4 {
        let recto = 90.0 * i as f32;
        let g = recto + 45.0;
        t.pon([
            // Las placas del blindaje, el timón de la cabeza, la aleta con su remate y el puntal del cuello.
            aleta(
                MEDIO,
                &[[-0.13, 0.12], [-0.11, 0.144], [0.15, 0.144], [0.17, 0.12]],
                [0.07; 2],
                recto,
            ),
            aleta(
                ACENTO,
                &[[-0.46, 0.14], [-0.37, 0.225], [-0.33, 0.225], [-0.34, 0.14]],
                [0.026, 0.014],
                g,
            ),
            aleta(
                CLARO,
                &[[0.2, 0.13], [0.33, 0.265], [0.5, 0.265], [0.47, 0.13]],
                [0.034, 0.018],
                g,
            ),
            taco(OSCURO, [0.4, 0.53], [0.2, 0.262], 0.028, g),
            taco(ACERO, [-0.3, -0.17], [0.09, 0.132], 0.022, g),
        ]);
        t.fino([0.0, 1.0, 2.0].map(|k| {
            let z = -0.07 + 0.075 * k;
            taco(NEGRO, [z, z + 0.045], [0.13, 0.1475], 0.04, recto)
        }));
        t.fino([taco(ACENTO, [-0.45, -0.42], [0.13, 0.146], 0.1, recto)]);
    }
}

/// Tres cohetes en haz alrededor de un alma, cada uno con su ojiva roja.
fn triad(t: &mut Taller) {
    t.pon([
        tubo(ACERO, [0.0; 2], 20, &[[-0.66, 0.006], [-0.6, 0.03]]),
        tubo(CLARO, [0.0; 2], 20, &[[-0.6, 0.032], [-0.42, 0.065], [-0.3, 0.072]]),
        tubo(LUZ, [0.0; 2], 20, &[[-0.3, 0.066], [-0.275, 0.066]]),
        tubo(OSCURO, [0.0; 2], 20, &[[-0.275, 0.07], [0.5, 0.07]]),
        tubo(MEDIO, [0.0; 2], 24, &[[-0.14, 0.13], [-0.07, 0.13]]),
        tubo(MEDIO, [0.0; 2], 24, &[[0.28, 0.13], [0.35, 0.13]]),
    ]);
    for i in 0..3 {
        let g = 90.0 + 120.0 * i as f32;
        let (s, c) = g.to_radians().sin_cos();
        let uno = |tono, secciones: &[[f32; 2]]| tubo(tono, [0.15 * c, 0.15 * s], 20, secciones);
        t.pon([
            uno(ACENTO, &[[-0.46, 0.006], [-0.4, 0.034], [-0.27, 0.062]]),
            uno(NEGRO, &[[-0.27, 0.058], [-0.25, 0.058]]),
            uno(CLARO, &[[-0.25, 0.068], [0.34, 0.068]]),
            uno(ACENTO, &[[0.02, 0.0695], [0.05, 0.0695]]),
            uno(MEDIO, &[[0.34, 0.068], [0.5, 0.064], [0.54, 0.05]]),
            aleta(
                MEDIO,
                &[[0.18, 0.2], [0.38, 0.33], [0.5, 0.33], [0.5, 0.2]],
                [0.022, 0.01],
                g,
            ),
            aleta(
                ACENTO,
                &[[0.365, 0.318], [0.385, 0.336], [0.51, 0.336], [0.51, 0.318]],
                [0.016; 2],
                g,
            ),
        ]);
        t.fino([taco(NEGRO, [-0.19, -0.09], [0.2, 0.2215], 0.03, g)]);
    }
}

/// Furtivo: facetado y plano, negro, con alas en flecha, dos derivas abiertas y una ranura roja.
fn specter(t: &mut Taller) {
    // Por cortes: su z, el medio ancho, lo que sube y lo que baja, y el medio ancho del lomo.
    let corte = |[z, a, sube, baja, lomo]: [f32; 5]| -> Vec<V3> {
        vec![
            [-lomo, sube, z],
            [lomo, sube, z],
            [a, 0.0, z],
            [lomo, -baja, z],
            [-lomo, -baja, z],
            [-a, 0.0, z],
        ]
    };
    let cortes = [
        [-0.68, 0.006, 0.004, 0.004, 0.002],
        [-0.36, 0.1, 0.055, 0.035, 0.03],
        [-0.05, 0.145, 0.085, 0.05, 0.05],
        [0.25, 0.15, 0.085, 0.055, 0.07],
        [0.45, 0.13, 0.055, 0.05, 0.08],
    ];
    for (par, tono) in cortes.windows(2).zip([CLARO, CLARO, MEDIO, CLARO]) {
        t.pon([caras(tono, unir(corte(par[0]), corte(par[1])))]);
    }
    for s in [1.0, -1.0] {
        // Una plancha tumbada que cae algo hacia la punta: sus puntos, hacia el lado y hacia atrás, y su grueso.
        let plancha = |tono, puntos: [[f32; 2]; 4], grueso: f32| {
            let en = |y: f32| -> Vec<V3> {
                puntos
                    .map(|[x, z]| [s * x, y - 0.05 * (x - 0.1), z])
                    .to_vec()
            };
            caras(tono, unir(en(-grueso), en(grueso)))
        };
        let deriva = |grueso: f32| -> Vec<V3> {
            [
                [0.07, 0.05, 0.16],
                [0.15, 0.19, 0.4],
                [0.15, 0.19, 0.5],
                [0.08, 0.05, 0.45],
            ]
            .map(|[x, y, z]| [s * (x + grueso), y, z])
            .to_vec()
        };
        t.pon([
            plancha(CLARO, [[0.09, -0.12], [0.34, 0.3], [0.34, 0.37], [0.1, 0.4]], 0.009),
            plancha(ACENTO, [[0.325, 0.27], [0.35, 0.31], [0.35, 0.39], [0.325, 0.385]], 0.012),
            plancha(MEDIO, [[0.07, -0.4], [0.17, -0.27], [0.17, -0.24], [0.09, -0.25]], 0.006),
            caras(MEDIO, unir(deriva(-0.008), deriva(0.008))),
            // La luz que recorre el canto del morro, y la del ala.
            barra(LUZ, [s * 0.065, 0.004, -0.5], [s * 0.1, 0.004, -0.37], 0.007),
            barra(LUZ, [s * 0.16, 0.009, 0.03], [s * 0.3, 0.002, 0.265], 0.006),
        ]);
        t.fino([barra(ACERO, [s * 0.047, 0.087, -0.03], [s * 0.066, 0.087, 0.24], 0.005)]);
    }
    let toma = |z: f32| {
        vec![
            [-0.035, 0.075, z],
            [0.035, 0.075, z],
            [0.045, 0.105, z + 0.02],
            [-0.045, 0.105, z + 0.02],
        ]
    };
    t.pon([
        caras(OSCURO, unir(toma(-0.03), toma(0.16))),
        caras(NEGRO, unir(toma(-0.036), toma(-0.03))),
    ]);
}

/// Con el ala en anillo alrededor de la cola, y tres aros de luz en la cintura.
fn halo(t: &mut Taller) {
    let c = |tono, s: &[[f32; 2]]| tubo(tono, [0.0; 2], 24, s);
    t.pon([
        c(ACENTO, &[[-0.64, 0.01], [-0.6, 0.045], [-0.5, 0.082]]),
        c(CLARO, &[[-0.5, 0.086], [-0.38, 0.104], [-0.22, 0.108]]),
        c(NEGRO, &[[-0.22, 0.085], [0.06, 0.085]]),
        c(CLARO, &[[0.06, 0.108], [0.3, 0.1], [0.45, 0.075]]),
    ]);
    t.pon([-0.175, -0.095, -0.015].map(|z| {
        let eje = [[0.0, 0.0, z], [0.0, 0.0, z + 0.03]];
        let aro = [[0.0, 0.096], [0.5, 0.101], [1.0, 0.096]];
        redondo(LUZ, eje, 24, &aro, 1.0, [true; 2])
    }));
    for i in 0..4 {
        let g = 90.0 * i as f32;
        t.pon([
            // Las costillas de la cintura, los brazos del anillo y los timones de delante.
            taco(MEDIO, [-0.25, 0.1], [0.08, 0.116], 0.03, g + 45.0),
            aleta(
                MEDIO,
                &[[0.12, 0.09], [0.3, 0.24], [0.44, 0.24], [0.36, 0.08]],
                [0.022, 0.016],
                g,
            ),
            aleta(
                ACENTO,
                &[[-0.44, 0.09], [-0.34, 0.17], [-0.3, 0.17], [-0.31, 0.1]],
                [0.016, 0.01],
                g + 45.0,
            ),
        ]);
    }
    t.pon(anillo([CLARO, OSCURO], [0.232, 0.262], [0.24, 0.47]));
    t.pon(anillo([LUZ, LUZ], [0.258, 0.268], [0.34, 0.37]));
}
