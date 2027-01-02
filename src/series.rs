//! Las series de niveles que se pueden elegir en la portada: una por cada carpeta de `levels`.

use crate::Niveles;
use crate::config::mapas_de;
use std::collections::HashMap;
use std::path::Path;

pub const CARPETA: &str = "levels";
/// La que sale primero, y cómo se llama en la pantalla lo que no es una carpeta de `levels`.
const PRIMERA: &str = "default";
const DE_SERIE: &str = "partidas.niveles-de-serie";
const OTRA: &str = "partidas.otros-niveles";
const AL_AZAR: &str = "partidas.laberinto-al-azar";

/// Lee los niveles de una plantilla, con lo que diga el texto de un fichero de configuración.
/// Lo último son los mapas cambiados en SETUP y sin guardar.
pub type Lector = Box<dyn Fn(&str, &str, &Retoques) -> Result<Niveles, String>>;

/// El texto que hay que usar para unos mapas, en vez del de su fichero.
pub type Retoques = HashMap<String, String>;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Serie {
    pub nombre: String,
    /// Lo que habría que poner en `plantilla` para jugarla.
    pub plantilla: String,
    pub mapas: Vec<String>,
}

pub struct Series {
    lista: Vec<Serie>,
    leer: Lector,
    /// El texto de la configuración con la que se juega.
    pub conf: String,
    pub retoques: Retoques,
}

impl Series {
    /// Las carpetas de `raiz` que tienen mapas.
    pub fn buscar(raiz: &str, conf: String, leer: Lector) -> Self {
        let mut carpetas: Vec<_> = std::fs::read_dir(raiz)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| !n.starts_with('.') && Path::new(raiz).join(n).is_dir())
            .collect();
        carpetas.sort_by_cached_key(|n| (n != PRIMERA, n.to_lowercase()));
        let lista = (carpetas.into_iter())
            .filter_map(|carpeta| {
                let plantilla = format!("{raiz}/{carpeta}");
                Some(Serie {
                    // Una coma separaría dos mapas: esa carpeta no se podría pedir.
                    mapas: mapas_de(&plantilla)
                        .ok()
                        .filter(|_| !carpeta.contains(','))?,
                    nombre: match titulo(&plantilla) {
                        // La del juego se traduce.
                        Some(t) if t == "Default levels" => DE_SERIE.into(),
                        otro => otro.unwrap_or(carpeta),
                    },
                    plantilla,
                })
            })
            .collect();
        Self {
            lista,
            leer,
            conf,
            retoques: Retoques::new(),
        }
    }

    /// Añade al final un laberinto al azar.
    pub fn con_azar(mut self) -> Self {
        self.lista.push(Serie {
            nombre: AL_AZAR.into(),
            plantilla: "ninguna".into(),
            mapas: vec![String::new()],
        });
        self
    }

    pub fn lista(&self) -> &[Serie] {
        &self.lista
    }

    /// Cuál es la de unos niveles ya leídos. Si no es ninguna, la añade.
    pub fn la_de(&mut self, niveles: &Niveles) -> usize {
        let mapas: Vec<_> = niveles.iter().map(|(c, _)| c.mapa.clone()).collect();
        if let Some(i) = self.lista.iter().position(|s| s.mapas == mapas) {
            return i;
        }
        let nombres = mapas.iter().map(|m| match m.as_str() {
            "" => "ninguna",
            m => m,
        });
        self.lista.push(Serie {
            nombre: OTRA.into(),
            plantilla: nombres.collect::<Vec<_>>().join(","),
            mapas,
        });
        self.lista.len() - 1
    }

    pub fn leer(&mut self, i: usize) -> Result<Niveles, String> {
        let niveles = (self.leer)(&self.conf, &self.lista[i].plantilla, &self.retoques)?;
        // Los ficheros pueden haber cambiado desde que se abrió el juego.
        self.lista[i].mapas = niveles.iter().map(|(c, _)| c.mapa.clone()).collect();
        Ok(niveles)
    }
}

/// El título del fichero descriptivo de una carpeta: README.md o, si no está, el primer .md.
fn titulo(carpeta: &str) -> Option<String> {
    let mut fichas: Vec<_> = std::fs::read_dir(carpeta)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.to_lowercase().ends_with(".md"))
        .collect();
    fichas.sort_by_cached_key(|n| (n.to_lowercase() != "readme.md", n.clone()));
    let texto = std::fs::read_to_string(Path::new(carpeta).join(fichas.first()?)).ok()?;
    let titulo = texto.lines().find_map(|l| l.trim().strip_prefix("# "))?;
    Some(titulo.trim().to_owned()).filter(|t| !t.is_empty())
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::config::Config;
    use crate::tablero::Tablero;

    /// Unas series que no están en ningún fichero: cada una, su nombre y sus mapas.
    pub fn inventadas(series: &[(&str, &[&str])]) -> Series {
        let lista = (series.iter())
            .map(|(nombre, mapas)| Serie {
                nombre: nombre.to_string(),
                plantilla: mapas.join(","),
                mapas: mapas.iter().map(|m| m.to_string()).collect(),
            })
            .collect();
        let leer =
            |_: &str, plantilla: &str, _: &Retoques| plantilla.split(',').map(nivel).collect();
        Series {
            lista,
            leer: Box::new(leer),
            conf: String::new(),
            retoques: Retoques::new(),
        }
    }

    /// Un nivel con un enemigo; uno que se llame «roto» no se puede leer.
    pub fn nivel(mapa: &str) -> Result<(Config, Tablero), String> {
        if mapa == "roto" {
            return Err("está roto".into());
        }
        let mut config = Config {
            mapa: mapa.into(),
            ..Config::default()
        }
        .sin_enemigos();
        config.clases[0].cuantos = 1;
        let tablero = Tablero::new(&config, Some(""))?;
        Ok((config, tablero))
    }

    #[test]
    fn cada_carpeta_es_una_serie_con_el_nombre_de_su_ficha() {
        let raiz = std::env::temp_dir().join(format!("ico-series-{}", std::process::id()));
        for (fichero, texto) in [
            ("zeta/mapa1.txt", ""),
            ("zeta/ficha.md", "Algo antes\n\n#  La última \n# Otra cosa"),
            ("default/mapa2.txt", ""),
            ("default/mapa10.txt", ""),
            ("default/README.md", "# De serie\n"),
            ("default/a.md", "# Esta no"),
            ("Beta/mapa1.txt", ""),
            ("vacia/README.md", "# Sin mapas"),
            ("suelto.txt", ""),
        ] {
            let fichero = raiz.join(fichero);
            std::fs::create_dir_all(fichero.parent().unwrap()).unwrap();
            std::fs::write(fichero, texto).unwrap();
        }
        let ruta = raiz.to_str().unwrap();
        let series = Series::buscar(ruta, String::new(), Box::new(|_, _, _| Ok(Vec::new())));
        std::fs::remove_dir_all(&raiz).unwrap();
        let vistas: Vec<_> = (series.lista().iter())
            .map(|s| (s.nombre.as_str(), s.mapas.len()))
            .collect();
        assert_eq!(vistas, [("De serie", 2), ("Beta", 1), ("La última", 1)]);
        assert_eq!(
            series.lista()[0].mapas[1],
            format!("{ruta}/default/mapa10.txt")
        );
        // Sin carpeta no hay ninguna, y lo que se juegue se añade.
        let mut ninguna = Series::buscar(
            "no/existe",
            String::new(),
            Box::new(|_, _, _| Ok(Vec::new())),
        );
        assert!(ninguna.lista().is_empty());
        let niveles = vec![nivel("a").unwrap(), nivel("").unwrap()];
        assert_eq!((ninguna.la_de(&niveles), ninguna.la_de(&niveles)), (0, 0));
        assert_eq!(ninguna.lista()[0].plantilla, "a,ninguna");
    }

    #[test]
    fn estan_las_que_trae_el_juego() {
        let series = Series::buscar(CARPETA, String::new(), Box::new(|_, _, _| Ok(Vec::new())));
        for (nombre, total) in [("partidas.niveles-de-serie", 11), ("theHunt", 6)] {
            let serie = series.lista().iter().find(|s| s.nombre == nombre);
            assert_eq!(serie.map(|s| s.mapas.len()), Some(total), "{nombre}");
        }
    }
}
