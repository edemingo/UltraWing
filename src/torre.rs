//! Los ortoedros: torres de pie sobre la nave capital, quietas: unas en el borde de la cubierta, repartidas por igual a
//! lo largo de los dos costados, y otras por el resto del casco, perpendiculares a él. Disparan con el cañón giratorio que llevan encima, que se les puede romper.

use crate::mates::*;
use crate::mundo::RADIO;
use crate::tablero::Tablero;

/// Las que caben, la mitad en cada costado.
pub const PUESTOS: usize = 10;
/// Lo que mide de alto, y la mitad de lo que mide a lo largo de su lado y de fondo.
pub const ALTO: f32 = 11.16;
pub const MEDIO_ANCHO: f32 = 1.32;
pub const MEDIO_FONDO: f32 = 1.14;
/// Lo que se puede volar por encima de una.
const HOLGURA: f32 = 5.0 * 2.0 * RADIO;
/// Lo que hay del borde del tablero a su centro.
pub const FUERA: f32 = 2.2;
/// La mitad de lo que mide la cabeza en la que gira el cañón, y lo que hay de su centro a la boca.
pub const CABEZA: V3 = [0.85, 0.7, 0.85];
/// Lo más alto que se puede volar encima de la cubierta.
pub const TECHO: f32 = HOLGURA + ALTO + 2.0 * CABEZA[1];
pub const CANON: f32 = 2.7;
/// La mitad de lo que mide de ancho.
pub const GRUESO: f32 = 0.42;
/// Lo que mira hacia abajo cuando no ve a nadie.
const CAIDA: f32 = -0.45;
/// Radianes que gira el cañón por segundo, y lo que se puede desviar para disparar.
const GIRO: f32 = 2.5;
const PUNTERIA: f32 = 0.02;

/// Gira una dirección hacia otra, como mucho un ángulo.
fn girar_hacia(de: V3, a: V3, maximo: f32) -> V3 {
    let eje = vectorial(de, a);
    let angulo = largo(eje).atan2(escalar(de, a));
    // Justo al revés no hay un eje: vale cualquiera de pie.
    let eje = if largo(eje) < 1e-4 {
        [0.0, 1.0, 0.0]
    } else {
        unitario(eje)
    };
    unitario(Giro::new(eje, angulo.min(maximo)).girar(de))
}

/// Si una de las de la cubierta está a la derecha, y su sitio: dice qué puesto ocupa y cuántas hay en total. Van una a
/// cada costado por turnos.
pub fn en_el_borde([puesto, total]: [usize; 2], [ancho, largo]: [f32; 2]) -> (bool, [f32; 2]) {
    let derecha = puesto % 2 == 1;
    let suyas = (total.max(puesto + 1) - derecha as usize).div_ceil(2);
    let x = if derecha { ancho + FUERA } else { -FUERA };
    let z = ((puesto / 2) as f32 + 0.5) * largo / suyas as f32;
    (derecha, [x, z])
}

#[derive(Clone)]
pub struct Torre {
    /// Si está a la derecha, mirando hacia la proa del revés: en la x más alta.
    derecha: bool,
    /// Hacia dónde apunta el cañón.
    pub canon: V3,
}

impl Torre {
    /// Una de las del borde de la cubierta, y su sitio.
    pub fn new(puesto: [usize; 2], tablero: &Tablero) -> (Self, [f32; 2]) {
        let medidas = [tablero.columnas, tablero.filas].map(|n| n as f32);
        let (derecha, sitio) = en_el_borde(puesto, medidas);
        (Self::mirando(derecha), sitio)
    }

    /// Una quieta, que mira hacia un lado de donde está.
    pub fn mirando(derecha: bool) -> Self {
        let mut torre = Self {
            derecha,
            canon: [0.0; 3],
        };
        torre.canon = torre.al_frente();
        torre
    }

    /// Lo que mide desde el centro hasta cada lado.
    pub fn medios(&self) -> V3 {
        [MEDIO_FONDO, ALTO / 2.0, MEDIO_ANCHO]
    }

    /// Hacia el tablero, y algo hacia el suelo.
    pub fn al_frente(&self) -> V3 {
        unitario([if self.derecha { -1.0 } else { 1.0 }, CAIDA, 0.0])
    }

    /// Gira el cañón hacia un punto, o al frente si no hay ninguno. `desde` es el centro de la cabeza.
    /// Devuelve si ya le apunta.
    pub fn apuntar(&mut self, desde: V3, blanco: Option<V3>, segundos: f32) -> bool {
        let hacia = blanco.map_or(self.al_frente(), |b| unitario(resta(b, desde)));
        self.canon = girar_hacia(self.canon, hacia, GIRO * segundos);
        blanco.is_some() && largo(resta(self.canon, hacia)) < PUNTERIA
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn estan_repartidas_por_igual_en_los_costados() {
        let config = Config {
            columnas: 20,
            filas: 80,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for total in 1..=PUESTOS {
            let todas: Vec<_> = (0..total)
                .map(|i| Torre::new([i, total], &tablero))
                .collect();
            for (x, cuantas) in [(-FUERA, total.div_ceil(2)), (20.0 + FUERA, total / 2)] {
                let suyas: Vec<_> = todas.iter().filter(|(_, s)| s[0] == x).collect();
                assert_eq!(suyas.len(), cuantas);
                for (i, (torre, [_, z])) in suyas.iter().enumerate() {
                    // A la misma distancia unas de otras, y la mitad hasta la punta.
                    let trozo = 80.0 / cuantas as f32;
                    assert!((z - (i as f32 + 0.5) * trozo).abs() < 1e-3);
                    // Al frente es hacia el tablero.
                    assert!(torre.canon[0] * (10.0 - x) > 0.0);
                }
            }
        }
    }

    #[test]
    fn el_canon_gira_hasta_apuntar() {
        let tablero = Tablero::new(&Config::default(), Some("")).unwrap();
        let (mut torre, [x, z]) = Torre::new([0, 1], &tablero);
        let (desde, blanco) = ([x, 15.0, z], [x + 6.0, 0.3, z + 9.0]);
        assert!(!torre.apuntar(desde, Some(blanco), 0.01));
        let mut veces = 0;
        while !torre.apuntar(desde, Some(blanco), 0.01) {
            veces += 1;
            assert!(veces < 200);
        }
        for _ in 0..200 {
            assert!(!torre.apuntar(desde, None, 0.01));
        }
        assert!(largo(resta(torre.canon, torre.al_frente())) < 1e-3);
    }
}
