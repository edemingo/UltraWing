//! Las naves capitales que se atacan, una distinta en cada nivel: cuáles hay y cómo es cada una. La Daga, que es
//! la primera que se hizo, está en `casco`.

use crate::casco::{AL_RAS, MOTOR, Obra, PROA, Seccion, Tono};
use crate::flota::azar;
use crate::mates::*;
use crate::ventanas::{self, Estilo};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Capital {
    Daga,
    Martillo,
    Tridente,
    Manta,
    Lanza,
}

/// En el orden en el que salen, de un nivel al siguiente.
pub const CAPITALES: [Capital; 5] = [
    Capital::Daga,
    Capital::Martillo,
    Capital::Tridente,
    Capital::Manta,
    Capital::Lanza,
];

const AMBAR: V3 = [1.0, 0.72, 0.3];
const ROJO: V3 = [1.0, 0.25, 0.18];
const VIOLETA: V3 = [0.72, 0.4, 1.0];
const VERDE: V3 = [0.4, 1.0, 0.65];
const LLAMA: V3 = [1.0, 0.62, 0.3];
const CLARO: V3 = [0.85, 0.65, 1.0];
/// La altura de la cubierta.
const D: f32 = -0.3;
const NARANJA: Tono = Tono::Tinte([0.62, 0.30, 0.13]);
const MARINO: Tono = Tono::Tinte([0.16, 0.34, 0.52]);
const PIEL: Tono = Tono::Tinte([0.23, 0.19, 0.32]);
const GRANATE: Tono = Tono::Tinte([0.42, 0.12, 0.12]);

/// Un motor: su centro, su radio y su color.
pub type Motor = (V3, f32, V3);

/// Lo que ocupa a un lado del centro un trozo de la nave: a lo largo, dónde empieza y dónde acaba.
type Franja = &'static [[f32; 3]];

/// El ala de la Manta, de proa a popa: lo que se separa del centro, su altura y lo que baja.
const ALA: [[f32; 4]; 12] = [
    [-78.0, 12.0, -9.0, 8.0],
    [-58.0, 27.0, -7.0, 13.0],
    [-28.0, 38.0, -5.0, 18.0],
    [5.0, 47.0, -5.0, 22.0],
    [50.0, 62.0, -6.0, 26.0],
    [100.0, 86.0, -7.0, 28.0],
    [145.0, 118.0, -7.0, 28.0],
    [180.0, 142.0, -3.0, 25.0],
    [200.0, 122.0, -5.0, 23.0],
    [222.0, 78.0, -6.0, 20.0],
    [246.0, 50.0, -7.0, 17.0],
    [272.0, 30.0, -8.0, 14.0],
];
impl Capital {
    /// El estilo de sus luces, si van mezclados.
    pub fn estilo(self) -> Estilo {
        match self {
            Self::Daga | Self::Manta => Estilo::Continua,
            Self::Martillo | Self::Lanza => Estilo::Ventanal,
            Self::Tridente => Estilo::Corte,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Daga => "Daga",
            Self::Martillo => "Martillo",
            Self::Tridente => "Tridente",
            Self::Manta => "Manta",
            Self::Lanza => "Lanza",
        }
    }

    /// Como acaban los nombres de sus parámetros.
    pub fn clave(self) -> &'static str {
        match self {
            Self::Daga => "-daga",
            Self::Martillo => "-martillo",
            Self::Tridente => "-tridente",
            Self::Manta => "-manta",
            Self::Lanza => "-lanza",
        }
    }

    /// Lo que ocupa a cada lado del centro, con las medidas del dibujo. El primero es el cuerpo que lleva el
    /// tablero.
    pub fn franjas(self) -> &'static [Franja] {
        match self {
            Self::Daga => &[&[[-9.0, 0.0, 43.5], [150.0, 0.0, 65.5], [262.0, 0.0, 85.5]]],
            Self::Martillo => &[
                &[
                    [-4.0, 0.0, 36.0],
                    [212.0, 0.0, 36.0],
                    [228.0, 0.0, 60.0],
                    [274.0, 0.0, 60.0],
                    [286.0, 0.0, 50.0],
                ],
                &[
                    [76.0, 36.0, 55.0],
                    [92.0, 36.0, 60.0],
                    [150.0, 36.0, 60.0],
                    [166.0, 36.0, 55.0],
                ],
                &[
                    [-34.0, 0.0, 33.0],
                    [-26.0, 0.0, 47.0],
                    [-15.0, 0.0, 47.0],
                    [-9.0, 0.0, 45.0],
                    [4.0, 0.0, 38.0],
                ],
            ],
            Self::Tridente => &[
                &[
                    [-58.0, 0.0, 2.0],
                    [0.0, 0.0, 34.0],
                    [236.0, 0.0, 35.0],
                    [270.0, 0.0, 27.0],
                ],
                &[
                    [-90.0, 59.0, 73.0],
                    [20.0, 54.0, 78.0],
                    [215.0, 52.0, 80.0],
                    [276.0, 57.0, 75.0],
                ],
            ],
            // Primero, solo lo que queda a la altura de la cubierta: el ala cae.
            Self::Manta => &[
                &[
                    [-20.0, 0.0, 26.0],
                    [0.0, 0.0, 34.0],
                    [240.0, 0.0, 34.0],
                    [272.0, 0.0, 18.0],
                ],
                &[
                    [-78.0, 0.0, 12.0],
                    [-58.0, 0.0, 27.0],
                    [-28.0, 0.0, 38.0],
                    [5.0, 0.0, 47.0],
                    [50.0, 0.0, 62.0],
                    [100.0, 0.0, 86.0],
                    [145.0, 0.0, 118.0],
                    [180.0, 0.0, 142.0],
                    [200.0, 0.0, 122.0],
                    [222.0, 0.0, 78.0],
                    [246.0, 0.0, 50.0],
                    [272.0, 0.0, 30.0],
                ],
                &[[168.0, 137.0, 139.0], [212.0, 137.0, 139.0]],
            ],
            Self::Lanza => &[
                &[
                    [-10.0, 0.0, 47.0],
                    [256.0, 0.0, 47.0],
                    [266.0, 0.0, 55.0],
                    [278.0, 0.0, 49.0],
                ],
                &[[-5.0, 45.0, 61.0], [209.0, 45.0, 61.0]],
                &[[-160.0, 0.0, 17.5], [-8.0, 0.0, 28.0]],
            ],
        }
    }

    /// Lo que asoma por delante y por detrás de todo eso: lo que se separa del centro, y dónde llega.
    pub fn asoma(self) -> &'static [[f32; 2]] {
        match self {
            Self::Daga => &[[43.5, -22.0], [85.5, 270.0]],
            Self::Martillo => &[[42.0, 291.0]],
            Self::Tridente => &[[76.0, 283.0]],
            Self::Manta => &[],
            Self::Lanza => &[[16.0, 288.0]],
        }
    }

    /// Las turbinas de admisión: su centro, mirando a proa, y su radio.
    pub fn turbinas(self) -> &'static [(V3, f32)] {
        match self {
            Self::Daga => &[([0.0, -21.0, PROA], 17.0)],
            // Metidas en el corte de los cascos, que está en -90.
            Self::Tridente => &[
                ([-66.0, -10.0, -90.0 + AL_RAS * 6.4], 6.4),
                ([66.0, -10.0, -90.0 + AL_RAS * 6.4], 6.4),
            ],
            _ => &[],
        }
    }

    /// Los motores, por su tobera.
    pub fn motores(self) -> Vec<Motor> {
        let fila = |xs: &[f32], y: f32, z: f32, radio: f32, color: V3| -> Vec<Motor> {
            xs.iter().map(|x| ([*x, y, z], radio, color)).collect()
        };
        match self {
            Self::Daga => [
                fila(&[0.0, -27.0, 27.0], -20.0, 262.0, 10.0, MOTOR),
                fila(&[-50.0, 50.0], -16.0, 262.0, 5.0, MOTOR),
            ]
            .concat(),
            Self::Martillo => {
                let xs = [-34.0, -11.5, 11.5, 34.0];
                [-12.0, -27.0]
                    .map(|y| fila(&xs, y, 286.0, 6.6, LLAMA))
                    .concat()
            }
            Self::Tridente => [
                fila(&[-66.0, 66.0], -9.0, 276.0, 9.0, MOTOR),
                fila(&[-13.0, 13.0], -10.0, 270.0, 6.5, MOTOR),
            ]
            .concat(),
            Self::Manta => [
                fila(&[-40.0, 40.0], -11.0, 246.0, 5.0, VIOLETA),
                fila(&[-60.0, 60.0], -11.0, 228.0, 5.0, VIOLETA),
            ]
            .concat(),
            Self::Lanza => [
                fila(&[0.0], -20.0, 278.0, 14.0, VERDE),
                fila(&[-34.0, 34.0], -17.0, 278.0, 7.0, VERDE),
            ]
            .concat(),
        }
    }
}

impl Obra {
    /// Una línea de luz por los dos costados, del estilo de la nave: lo que se separa del centro en cada sitio a lo largo,
    /// a qué altura está y lo que mide su ventana, desde dónde se cuentan los cortes y de dónde a dónde llega.
    pub fn tira(
        &mut self,
        ancho: &dyn Fn(f32) -> f32,
        [y, alto]: [f32; 2],
        (desde, zs): (f32, [f32; 2]),
        color: V3,
    ) {
        // Por donde se dobla el casco, o cambia lo que se estira a lo largo.
        const CODOS: [f32; 3] = [0.0, 150.0, 240.0];
        let estilo = self.plano.estilo();
        for b in self.plano.ventanas.bandas(estilo) {
            let [y0, y1] = b.altos.map(|a| y + a * alto);
            for [de, a] in ventanas::trozos_del_costado(estilo, desde, zs) {
                let mut cortes = vec![de];
                cortes.extend(CODOS.into_iter().filter(|z| de < *z && *z < a));
                cortes.push(a);
                for par in cortes.windows(2) {
                    for signo in [1.0, -1.0] {
                        let en = |z: f32, y: f32| [signo * ancho(z), y, z];
                        let [p, q] = [par[0], par[1]];
                        let cara = [en(p, y0), en(q, y0), en(q, y1), en(p, y1)];
                        let tono = Tono::Luz(por(color, b.luz));
                        self.pegada(&cara, tono, [0.0, y, (p + q) / 2.0]);
                    }
                }
            }
        }
    }

    /// Una luz plana en los dos costados. `medio` es la mitad de lo que mide a lo alto y a lo largo.
    fn luz(&mut self, [x, y, z]: V3, medio: [f32; 2], color: V3) {
        for signo in [1.0, -1.0] {
            let en = |a: f32, b: f32| [signo * x, y + a * medio[0], z + b * medio[1]];
            let cara = [en(-1.0, -1.0), en(-1.0, 1.0), en(1.0, 1.0), en(1.0, -1.0)];
            self.pegada(&cara, Tono::Luz(color), [0.0, y, z]);
        }
    }

    /// Bultos de chapa a los dos lados: siempre los mismos.
    fn bultos(
        &mut self,
        xs: [f32; 2],
        y: f32,
        zs: [f32; 2],
        [cuantos, semilla]: [usize; 2],
        alto: f32,
    ) {
        for i in 0..cuantos {
            let n = |cosa: usize| azar(semilla, i * 7 + cosa);
            let x = xs[0] + (xs[1] - xs[0]) * n(0);
            let z = zs[0] + (zs[1] - zs[0]) * (i as f32 + n(1)) / cuantos as f32;
            let (ancho, largo) = (0.8 + 1.8 * n(2), 2.0 + 5.0 * n(3));
            let arriba = y + alto * (0.3 + 0.7 * n(4));
            let tono = if n(5) < 0.5 {
                Tono::Oscuro
            } else {
                Tono::Casco
            };
            self.cajas(
                [x - ancho, y, z - largo],
                [x + ancho, arriba, z + largo],
                tono,
            );
        }
    }

    /// Un aro de ocho cajas alrededor del cañón de la Lanza.
    fn aro_de_cajas(&mut self, y: f32, z: f32, radio: f32, grueso: f32) {
        const LADOS: usize = 8;
        let en = |i: usize, radio: f32, z: f32| {
            let (s, c) = ((i as f32 + 0.5) / LADOS as f32 * TAU).sin_cos();
            [c * radio, y + s * radio, z]
        };
        let (fuera, medio) = (radio + grueso, grueso * 0.8);
        for i in 0..LADOS {
            let dentro = por(suma(en(i, radio, z), en(i + 1, fuera, z)), 0.5);
            for r in [radio, fuera] {
                let cara = [
                    en(i, r, z - medio),
                    en(i + 1, r, z - medio),
                    en(i + 1, r, z + medio),
                    en(i, r, z + medio),
                ];
                self.cara(&cara, Tono::Oscuro, dentro);
            }
            for z in [z - medio, z + medio] {
                let cara = [
                    en(i, radio, z),
                    en(i + 1, radio, z),
                    en(i + 1, fuera, z),
                    en(i, fuera, z),
                ];
                self.cara(&cara, Tono::Oscuro, dentro);
                self.filo(en(i + 1, fuera, z), en(i, fuera, z));
            }
        }
    }

    /// Una cabeza ancha pegada al cuerpo, que tiene una ranura de luz, y un bloque de motores detrás.
    pub fn martillo(&mut self) {
        let (c, n) = (Tono::Casco, Tono::Oscuro);
        let cuerpo = |w: f32, a: f32, b: f32| {
            vec![[w, a], [w + 3.0, a - 4.0], [w + 3.0, b + 7.0], [w - 7.0, b]]
        };
        let bloque =
            |w: f32, a: f32, b: f32| vec![[w - 7.0, a], [w, a - 5.0], [w, b + 6.0], [w - 7.0, b]];
        let tronco = [
            (-4.0, cuerpo(33.0, D, -24.0)),
            (232.0, cuerpo(33.0, D, -24.0)),
        ];
        self.cuerpo(0.0, &tronco, &[c, c, n]);
        // Por detrás baja hasta la cubierta: ahí llega la cámara.
        let cabeza = [
            (-34.0, bloque(33.0, 0.0, -18.0)),
            (-26.0, bloque(47.0, 2.5, -23.0)),
            (-15.0, bloque(47.0, 2.5, -23.0)),
            (-9.0, bloque(45.0, -0.6, -23.0)),
            (4.0, bloque(38.0, -0.6, -21.0)),
        ];
        self.cuerpo(0.0, &cabeza, &[c, c, n]);
        let ranura = [[-24.0, -7.5], [24.0, -7.5], [24.0, -10.0], [-24.0, -10.0]];
        let ranura = ranura.map(|[x, y]| [x, y, -34.4]);
        self.pegada(&ranura, Tono::Luz(ROJO), [0.0, -9.0, 0.0]);
        for i in 0..4 {
            let i = i as f32;
            self.luz([47.3, -5.0 - 3.4 * i, -20.5], [0.5, 4.5 - 0.4 * i], AMBAR);
        }
        // Las cuadernas. Una línea de luz las recorre todas.
        let [ambar, _] = self.plano.ventanas.colores();
        for i in 0..7 {
            let i = i as f32;
            let z = 14.0 + 30.0 * i;
            let cuaderna = [
                (z, cuerpo(36.0, -1.5, -28.0)),
                (z + 7.0, cuerpo(36.0, -1.5, -28.0)),
            ];
            self.cuerpo(0.0, &cuaderna, &[n]);
            let (mia, sigue) = (z + 7.0, if i == 6.0 { 212.0 } else { z + 30.0 });
            self.tira(&|_| 36.3, [-9.0, 1.4], (14.0, [mia, sigue]), ambar);
            self.tira(&|_| 39.25, [-9.0, 1.4], (14.0, [z, mia]), ambar);
        }
        // Los hangares de los costados.
        let punta = vec![[5.0, -5.0], [8.0, -12.0], [5.0, -19.0]];
        let hangar = vec![[9.0, -2.0], [13.0, -12.0], [9.0, -24.0]];
        let hangar = [
            (76.0, punta.clone()),
            (92.0, hangar.clone()),
            (150.0, hangar),
            (166.0, punta),
        ];
        for x in [47.0, -47.0] {
            self.cuerpo(x, &hangar, &[NARANJA, c, n]);
        }
        let popa = [
            (212.0, bloque(44.0, -2.0, -30.0)),
            (228.0, bloque(60.0, -1.0, -40.0)),
            (274.0, bloque(60.0, -1.0, -40.0)),
            (286.0, bloque(50.0, -5.0, -34.0)),
        ];
        self.cuerpo(0.0, &popa, &[c, NARANJA, n]);
        self.bultos([40.0, 52.0], -1.0, [232.0, 270.0], [9, 11], 5.0);
        self.bultos([8.0, 34.0], 0.5, [-22.0, -17.0], [6, 12], 5.0);
    }

    /// Dos cascos largos a los lados del que lleva el tablero, unidos a él por brazos, con una turbina en cada proa.
    pub fn tridente(&mut self) {
        let (c, n) = (Tono::Casco, Tono::Oscuro);
        let centro = |w: f32, a: f32, b: f32| vec![[w, a], [w + 1.0, a - 5.0], [w * 0.5, b]];
        let secciones = [
            (-58.0, centro(1.0, -1.0, -8.0)),
            (0.0, centro(33.0, D, -20.0)),
            (236.0, centro(34.0, D, -24.0)),
            (270.0, centro(26.0, D, -18.0)),
        ];
        self.cuerpo(0.0, &secciones, &[c, n]);
        let casco = |w: f32, a: f32, b: f32| {
            vec![
                [w * 0.45, a],
                [w, a - 8.0],
                [w * 0.9, b + 7.0],
                [w * 0.35, b],
            ]
        };
        let secciones = [
            (-90.0, casco(7.0, -1.0, -20.0)),
            (20.0, casco(12.0, 5.0, -24.0)),
            (215.0, casco(14.0, 7.0, -28.0)),
            (276.0, casco(9.0, 2.0, -22.0)),
        ];
        let aleta = [
            (196.0, vec![[0.8, 7.5], [1.2, 5.0]]),
            (236.0, vec![[0.5, 34.0], [1.2, 5.0]]),
            (262.0, vec![[0.4, 36.0], [1.2, 3.0]]),
        ];
        for x in [66.0, -66.0] {
            self.cuerpo_abierto(x, &secciones, &[MARINO, c, n]);
            self.cuerpo(x, &aleta, &[n]);
        }
        for (centro, radio) in Capital::Tridente.turbinas() {
            self.boca_al_ras(*centro, *radio, &secciones[0]);
        }
        for z in [10.0, 78.0, 146.0, 214.0] {
            self.cajas([32.0, -12.0, z], [56.0, -5.0, z + 14.0], n);
        }
        // Por fuera y por dentro de cada casco, que se ensancha hacia la popa.
        let azul = self.plano.ventanas.colores()[1];
        let zs = [20.0, 215.0];
        let mas = |z: f32| 1.9 * (z - zs[0]) / (zs[1] - zs[0]);
        self.tira(&|z| 78.05 + mas(z), [-5.0, 1.4], (zs[0], zs), azul);
        self.tira(&|z| 53.95 - mas(z), [-5.0, 1.4], (zs[0], zs), azul);
        self.bultos([60.0, 72.0], 5.0, [40.0, 190.0], [14, 21], 3.0);
    }

    /// Un ala viva, con venas de luz y las puntas levantadas.
    pub fn manta(&mut self) {
        let (c, n) = (Tono::Casco, Tono::Oscuro);
        let secciones = ALA.map(|[z, w, y, h]| -> Seccion {
            let (borde, alto) = if z < 0.0 {
                (32.0 * (1.0 + z / 110.0), D + (z + 20.0).min(0.0) * 0.08)
            } else {
                (34.0 - (z - 240.0).max(0.0) * 0.5, D)
            };
            let borde = [borde.min(w - 2.0), alto];
            (z, vec![borde, [w, y], [w * 0.5, -h * 0.75], [w * 0.15, -h]])
        });
        self.cuerpo(0.0, &secciones, &[c, PIEL, PIEL, n]);
        // Las venas, por los pliegues.
        for (z, medio) in &secciones[3..11] {
            let ([ax, ay], [bx, by]) = (medio[0], medio[1]);
            for signo in [1.0, -1.0] {
                let en = |t: f32, dz: f32| {
                    let x = ax + 2.0 + (bx - ax - 4.0) * t;
                    [signo * x, ay + (by - ay) * t + 0.5, z + dz]
                };
                let vena = [en(0.0, -0.9), en(1.0, -0.15), en(1.0, 0.15), en(0.0, 0.9)];
                self.pegada(&vena, Tono::Luz(VIOLETA), [0.0, -60.0, *z]);
            }
        }
        for signo in [1.0, -1.0] {
            let punta = [
                (168.0, vec![[0.6, 0.0], [1.0, -6.0]]),
                (190.0, vec![[0.5, 14.0], [1.0, -5.0]]),
                (212.0, vec![[0.3, 26.0], [0.6, 18.0]]),
            ];
            self.cuerpo(signo * 138.0, &punta, &[PIEL]);
        }
        let rendija = [[-27.0, -9.5], [27.0, -9.5], [20.0, -13.5], [-20.0, -13.5]];
        let rendija = rendija.map(|[x, y]| [x, y, 272.4]);
        self.pegada(&rendija, Tono::Luz(CLARO), [0.0, -11.0, 200.0]);
    }

    /// Un cañón a lo largo de toda la nave, con el casco por anillos de blindaje y baterías a los costados.
    pub fn lanza(&mut self) {
        let (c, n) = (Tono::Casco, Tono::Oscuro);
        let hex = |w: f32, a: f32, b: f32| vec![[w, a], [w + 9.0, a - 11.0], [w - 4.0, b]];
        let tronco = [(-10.0, hex(31.0, D, -22.0)), (262.0, hex(31.0, D, -22.0))];
        self.cuerpo(0.0, &tronco, &[c, n]);
        for i in 0..8 {
            let z = -6.0 + 33.0 * i as f32;
            let anillo = [
                (z, hex(36.0, -1.0, -30.0)),
                (z + 4.0, hex(39.0, -0.8, -33.0)),
                (z + 25.0, hex(39.0, -0.8, -33.0)),
                (z + 27.0, hex(37.0, -1.0, -31.0)),
            ];
            let banda = if i % 3 == 1 { GRANATE } else { c };
            self.cuerpo(0.0, &anillo, &[c, banda, n]);
            self.tira(&|_| 41.5, [-11.8, 1.4], (-6.0, [z + 27.0, z + 33.0]), VERDE);
        }
        // Los raíles del cañón, lo que brilla entre ellos y sus aros.
        let rail = [
            (-160.0, vec![[1.5, -6.0], [1.5, -16.0]]),
            (-144.0, vec![[3.5, -3.0], [3.5, -19.0]]),
            (-8.0, vec![[5.0, -2.0], [5.0, -20.0]]),
        ];
        for x in [16.0, -16.0] {
            self.cuerpo(x, &rail, &[c, n]);
        }
        let rayo = [
            (-152.0, vec![[3.0, -6.5], [3.0, -13.5]]),
            (-8.0, vec![[4.5, -5.5], [4.5, -14.5]]),
        ];
        self.cuerpo(0.0, &rayo, &[Tono::Luz(VERDE)]);
        for i in 0..4 {
            let i = i as f32;
            self.aro_de_cajas(-11.0, -30.0 - 32.0 * i, 24.0 - 1.5 * i, 4.0);
        }
        for i in 0..4 {
            let z = 26.0 + 58.0 * i as f32;
            let bateria = [
                (z - 9.0, vec![[4.0, -4.0], [7.0, -14.0]]),
                (z - 5.0, vec![[6.0, -2.0], [8.0, -14.0]]),
                (z + 9.0, vec![[6.0, -2.0], [8.0, -14.0]]),
            ];
            for x in [53.0, -53.0] {
                self.cuerpo(x, &bateria, &[c, n]);
            }
            for x in [50.4, 55.6] {
                self.cajas([x - 0.9, -8.6, z - 31.0], [x + 0.9, -6.8, z - 8.0], n);
            }
            self.cajas([40.0, -15.0, z - 5.0], [48.0, -11.0, z + 5.0], n);
        }
        let popa = [
            (256.0, hex(40.0, -1.0, -38.0)),
            (266.0, hex(46.0, -1.0, -42.0)),
            (278.0, hex(40.0, -4.0, -38.0)),
        ];
        self.cuerpo(0.0, &popa, &[c, n]);
        self.bultos([33.0, 37.0], D, [10.0, 240.0], [20, 31], 2.0);
    }
}
