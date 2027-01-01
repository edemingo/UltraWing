//! De qué están hechos los mechas: trozos convexos de caras planas, cada uno unido a un hueso. Miran hacia -z, y +x es
//! su derecha. Las medidas son las del modelo, sin escalar.

use crate::mates::*;
use crate::solido::media;

/// Los huesos. Los que van a pares son el de la derecha y, después, el de la izquierda.
pub const PELVIS: usize = 0;
pub const FALDON: usize = 1;
pub const MUSLO: usize = 3;
pub const TIBIA: usize = 5;
pub const PIE: usize = 7;
pub const TORSO: usize = 9;
pub const CANON: usize = 10;
pub const TUBO: usize = 11;
pub const HOMBRERA: usize = 12;
pub const BRAZO: usize = 14;
pub const ANTEBRAZO: usize = 16;
pub const ANTENA: usize = 18;
pub const HUESOS: usize = 19;
/// El de los escudos del pesado: va con el torso, pero no crece con él. Solo cuenta al hacer las piezas.
pub const ESCUDO: usize = 30;

/// De qué está hecha una pieza: así se elige su color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tono {
    Blindaje,
    Claro,
    Oscuro,
    Canon,
    /// El freno de la boca, que avisa de la munición.
    Boca,
    Luz,
    /// El segundo color del mecha o las franjas de los tanques bípedos, y las lentes rojas de estos.
    Adorno,
    Ojo,
    /// Lo dorado del mecha.
    Oro,
}

/// Los tonos que hay.
pub const TONOS: usize = 9;

/// Un triángulo, y los lados que no son una arista: el i es el de enfrente de la esquina i.
pub type Triangulo = ([V3; 3], [bool; 3]);

pub struct Pieza {
    pub hueso: usize,
    /// La placa con la que se pierde.
    pub placa: usize,
    pub tono: Tono,
    /// Un detalle que de lejos no se distingue.
    pub fina: bool,
    pub triangulos: Vec<Triangulo>,
}

pub type Poligonos = Vec<Vec<V3>>;

/// Un trozo convexo entre dos tapas con los mismos puntos: sus lados, y las tapas al final. Todos
/// miran hacia fuera.
pub fn unir(a: Vec<V3>, b: Vec<V3>) -> Poligonos {
    let n = a.len();
    let dentro = media(&[a.clone(), b.clone()].concat());
    let mut caras: Vec<_> = (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            vec![a[i], a[j], b[j], b[i]]
        })
        .collect();
    caras.extend([a, b]);
    for cara in &mut caras {
        let medio = media(cara);
        let normal = vectorial(resta(cara[0], medio), resta(cara[1], medio));
        if escalar(normal, resta(medio, dentro)) < 0.0 {
            cara.reverse();
        }
    }
    caras
}

/// Los triángulos de un polígono convexo, sin marcar los lados de dentro.
pub fn triangular(poligono: &[V3]) -> impl Iterator<Item = Triangulo> {
    let n = poligono.len();
    (1..n - 1).map(move |i| {
        let esquinas = [poligono[0], poligono[i], poligono[i + 1]];
        (esquinas, [false, i + 1 != n - 1, i != 1])
    })
}
