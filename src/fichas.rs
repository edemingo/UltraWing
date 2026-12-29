//! La ficha de cada nave del jugador: lo que corre, lo que aguanta, las armas que lleva y lo que hace cada una.

use crate::armas::Arma;
use crate::config::numero;
use crate::nave::Modelo;

/// Un arma de las que gastan munición.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dotacion {
    /// El de cada proyectil.
    pub dano: usize,
    /// Los disparos que le caben. Si no le cabe ninguno, no la lleva.
    pub maximo: usize,
    /// Los que tiene al empezar la partida.
    pub inicio: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ficha {
    /// Huecos por segundo.
    pub velocidad: f32,
    /// El daño que aguanta antes de quedarse sin placas.
    pub vida: usize,
    /// Lo que para de cada golpe, en tanto por ciento.
    pub blindaje: f32,
    /// El daño de cada disparo normal, y los que hace por segundo mientras haya energía.
    pub dano: usize,
    pub cadencia: f32,
    /// El tiro rápido, el tridente y el cañón, en el orden de sus huecos.
    pub armas: [Dotacion; 3],
    /// Las que caben, y el daño que hace cada una.
    pub bombas: usize,
    pub dano_bombas: usize,
}

/// Como acaban los parámetros de cada arma.
pub const CLAVES: [&str; 3] = ["rapida", "tridente", "canon"];

/// Los que en las versiones de antes eran de la nave, fuera cual fuera. Ahora valen para todas a la vez.
pub const DE_TODAS: [&str; 7] = [
    "velocidad",
    "dano",
    "cadencia",
    "blindaje",
    "potencia-canon",
    "bombas",
    "dano-bombas",
];

impl Ficha {
    /// Con la que viene el juego.
    pub const fn de_fabrica(modelo: Modelo) -> Self {
        const fn arma([dano, maximo, inicio]: [usize; 3]) -> Dotacion {
            Dotacion {
                dano,
                maximo,
                inicio,
            }
        }
        // Las que no se llevan tienen un daño para cuando se les ponga munición en SETUP.
        const SIN_RAPIDA: [usize; 3] = [2, 0, 0];
        const SIN_TRIDENTE: [usize; 3] = [2, 0, 0];
        const SIN_CANON: [usize; 3] = [20, 0, 0];
        let ([velocidad, blindaje], vida, (dano, cadencia), armas, [bombas, dano_bombas]) =
            match modelo {
                Modelo::Flecha => (
                    [5.0, 0.0],
                    20,
                    (2, 3.0),
                    [[2, 200, 0], [2, 100, 0], [20, 20, 0]],
                    [5, 5],
                ),
                Modelo::Garra => (
                    [5.25, 20.0],
                    24,
                    (2, 5.0),
                    [[2, 300, 100], [2, 60, 0], SIN_CANON],
                    [3, 5],
                ),
                Modelo::Bastion => (
                    [4.0, 25.0],
                    26,
                    (2, 2.5),
                    [SIN_RAPIDA, [2, 120, 30], [30, 40, 10]],
                    [10, 6],
                ),
                Modelo::Arpon => (
                    [6.25, 0.0],
                    14,
                    (4, 2.5),
                    [SIN_RAPIDA, SIN_TRIDENTE, [25, 25, 5]],
                    [2, 5],
                ),
                Modelo::Halcon => (
                    [4.5, 40.0],
                    30,
                    (2, 3.0),
                    [[2, 150, 0], [2, 80, 20], SIN_CANON],
                    [6, 5],
                ),
                Modelo::Kross => (
                    [5.25, 10.0],
                    18,
                    (2, 3.5),
                    [[2, 200, 0], [3, 150, 50], SIN_CANON],
                    [4, 5],
                ),
                Modelo::FlatWing => (
                    [5.5, 0.0],
                    16,
                    (2, 3.0),
                    [[2, 150, 0], SIN_TRIDENTE, [20, 10, 0]],
                    [12, 7],
                ),
            };
        let [rapida, tridente, canon] = armas;
        Self {
            velocidad,
            vida,
            blindaje,
            dano,
            cadencia,
            armas: [arma(rapida), arma(tridente), arma(canon)],
            bombas,
            dano_bombas,
        }
    }

    /// Lo que tiene de un arma. Nada, si es de las que no gastan munición.
    pub fn de(&self, arma: Arma) -> Option<&Dotacion> {
        self.armas.get((arma as usize).checked_sub(1)?)
    }

    pub fn lleva(&self, arma: Arma) -> bool {
        self.de(arma).is_none_or(|a| a.maximo > 0)
    }

    /// El daño de cada proyectil de un arma.
    pub fn dano_de(&self, arma: Arma) -> usize {
        match arma {
            Arma::Bombas => self.dano_bombas,
            _ => self.de(arma).map_or(self.dano, |a| a.dano),
        }
    }

    /// Lo que hay que escribir en el fichero, sin el nombre de la nave.
    pub fn valor(&self, que: &str) -> Option<String> {
        Some(match que {
            "velocidad" => self.velocidad.to_string(),
            "vida" => self.vida.to_string(),
            "blindaje" => self.blindaje.to_string(),
            "dano" => self.dano.to_string(),
            "cadencia" => self.cadencia.to_string(),
            "bombas" => self.bombas.to_string(),
            "dano-bombas" => self.dano_bombas.to_string(),
            _ => {
                let (prefijo, clave) = que.split_once('-')?;
                let arma = &self.armas[CLAVES.iter().position(|c| *c == clave)?];
                match prefijo {
                    "dano" => arma.dano.to_string(),
                    "maximo" => arma.maximo.to_string(),
                    "inicio" => arma.inicio.to_string(),
                    _ => return None,
                }
            }
        })
    }

    /// Pone un parámetro, que se llama sin el nombre de la nave; `nombre` lo lleva. Dice si es uno de ellos.
    pub fn aplicar(&mut self, que: &str, nombre: &str, valor: &str) -> Result<bool, String> {
        match que {
            "velocidad" => self.velocidad = numero(nombre, valor, 1.0..=15.0)?,
            "vida" => self.vida = numero(nombre, valor, 1..=200)?,
            "blindaje" => self.blindaje = numero(nombre, valor, 0.0..=90.0)?,
            "dano" => self.dano = numero(nombre, valor, 1..=20)?,
            "cadencia" => self.cadencia = numero(nombre, valor, 0.5..=20.0)?,
            "bombas" => self.bombas = numero(nombre, valor, 1..=99)?,
            "dano-bombas" => self.dano_bombas = numero(nombre, valor, 1..=100)?,
            _ => {
                let Some((prefijo, clave)) = que.split_once('-') else {
                    return Ok(false);
                };
                let Some(cual) = CLAVES.iter().position(|c| *c == clave) else {
                    return Ok(false);
                };
                let arma = &mut self.armas[cual];
                let mayor = [20, 20, 200][cual];
                match prefijo {
                    "dano" => arma.dano = numero(nombre, valor, 1..=mayor)?,
                    "maximo" => arma.maximo = numero(nombre, valor, 0..=999)?,
                    "inicio" => arma.inicio = numero(nombre, valor, 0..=999)?,
                    _ => return Ok(false),
                }
            }
        }
        Ok(true)
    }

    /// Uno de los de antes, que valen para todas. Dice si lo es.
    pub fn aplicar_de_antes(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        match nombre {
            "blindaje" => {
                // Era el daño que hacía falta para perder cada placa.
                let n: usize = numero(nombre, valor, 1..=10)?;
                self.blindaje = 100.0 - 100.0 / n as f32;
            }
            "potencia-canon" => {
                // Eran los disparos normales por los que valía cada uno.
                let n: usize = numero(nombre, valor, 1..=100)?;
                self.armas[2].dano = (n * self.dano).min(200);
            }
            "dano" => {
                let nuevo = numero(nombre, valor, 1..=20)?;
                let [rapida, tridente, canon] = &mut self.armas;
                (rapida.dano, tridente.dano) = (nuevo, nuevo);
                canon.dano = (canon.dano * nuevo / self.dano).clamp(1, 200);
                self.dano = nuevo;
            }
            _ if DE_TODAS.contains(&nombre) => return self.aplicar(nombre, nombre, valor),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// Los golpes por los que cuenta un daño en lo que solo cuenta golpes: uno normal vale por uno.
pub fn golpes(dano: usize) -> usize {
    (dano / 2).max(1)
}

/// El daño repartido en esos golpes.
pub fn repartido(dano: usize) -> impl Iterator<Item = usize> {
    let n = golpes(dano);
    (0..n).map(move |i| dano / n + (i < dano % n) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_dano_se_reparte_sin_perder_nada() {
        for dano in 1..=200 {
            let partes: Vec<_> = repartido(dano).collect();
            assert_eq!(partes.iter().sum::<usize>(), dano);
            assert_eq!(partes.len(), golpes(dano));
            assert!(partes.iter().all(|p| *p >= 1));
        }
        assert_eq!([1, 2, 3, 4, 20].map(golpes), [1, 1, 1, 2, 10]);
    }

    #[test]
    fn los_de_antes_dan_lo_mismo_en_cualquier_orden() {
        let con = |lineas: &[(&str, &str)]| {
            let mut ficha = Ficha::de_fabrica(Modelo::Flecha);
            for (nombre, valor) in lineas {
                assert!(ficha.aplicar_de_antes(nombre, valor).unwrap());
            }
            ficha
        };
        let una = con(&[("dano", "4"), ("potencia-canon", "20")]);
        assert_eq!(una, con(&[("potencia-canon", "20"), ("dano", "4")]));
        assert_eq!((una.dano, una.armas[0].dano, una.armas[2].dano), (4, 4, 80));
        assert_eq!(con(&[("blindaje", "2")]).blindaje, 50.0);
        assert_eq!(con(&[("blindaje", "1")]).blindaje, 0.0);
    }
}
