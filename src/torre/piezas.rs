//! Las piezas de una Torre: la base, que es un prisma de 20 caras, la cabina que gira encima y los dos cañones, que
//! suben y bajan. Son trozos convexos de caras planas, cada uno unido a un hueso. Miran hacia +z.

use super::{ALTO, CABEZA, CANON, LADO, RADIO_BASE};
use crate::mates::*;
use crate::mecha::piezas::{Poligonos, Triangulo, triangular, unir};
use crate::ventanas::{Estilo, Ventanas};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Los huesos. Los de los cañones tienen el origen en su eje.
pub const BASE: usize = 0;
pub const CABINA: usize = 1;
pub const CANONES: usize = 2;

/// De qué está hecha una pieza: así se elige su color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tono {
    Cuerpo,
    Claro,
    Oscuro,
    Negro,
    Franja,
    /// Lo que se enciende al ir a disparar.
    Carga,
    Blanco,
    Luz,
    /// El cristal de las ventanas, con poca luz.
    Cristal,
}

pub const TONOS: usize = 9;

pub struct Pieza {
    pub hueso: usize,
    pub tono: Tono,
    /// Un detalle que de lejos no se distingue.
    pub fina: bool,
    /// Si es un cohete en su tubo, cuál: los de una cabeza y después los de la otra.
    pub cohete: Option<usize>,
    pub triangulos: Vec<Triangulo>,
}

/// Las caras de la base.
const LADOS: usize = 20;
/// Lo que se mete en el casco, que no es plano.
const HUNDIDA: f32 = 0.7;
/// Lo que se adelanta la cara de fuera de una placa.
const PLACA: f32 = 0.03;

/// Un polígono regular tumbado, con una cara hacia cada eje.
pub(super) fn regular(lados: usize, y: f32, radio: f32) -> Vec<V3> {
    (0..lados)
        .map(|i| {
            let (s, c) = ((i as f32 + 0.5) * TAU / lados as f32).sin_cos();
            [radio * s, y, radio * c]
        })
        .collect()
}

pub(super) fn prisma([y0, y1]: [f32; 2], [r0, r1]: [f32; 2]) -> Poligonos {
    unir(regular(LADOS, y0, r0), regular(LADOS, y1, r1))
}

/// Un aro de puntos de pie, a lo largo del cañón.
fn aro(z: f32, radio: f32) -> Vec<V3> {
    const PUNTOS: usize = 16;
    (0..PUNTOS)
        .map(|i| {
            let (s, c) = ((i as f32 + 0.5) * TAU / PUNTOS as f32).sin_cos();
            [radio * c, radio * s, z]
        })
        .collect()
}

fn tubo([z0, z1]: [f32; 2], [r0, r1]: [f32; 2]) -> Poligonos {
    unir(aro(z0, r0), aro(z1, r1))
}

/// Una caja a lo largo de z, con las cuatro aristas largas cortadas.
pub(super) fn ochavada(
    [x0, x1]: [f32; 2],
    [y0, y1]: [f32; 2],
    [z0, z1]: [f32; 2],
    corte: f32,
) -> Poligonos {
    let en = |z: f32| {
        let c = corte;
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
    };
    unir(en(z0), en(z1))
}

/// Una caja con la tapa algo más estrecha.
pub(super) fn caja(
    [x0, x1]: [f32; 2],
    [y0, y1]: [f32; 2],
    [z0, z1]: [f32; 2],
    mete: f32,
) -> Poligonos {
    let en = |z: f32| {
        vec![
            [x0, y0, z],
            [x1, y0, z],
            [x1 - mete, y1, z],
            [x0 + mete, y1, z],
        ]
    };
    unir(en(z0), en(z1))
}

/// Un trapecio de pie: medio ancho y altura de abajo y de arriba, y a qué distancia está.
pub(super) fn de_frente(
    [ancho, y]: [f32; 2],
    [ancho_arriba, y_arriba]: [f32; 2],
    z: [f32; 2],
) -> Vec<V3> {
    vec![
        [-ancho, y, z[0]],
        [ancho, y, z[0]],
        [ancho_arriba, y_arriba, z[1]],
        [-ancho_arriba, y_arriba, z[1]],
    ]
}

/// Un perfil visto de lado, con su fondo y su altura, de un lado a otro. Por fuera es algo menor.
pub(super) fn perfil(puntos: &[[f32; 2]], [x0, x1]: [f32; 2], mete: f32) -> Poligonos {
    let n = puntos.len() as f32;
    let medio = [0, 1].map(|i| puntos.iter().map(|p| p[i]).sum::<f32>() / n);
    let en = |x: f32, parte: f32| {
        let punto = |p: &[f32; 2]| {
            let [z, y] = [0, 1].map(|i| medio[i] + (p[i] - medio[i]) * parte);
            [x, y, z]
        };
        puntos.iter().map(punto).collect()
    };
    unir(en(x0, 1.0), en(x1, 1.0 - mete))
}

/// De menor a mayor.
pub(super) fn entre(a: f32, b: f32) -> [f32; 2] {
    [a.min(b), a.max(b)]
}

#[derive(Default)]
pub(super) struct Obra(Vec<Pieza>);

impl Obra {
    pub(super) fn pon(&mut self, hueso: usize, tono: Tono, trozo: Poligonos) {
        self.0.push(Pieza {
            hueso,
            tono,
            fina: false,
            cohete: None,
            triangulos: trozo.iter().flat_map(|p| triangular(p)).collect(),
        });
    }

    pub(super) fn fina(&mut self, hueso: usize, tono: Tono, trozo: Poligonos) {
        self.pon(hueso, tono, trozo);
        self.0.last_mut().expect("la acaba de poner").fina = true;
    }

    pub(super) fn cuantas(&self) -> usize {
        self.0.len()
    }

    /// Las que se han puesto desde una son de un cohete.
    pub(super) fn es_cohete(&mut self, desde: usize, cual: usize) {
        for pieza in &mut self.0[desde..] {
            pieza.cohete = Some(cual);
        }
    }

    /// Lleva a un lado las que se han puesto desde una.
    pub(super) fn correr(&mut self, desde: usize, x: f32) {
        for pieza in &mut self.0[desde..] {
            for v in pieza.triangulos.iter_mut().flat_map(|(t, _)| t) {
                v[0] += x;
            }
        }
    }

    pub(super) fn piezas(self) -> Vec<Pieza> {
        self.0
    }
}

/// Todas, una sola vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut obra = Obra::default();
        base(&mut obra);
        cabina(&mut obra);
        for lado in [1.0, -1.0] {
            canon(&mut obra, lado);
        }
        obra.0
    })
}

fn base(obra: &mut Obra) {
    let r = RADIO_BASE;
    let mut pon = |tono, altos, radios: [f32; 2]| {
        obra.pon(BASE, tono, prisma(altos, radios.map(|k| r * k)));
    };
    pon(Tono::Oscuro, [-HUNDIDA, 0.32], [1.28, 1.2]);
    pon(Tono::Cuerpo, [0.32, ALTO - 0.3], [1.0, 1.0]);
    pon(Tono::Negro, [ALTO - 0.62, ALTO - 0.5], [1.03, 1.03]);
    pon(Tono::Claro, [ALTO - 0.3, ALTO], [1.1, 1.17]);
}

/// Las ventanas de la base, de un estilo: una línea por sus caras.
pub fn ventanas(estilo: Estilo, ventanas: &Ventanas) -> Vec<Pieza> {
    /// La altura a la que están, y lo que miden.
    const CENTRO: f32 = 0.5 * ALTO;
    const MIDE: f32 = 0.5;
    let mut obra = Obra::default();
    for b in ventanas.bandas(estilo) {
        let tono = if b.luz < 1.0 {
            Tono::Cristal
        } else {
            Tono::Luz
        };
        let altos = b.altos.map(|a| CENTRO + a * MIDE);
        for cara in 0..LADOS {
            // El corte se repite dos veces alrededor.
            if estilo == Estilo::Corte && matches!(cara % (LADOS / 2), 6 | 8 | 9) {
                continue;
            }
            let en = |radio: f32| -> Vec<V3> {
                let esquina = |i: usize, y: f32| {
                    let (s, c) = ((i as f32 + 0.5) * TAU / LADOS as f32).sin_cos();
                    [radio * s, y, radio * c]
                };
                vec![
                    esquina(cara, altos[0]),
                    esquina(cara + 1, altos[0]),
                    esquina(cara + 1, altos[1]),
                    esquina(cara, altos[1]),
                ]
            };
            obra.pon(
                BASE,
                tono,
                unir(en(RADIO_BASE - 0.02), en(RADIO_BASE + PLACA)),
            );
        }
    }
    obra.0
}

fn cabina(obra: &mut Obra) {
    const H: f32 = ALTO;
    let mut pon = |tono, trozo| obra.pon(CABINA, tono, trozo);
    pon(Tono::Negro, prisma([H, H + 0.16], [1.0, 1.0]));
    let cuello = ochavada([-0.5, 0.5], [H + 0.16, H + 1.5], [-0.95, 0.55], 0.12);
    pon(Tono::Oscuro, cuello);
    // El morro, con su visor.
    let detras = de_frente([0.42, H + 0.5], [0.36, H + 1.45], [0.5; 2]);
    let delante = de_frente([0.28, H + 0.62], [0.22, H + 1.1], [0.95, 0.8]);
    pon(Tono::Cuerpo, unir(detras, delante));
    let visor = |z: f32| de_frente([0.17, H + 0.76], [0.15, H + 0.92], [z, z - 0.04]);
    pon(Tono::Carga, unir(visor(0.9), visor(0.95)));
    // La caja de arriba, con los botes a los lados.
    let caja_de_arriba = ochavada([-0.58, 0.58], [H + 1.3, H + 1.72], [-1.25, 0.1], 0.1);
    pon(Tono::Cuerpo, caja_de_arriba);
    pon(
        Tono::Claro,
        caja([-0.4, 0.4], [H + 1.68, H + 1.78], [-1.1, -0.05], 0.0),
    );
    for lado in [1.0, -1.0] {
        let eje = caja(
            entre(lado * 0.45, lado * 0.62),
            [H + 0.6, H + 1.2],
            [-0.35, 0.35],
            0.0,
        );
        obra.pon(CABINA, Tono::Negro, eje);
        for i in 0..4 {
            let en = |alto: f32, radio: f32| -> Vec<V3> {
                let pie = [
                    lado * (0.48 + 0.35 * alto),
                    H + 1.62 + alto,
                    i as f32 * 0.2 - 1.0,
                ];
                (regular(8, 0.0, radio).into_iter())
                    .map(|p| suma(pie, p))
                    .collect()
            };
            obra.fina(CABINA, Tono::Carga, unir(en(0.0, 0.07), en(0.24, 0.07)));
            obra.fina(CABINA, Tono::Blanco, unir(en(0.24, 0.08), en(0.34, 0.07)));
        }
    }
}

/// Un cañón: el tubo con sus aros entre dos vigas, y el blindaje por fuera.
fn canon(obra: &mut Obra, lado: f32) {
    const TUBO: f32 = 0.15;
    const ALTA: f32 = 0.22;
    let desde = obra.cuantas();
    let mut pon = |tono, trozo| obra.pon(CANONES, tono, trozo);
    let fin = CANON - 0.25;
    for s in [1.0, -1.0] {
        let en = |z: f32, a: f32, b: f32| -> Vec<V3> {
            vec![
                [s * 0.17 * a, -ALTA * b, z],
                [s * 0.31 * a, -ALTA * b, z],
                [s * 0.36 * a, 0.0, z],
                [s * 0.31 * a, ALTA * b, z],
                [s * 0.17 * a, ALTA * b, z],
            ]
        };
        pon(Tono::Claro, unir(en(-0.75, 1.0, 1.0), en(fin, 0.7, 0.7)));
        // El marco de la boca.
        let marco = |z: f32, a: f32, b: f32| -> Vec<V3> {
            vec![
                [-0.25, s * 0.7 * TUBO, z],
                [0.25, s * 0.7 * TUBO, z],
                [a, s * b, z],
                [-a, s * b, z],
            ]
        };
        pon(
            Tono::Oscuro,
            unir(
                marco(CANON - 0.36, 0.2, 0.234),
                marco(CANON - 0.04, 0.185, 0.21),
            ),
        );
        pon(
            Tono::Claro,
            caja(
                entre(s * 0.85 * TUBO, s * 0.337),
                [-0.75 * TUBO, 0.75 * TUBO],
                [CANON - 0.36, CANON - 0.06],
                0.0,
            ),
        );
    }
    pon(Tono::Negro, tubo([0.0, CANON - 0.2], [TUBO, 0.82 * TUBO]));
    // Lo que se enciende, en el fondo de la boca.
    pon(
        Tono::Carga,
        tubo([CANON - 0.3, CANON - 0.12], [0.58 * TUBO; 2]),
    );
    pon(
        Tono::Cuerpo,
        caja([-0.29, 0.29], [0.15, 0.46], [-0.35, 0.62], 0.1),
    );
    pon(
        Tono::Claro,
        caja([-0.18, 0.18], [0.42, 0.5], [-0.25, 0.5], 0.0),
    );
    // El blindaje en cuña, con su franja.
    let cuna = [
        [0.85, -0.3],
        [0.3, 0.3],
        [-0.55, 0.36],
        [-0.8, 0.05],
        [-0.8, -0.3],
    ];
    pon(Tono::Cuerpo, perfil(&cuna, [lado * 0.3, lado * 0.52], 0.12));
    let franja = [[0.9, -0.32], [0.77, -0.32], [0.25, 0.32], [0.35, 0.33]];
    pon(
        Tono::Franja,
        perfil(&franja, [lado * 0.32, lado * 0.54], 0.0),
    );
    // Los aros, cada vez menores.
    for k in 0..6 {
        let parte = k as f32 / 5.0;
        let z = 0.75 + (CANON - 0.45 - 0.75) * parte;
        let radio = TUBO * (1.24 - 0.2 * parte);
        obra.fina(CANONES, Tono::Claro, tubo([z - 0.05, z + 0.05], [radio; 2]));
    }
    // El borde de la boca, hueco.
    let [dentro, fuera] = [0.6, 0.95].map(|k| {
        let en = |z: f32| aro(z, k * TUBO);
        [en(CANON - 0.3), en(CANON)]
    });
    let n = dentro[0].len();
    for i in 0..n {
        let j = (i + 1) % n;
        let en = |k: usize| vec![dentro[k][i], fuera[k][i], fuera[k][j], dentro[k][j]];
        obra.fina(CANONES, Tono::Oscuro, unir(en(0), en(1)));
    }
    // Las marcas de los costados.
    for s in [1.0, -1.0] {
        for k in 0..3 {
            let parte = 0.35 + 0.18 * k as f32;
            let z = -0.75 + (fin + 0.75) * parte;
            let x = 0.36 * (1.0 - 0.3 * parte);
            let marca = caja(
                entre(s * (x - 0.03), s * (x + 0.012)),
                [-0.32 * ALTA, 0.32 * ALTA],
                [z - 0.03, z + 0.03],
                0.0,
            );
            obra.fina(CANONES, Tono::Oscuro, marca);
        }
    }
    // Cada uno, a su lado.
    obra.correr(desde, lado * LADO);
}

/// Por dónde se parte la cabina al romperse los cañones.
pub const CORTE: f32 = ALTO + 0.75 * CABEZA[1];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_piezas_son_macizas_y_miran_hacia_fuera() {
        for (i, pieza) in piezas().iter().enumerate() {
            let volumen: f32 = (pieza.triangulos.iter())
                .map(|([a, b, c], _)| escalar(*a, vectorial(*b, *c)) / 6.0)
                .sum();
            assert!(volumen > 1e-5, "{i} {:?} {volumen}", pieza.tono);
        }
        let total: usize = piezas().iter().map(|p| p.triangulos.len()).sum();
        assert!((2000..4000).contains(&total), "{total}");
    }

    #[test]
    fn las_ventanas_asoman_de_la_base_y_solo_el_corte_deja_huecos() {
        let v = Ventanas::default();
        let caras = |estilo| {
            let suyas = ventanas(estilo, &v);
            for p in suyas
                .iter()
                .flat_map(|p| p.triangulos.iter().flat_map(|(t, _)| t))
            {
                assert!((0.38 * ALTO..0.62 * ALTO).contains(&p[1]));
            }
            let volumen = |p: &Pieza| -> f32 {
                let seis = |[a, b, c]: &[V3; 3]| escalar(*a, vectorial(*b, *c));
                p.triangulos.iter().map(|(t, _)| seis(t)).sum()
            };
            assert!(suyas.iter().all(|p| volumen(p) > 0.0));
            suyas.iter().filter(|p| p.tono == Tono::Luz).count()
        };
        let [continua, ventanal, corte] = crate::ventanas::ESTILOS.map(caras);
        assert_eq!([continua, ventanal, corte], [20, 20, 14]);
    }

    #[test]
    fn la_base_tiene_20_caras_y_la_torre_mide_la_mitad_que_antes() {
        let cuerpo = (piezas().iter()).find(|p| p.hueso == BASE && p.tono == Tono::Cuerpo);
        let mut lados: Vec<_> = (cuerpo.unwrap().triangulos.iter())
            .map(|([a, b, c], _)| unitario(vectorial(resta(*b, *a), resta(*c, *a))))
            .filter(|n| n[1].abs() < 0.5)
            .map(|n| n.map(|v| (v * 100.0).round() as i32))
            .collect();
        lados.sort_unstable();
        lados.dedup();
        assert_eq!(lados.len(), 20);
        let alto = (piezas().iter().filter(|p| p.hueso == CABINA))
            .flat_map(|p| p.triangulos.iter().flat_map(|(t, _)| t.map(|v| v[1])))
            .fold(0.0, f32::max);
        assert!((alto - 12.56 / 2.0).abs() < 0.01, "{alto}");
    }
}
