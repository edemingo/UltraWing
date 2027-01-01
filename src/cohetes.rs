//! Los cohetes de las torres y de las corbetas: un tubo estrecho de cabeza redonda, tan ancha como él, y el propulsor a ras.
//! Miran hacia -z, con el centro en medio, y miden en huecos.

use crate::caza::piezas::{Pieza, TONOS, Trozo, juntar_tonos, tubo};
use crate::mates::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;

/// El radio del tubo, y la mitad de lo que mide: donde se junta con la cabeza y donde acaba la cola.
pub const RADIO: f32 = 0.04;
pub const MEDIO: f32 = 0.5;
/// Lo que sobresale la cabeza.
const OJIVA: f32 = 1.15 * RADIO;
/// El color de su llama.
pub const LLAMA: V3 = [1.0, 0.55, 0.2];

const BLANCO: usize = 0;
const ARO: usize = 1;
const ACERO: usize = 2;
const NEGRO: usize = 3;
const FUEGO: usize = 4;

pub fn tonos() -> [f32; 4 * TONOS] {
    let blanco = ([0.88, 0.9, 0.93], 1.0);
    juntar_tonos([
        blanco,
        ([0.9, 0.4, 0.1], 1.0),
        ([0.3, 0.32, 0.36], 1.0),
        ([0.04, 0.043, 0.05], 1.0),
        ([1.0, 0.72, 0.4], 1.4),
        blanco,
        blanco,
        blanco,
    ])
}

pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let pieza = |(tono, triangulos)| Pieza {
            placa: 0,
            tono,
            fina: false,
            triangulos,
        };
        trozos().into_iter().map(pieza).collect()
    })
}

fn trozos() -> Vec<Trozo> {
    let tramo = |tono, [z0, r0]: [f32; 2], [z1, r1]: [f32; 2]| {
        tubo(tono, [0.0; 2], 16, &[[z0, r0 * RADIO], [z1, r1 * RADIO]])
    };
    // La cabeza, redonda de verdad: sin aristas.
    let media: Vec<[f32; 2]> = (0..=6)
        .map(|i| {
            let (s, c) = (i as f32 / 6.0 * FRAC_PI_2).sin_cos();
            [-MEDIO - OJIVA * c, (RADIO * s).max(5e-4)]
        })
        .collect();
    let (tono, mut cabeza) = tubo(BLANCO, [0.0; 2], 16, &media);
    cabeza.iter_mut().for_each(|t| t.1 = [true; 3]);
    vec![
        (tono, cabeza),
        tramo(BLANCO, [-MEDIO, 1.0], [-0.43, 1.0]),
        tramo(ARO, [-0.43, 1.0], [-0.41, 1.0]),
        tramo(BLANCO, [-0.41, 1.0], [MEDIO - 0.045, 1.0]),
        tramo(ACERO, [MEDIO - 0.045, 1.0], [MEDIO, 0.9]),
        tramo(NEGRO, [MEDIO - 0.01, 0.8], [MEDIO + 0.001, 0.8]),
        tramo(FUEGO, [MEDIO - 0.01, 0.62], [MEDIO + 0.002, 0.62]),
    ]
}

/// Lo que separa un punto de un cohete: de su eje, desde la cabeza hasta la cola.
pub fn lejos(punto: V3, centro: V3, rumbo: V3) -> f32 {
    let hasta = resta(punto, centro);
    let a_lo_largo = escalar(hasta, rumbo).clamp(-MEDIO, MEDIO);
    largo(resta(hasta, por(rumbo, a_lo_largo)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn es_un_tubo_estrecho_y_la_cabeza_no_es_mas_ancha_que_el() {
        let puntos = (piezas().iter()).flat_map(|p| p.triangulos.iter().flat_map(|t| t.0));
        let (mut ancho, mut atras, mut delante) = (0.0f32, 0.0f32, 0.0f32);
        for [x, y, z] in puntos {
            ancho = ancho.max(x.hypot(y));
            (atras, delante) = (atras.max(z), delante.min(z));
        }
        assert!((ancho - RADIO).abs() < 1e-4, "{ancho}");
        assert!((atras - MEDIO).abs() < 0.01 && (delante + MEDIO + OJIVA).abs() < 1e-4);
        for p in piezas() {
            let volumen: f32 = (p.triangulos.iter())
                .map(|(t, ..)| escalar(t[0], vectorial(t[1], t[2])) / 6.0)
                .sum();
            assert!(volumen > 0.0, "{}", p.tono);
        }
    }

    #[test]
    fn lo_que_separa_un_punto_de_un_cohete_cuenta_todo_su_largo() {
        let lejos = |p| lejos(p, [1.0, 2.0, 3.0], [0.0, 0.0, -1.0]);
        assert!((lejos([1.3, 2.0, 3.4]) - 0.3).abs() < 1e-5);
        assert!((lejos([1.0, 2.0, 2.0]) - 0.5).abs() < 1e-5);
    }
}
