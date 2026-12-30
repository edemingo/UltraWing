//! Lo que hay que destruir: los cuatro condensadores que están repartidos por la cubierta, los del casco y las luces del
//! puente de mando. Los condensadores alimentan el escudo del puente, que cae con el último.

use crate::casco;
use crate::config::Config;
use crate::mates::*;
use crate::tablero::Tablero;

/// De dónde a dónde está el núcleo de un condensador, que es donde se le hace daño. A media altura.
pub const NUCLEO: [f32; 2] = [6.3, 10.3];
/// Lo que mide desde su eje, y lo que mide de alto.
pub const RADIO: f32 = 2.0;
pub const ALTO: f32 = 11.6;
/// Lo que sobresale del casco el centro de uno de los de fuera.
pub const SOBRESALE: f32 = 2.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meta {
    /// Un punto estratégico.
    Punto,
    /// Una luz del puente.
    Luz,
}

#[derive(Clone, Debug)]
pub struct Objetivo {
    pub clase: Meta,
    pub centro: V3,
    /// Lo que mide desde el centro hacia cada lado.
    pub medios: V3,
    pub vida: usize,
    pub total: usize,
    /// En los que van pegados al casco, por fuera del tablero, hacia dónde sobresalen.
    pub fuera: Option<V3>,
}

impl Objetivo {
    pub fn vivo(&self) -> bool {
        self.vida > 0
    }

    /// La vida que le queda, de 0 a 1.
    pub fn parte(&self) -> f32 {
        self.vida as f32 / self.total as f32
    }

    /// Si un punto, o lo que esté a menos de un margen de él, le da.
    pub fn toca(&self, punto: V3, margen: f32) -> bool {
        let d = resta(punto, self.centro);
        if self.fuera.is_some() {
            return largo(d) < RADIO + margen;
        }
        match self.clase {
            // Es redondo.
            Meta::Punto => {
                d[0].hypot(d[2]) < self.medios[0] + margen && d[1].abs() < self.medios[1] + margen
            }
            Meta::Luz => (0..3).all(|i| d[i].abs() < self.medios[i] + margen),
        }
    }

    /// Lo que queda en pie de una columna rota, si se rompe un tanto por ciento.
    pub fn tocon(rotura: f32) -> f32 {
        ALTO * (1.0 - rotura / 100.0)
    }

    /// Lo lejos que queda de un punto por fuera.
    pub fn lejos(&self, punto: V3) -> f32 {
        let d = resta(punto, self.centro);
        largo([0, 1, 2].map(|i| (d[i].abs() - self.medios[i]).max(0.0)))
    }
}

/// Los de un tablero: ninguno si no es la cubierta de una nave.
pub fn colocar(config: &Config, tablero: &Tablero) -> Vec<Objetivo> {
    if tablero.puntos.is_empty() {
        return Vec::new();
    }
    let [abajo, arriba] = NUCLEO;
    let puntos = tablero.puntos.iter().map(|[x, z]| Objetivo {
        clase: Meta::Punto,
        centro: [*x, (abajo + arriba) / 2.0, *z],
        medios: [RADIO, (arriba - abajo) / 2.0, RADIO],
        vida: config.vida_puntos,
        total: config.vida_puntos,
        fuera: None,
    });
    let luces = casco::ventanas(tablero.columnas as f32, tablero.filas as f32);
    let luces = luces.into_iter().map(|[min, max]| Objetivo {
        clase: Meta::Luz,
        centro: por(suma(min, max), 0.5),
        medios: por(resta(max, min), 0.5),
        vida: config.vida_luces,
        total: config.vida_luces,
        fuera: None,
    });
    let anclajes = (tablero.fuera.as_ref()).map_or(Vec::new(), |f| f.chapa.anclajes());
    let de_fuera = anclajes.into_iter().take(config.puntos_fuera);
    let de_fuera = de_fuera.map(|a| Objetivo {
        clase: Meta::Punto,
        centro: suma(a.sitio, por(a.hacia, SOBRESALE)),
        medios: [RADIO; 3],
        vida: config.vida_puntos,
        total: config.vida_puntos,
        fuera: Some(a.hacia),
    });
    puntos.chain(luces).chain(de_fuera).collect()
}

/// Lo que se avanza por una línea hasta entrar en una caja, si la cruza.
pub fn entra(desde: V3, rumbo: V3, [min, max]: [V3; 2]) -> Option<f32> {
    let (mut entra, mut sale) = (0.0f32, f32::INFINITY);
    for i in 0..3 {
        if rumbo[i].abs() < 1e-9 {
            if desde[i] < min[i] || desde[i] > max[i] {
                return None;
            }
            continue;
        }
        let [a, b] = [min[i], max[i]].map(|n| (n - desde[i]) / rumbo[i]);
        (entra, sale) = (entra.max(a.min(b)), sale.min(a.max(b)));
    }
    (entra <= sale).then_some(entra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hay_cuatro_puntos_y_once_luces_solo_en_una_cubierta() {
        let config = Config::default();
        let tablero = Tablero::new(&config, None).unwrap();
        assert!(!tablero.aislados());
        let todos = colocar(&config, &tablero);
        let de = |clase| todos.iter().filter(move |o| o.clase == clase);
        assert_eq!((de(Meta::Punto).count(), de(Meta::Luz).count()), (4, 11));
        assert!(de(Meta::Punto).all(|o| o.vida == 25) && de(Meta::Luz).all(|o| o.vida == 20));
        // Uno en cada cuarto de la nave, a media altura; las luces, por encima de la popa.
        for (i, o) in de(Meta::Punto).enumerate() {
            assert_eq!((o.centro[2] / 20.0) as usize, i);
            assert!(tablero.choca(o.centro));
        }
        assert!(de(Meta::Luz).all(|o| o.centro[2] > 80.0 && o.centro[1] > 8.0));
        let cuadrado = Config {
            columnas: 20,
            filas: 20,
            ..config
        };
        let tablero = Tablero::new(&cuadrado, None).unwrap();
        assert!(colocar(&cuadrado, &tablero).is_empty());
    }

    #[test]
    fn entra_en_una_caja_por_delante() {
        let caja = [[-1.0; 3], [1.0; 3]];
        assert_eq!(entra([0.0, 0.0, -5.0], [0.0, 0.0, 1.0], caja), Some(4.0));
        assert_eq!(entra([0.0, 3.0, -5.0], [0.0, 0.0, 1.0], caja), None);
        assert_eq!(entra([0.0, 0.0, 5.0], [0.0, 0.0, 1.0], caja), None);
    }
}
