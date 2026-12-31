//! Los diseños de las naves del jugador: sus piezas macizas, los colores con los que salen, y de dónde salen sus
//! disparos y sus llamas. Miran hacia -z, y +x es su derecha.

mod arrow;
mod claw;
mod falcon;
mod flatwing;
mod gunner;
mod harpoon;
mod kross;
pub mod taller;

use crate::caza::piezas::{Pieza, TONOS, de_placas};
use crate::mates::*;
use crate::solido::Forma;

/// Lo que pierden con los impactos.
pub const PLACAS: usize = 20;

pub struct Diseno {
    pub piezas: fn() -> &'static [Pieza],
    /// Los colores de sus tonos: el general manda en el casco.
    pub tonos: fn(V3, f32) -> [f32; 4 * TONOS],
    /// Su perfil de color: el general y el de las aristas, con su ancho, en milésimas de lo que mide la nave de media,
    /// y su luz, en tanto por ciento.
    pub color: u32,
    pub color_aristas: u32,
    pub ancho_aristas: f32,
    pub brillo_aristas: f32,
    /// Las bocas de sus cañones: de cada una sale un proyectil en cada disparo.
    pub canones: &'static [V3],
    /// El centro de cada motor, por donde salen las llamas, y su radio.
    pub motores: &'static [(V3, f32)],
    /// La punta de la derecha, de la que sale la estela.
    pub ala: V3,
}

/// En el orden de las naves.
pub const DISENOS: [&Diseno; 7] = [
    &arrow::ARROW,
    &claw::CLAW,
    &gunner::GUNNER,
    &harpoon::HARPOON,
    &falcon::FALCON,
    &kross::KROSS,
    &flatwing::FLATWING,
];

/// Lo que cuenta para los impactos: el centro de cada placa, y hacia dónde mira desde el medio de la nave.
pub fn forma(piezas: &[Pieza]) -> Forma {
    let placa = |cual: usize| {
        let (mut centro, mut total) = ([0.0; 3], 0.0);
        for t in piezas
            .iter()
            .filter(|p| p.placa == cual)
            .flat_map(|p| &p.triangulos)
        {
            let [a, b, c] = t.0;
            let area = largo(vectorial(resta(b, a), resta(c, a)));
            centro = suma(centro, por(suma(suma(a, b), c), area / 3.0));
            total += area;
        }
        let centro = por(centro, 1.0 / total.max(1e-6));
        (centro, suma(centro, [0.0, 0.01, 0.0]))
    };
    de_placas((0..PLACAS).map(placa).collect())
}
