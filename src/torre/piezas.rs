//! Las piezas de las Torres. La de cañones: un plato con un cuenco, pegado al casco, la cabina que gira en medio, con su
//! ojo y sus aletas, y los dos cañones de raíles, que suben y bajan. Miran hacia +z, y todas se miden desde el eje en el
//! que suben y bajan los cañones.

use super::{ALTO, CANON, EJE, LADO, RADIO_BASE};
use crate::caza::piezas::{self as de_caza, Triangulo, Trozo};
use crate::mates::*;
use crate::mecha::piezas::{Poligonos, unir};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// Los huesos: lo quieto, lo que gira, y lo que además sube y baja.
pub const BASE: usize = 0;
pub const CABINA: usize = 1;
pub const CANONES: usize = 2;
pub const HUESOS: usize = 3;

/// Lo que se mete en el casco, que no es plano.
pub(super) const HUNDIDA: f32 = 1.8;
/// Por dónde se parte la cabina al romperse los cañones.
pub const CORTE: f32 = 0.3;

/// De qué está hecha una pieza: así se elige su color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tono {
    /// El casco, del color de la torre, y los dos más oscuros que salen de él.
    Cuerpo,
    Claro,
    Gris,
    Diente,
    Acero,
    Negro,
    Naranja,
    /// Lo que se enciende al ir a disparar.
    Carga,
}

pub const TONOS: usize = 8;

pub struct Pieza {
    pub hueso: usize,
    pub tono: usize,
    /// Un detalle que de lejos no se distingue.
    pub fina: bool,
    /// Si es un cohete en su tubo, cuál.
    pub cohete: Option<usize>,
    pub triangulos: Vec<Triangulo>,
}

/// Lo que se va poniendo, en el hueso que toca.
#[derive(Default)]
pub(super) struct Obra {
    pub(super) hueso: usize,
    pub(super) piezas: Vec<Pieza>,
}

impl Obra {
    pub(super) fn pon(&mut self, (tono, triangulos): Trozo) {
        self.piezas.push(Pieza {
            hueso: self.hueso,
            tono,
            fina: false,
            cohete: None,
            triangulos,
        });
    }

    pub(super) fn fino(&mut self, trozo: Trozo) {
        self.pon(trozo);
        self.piezas.last_mut().expect("la acaba de poner").fina = true;
    }

    pub(super) fn cuantas(&self) -> usize {
        self.piezas.len()
    }

    /// Mueve las que se han puesto desde una. No cambia las normales: o solo se desplazan, o no son de algo redondo.
    pub(super) fn corre(&mut self, desde: usize, f: impl Fn(V3) -> V3) {
        for (esquinas, ..) in self.piezas[desde..]
            .iter_mut()
            .flat_map(|p| &mut p.triangulos)
        {
            *esquinas = esquinas.map(&f);
        }
    }

    /// Gira alrededor de lo alto las que se han puesto desde una.
    pub(super) fn gira(&mut self, desde: usize, cuanto: f32) {
        let (s, c) = cuanto.sin_cos();
        let gira = |[x, y, z]: V3| [x * c + z * s, y, z * c - x * s];
        for (esquinas, _, normales) in self.piezas[desde..]
            .iter_mut()
            .flat_map(|p| &mut p.triangulos)
        {
            *esquinas = esquinas.map(gira);
            *normales = normales.map(|n| n.map(gira));
        }
    }
}

pub(super) type P2 = [f32; 2];

fn caras(tono: Tono, poligonos: Poligonos) -> Trozo {
    de_caza::caras(tono as usize, poligonos)
}

/// Un cilindro de un punto a otro.
pub(super) fn rodillo(tono: Tono, puntos: [V3; 2], n: usize, secciones: &[P2]) -> Trozo {
    de_caza::redondo(tono as usize, puntos, n, secciones, 1.0, [true; 2])
}

/// Une aros de puntos, uno tras otro. Las aristas salen donde dobla; en las costuras, una raya por arriba.
pub(super) fn loft(
    tono: Tono,
    aros: &[Vec<V3>],
    tapas: bool,
    cerrado: bool,
    costuras: &[usize],
) -> Trozo {
    let (m, n) = (aros.len(), aros[0].len());
    let q = if cerrado { m } else { m - 1 };
    let en = |i: usize, j: usize| aros[i % m][j % n];
    let normal = |i: usize, j: usize| {
        let d1 = resta(en(i + 1, j + 1), en(i, j));
        let d2 = resta(en(i + 1, j), en(i, j + 1));
        let v = vectorial(d1, d2);
        let l = largo(v);
        if l < 1e-9 { [0.0; 3] } else { por(v, 1.0 / l) }
    };
    let ns: Vec<Vec<V3>> = (0..q)
        .map(|i| (0..n).map(|j| normal(i, j)).collect())
        .collect();
    let liso = |a: V3, b: V3| escalar(a, b) > 0.8;
    let mut t: Vec<Triangulo> = vec![];
    for i in 0..q {
        for j in 0..n {
            let yo = ns[i][j];
            if yo == [0.0; 3] {
                continue;
            }
            let (ja, jb) = ((j + n - 1) % n, (j + 1) % n);
            let ia = if i > 0 {
                Some(i - 1)
            } else if cerrado {
                Some(q - 1)
            } else {
                None
            };
            let ib = if i + 1 < q {
                Some(i + 1)
            } else if cerrado {
                Some(0)
            } else {
                None
            };
            let vec =
                |i2: Option<usize>, j2: usize| i2.map(|i2| ns[i2][j2]).filter(|v| liso(*v, yo));
            let esquina = |i2: Option<usize>, j2: usize| {
                let mut s = yo;
                for v in [vec(Some(i), j2), vec(i2, j), vec(i2, j2)]
                    .into_iter()
                    .flatten()
                {
                    s = suma(s, v)
                }
                unitario(s)
            };
            let raya = |r: usize| costuras.contains(&r) && yo[1] > 0.3;
            let [c0, c1, c2, c3] = [en(i, j), en(i, j + 1), en(i + 1, j + 1), en(i + 1, j)];
            let [n0, n1, n2, n3] = [
                esquina(ia, ja),
                esquina(ia, jb),
                esquina(ib, jb),
                esquina(ib, ja),
            ];
            let l01 = vec(ia, j).is_some() && !raya(i);
            let l12 = vec(Some(i), jb).is_some();
            let l23 = vec(ib, j).is_some() && !raya(i + 1);
            let l30 = vec(Some(i), ja).is_some();
            if largo(vectorial(resta(c1, c0), resta(c2, c0))) > 1e-9 {
                t.push(([c0, c1, c2], [l12, true, l01], Some([n0, n1, n2])))
            }
            if largo(vectorial(resta(c2, c0), resta(c3, c0))) > 1e-9 {
                t.push(([c0, c2, c3], [l23, l30, true], Some([n0, n2, n3])))
            }
        }
    }
    if tapas && !cerrado {
        for (i, da) in [(0, true), (m - 1, false)] {
            let c = por(
                aros[i].iter().fold([0.0; 3], |a, b| suma(a, *b)),
                1.0 / n as f32,
            );
            for j in 0..n {
                let (a, b) = (en(i, j), en(i, j + 1));
                if largo(resta(a, b)) < 1e-6 {
                    continue;
                }
                t.push(if da {
                    ([c, b, a], [false, true, true], None)
                } else {
                    ([c, a, b], [false, true, true], None)
                })
            }
        }
    }
    let vol: f32 = t
        .iter()
        .map(|(t, ..)| escalar(t[0], vectorial(t[1], t[2])))
        .sum();
    if vol < 0.0 {
        for x in &mut t {
            x.0.swap(1, 2);
            x.1.swap(1, 2);
            if let Some(n) = &mut x.2 {
                n.swap(1, 2);
            }
        }
    }
    for x in &mut t {
        let c = vectorial(resta(x.0[1], x.0[0]), resta(x.0[2], x.0[0]));
        if let Some(n) = &mut x.2
            && escalar(c, n[0]) < 0.0
        {
            *n = n.map(|n| por(n, -1.0));
        }
    }
    (tono as usize, t)
}
/// De revolución alrededor de lo alto: por puntos, su radio y su altura.
pub(super) fn torno(tono: Tono, n: usize, p: &[P2], cerrado: bool) -> Trozo {
    let aros: Vec<Vec<V3>> = p
        .iter()
        .map(|[r, y]| {
            (0..n)
                .map(|i| {
                    let (s, c) = ((i as f32 + 0.5) * TAU / n as f32).sin_cos();
                    [r * s, *y, r * c]
                })
                .collect()
        })
        .collect();
    loft(tono, &aros, true, cerrado, &[])
}
/// De revolución alrededor de z: su z y su radio.
pub(super) fn bola(tono: Tono, [x, y]: P2, n: usize, p: &[P2], costuras: &[usize]) -> Trozo {
    let aros: Vec<Vec<V3>> = p
        .iter()
        .map(|[z, r]| {
            (0..n)
                .map(|i| {
                    let (s, c) = ((i as f32 + 0.5) * TAU / n as f32).sin_cos();
                    [x + r * c, y + r * s, *z]
                })
                .collect()
        })
        .collect();
    loft(tono, &aros, true, false, costuras)
}
pub(super) fn caja(tono: Tono, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2) -> Trozo {
    let en = |z: f32| vec![[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
    caras(tono, unir(en(z0), en(z1)))
}
/// Caja de esquinas cortadas a lo largo de z.
pub(super) fn ocho([x0, x1]: P2, [y0, y1]: P2, c: f32, z: f32) -> Vec<V3> {
    vec![
        [x0 + c, y0, z],
        [x1 - c, y0, z],
        [x1, y0 + c, z],
        [x1, y1 - c, z],
        [x1 - c, y1, z],
        [x0 + c, y1, z],
        [x0, y1 - c, z],
        [x0, y0 + c, z],
    ]
}
/// Una placa de esquinas cortadas, pegada a un costado: hacia x, desde dónde sobresale y cuánto.
pub(super) fn placa(tono: Tono, x: f32, saca: f32, [z0, z1]: P2, [y0, y1]: P2, c: f32) -> Trozo {
    let en = |x: f32, m: f32| {
        ocho([z0 + m, z1 - m], [y0 + m, y1 - m], c, x)
            .into_iter()
            .map(|[z, y, x]| [x, y, z])
            .collect::<Vec<V3>>()
    };
    caras(
        tono,
        unir(en(x - saca, 0.0), en(x + saca, 0.3 * saca.abs())),
    )
}
/// Una plancha de contorno libre en (z, y), por tramos: su z, su abajo y su arriba; de un x a otro.
pub(super) fn tramos(tono: Tono, [x0, x1]: P2, s: &[[f32; 3]]) -> Trozo {
    let aros: Vec<Vec<V3>> = s
        .iter()
        .map(|[z, a, b]| vec![[x0, *a, *z], [x1, *a, *z], [x1, *b, *z], [x0, *b, *z]])
        .collect();
    loft(tono, &aros, true, false, &[])
}

/// Un cañón de raíles con su funda.
fn canon(obra: &mut Obra, lado: f32) {
    let desde = obra.cuantas();
    let f = 1.62; // donde acaba la funda
    let l = 2.55;
    let fin = CANON;
    let z = |k: f32| f + l * k; // de la funda a la boca
    const A: f32 = 0.18; // medio ancho
    const H: f32 = 0.3;
    for s in [1.0f32, -1.0] {
        let g = 0.035;
        let w = 0.15;
        // La plancha de fuera y la de dentro, con sus dos ventanas.
        let perfil = [
            [z(-0.1), w * 0.9],
            [z(0.1), w * 0.9],
            [z(0.105), g],
            [z(0.3), g],
            [z(0.36), w],
            [z(0.56), w],
            [z(0.66), g],
            [fin, g],
        ];
        for x in [1.0f32, -1.0] {
            let pr: Vec<[f32; 3]> = perfil
                .iter()
                .map(|[z, y]| {
                    if s > 0.0 {
                        [*z, *y, H - 0.06]
                    } else {
                        [*z, 0.06 - H, -y]
                    }
                })
                .collect();
            obra.pon(tramos(Tono::Claro, [x * (A - 0.045), x * A], &pr));
            // El marco de las ventanas, que dibuja el borde.
            for v in [&perfil[3..7], &perfil[0..3]] {
                let m: Vec<[f32; 3]> = v
                    .iter()
                    .map(|[z, y]| {
                        if s > 0.0 {
                            [*z, *y - 0.004, *y + 0.022]
                        } else {
                            [*z, -y - 0.022, 0.004 - y]
                        }
                    })
                    .collect();
                obra.fino(tramos(Tono::Gris, [x * (A - 0.06), x * (A + 0.008)], &m));
            }
            // Los recuadros junto a la boca.
            let y = if s > 0.0 {
                [0.085, 0.215]
            } else {
                [-0.215, -0.085]
            };
            obra.fino(placa(
                Tono::Claro,
                x * A,
                x * 0.006,
                [z(0.74), z(0.95)],
                y,
                0.025,
            ));
            obra.fino(placa(
                Tono::Gris,
                x * A,
                x * 0.01,
                [z(0.755), z(0.935)],
                [y[0] + 0.02, y[1] - 0.02],
                0.02,
            ));
        }
        // El lomo, de bordes cortados, en dos tramos: el de atrás es más ancho.
        let lomo = |z: f32, k: f32| -> Vec<V3> {
            [
                [-A * k, H - 0.07],
                [A * k, H - 0.07],
                [A * k, H - 0.06],
                [0.1, H * k + 0.005],
                [-0.1, H * k + 0.005],
                [-A * k, H - 0.06],
            ]
            .map(|[x, y]| [x, s * y, z])
            .to_vec()
        };
        obra.pon(loft(
            Tono::Claro,
            &[lomo(z(0.3), 1.0), lomo(fin, 1.0)],
            true,
            false,
            &[],
        ));
        obra.pon(loft(
            Tono::Claro,
            &[lomo(z(-0.1), 1.05), lomo(z(0.3), 1.05)],
            true,
            false,
            &[],
        ));
        obra.pon(loft(
            Tono::Claro,
            &[lomo(z(-0.1), 1.1), lomo(z(0.17), 1.1)],
            true,
            false,
            &[],
        ));
        // La placa de encima de la boca.
        let y = s * (H + 0.005);
        let en = |y: f32| {
            ocho([-0.085, 0.085], [z(0.72), z(0.95)], 0.02, y)
                .into_iter()
                .map(|[x, z, y]| [x, y, z])
                .collect::<Vec<V3>>()
        };
        obra.pon(caras(
            Tono::Cuerpo,
            unir(en(y - s * 0.004), en(y + s * 0.008)),
        ));
        // El raíl de dentro, con los dientes inclinados, y el bloque del fondo de la boca.
        obra.pon(caja(
            Tono::Diente,
            [-0.09, 0.09],
            if s > 0.0 { [0.2, 0.25] } else { [-0.25, -0.2] },
            [z(-0.05), z(0.97)],
        ));
        let cuantos = (l / 0.088) as usize;
        for k in 0..cuantos {
            let zz = z(0.0) + 0.03 + k as f32 * (l - 0.14) / cuantos as f32;
            let [a, b] = if s > 0.0 {
                [0.22, 0.085]
            } else {
                [-0.22, 0.012]
            };
            let d = |y: f32, e: f32| {
                vec![
                    [-0.07, y, zz + e],
                    [0.07, y, zz + e],
                    [0.07, y, zz + 0.05 + e],
                    [-0.07, y, zz + 0.05 + e],
                ]
            };
            obra.fino(caras(
                Tono::Diente,
                unir(d(a, 0.0), d(a + (b - a) * 0.68, 0.035)),
            ));
            let d2 = |y: f32, e: f32| {
                vec![
                    [-0.035, y, zz + 0.008 + e],
                    [0.035, y, zz + 0.008 + e],
                    [0.035, y, zz + 0.042 + e],
                    [-0.035, y, zz + 0.042 + e],
                ]
            };
            obra.fino(caras(
                Tono::Acero,
                unir(d2(a + (b - a) * 0.68, 0.035), d2(b, 0.05)),
            ));
        }
        obra.pon(caja(
            Tono::Carga,
            [-0.075, 0.075],
            if s > 0.0 {
                [0.06, 0.24]
            } else {
                [-0.24, -0.06]
            },
            [fin - 0.14, fin - 0.05],
        ));
    }
    // La funda: alta, de canto redondo por arriba, que baja en curva por delante y en rampa por detrás.
    let m = 0.245;
    let perfil: [[f32; 3]; 12] = [
        [f, 0.34, -0.34],
        [f - 0.02, 0.42, -0.36],
        [f - 0.08, 0.52, -0.39],
        [f - 0.18, 0.62, -0.43],
        [f - 0.32, 0.69, -0.47],
        [f - 0.5, 0.73, -0.5],
        [f - 0.72, 0.745, -0.5],
        [f - 1.3, 0.77, -0.5],
        [f - 1.44, 0.775, -0.5],
        [f - 1.5, 0.76, -0.48],
        [f - 1.85, 0.45, -0.42],
        [f - 2.0, 0.3, -0.3],
    ];
    let corte = |[z, a, b]: [f32; 3]| -> Vec<V3> {
        let r = 0.2f32.min((a - b) * 0.45);
        let mut v = vec![[-m + 0.05, b, z], [m - 0.05, b, z], [m, b + 0.05, z]];
        v.extend((0..=8).map(|i| {
            let (s, c) = (i as f32 / 8.0 * PI).sin_cos();
            [m * c, a - r + r * s, z]
        }));
        v.push([-m, b + 0.05, z]);
        v
    };
    obra.pon(loft(Tono::Cuerpo, &perfil.map(corte), true, false, &[5, 7]));
    // El recuadro de su costado, el ojal del frente y el muñón.
    obra.pon(placa(
        Tono::Cuerpo,
        lado * m,
        lado * 0.006,
        [f - 1.25, f - 0.35],
        [0.12, 0.46],
        0.03,
    ));
    obra.pon(caja(
        Tono::Claro,
        [-0.2, 0.2],
        [-0.32, 0.325],
        [f - 0.05, f + 0.02],
    ));
    obra.pon(rodillo(
        Tono::Cuerpo,
        [[-0.27, 0.0, 0.0], [0.27, 0.0, 0.0]],
        28,
        &[[0.0, 0.3], [0.04, 0.33], [0.96, 0.33], [1.0, 0.3]],
    ));
    obra.fino(rodillo(
        Tono::Claro,
        [[-0.29, 0.0, 0.0], [0.29, 0.0, 0.0]],
        20,
        &[[0.0, 0.16], [1.0, 0.16]],
    ));
    obra.corre(desde, |[x, y, z]| [x + lado * LADO, y, z]);
}

/// La cabina: el ojo redondo entre los dos cañones, con sus abrazaderas, el cilindro de arriba, las aletas de atrás y la viga.
fn cabina(obra: &mut Obra) {
    let y = 0.2;
    obra.pon(bola(
        Tono::Cuerpo,
        [0.0, y],
        40,
        &[
            [0.72, 0.001],
            [0.72, 0.28],
            [0.96, 0.3],
            [1.0, 0.33],
            [0.97, 0.36],
            [0.9, 0.38],
            [0.72, 0.43],
            [0.45, 0.475],
            [0.15, 0.49],
            [-0.2, 0.49],
            [-0.7, 0.49],
            [-0.95, 0.4],
            [-0.95, 0.001],
        ],
        &[6, 8],
    ));
    // Las lentes.
    for (x, yy, r, z) in [
        (-0.11, 0.1, 0.125, 0.86),
        (0.0, -0.06, 0.085, 1.0),
        (0.14, -0.04, 0.06, 0.95),
        (0.08, 0.13, 0.05, 0.85),
    ] {
        obra.pon(bola(
            Tono::Cuerpo,
            [x, y + yy],
            20,
            &[
                [0.7, r],
                [z - 0.05, r],
                [z - 0.015, r * 0.85],
                [z, r * 0.55],
            ],
            &[],
        ));
    }
    obra.fino(bola(
        Tono::Negro,
        [0.0, y - 0.06],
        16,
        &[[0.99, 0.035], [1.004, 0.035]],
        &[],
    ));
    let radial = |tono: Tono, [z0, z1]: P2, [r0, r1]: P2, a: f32, g: f32| -> Trozo {
        let (s, c) = g.to_radians().sin_cos();
        let en = |r: f32, a: f32, z: f32| [r * c - a * s, y + r * s + a * c, z];
        let cara = |r: f32| vec![en(r, -a, z0), en(r, a, z0), en(r, a, z1), en(r, -a, z1)];
        caras(tono, unir(cara(r0), cara(r1)))
    };
    for g in [75.0, 195.0, 315.0] {
        let (s, c) = (g as f32).to_radians().sin_cos();
        obra.pon(bola(
            Tono::Cuerpo,
            [0.37 * c, y + 0.37 * s],
            12,
            &[[0.8, 0.045], [1.0, 0.045], [1.02, 0.035]],
            &[],
        ));
        obra.fino(bola(
            Tono::Negro,
            [0.37 * c, y + 0.37 * s],
            8,
            &[[1.01, 0.018], [1.024, 0.018]],
            &[],
        ));
    }
    for (z, g, a) in [
        ([0.2, 0.34], 52.0, 0.06),
        ([0.2, 0.34], 30.0, 0.06),
        ([0.48, 0.66], 8.0, 0.07),
    ] {
        obra.fino(radial(Tono::Claro, z, [0.4, 0.497], a, g))
    }
    // Las abrazaderas.
    for z in [-0.06, -0.5] {
        for (r, a, tono) in [(0.545, 0.07, Tono::Cuerpo), (0.575, 0.035, Tono::Claro)] {
            let aros: Vec<Vec<V3>> = (0..=14)
                .map(|i| {
                    let (s, c) = (-20f32 + 220.0 * i as f32 / 14.0).to_radians().sin_cos();
                    [[0.46, -a], [0.46, a], [r, a], [r, -a]]
                        .map(|[r, a]| [r * c, y + r * s, z + a])
                        .to_vec()
                })
                .collect();
            obra.pon(loft(tono, &aros, true, false, &[]));
        }
    }
    // El cilindro de arriba, con su tapa.
    obra.pon(torno(
        Tono::Cuerpo,
        32,
        &[
            [0.21, y + 0.4],
            [0.21, y + 0.72],
            [0.19, y + 0.765],
            [0.16, y + 0.78],
        ],
        false,
    ));
    let d = obra.cuantas() - 1;
    obra.fino(torno(
        Tono::Claro,
        28,
        &[[0.13, y + 0.775], [0.13, y + 0.79]],
        false,
    ));
    for x in [-0.08, 0.09] {
        obra.fino(torno(
            Tono::Acero,
            10,
            &[[0.022, y + 0.78], [0.022, y + 0.815]],
            false,
        ));
        let k = obra.cuantas() - 1;
        obra.corre(k, |[a, b, c]| [a + x, b, c + 0.05]);
    }
    obra.corre(d, |[a, b, c]| [a, b, c - 0.27]);
    for s in [1.0f32, -1.0] {
        // La plancha escalonada de cada lado del ojo, con su peine negro.
        obra.pon(tramos(
            Tono::Cuerpo,
            [s * 0.5, s * 0.62],
            &[
                [-0.95, -0.3, 0.52],
                [-0.1, -0.3, 0.6],
                [0.3, -0.3, 0.6],
                [0.42, -0.3, 0.5],
                [0.5, -0.3, 0.3],
                [0.62, -0.3, 0.2],
                [0.68, -0.28, 0.1],
            ],
        ));
        obra.pon(caja(
            Tono::Claro,
            [s * 0.5, s * 0.64],
            [0.6, 0.64],
            [-0.12, 0.28],
        ));
        for k in 0..7 {
            let z = -0.1 + 0.052 * k as f32;
            obra.fino(caja(
                Tono::Negro,
                [s * 0.5, s * 0.64],
                [0.63, 0.72],
                [z, z + 0.03],
            ));
        }
        // La aleta alta de atrás, cóncava por delante.
        let sec = |y: f32, a: f32, b: f32, x: f32| {
            vec![
                [s * (0.72 - x), y, b],
                [s * (0.72 + x), y, b],
                [s * (0.72 + x), y, a],
                [s * (0.72 - x), y, a],
            ]
        };
        obra.pon(loft(
            Tono::Cuerpo,
            &[
                sec(-0.2, 0.05, -1.5, 0.17),
                sec(0.35, -0.38, -1.5, 0.17),
                sec(0.5, -0.58, -1.5, 0.17),
                sec(0.68, -0.76, -1.5, 0.17),
                sec(0.88, -0.9, -1.5, 0.17),
                sec(1.08, -0.97, -1.5, 0.17),
                sec(1.1, -0.97, -1.5, 0.17),
                sec(1.26, -0.98, -1.48, 0.17),
                sec(1.32, -1.04, -1.44, 0.14),
                sec(1.34, -1.12, -1.38, 0.1),
            ],
            true,
            false,
            &[],
        ));
        // La joroba redonda, con su hueco.
        let jor = |z: f32| -> Vec<V3> {
            let mut v = vec![[s * 0.3 - 0.17, -0.2, z], [s * 0.3 + 0.17, -0.2, z]];
            v.extend((0..=8).map(|i| {
                let (se, c) = (i as f32 / 8.0 * PI).sin_cos();
                [s * 0.3 + 0.17 * c, 0.78 + 0.17 * se, z]
            }));
            v
        };
        obra.pon(loft(
            Tono::Cuerpo,
            &[jor(-0.72), jor(-1.32)],
            true,
            false,
            &[],
        ));
        obra.pon(caja(
            Tono::Claro,
            [s * 0.3 - 0.11, s * 0.3 + 0.11],
            [0.5, 0.82],
            [-0.73, -0.705],
        ));
        obra.pon(caja(
            Tono::Negro,
            [s * 0.3 - 0.07, s * 0.3 + 0.07],
            [0.54, 0.78],
            [-0.72, -0.695],
        ));
    }
    // La viga de debajo, con su cartela.
    obra.pon(caja(
        Tono::Cuerpo,
        [-0.075, 0.075],
        [-0.36, -0.1],
        [-0.9, 1.75],
    ));
    obra.pon(caras(
        Tono::Cuerpo,
        unir(
            vec![
                [-0.05, -0.36, 0.9],
                [-0.05, -0.36, 1.3],
                [-0.05, -0.78, 0.55],
            ],
            vec![[0.05, -0.36, 0.9], [0.05, -0.36, 1.3], [0.05, -0.78, 0.55]],
        ),
    ));
    // El cuerpo que lo sujeta todo, y el tambor.
    obra.pon(loft(
        Tono::Cuerpo,
        &[
            ocho([-0.75, 0.75], [-1.5, 0.3], 0.15, -0.3)
                .iter()
                .map(|[a, b, _]| [*a, -0.75, *b + 0.35])
                .collect(),
            ocho([-0.6, 0.6], [-1.4, 0.2], 0.12, 0.0)
                .iter()
                .map(|[a, b, _]| [*a, -0.2, *b + 0.2])
                .collect(),
        ],
        true,
        false,
        &[],
    ));
    obra.pon(torno(
        Tono::Cuerpo,
        56,
        &[
            [0.5, -0.62],
            [0.9, -0.66],
            [1.1, -0.74],
            [1.2, -0.86],
            [1.22, -0.98],
            [1.22, -1.5],
            [1.3, -1.56],
            [1.3, -1.8],
        ],
        false,
    ));
}

/// El plato de la foto: un muro redondo y, por dentro, un cuenco.
fn plato(obra: &mut Obra) {
    let r = RADIO_BASE;
    let [y0, y1] = [-EJE, ALTO - EJE];
    let h = y1 - y0;
    let d = r - 1.3;
    obra.pon(torno(
        Tono::Cuerpo,
        72,
        &[
            [1.15, y0 - HUNDIDA],
            [r, y0 - HUNDIDA],
            [r, y0],
            [r + 0.04, y1 - 0.06],
            [r, y1],
            [r - 0.14 * d, y1],
            [r - 0.2 * d, y1 - 0.06 * h],
            [r - 0.3 * d, y1 - 0.3 * h],
            [r - 0.44 * d, y1 - 0.55 * h],
            [r - 0.62 * d, y1 - 0.72 * h],
            [r - 0.85 * d, y1 - 0.8 * h],
            [1.15, y1 - 0.82 * h],
        ],
        true,
    ));
    // Las placas del cuenco.
    for i in 0..12 {
        let g = (i as f32 + 0.5) * TAU / 12.0;
        let desde = obra.cuantas();
        obra.fino(caja(
            if i % 3 == 0 {
                Tono::Claro
            } else {
                Tono::Cuerpo
            },
            [-0.16, 0.16],
            [y1 - 0.85 * h, y1 - 0.74 * h],
            [r - 0.9 * d, r - 0.72 * d],
        ));
        obra.gira(desde, g);
    }
}

/// Todas, una sola vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut obra = Obra::default();
        plato(&mut obra);
        obra.hueso = CABINA;
        cabina(&mut obra);
        obra.hueso = CANONES;
        for lado in [1.0, -1.0] {
            canon(&mut obra, lado);
        }
        obra.piezas
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::{CABEZA, CULATA, GRUESO, TAMBOR};
    use super::*;

    /// Entre dónde y dónde están las de unos huesos.
    pub fn mide(piezas: &[Pieza], hueso: usize) -> [V3; 2] {
        let suyas = piezas.iter().filter(|p| p.hueso == hueso);
        let puntos = suyas.flat_map(|p| &p.triangulos).flat_map(|t| t.0);
        puntos.fold([[f32::MAX; 3], [f32::MIN; 3]], |[a, b], p| {
            [
                [0, 1, 2].map(|i| a[i].min(p[i])),
                [0, 1, 2].map(|i| b[i].max(p[i])),
            ]
        })
    }

    pub fn son_macizas(piezas: &[Pieza]) -> usize {
        for (i, pieza) in piezas.iter().enumerate() {
            let triangulos = pieza.triangulos.iter();
            let volumen: f32 = (triangulos.map(|([a, b, c], ..)| {
                let o = pieza.triangulos[0].0[0];
                escalar(resta(*a, o), vectorial(resta(*b, o), resta(*c, o))) / 6.0
            }))
            .sum();
            assert!(volumen > 1e-8, "{i} {} {volumen}", pieza.tono);
            assert!(pieza.hueso < HUESOS && pieza.tono < TONOS);
            for (t, _, normales) in &pieza.triangulos {
                let suya = vectorial(resta(t[1], t[0]), resta(t[2], t[0]));
                for n in normales.iter().flatten() {
                    assert!((largo(*n) - 1.0).abs() < 1e-3, "{i} {n:?}");
                    assert!(escalar(*n, suya) > 0.0, "{i} {n:?}");
                }
            }
        }
        piezas.iter().map(|p| p.triangulos.len()).sum()
    }

    #[test]
    fn las_piezas_son_macizas_y_miran_hacia_fuera() {
        let total = son_macizas(piezas());
        assert!((5000..13000).contains(&total), "{total}");
        let lejos: usize = (piezas().iter().filter(|p| !p.fina))
            .map(|p| p.triangulos.len())
            .sum();
        assert!(lejos < 9000, "{lejos}");
    }

    #[test]
    fn miden_lo_que_dice_la_torre() {
        // El plato, apoyado en el casco y algo metido en él.
        let [abajo, arriba] = mide(piezas(), BASE);
        assert!((abajo[1] + EJE + HUNDIDA).abs() < 0.01);
        assert!((arriba[1] + EJE - ALTO).abs() < 0.01);
        assert!((arriba[0] - RADIO_BASE).abs() < 0.06);
        // La cabina, con el tambor por debajo.
        let [abajo, arriba] = mide(piezas(), CABINA);
        assert!(
            arriba[1] > CORTE + 0.5 && arriba[1] < CABEZA[1] + super::super::MEDIO_DE_CABEZA + 0.1
        );
        assert!((arriba[0] - TAMBOR[0]).abs() < 0.1 && abajo[1] > -EJE);
        // Los cañones llegan hasta la boca.
        let [abajo, arriba] = mide(piezas(), CANONES);
        assert!((arriba[2] - CANON).abs() < 0.01);
        assert!((abajo[2] + CULATA).abs() < 0.1, "{abajo:?}");
        assert!(arriba[0] - LADO < GRUESO);
    }
}
