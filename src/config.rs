//! Parámetros del juego: del programa, del fichero, del mapa y de la línea de comandos.

use crate::caza;
use crate::enemigos::{TIPOS, Tipo};
use crate::escena::{APERTURA_MAX, APERTURA_MIN};
use crate::helicoptero;
use crate::nave::{MODELOS, Modelo};
use crate::tanque;
use std::fmt::Display;
use std::ops::RangeInclusive;
use std::str::FromStr;

const FICHERO: &str = "ultrawing.conf";
/// El de una serie de niveles, dentro de su carpeta.
const FICHERO_SERIE: &str = "serie.conf";

const USO: &str = "\
Uso: ultrawing [--nombre valor]...
Los nombres son los de ultrawing.conf; el manual está en MANUAL.md";

const COLORES: [(&str, u32); 10] = [
    ("rojo", 0xE53935),
    ("verde", 0x35E07A),
    ("azul", 0x1E88E5),
    ("amarillo", 0xFDD835),
    ("naranja", 0xF38B47),
    ("morado", 0x8E24AA),
    ("rosa", 0xEC407A),
    ("blanco", 0xFFFFFF),
    ("gris", 0x9A9DA6),
    ("negro", 0x000000),
];

/// Lo que se puede cambiar de cada tipo de enemigo.
#[derive(Clone, Debug)]
pub struct Clase {
    pub cuantos: usize,
    /// Cuánto más lento es que el jugador, en tanto por ciento.
    pub lentitud: f32,
    /// Caras que quita con cada impacto.
    pub dano: usize,
    pub color: u32,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub columnas: usize,
    pub filas: usize,
    pub divisiones: usize,
    /// Cuadritos en los que se reparte la luz del suelo por cada hueco, a lo largo.
    pub cuadritos: usize,
    /// Fichero del mapa de cada nivel, por orden; vacío para hacerlo al azar.
    pub mapas: Vec<String>,
    /// El del nivel de esta configuración.
    pub mapa: String,
    pub bloqueados: usize,
    pub obstaculos: usize,
    /// Si se ponen los obstáculos bajos, los del mapa y los que salen al azar.
    pub con_obstaculos: bool,
    pub altura_muros: f32,
    /// En veces lo que mide la nave.
    pub altura_bloques: f32,
    pub altura_obstaculos: f32,
    pub dianas: usize,
    /// Huecos por segundo.
    pub velocidad: f32,
    /// Disparos que caben en la barra de energía.
    pub disparos: usize,
    /// Caras que quita a un enemigo cada disparo acertado.
    pub dano: usize,
    /// Disparos por segundo mientras haya energía.
    pub cadencia: f32,
    /// Cuánto más lenta que la cadencia es la recarga, en tanto por ciento.
    pub recarga_lenta: f32,
    pub sensibilidad: f32,
    /// Del sonido, de 0 a 100.
    pub volumen: f32,
    /// Grados que se ven en vertical al empezar; la rueda los cambia.
    pub apertura: f32,
    pub ancho: f32,
    pub alto: f32,
    pub color: u32,
    pub color_suelo: u32,
    pub color_cielo: u32,
    pub color_muros: u32,
    pub color_bloques: u32,
    pub color_obstaculos: u32,
    pub color_dianas: u32,
    /// Veces que se puede volver a empezar, contando la primera.
    pub vidas: usize,
    /// Huecos que alcanza el radar; 0, sin él.
    pub radar: f32,
    /// Segundos que dura el escudo al aparecer: ni la ven ni la dañan.
    pub escudo: f32,
    /// Caras que se pierden al darse contra una pared.
    pub dano_choque: usize,
    pub nave: Modelo,
    /// Los modelos de los enemigos.
    pub modelo_helicopteros: helicoptero::Modelo,
    pub modelo_tanques: tanque::Modelo,
    pub modelo_cazas: caza::Modelo,
    /// Lo que miden de alto los túneles por dentro.
    pub altura_tuneles: f32,
    /// Segundos quieto y sin recibir daño para empezar a recuperar caras, y los que tarda
    /// cada una.
    pub espera_curacion: f32,
    pub ritmo_curacion: f32,
    /// Ayudas que salen en cada nivel, las que puede haber a la vez y los segundos que pasan
    /// más o menos entre una y otra.
    pub ayudas: usize,
    pub ayudas_a_la_vez: usize,
    pub espera_ayudas: f32,
    /// Caras que devuelve la salud.
    pub caras_salud: usize,
    /// Disparos que trae cada arma y los que hace por segundo.
    pub municion_rapida: usize,
    pub municion_tridente: usize,
    pub municion_canon: usize,
    /// Disparos de las armas 2 a 4 con los que se empieza la partida.
    pub inicio: [usize; 3],
    pub cadencia_rapida: f32,
    pub cadencia_tridente: f32,
    pub cadencia_canon: f32,
    /// Disparos normales por los que vale uno del cañón.
    pub potencia_canon: usize,
    /// Por tipo de enemigo, en el orden de `TIPOS`.
    pub clases: [Clase; 4],
    /// Trucos: no recibir daño, empezar con todas las armas y no gastar munición ni energía.
    pub sin_dano: bool,
    pub todas_las_armas: bool,
    pub sin_gasto: bool,
    /// Huecos a los que ve un enemigo.
    pub vision_enemigos: f32,
    /// Segundos que siguen en alerta después de recibir un disparo sin ver quién ha sido.
    pub alerta_enemigos: f32,
    /// Enemigos que pueden disparar al jugador a la vez. Los demás esperan su turno.
    pub atacantes: usize,
    /// Los helicópteros que pueden hacerlo, aparte de los demás. Cada disparo suyo hace ir más
    /// despacio: cuánto, en tanto por ciento, y los segundos que dura.
    pub atacantes_helicopteros: usize,
    pub freno: f32,
    pub tiempo_freno: f32,
    /// Lo más lento que huye un helicóptero que la nave, en tanto por ciento.
    pub lentitud_huida: f32,
    /// Lo más lentos que persiguen los cazas que la nave, en tanto por
    /// ciento, y la fuerza con la que un choque aparta a la nave.
    pub lentitud_persecucion: f32,
    pub empuje: f32,
    /// Segundos entre dos disparos de un enemigo.
    pub espera_enemigos: f32,
    /// Y entre dos disparos de un ortoedro, y los huecos a los que ve.
    pub espera_ortoedros: f32,
    pub vision_ortoedros: f32,
    /// Disparos normales que aguanta cada una de sus caras.
    pub dureza_ortoedros: usize,
    /// Radio de la zona que vigila un tanque.
    pub zona_tanques: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            columnas: 20,
            filas: 20,
            divisiones: 5,
            cuadritos: 15,
            mapas: vec![String::new()],
            mapa: String::new(),
            bloqueados: 30,
            obstaculos: 15,
            con_obstaculos: false,
            altura_muros: 7.2,
            altura_bloques: 16.0,
            altura_obstaculos: 0.25,
            dianas: 0,
            velocidad: 5.0,
            disparos: 5,
            dano: 2,
            cadencia: 3.0,
            recarga_lenta: 20.0,
            sensibilidad: 1.0,
            volumen: 70.0,
            apertura: 75.0,
            ancho: 1280.0,
            alto: 720.0,
            color: 0x35E07A,
            color_suelo: 0x9A9DA6,
            color_cielo: 0x000000,
            color_muros: 0xD9A3AE,
            color_bloques: 0xD9A3AE,
            color_obstaculos: 0xC79A5B,
            color_dianas: 0xF38B47,
            vidas: 3,
            radar: 20.0,
            ayudas: 4,
            ayudas_a_la_vez: 2,
            espera_ayudas: 15.0,
            caras_salud: 5,
            municion_rapida: 100,
            municion_tridente: 50,
            municion_canon: 10,
            inicio: [0; 3],
            cadencia_rapida: 10.0,
            cadencia_tridente: 3.0,
            cadencia_canon: 1.0,
            potencia_canon: 10,
            escudo: 3.0,
            dano_choque: 1,
            nave: Modelo::Flecha,
            modelo_helicopteros: helicoptero::Modelo::Cobra,
            modelo_tanques: tanque::Modelo::Cuna,
            modelo_cazas: caza::Modelo::Tenaza,
            altura_tuneles: 3.0,
            espera_curacion: 5.0,
            ritmo_curacion: 2.0,
            clases: TIPOS.map(|tipo| {
                let (cuantos, lentitud, dano, color) = match tipo {
                    Tipo::Helicoptero => (6, 55.0, 0, 0x3D8BFF),
                    Tipo::Tanque => (6, 52.0, 1, 0xFF8A2B),
                    Tipo::Caza => (2, 52.0, 2, 0xFF3B30),
                    Tipo::Ortoedro => (4, 30.0, 2, 0xA0A0BE),
                };
                Clase {
                    cuantos,
                    lentitud,
                    dano,
                    color,
                }
            }),
            sin_dano: false,
            todas_las_armas: false,
            sin_gasto: false,
            vision_enemigos: 14.0,
            alerta_enemigos: 20.0,
            atacantes: 2,
            atacantes_helicopteros: 2,
            freno: 30.0,
            tiempo_freno: 3.5,
            lentitud_huida: 25.0,
            lentitud_persecucion: 10.0,
            empuje: 1.0,
            espera_enemigos: 3.0,
            espera_ortoedros: 1.2,
            vision_ortoedros: 25.0,
            dureza_ortoedros: 3,
            zona_tanques: 6.0,
        }
    }
}

impl Config {
    #[cfg(test)]
    pub fn sin_enemigos(mut self) -> Self {
        self.clases.iter_mut().for_each(|c| c.cuantos = 0);
        self.ayudas = 0;
        self
    }

    fn aplicar(&mut self, nombre: &str, valor: &str) -> Result<(), String> {
        match nombre {
            "horizontales" => self.columnas = numero(nombre, valor, 3..=100)?,
            "verticales" => self.filas = numero(nombre, valor, 3..=100)?,
            "cuadritos" => self.cuadritos = numero(nombre, valor, 1..=20)?,
            "divisiones" => self.divisiones = numero(nombre, valor, 1..=10)?,
            "plantilla" => {
                let mapas = valor.split(',').map(|m| match m.trim() {
                    "" => Err(format!("falta el nombre de un mapa en '{valor}'")),
                    "ninguna" => Ok(String::new()),
                    m => Ok(m.to_owned()),
                });
                self.mapas = mapas.collect::<Result<_, _>>()?;
            }
            "bloqueados" => self.bloqueados = numero(nombre, valor, 0..=2499)?,
            "con-obstaculos" => self.con_obstaculos = numero(nombre, valor, 0..=1)? == 1,
            "obstaculos" => self.obstaculos = numero(nombre, valor, 0..=2499)?,
            // Un muro más bajo se podría saltar, y un obstáculo más alto, no.
            "altura-bloques" => self.altura_bloques = numero(nombre, valor, 1.5..=20.0)?,
            "altura-muros" => self.altura_muros = numero(nombre, valor, 0.8..=12.0)?,
            "altura-obstaculos" => self.altura_obstaculos = numero(nombre, valor, 0.05..=0.4)?,
            "dianas" => self.dianas = numero(nombre, valor, 0..=100)?,
            "velocidad" => self.velocidad = numero(nombre, valor, 1.0..=15.0)?,
            "dano" => self.dano = numero(nombre, valor, 1..=20)?,
            "disparos" => self.disparos = numero(nombre, valor, 1..=20)?,
            "cadencia" => self.cadencia = numero(nombre, valor, 0.5..=20.0)?,
            "recarga-lenta" => self.recarga_lenta = numero(nombre, valor, 0.0..=95.0)?,
            "apertura" => self.apertura = numero(nombre, valor, APERTURA_MIN..=APERTURA_MAX)?,
            "sensibilidad" => self.sensibilidad = numero(nombre, valor, 0.1..=10.0)?,
            "volumen" => self.volumen = numero(nombre, valor, 0.0..=100.0)?,
            "ancho" => self.ancho = numero(nombre, valor, 480.0..=7680.0)?,
            "alto" => self.alto = numero(nombre, valor, 360.0..=4320.0)?,
            "color" => self.color = color(valor)?,
            "color-suelo" => self.color_suelo = color(valor)?,
            // El suelo ya no tiene líneas, pero los ficheros de antes lo dicen: no es un error.
            "color-lineas" => drop(color(valor)?),
            "color-cielo" => self.color_cielo = color(valor)?,
            "color-bloques" => self.color_bloques = color(valor)?,
            "color-muros" => self.color_muros = color(valor)?,
            "color-obstaculos" => self.color_obstaculos = color(valor)?,
            "color-dianas" => self.color_dianas = color(valor)?,
            "ayudas" => self.ayudas = numero(nombre, valor, 0..=50)?,
            "ayudas-a-la-vez" => self.ayudas_a_la_vez = numero(nombre, valor, 1..=20)?,
            "espera-ayudas" => self.espera_ayudas = numero(nombre, valor, 1.0..=600.0)?,
            "caras-salud" => self.caras_salud = numero(nombre, valor, 1..=20)?,
            "inicio-rapida" => self.inicio[0] = numero(nombre, valor, 0..=9999)?,
            "inicio-tridente" => self.inicio[1] = numero(nombre, valor, 0..=9999)?,
            "inicio-canon" => self.inicio[2] = numero(nombre, valor, 0..=9999)?,
            "municion-rapida" => self.municion_rapida = numero(nombre, valor, 1..=999)?,
            "municion-tridente" => self.municion_tridente = numero(nombre, valor, 1..=999)?,
            "municion-canon" => self.municion_canon = numero(nombre, valor, 1..=999)?,
            "cadencia-rapida" => self.cadencia_rapida = numero(nombre, valor, 0.5..=20.0)?,
            "cadencia-tridente" => self.cadencia_tridente = numero(nombre, valor, 0.5..=20.0)?,
            "cadencia-canon" => self.cadencia_canon = numero(nombre, valor, 0.2..=20.0)?,
            "potencia-canon" => self.potencia_canon = numero(nombre, valor, 1..=100)?,
            "escudo" => self.escudo = numero(nombre, valor, 0.0..=30.0)?,
            "dano-choque" => self.dano_choque = numero(nombre, valor, 0..=20)?,
            "nave" => self.nave = modelo("nave", &MODELOS, Modelo::nombre, valor)?,
            "modelo-helicopteros" => {
                let (modelos, nombre) = (&helicoptero::MODELOS, helicoptero::Modelo::nombre);
                self.modelo_helicopteros = modelo("helicóptero", modelos, nombre, valor)?;
            }
            "modelo-tanques" => {
                let nombre = tanque::Modelo::nombre;
                self.modelo_tanques = modelo("tanque", &tanque::MODELOS, nombre, valor)?;
            }
            "modelo-cazas" => {
                let nombre = caza::Modelo::nombre;
                self.modelo_cazas = modelo("caza", &caza::MODELOS, nombre, valor)?;
            }
            "altura-tuneles" => self.altura_tuneles = numero(nombre, valor, 1.5..=6.0)?,
            "espera-curacion" => self.espera_curacion = numero(nombre, valor, 0.0..=600.0)?,
            "ritmo-curacion" => self.ritmo_curacion = numero(nombre, valor, 0.1..=600.0)?,
            "radar" => self.radar = numero(nombre, valor, 0.0..=100.0)?,
            "vidas" => self.vidas = numero(nombre, valor, 1..=99)?,
            "atacantes" => self.atacantes = numero(nombre, valor, 0..=300)?,
            "atacantes-helicopteros" => {
                self.atacantes_helicopteros = numero(nombre, valor, 0..=300)?;
            }
            "freno-helicopteros" => self.freno = numero(nombre, valor, 0.0..=100.0)?,
            "tiempo-freno" => self.tiempo_freno = numero(nombre, valor, 0.1..=60.0)?,
            "lentitud-huida" => self.lentitud_huida = numero(nombre, valor, 0.0..=90.0)?,
            "lentitud-persecucion" => {
                self.lentitud_persecucion = numero(nombre, valor, 0.0..=90.0)?
            }
            "empuje" => self.empuje = numero(nombre, valor, 0.0..=5.0)?,
            // Los trucos, con mayúsculas o sin ellas.
            n if n.eq_ignore_ascii_case("godMode") => {
                self.sin_dano = numero(nombre, valor, 0..=1)? == 1;
            }
            n if n.eq_ignore_ascii_case("AllWeapons") => {
                self.todas_las_armas = numero(nombre, valor, 0..=1)? == 1;
            }
            n if n.eq_ignore_ascii_case("noReload") => {
                self.sin_gasto = numero(nombre, valor, 0..=1)? == 1;
            }
            "alerta-enemigos" => self.alerta_enemigos = numero(nombre, valor, 0.0..=120.0)?,
            "vision-enemigos" => self.vision_enemigos = numero(nombre, valor, 1.0..=50.0)?,
            "espera-enemigos" => self.espera_enemigos = numero(nombre, valor, 0.2..=60.0)?,
            "espera-ortoedros" => self.espera_ortoedros = numero(nombre, valor, 0.2..=60.0)?,
            "vision-ortoedros" => self.vision_ortoedros = numero(nombre, valor, 1.0..=100.0)?,
            "dureza-ortoedros" => self.dureza_ortoedros = numero(nombre, valor, 1..=50)?,
            "zona-tanques" => self.zona_tanques = numero(nombre, valor, 1.0..=20.0)?,
            _ => return self.aplicar_clase(nombre, valor),
        }
        Ok(())
    }

    /// Los parámetros de cada tipo de enemigo: "octaedros", "lentitud-octaedros",
    /// "dano-octaedros" y "color-octaedros".
    fn aplicar_clase(&mut self, nombre: &str, valor: &str) -> Result<(), String> {
        for (clase, tipo) in self.clases.iter_mut().zip(TIPOS) {
            let Some(prefijo) = nombre.strip_suffix(tipo.nombre()) else {
                continue;
            };
            match prefijo {
                "" => clase.cuantos = numero(nombre, valor, 0..=50)?,
                "lentitud-" => clase.lentitud = numero(nombre, valor, 0.0..=90.0)?,
                "dano-" => clase.dano = numero(nombre, valor, 0..=20)?,
                "color-" => clase.color = color(valor)?,
                _ => continue,
            }
            return Ok(());
        }
        Err(format!("parámetro desconocido: '{nombre}'"))
    }

    fn aplicar_fichero(&mut self, texto: &str) -> Result<(), String> {
        self.aplicar_lineas(texto, FICHERO, Self::aplicar)
    }

    /// Lo que solo vale para los niveles de una carpeta, si tiene su fichero.
    fn aplicar_serie(&mut self) -> Result<(), String> {
        let Some((carpeta, _)) = self.mapa.rsplit_once('/') else {
            return Ok(());
        };
        let fichero = format!("{carpeta}/{FICHERO_SERIE}");
        let texto = match std::fs::read_to_string(&fichero) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            otro => otro.map_err(|e| format!("no se puede leer {fichero}: {e}"))?,
        };
        self.aplicar_lineas(&texto, &fichero, |config, nombre, valor| match nombre {
            // Unos eligen los mapas o los hacen al azar, y otros solo cuentan al abrir la ventana.
            "plantilla" | "bloqueados" | "obstaculos" | "ancho" | "alto" | "volumen" => {
                Err(format!("'{nombre}' solo se puede usar en {FICHERO}"))
            }
            _ => config.aplicar(nombre, valor),
        })
    }

    fn aplicar_lineas(
        &mut self,
        texto: &str,
        fichero: &str,
        aplicar: impl Fn(&mut Self, &str, &str) -> Result<(), String>,
    ) -> Result<(), String> {
        for (i, linea) in texto.lines().enumerate() {
            let linea = linea.trim();
            if linea.is_empty() || linea.starts_with('#') {
                continue;
            }
            (linea.split_once('='))
                .ok_or_else(|| format!("se esperaba 'nombre = valor': '{linea}'"))
                .and_then(|(nombre, valor)| aplicar(self, nombre.trim(), valor.trim()))
                .map_err(|e| format!("{fichero}, línea {}: {e}", i + 1))?;
        }
        Ok(())
    }

    /// Aplica las líneas "nombre = valor" de un mapa. Las demás las lee `Tablero`.
    fn aplicar_mapa(&mut self, texto: &str) -> Result<(), String> {
        for (i, linea) in texto.lines().enumerate() {
            if let Some((nombre, valor)) = linea.split_once('=')
                && !linea.trim_start().starts_with('#')
            {
                match nombre.trim() {
                    n @ ("plantilla" | "bloqueados" | "obstaculos") => {
                        Err(format!("'{n}' no se puede usar dentro de un mapa"))
                    }
                    n => self.aplicar(n, valor.trim()),
                }
                .map_err(|e| format!("{}, línea {}: {e}", self.mapa, i + 1))?;
            }
        }
        Ok(())
    }

    fn aplicar_args(&mut self, args: &[String]) -> Result<(), String> {
        let mut resto = args.iter();
        while let Some(arg) = resto.next() {
            let opcion = (arg.strip_prefix("--"))
                .ok_or_else(|| format!("falta el nombre del parámetro para '{arg}'\n{USO}"))?;
            let (nombre, valor) = match opcion.split_once('=') {
                Some(partes) => partes,
                None => {
                    let valor = resto
                        .next()
                        .ok_or_else(|| format!("falta el valor de {arg}\n{USO}"))?;
                    (opcion, valor.as_str())
                }
            };
            self.aplicar(nombre, valor)
                .map_err(|e| format!("{e}\n{USO}"))?;
        }
        Ok(())
    }

    /// Lo que dice `plantilla` en el fichero.
    pub fn plantilla_de(fichero: &str) -> Result<String, String> {
        let mut config = Self::default();
        config.aplicar_fichero(fichero)?;
        Ok(config.mapas.join(","))
    }

    /// Reúne la configuración y el texto del mapa, si lo hay, de cada nivel. De menos a más
    /// prioridad: valores del programa, fichero, el de la serie, mapa y línea de comandos.
    pub fn leer(
        fichero: &str,
        args: &[String],
        cargar: impl Fn(&str) -> Result<String, String>,
    ) -> Result<Vec<(Self, Option<String>)>, String> {
        let mut config = Self::default();
        config.aplicar_fichero(fichero)?;
        let mut con_args = config.clone();
        con_args.aplicar_args(args)?;
        let nivel = |mapa: &String| {
            if mapa.is_empty() {
                return Ok((con_args.clone(), None));
            }
            let texto = cargar(mapa)?;
            let mut config = config.clone();
            config.mapa = mapa.clone();
            config.aplicar_serie()?;
            config.aplicar_mapa(&texto)?;
            config.aplicar_args(args)?;
            Ok((config, Some(texto)))
        };
        expandir(&con_args.mapas)?.iter().map(nivel).collect()
    }
}

/// Cambia cada carpeta de la lista por los mapas que tiene dentro.
fn expandir(mapas: &[String]) -> Result<Vec<String>, String> {
    let mut todos = Vec::new();
    for mapa in mapas {
        if mapa.is_empty() || !std::path::Path::new(mapa).is_dir() {
            todos.push(mapa.clone());
            continue;
        }
        todos.extend(mapas_de(mapa)?);
    }
    Ok(todos)
}

/// Los mapas de una carpeta, por orden de número.
pub fn mapas_de(carpeta: &str) -> Result<Vec<String>, String> {
    let entradas = std::fs::read_dir(carpeta)
        .map_err(|e| format!("no se puede leer la carpeta {carpeta}: {e}"))?;
    let mut dentro: Vec<_> = entradas
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".txt") && !n.starts_with('.'))
        .collect();
    if dentro.is_empty() {
        return Err(format!("en la carpeta {carpeta} no hay ningún mapa (.txt)"));
    }
    dentro.sort_by_cached_key(|n| (por_numeros(n), n.clone()));
    let carpeta = carpeta.trim_end_matches('/');
    Ok(dentro.iter().map(|n| format!("{carpeta}/{n}")).collect())
}

/// Un nombre partido en letras y números, para que mapa10 vaya después de mapa9.
fn por_numeros(nombre: &str) -> Vec<(String, u64)> {
    let mut trozos = vec![(String::new(), 0u64)];
    let mut en_numero = false;
    for c in nombre.chars() {
        if en_numero && !c.is_ascii_digit() {
            trozos.push((String::new(), 0));
        }
        en_numero = c.is_ascii_digit();
        let (letras, numero) = trozos.last_mut().expect("nunca está vacío");
        match c.to_digit(10) {
            Some(cifra) => *numero = numero.saturating_mul(10).saturating_add(cifra as u64),
            None => letras.push(c),
        }
    }
    trozos
}

/// Lee el fichero de configuración; si no existe, es como si estuviera vacío.
pub fn leer_fichero() -> Result<String, String> {
    match std::fs::read_to_string(FICHERO) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        otro => otro.map_err(|e| format!("no se puede leer {FICHERO}: {e}")),
    }
}

fn numero<T>(nombre: &str, valor: &str, rango: RangeInclusive<T>) -> Result<T, String>
where
    T: FromStr + PartialOrd + Display,
{
    (valor.parse().ok().filter(|n| rango.contains(n))).ok_or_else(|| {
        let (min, max) = rango.into_inner();
        format!("valor no válido para {nombre}: '{valor}' (debe ser de {min} a {max})")
    })
}

/// Un nombre en minúsculas y sin acentos, para compararlo.
fn llano(texto: &str) -> String {
    let letra = |c: char| match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' => 'u',
        'ñ' => 'n',
        _ => c,
    };
    texto.to_lowercase().chars().map(letra).collect()
}

/// El modelo que tiene un nombre, con sus acentos o sin ellos.
fn modelo<T: Copy>(
    que: &str,
    modelos: &[T],
    nombre: fn(T) -> &'static str,
    texto: &str,
) -> Result<T, String> {
    let es = |m: &T| llano(nombre(*m)) == llano(texto);
    modelos.iter().copied().find(es).ok_or_else(|| {
        let nombres: Vec<_> = modelos.iter().map(|m| nombre(*m)).collect();
        let nombres = nombres.join(", ");
        format!("modelo de {que} no válido: '{texto}' (usa {nombres})")
    })
}

fn color(texto: &str) -> Result<u32, String> {
    if let Some((_, color)) = COLORES.iter().find(|(n, _)| *n == texto.to_lowercase()) {
        return Ok(*color);
    }
    let hex = texto.strip_prefix('#').unwrap_or(texto);
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return u32::from_str_radix(hex, 16).map_err(|e| e.to_string());
    }
    let nombres = COLORES.map(|(n, _)| n).join(", ");
    Err(format!(
        "color no válido: '{texto}' (usa {nombres} o un código RRGGBB)"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leer(fichero: &str, mapa: &str, args: &[&str]) -> Result<Config, String> {
        let args: Vec<_> = args.iter().map(|a| a.to_string()).collect();
        Config::leer(fichero, &args, |_| Ok(mapa.into())).map(|mut niveles| niveles.remove(0).0)
    }

    #[test]
    fn la_nave_se_elige_por_su_nombre() {
        assert_eq!(leer("", "", &[]).unwrap().nave, Modelo::Flecha);
        for (texto, modelo) in [
            ("Flecha", Modelo::Flecha),
            ("Ala", Modelo::Ala),
            ("XWing", Modelo::XWing),
            ("xwing", Modelo::XWing),
        ] {
            let c = leer(&format!("nave = {texto}"), "", &[]).unwrap();
            assert_eq!(c.nave, modelo);
        }
        let error = leer("nave = 2", "", &[]).unwrap_err();
        assert!(error.contains("Flecha, Ala, XWing"), "{error}");
    }

    #[test]
    fn los_cazas_se_eligen_por_su_nombre() {
        use caza::Modelo::*;
        assert_eq!(leer("", "", &[]).unwrap().modelo_cazas, Tenaza);
        for (texto, modelo) in [
            ("Daga", Daga),
            ("tenaza", Tenaza),
            ("Aguijon", Aguijon),
            ("Aguijón", Aguijon),
        ] {
            let c = leer(&format!("modelo-cazas = {texto}"), "", &[]).unwrap();
            assert_eq!(c.modelo_cazas, modelo);
        }
        // Un nivel puede llevar los suyos.
        let fichero = "plantilla = m.txt\nmodelo-cazas = Daga";
        let c = leer(fichero, "modelo-cazas = Aguijon\n1,1", &[]).unwrap();
        assert_eq!(c.modelo_cazas, Aguijon);
        let error = leer("modelo-cazas = 2", "", &[]).unwrap_err();
        assert!(error.contains("Daga, Tenaza, Aguijon"), "{error}");
    }

    #[test]
    fn los_tanques_se_eligen_por_su_nombre() {
        use tanque::Modelo::*;
        assert_eq!(leer("", "", &[]).unwrap().modelo_tanques, Cuna);
        for (texto, modelo) in [
            ("Clasico", Clasico),
            ("Clásico", Clasico),
            ("Cuña", Cuna),
            ("cuna", Cuna),
            ("Antiaereo", Antiaereo),
            ("ANTIAÉREO", Antiaereo),
        ] {
            let c = leer(&format!("modelo-tanques = {texto}"), "", &[]).unwrap();
            assert_eq!(c.modelo_tanques, modelo);
        }
        let error = leer("modelo-tanques = 2", "", &[]).unwrap_err();
        assert!(error.contains("Clasico, Cuña, Antiaereo"), "{error}");
    }

    #[test]
    fn los_helicopteros_se_eligen_por_su_nombre() {
        use helicoptero::Modelo::*;
        assert_eq!(leer("", "", &[]).unwrap().modelo_helicopteros, Cobra);
        for (texto, modelo) in [
            ("cobra", Cobra),
            ("Libelula", Libelula),
            ("Libélula", Libelula),
        ] {
            let c = leer(&format!("modelo-helicopteros = {texto}"), "", &[]).unwrap();
            assert_eq!(c.modelo_helicopteros, modelo);
        }
        let error = leer("modelo-helicopteros = Avispa", "", &[]).unwrap_err();
        assert!(error.contains("Cobra, Libelula"), "{error}");
    }

    #[test]
    fn cada_sitio_manda_sobre_el_anterior() {
        let fichero = "plantilla = m.txt\nvelocidad = 2\ndianas = 2\ncadencia = 2";
        let c = leer(
            fichero,
            "dianas = 3\ncadencia = 3\n1,1",
            &["--cadencia", "4"],
        )
        .unwrap();
        assert_eq!((c.velocidad, c.dianas, c.cadencia), (2.0, 3, 4.0));
        let c = leer(fichero, "dianas = 3", &["--plantilla=ninguna"]).unwrap();
        assert_eq!((c.mapa.as_str(), c.dianas), ("", 2));
    }

    #[test]
    fn los_mapas_son_una_lista_y_cada_uno_tiene_sus_parametros() {
        let fichero = "plantilla = a, b.txt ,ninguna\nvelocidad = 2\nhelicopteros = 9";
        let cargar = |nombre: &str| Ok(format!("helicopteros = {}", nombre.len()));
        let niveles = Config::leer(fichero, &["--velocidad=3".into()], cargar).unwrap();
        let vistos: Vec<_> = (niveles.iter())
            .map(|(c, texto)| {
                (
                    c.mapa.as_str(),
                    c.clases[0].cuantos,
                    c.velocidad,
                    texto.is_some(),
                )
            })
            .collect();
        // Lo que dice un mapa no pasa al siguiente.
        assert_eq!(
            vistos,
            [
                ("a", 1, 3.0, true),
                ("b.txt", 5, 3.0, true),
                ("", 9, 3.0, false)
            ]
        );
        let falla = |nombre: &str| Err(format!("no está {nombre}"));
        assert!(Config::leer("plantilla = a,b", &[], falla).is_err());
    }

    #[test]
    fn de_una_carpeta_salen_todos_sus_mapas_por_orden() {
        let carpeta = std::env::temp_dir().join(format!("ico-niveles-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let ruta = carpeta.to_str().unwrap();
        let mapas = [format!("{ruta}/")];
        assert!(expandir(&mapas).unwrap_err().contains("ningún mapa"));
        for nombre in [
            "mapa10.txt",
            "mapa9.txt",
            "mapa1.txt",
            "02-a.txt",
            "README.md",
        ] {
            std::fs::write(carpeta.join(nombre), "").unwrap();
        }
        let niveles = expandir(&["suelto.txt".into(), mapas[0].clone(), String::new()]);
        std::fs::remove_dir_all(&carpeta).unwrap();
        let dentro = |n: &str| format!("{ruta}/{n}");
        let esperados = [
            "suelto.txt".to_owned(),
            dentro("02-a.txt"),
            dentro("mapa1.txt"),
            dentro("mapa9.txt"),
            dentro("mapa10.txt"),
            String::new(),
        ];
        assert_eq!(niveles.unwrap(), esperados);
    }

    #[test]
    fn cada_serie_tiene_su_configuracion() {
        let carpeta = std::env::temp_dir().join(format!("ico-conf-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let ruta = carpeta.to_str().unwrap();
        let con = |serie: &str| {
            std::fs::write(carpeta.join(FICHERO_SERIE), serie).unwrap();
            let fichero = format!("plantilla = {ruta}/a.txt,otro.txt\nvelocidad = 2\ndano = 2");
            let mapa = |_: &str| Ok("cadencia = 9".to_owned());
            Config::leer(&fichero, &["--dano=4".into()], mapa)
        };
        let niveles =
            con("# Nada\nvelocidad = 3\ndano = 3\ncadencia = 3\ninicio-canon = 7").unwrap();
        // Manda sobre el fichero, pero no sobre el mapa ni la línea de comandos.
        let c = &niveles[0].0;
        assert_eq!(
            (c.velocidad, c.dano, c.cadencia, c.inicio),
            (3.0, 4, 9.0, [0, 0, 7])
        );
        // Y solo en su carpeta.
        let c = &niveles[1].0;
        assert_eq!((c.velocidad, c.inicio), (2.0, [0; 3]));
        let errores = ["volumen = 3", "jefes = 1", "velocidad = 99"].map(|s| con(s).unwrap_err());
        std::fs::remove_dir_all(&carpeta).unwrap();
        assert!(errores[0].contains("serie.conf, línea 1") && errores[0].contains("solo se puede"));
        assert!(errores[1].contains("desconocido") && errores[2].contains("velocidad"));
    }

    #[test]
    fn los_trucos_se_activan_por_su_nombre() {
        let trucos = |c: Config| [c.sin_dano, c.todas_las_armas, c.sin_gasto];
        assert_eq!(trucos(leer("", "", &[]).unwrap()), [false; 3]);
        let fichero = "godMode = 1\nAllWeapons = 1\nnoReload = 1";
        assert_eq!(trucos(leer(fichero, "", &[]).unwrap()), [true; 3]);
        let fichero = "godmode = 1\nallWeapons = 0\nnoreload = 1";
        assert_eq!(trucos(leer(fichero, "", &[]).unwrap()), [true, false, true]);
        assert!(leer("godMode = 2", "", &[]).is_err());
    }

    #[test]
    fn cada_tipo_de_enemigo_tiene_sus_parametros() {
        let fichero = "tanques = 1\nortoedros = 2\nlentitud-helicopteros = 30\n\
                       dano-cazas = 5\ncolor-ortoedros = 010203";
        let c = leer(fichero, "", &[]).unwrap().clases;
        assert_eq!((c[1].cuantos, c[3].cuantos), (1, 2));
        assert_eq!((c[0].lentitud, c[2].dano, c[3].color), (30.0, 5, 0x010203));
        assert!(leer("plantilla = a.txt,,b.txt", "", &[]).is_err());
        assert!(leer("x-tanques = 1", "", &[]).is_err());
    }

    #[test]
    fn dice_donde_esta_el_error() {
        assert!(
            leer("\nvelocidad = 99", "", &[])
                .unwrap_err()
                .contains("línea 2")
        );
        assert!(
            leer("plantilla = m", "1,1\ncolor = x", &[])
                .unwrap_err()
                .contains("m, línea 2")
        );
        for args in [
            &["--velocidad"][..],
            &["hola"],
            &["--nada", "1"],
            &["--velocidad", "NaN"],
        ] {
            assert!(leer("", "", args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn lo_que_trae_el_programa_es_valido() {
        let fichero = include_str!("../ultrawing.conf");
        let mut solo_fichero = Config::default();
        solo_fichero.aplicar_fichero(fichero).unwrap();
        // El .conf trae los mismos valores que el programa, salvo los mapas.
        let programa = Config {
            mapas: solo_fichero.mapas.clone(),
            ..Config::default()
        };
        assert_eq!(format!("{solo_fichero:?}"), format!("{programa:?}"));
    }
}
