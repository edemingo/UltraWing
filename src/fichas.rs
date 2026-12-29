//! La ficha de cada nave del jugador: lo que corre, lo que aguanta, las armas que lleva y lo que hace cada una.

use crate::armas::{ARMAS, Arma, Auxiliar};
use crate::config::{llano, numero};
use crate::nave::Modelo;

/// Un arma de las que gastan munición.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dotacion {
    /// El de cada proyectil.
    pub dano: usize,
    /// Los disparos que le caben.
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
    /// Las que lleva, en el orden de sus teclas, y la que dispara con el botón derecho.
    pub principales: [Option<Arma>; HUECOS],
    pub auxiliar: Option<Auxiliar>,
    /// El tiro rápido, el tridente y el cañón, en el orden de sus huecos.
    pub armas: [Dotacion; 3],
    /// Las que caben, y el daño que hace cada una.
    pub bombas: usize,
    pub dano_bombas: usize,
}

/// Las armas principales que caben en una nave.
pub const HUECOS: usize = 3;

/// Lo que se escribe en el fichero por un hueco vacío.
const NADA: &str = "Ninguna";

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
        // Las de las que no la llevan de serie, para cuando se les ponga en un hueco.
        const RAPIDA: [usize; 3] = [2, 200, 0];
        const TRIDENTE: [usize; 3] = [2, 100, 0];
        const CANON: [usize; 3] = [20, 20, 0];
        let otras = match modelo {
            Modelo::Flecha => [Arma::Rapida, Arma::Canon],
            Modelo::Garra => [Arma::Rapida, Arma::Bombas],
            Modelo::Bastion => [Arma::Tridente, Arma::Canon],
            Modelo::Halcon => [Arma::Tridente, Arma::Bombas],
            Modelo::Kross => [Arma::Rapida, Arma::Tridente],
            Modelo::Arpon | Modelo::FlatWing => [Arma::Canon, Arma::Bombas],
        };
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
                    [[2, 300, 100], [2, 60, 0], CANON],
                    [3, 5],
                ),
                Modelo::Bastion => (
                    [4.0, 25.0],
                    26,
                    (2, 2.5),
                    [RAPIDA, [2, 120, 30], [30, 40, 10]],
                    [10, 6],
                ),
                Modelo::Arpon => (
                    [6.25, 0.0],
                    14,
                    (4, 2.5),
                    [RAPIDA, TRIDENTE, [25, 25, 5]],
                    [2, 5],
                ),
                Modelo::Halcon => (
                    [4.5, 40.0],
                    30,
                    (2, 3.0),
                    [[2, 150, 0], [2, 80, 20], CANON],
                    [6, 5],
                ),
                Modelo::Kross => (
                    [5.25, 10.0],
                    18,
                    (2, 3.5),
                    [[2, 200, 0], [3, 150, 50], CANON],
                    [4, 5],
                ),
                Modelo::FlatWing => (
                    [5.5, 0.0],
                    16,
                    (2, 3.0),
                    [[2, 150, 0], TRIDENTE, [20, 10, 0]],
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
            principales: [Some(Arma::Normal), Some(otras[0]), Some(otras[1])],
            auxiliar: Some(Auxiliar::Ralentizador),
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
        self.principales.contains(&Some(arma))
    }

    /// Las que lleva, sin los huecos vacíos.
    pub fn llevadas(&self) -> Vec<Arma> {
        self.principales.into_iter().flatten().collect()
    }

    /// Pone un arma en un hueco. Si ya estaba en otro, se cambia por la que hubiera.
    pub fn colocar(&self, hueco: usize, arma: Arma) -> [Option<Arma>; HUECOS] {
        let mut huecos = self.principales;
        if let Some(antes) = huecos.iter().position(|h| *h == Some(arma)) {
            huecos[antes] = huecos[hueco];
        }
        huecos[hueco] = Some(arma);
        huecos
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
            "armas" => escribir_armas(&self.principales),
            "auxiliar" => self.auxiliar.map_or(NADA, Auxiliar::en_fichero).to_owned(),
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
            "armas" => self.principales = leer_armas(nombre, valor)?,
            "auxiliar" => {
                let suya = llano(valor);
                self.auxiliar = match suya.as_str() {
                    "ninguna" => None,
                    _ if suya == llano(Auxiliar::Ralentizador.en_fichero()) => {
                        Some(Auxiliar::Ralentizador)
                    }
                    _ => return Err(format!("'{nombre}' es Ralentizador o Ninguna: '{valor}'")),
                };
            }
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
                    "maximo" => arma.maximo = numero(nombre, valor, 1..=999)?,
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

/// Con lo que nunca se queda sin nada que disparar: se recargan solas.
pub fn se_recarga(arma: Arma) -> bool {
    matches!(arma, Arma::Normal | Arma::Bombas)
}

/// Los huecos, como van en el fichero: "Blaster, Rapida, Ninguna".
pub fn escribir_armas(huecos: &[Option<Arma>; HUECOS]) -> String {
    huecos.map(|h| h.map_or(NADA, Arma::en_fichero)).join(", ")
}

fn leer_armas(nombre: &str, valor: &str) -> Result<[Option<Arma>; HUECOS], String> {
    let mut huecos = [None; HUECOS];
    for (i, suya) in valor.split(',').map(|v| llano(v.trim())).enumerate() {
        if i >= HUECOS {
            return Err(format!("en '{nombre}' caben {HUECOS} armas: '{valor}'"));
        }
        if suya == llano(NADA) {
            continue;
        }
        let Some(arma) = (ARMAS.into_iter()).find(|a| llano(a.en_fichero()) == suya) else {
            let todas = ARMAS.map(Arma::en_fichero).join(", ");
            return Err(format!("'{nombre}' lleva {todas} o {NADA}: '{valor}'"));
        };
        if huecos.contains(&Some(arma)) {
            return Err(format!("en '{nombre}' hay un arma repetida: '{valor}'"));
        }
        huecos[i] = Some(arma);
    }
    if !huecos.into_iter().flatten().any(se_recarga) {
        return Err(format!(
            "'{nombre}' necesita Blaster o Bombas, que se recargan solas: '{valor}'"
        ));
    }
    Ok(huecos)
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
