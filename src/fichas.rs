//! La ficha de cada nave y de cada mecha del jugador: lo que corre, lo que aguanta, las armas que lleva y lo que hace cada una.

use crate::armas::{ARMAS, AUXILIARES, Arma, Auxiliar};
use crate::config::{color, llano, nombre_de_color, numero};
use crate::disenos::DISENOS;
use crate::mecha::pilotables::COLORES;
use crate::nave::Modelo;

/// Lo que hace un arma de las que no son el Blaster ni las bombas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dotacion {
    /// El de cada proyectil.
    pub dano: usize,
    /// Los disparos que caben en su barra.
    pub maximo: usize,
}

/// El arma auxiliar que gasta los escudos.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rompescudos {
    /// Los puntos de escudo que quita cada impacto.
    pub dano: usize,
    pub cadencia: f32,
    /// Los disparos que caben en su barra.
    pub maximo: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ficha {
    /// Huecos por segundo.
    pub velocidad: f32,
    /// El daño que aguanta antes de quedarse sin placas.
    pub vida: usize,
    /// Lo que para de cada golpe, en tanto por ciento.
    pub blindaje: f32,
    /// Los puntos que aguanta su escudo, y los que recupera por segundo.
    pub escudo: usize,
    pub regeneracion: f32,
    /// El daño de cada disparo normal, y los que hace por segundo mientras haya energía.
    pub dano: usize,
    pub cadencia: f32,
    /// Las que lleva, en el orden de sus teclas, y las auxiliares, que dispara con el botón derecho.
    pub principales: [Option<Arma>; HUECOS],
    pub auxiliares: Auxiliares,
    pub rompescudos: Rompescudos,
    /// El tiro rápido, el tridente y el cañón, en el orden de sus huecos.
    pub armas: [Dotacion; 3],
    /// Las que caben, y el daño que hace cada una.
    pub bombas: usize,
    pub dano_bombas: usize,
    /// Los que caben en la barra del Blaster, y cuánto más despacio se recarga, en tanto por ciento.
    pub disparos: usize,
    pub recarga_lenta: f32,
    /// Lo mismo, de las demás armas, las auxiliares también.
    pub recarga_lenta_armas: f32,
    /// Los disparos por segundo de las demás.
    pub cadencia_rapida: f32,
    pub cadencia_tridente: f32,
    pub cadencia_canon: f32,
    /// Si de cada cañón sale el daño entero, o se lo reparten.
    pub dano_entero: bool,
    /// Las que tira por segundo, y hasta dónde llegan, en veces lo que mide un mecha.
    pub cadencia_bombas: f32,
    pub alcance_bombas: f32,
    /// El ralentizador: los que caben, los que dispara por segundo, lo que frenan y los segundos que duran.
    pub ralentizadores: usize,
    pub cadencia_ralentizador: f32,
    pub freno_enemigos: f32,
    pub tiempo_freno_enemigos: f32,
    /// Las de cada nivel, y los segundos que nadie la ve al aparecer.
    pub vidas: usize,
    pub proteccion: f32,
    /// Lo que le cuesta un choque, las chispas que saltan, en tanto por ciento, y lo que la aparta.
    pub dano_choque: usize,
    pub chispas_choque: f32,
    pub empuje: f32,
    /// Los segundos sin daño para empezar a recuperarse, y los que tarda cada punto.
    pub espera_curacion: f32,
    pub ritmo_curacion: f32,
    /// Los segundos que dura su estela.
    pub estela: f32,
    /// Los segundos que dura el turbo, lo que corre con él, y lo que tarda en volver cada segundo.
    pub turbo: f32,
    pub velocidad_turbo: f32,
    pub recarga_turbo: f32,
    /// De un mecha: los huecos que sube como mucho con los repulsores.
    pub salto: f32,
    /// El de la barra del turbo, y los de los disparos.
    pub color_turbo: u32,
    pub color_ralentizador: u32,
    pub color_rompescudos: u32,
    pub color_disparos: u32,
    /// El general, el de las aristas y, de ellas, su ancho y su luz: en milésimas de la nave y en tanto por ciento.
    pub color: u32,
    pub color_aristas: u32,
    pub ancho_aristas: f32,
    pub brillo_aristas: f32,
}

/// Las armas principales que caben en una nave.
pub const HUECOS: usize = 3;
/// Y las auxiliares, también en las de los enemigos.
pub const HUECOS_AUXILIARES: usize = 2;
pub type Auxiliares = [Option<Auxiliar>; HUECOS_AUXILIARES];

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

/// Los que en las versiones de antes eran de todas las naves a la vez, como se llaman ahora en cada una y lo que valían
/// de fábrica. Siguen valiendo para todas.
pub const DE_LA_FLOTA: [(&str, &str, &str); 28] = [
    ("disparos", "disparos", "5"),
    ("recarga-lenta", "recarga-lenta", "20"),
    ("recarga-lenta-armas", "recarga-lenta-armas", "90"),
    ("cadencia-rapida", "cadencia-rapida", "10"),
    ("cadencia-tridente", "cadencia-tridente", "3"),
    ("cadencia-canon", "cadencia-canon", "1"),
    ("dano-entero", "dano-entero", "0"),
    ("cadencia-bombas", "cadencia-bombas", "1"),
    ("alcance-bombas", "alcance-bombas", "1.5"),
    ("ralentizadores", "ralentizadores", "5"),
    ("cadencia-ralentizador", "cadencia-ralentizador", "3"),
    ("freno-enemigos", "freno-enemigos", "30"),
    ("tiempo-freno-enemigos", "tiempo-freno-enemigos", "3.5"),
    ("vidas", "vidas", "3"),
    ("escudo", "proteccion", "3"),
    ("dano-choque", "dano-choque", "1"),
    ("chispas-choque", "chispas-choque", "100"),
    ("empuje", "empuje", "1"),
    ("espera-curacion", "espera-curacion", "5"),
    ("ritmo-curacion", "ritmo-curacion", "2"),
    ("estela", "estela", "0.65"),
    ("turbo", "turbo", "4"),
    ("velocidad-turbo", "velocidad-turbo", "200"),
    ("recarga-turbo", "recarga-turbo", "1.4"),
    ("color-turbo", "color-turbo", "189E4E"),
    ("color-ralentizador", "color-ralentizador", "BC9CFF"),
    ("color-rompescudos", "color-rompescudos", "FF5FA8"),
    ("color", "color-disparos", "verde"),
];

impl Ficha {
    /// Con la que viene el juego.
    pub const fn de_fabrica(modelo: Modelo) -> Self {
        const fn arma([dano, maximo]: [usize; 2]) -> Dotacion {
            Dotacion { dano, maximo }
        }
        // Las de las que no la llevan de serie, para cuando se les ponga en un hueco.
        const RAPIDA: [usize; 2] = [2, 200];
        const TRIDENTE: [usize; 2] = [2, 100];
        const CANON: [usize; 2] = [20, 20];
        let otras = match modelo {
            Modelo::Arrow => [Arma::Rapida, Arma::Canon],
            Modelo::Claw => [Arma::Rapida, Arma::Bombas],
            Modelo::Gunner => [Arma::Tridente, Arma::Canon],
            Modelo::Falcon => [Arma::Tridente, Arma::Bombas],
            Modelo::Kross => [Arma::Rapida, Arma::Tridente],
            Modelo::Harpoon | Modelo::FlatWing => [Arma::Canon, Arma::Bombas],
            // El arma del brazo, y los cañones de los hombros.
            Modelo::Bullhorn | Modelo::Warden => [Arma::Rapida, Arma::Canon],
            Modelo::Bruiser => [Arma::Tridente, Arma::Canon],
            Modelo::Rampart => [Arma::Canon, Arma::Bombas],
        };
        let ([velocidad, blindaje], vida, (dano, cadencia), armas, [bombas, dano_bombas]) =
            match modelo {
                Modelo::Arrow => (
                    [5.0, 0.0],
                    20,
                    (2, 3.0),
                    [[2, 200], [2, 100], [20, 20]],
                    [5, 5],
                ),
                Modelo::Claw => (
                    [5.25, 20.0],
                    24,
                    (2, 5.0),
                    [[2, 300], [2, 60], CANON],
                    [3, 5],
                ),
                Modelo::Gunner => (
                    [4.0, 25.0],
                    26,
                    (2, 2.5),
                    [RAPIDA, [2, 120], [30, 40]],
                    [10, 6],
                ),
                Modelo::Harpoon => (
                    [6.25, 0.0],
                    14,
                    (4, 2.5),
                    [RAPIDA, TRIDENTE, [25, 25]],
                    [2, 5],
                ),
                Modelo::Falcon => (
                    [4.5, 40.0],
                    30,
                    (2, 3.0),
                    [[2, 150], [2, 80], CANON],
                    [6, 5],
                ),
                Modelo::Kross => (
                    [5.25, 10.0],
                    18,
                    (2, 3.5),
                    [[2, 200], [3, 150], CANON],
                    [4, 5],
                ),
                Modelo::FlatWing => (
                    [5.5, 0.0],
                    16,
                    (2, 3.0),
                    [[2, 150], TRIDENTE, [20, 10]],
                    [12, 7],
                ),
                Modelo::Bullhorn => (
                    [3.5, 30.0],
                    32,
                    (3, 4.0),
                    [[2, 400], TRIDENTE, [25, 20]],
                    [4, 6],
                ),
                Modelo::Bruiser => (
                    [4.0, 20.0],
                    28,
                    (3, 4.0),
                    [RAPIDA, [3, 140], [22, 25]],
                    [4, 5],
                ),
                Modelo::Rampart => (
                    [3.0, 45.0],
                    40,
                    (6, 2.0),
                    [RAPIDA, TRIDENTE, [32, 30]],
                    [8, 8],
                ),
                Modelo::Warden => (
                    [4.5, 10.0],
                    24,
                    (3, 3.5),
                    [[2, 250], TRIDENTE, [20, 30]],
                    [6, 6],
                ),
            };
        let [rapida, tridente, canon] = armas;
        let (color, color_aristas, ancho_aristas, brillo_aristas) = match modelo.mecha() {
            Some(cual) => (COLORES[cual][0], COLORES[cual][1], 2.2, 90.0),
            None => {
                let d = DISENOS[modelo as usize];
                (d.color, d.color_aristas, d.ancho_aristas, d.brillo_aristas)
            }
        };
        let salto = match modelo {
            Modelo::Bruiser => 10.0,
            Modelo::Rampart => 8.5,
            Modelo::Warden => 11.0,
            _ => 9.0,
        };
        Self {
            velocidad,
            vida,
            blindaje,
            escudo: 10,
            regeneracion: 0.5,
            dano,
            cadencia,
            principales: [Some(Arma::Normal), Some(otras[0]), Some(otras[1])],
            auxiliares: [Some(Auxiliar::Rompescudos), Some(Auxiliar::Ralentizador)],
            rompescudos: Rompescudos {
                dano: 2,
                cadencia: 3.0,
                maximo: 10,
            },
            armas: [arma(rapida), arma(tridente), arma(canon)],
            bombas,
            dano_bombas,
            disparos: 5,
            recarga_lenta: 20.0,
            recarga_lenta_armas: 90.0,
            cadencia_rapida: 10.0,
            cadencia_tridente: 3.0,
            cadencia_canon: 1.0,
            dano_entero: false,
            cadencia_bombas: 1.0,
            alcance_bombas: 1.5,
            ralentizadores: 5,
            cadencia_ralentizador: 3.0,
            freno_enemigos: 30.0,
            tiempo_freno_enemigos: 3.5,
            vidas: 3,
            proteccion: 3.0,
            dano_choque: 1,
            chispas_choque: 100.0,
            empuje: 1.0,
            espera_curacion: 5.0,
            ritmo_curacion: 2.0,
            estela: 0.65,
            turbo: 4.0,
            velocidad_turbo: 200.0,
            recarga_turbo: 1.4,
            salto,
            color_turbo: 0x189E4E,
            color_ralentizador: 0xBC9CFF,
            color_rompescudos: 0xFF5FA8,
            color_disparos: 0x35E07A,
            color,
            color_aristas,
            ancho_aristas,
            brillo_aristas,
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
            "escudo" => self.escudo.to_string(),
            "regeneracion" => self.regeneracion.to_string(),
            "auxiliares" => escribir_auxiliares(&self.auxiliares),
            "dano-rompescudos" => self.rompescudos.dano.to_string(),
            "cadencia-rompescudos" => self.rompescudos.cadencia.to_string(),
            "maximo-rompescudos" => self.rompescudos.maximo.to_string(),
            "bombas" => self.bombas.to_string(),
            "dano-bombas" => self.dano_bombas.to_string(),
            "disparos" => self.disparos.to_string(),
            "recarga-lenta" => self.recarga_lenta.to_string(),
            "recarga-lenta-armas" => self.recarga_lenta_armas.to_string(),
            "cadencia-rapida" => self.cadencia_rapida.to_string(),
            "cadencia-tridente" => self.cadencia_tridente.to_string(),
            "cadencia-canon" => self.cadencia_canon.to_string(),
            "dano-entero" => (self.dano_entero as u8).to_string(),
            "cadencia-bombas" => self.cadencia_bombas.to_string(),
            "alcance-bombas" => self.alcance_bombas.to_string(),
            "ralentizadores" => self.ralentizadores.to_string(),
            "cadencia-ralentizador" => self.cadencia_ralentizador.to_string(),
            "freno-enemigos" => self.freno_enemigos.to_string(),
            "tiempo-freno-enemigos" => self.tiempo_freno_enemigos.to_string(),
            "vidas" => self.vidas.to_string(),
            "proteccion" => self.proteccion.to_string(),
            "dano-choque" => self.dano_choque.to_string(),
            "chispas-choque" => self.chispas_choque.to_string(),
            "empuje" => self.empuje.to_string(),
            "espera-curacion" => self.espera_curacion.to_string(),
            "ritmo-curacion" => self.ritmo_curacion.to_string(),
            "estela" => self.estela.to_string(),
            "turbo" => self.turbo.to_string(),
            "velocidad-turbo" => self.velocidad_turbo.to_string(),
            "recarga-turbo" => self.recarga_turbo.to_string(),
            "salto" => self.salto.to_string(),
            "color-turbo" => nombre_de_color(self.color_turbo),
            "color-ralentizador" => nombre_de_color(self.color_ralentizador),
            "color-rompescudos" => nombre_de_color(self.color_rompescudos),
            "color-disparos" => nombre_de_color(self.color_disparos),
            "color" => nombre_de_color(self.color),
            "color-aristas" => nombre_de_color(self.color_aristas),
            "ancho-aristas" => self.ancho_aristas.to_string(),
            "brillo-aristas" => self.brillo_aristas.to_string(),
            _ => {
                let (prefijo, clave) = que.split_once('-')?;
                let arma = &self.armas[CLAVES.iter().position(|c| *c == clave)?];
                match prefijo {
                    "dano" => arma.dano.to_string(),
                    "maximo" => arma.maximo.to_string(),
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
            "escudo" => self.escudo = numero(nombre, valor, 0..=200)?,
            "regeneracion" => self.regeneracion = numero(nombre, valor, 0.0..=50.0)?,
            "auxiliares" => self.auxiliares = leer_auxiliares(nombre, valor)?,
            "dano-rompescudos" => self.rompescudos.dano = numero(nombre, valor, 1..=50)?,
            "cadencia-rompescudos" => {
                self.rompescudos.cadencia = numero(nombre, valor, 0.2..=20.0)?;
            }
            "maximo-rompescudos" => self.rompescudos.maximo = numero(nombre, valor, 1..=99)?,
            // Cuando solo había un hueco: el segundo.
            "auxiliar" => {
                let suyas = leer_auxiliares(nombre, valor)?;
                self.auxiliares = [Some(Auxiliar::Rompescudos), suyas[0]];
            }
            "bombas" => self.bombas = numero(nombre, valor, 1..=99)?,
            "dano-bombas" => self.dano_bombas = numero(nombre, valor, 1..=100)?,
            "disparos" => self.disparos = numero(nombre, valor, 1..=20)?,
            "recarga-lenta" => self.recarga_lenta = numero(nombre, valor, 0.0..=95.0)?,
            "recarga-lenta-armas" => self.recarga_lenta_armas = numero(nombre, valor, 0.0..=99.0)?,
            "cadencia-rapida" => self.cadencia_rapida = numero(nombre, valor, 0.5..=20.0)?,
            "cadencia-tridente" => self.cadencia_tridente = numero(nombre, valor, 0.5..=20.0)?,
            "cadencia-canon" => self.cadencia_canon = numero(nombre, valor, 0.2..=20.0)?,
            "dano-entero" => self.dano_entero = numero(nombre, valor, 0..=1)? == 1,
            "cadencia-bombas" => self.cadencia_bombas = numero(nombre, valor, 0.2..=20.0)?,
            "alcance-bombas" => self.alcance_bombas = numero(nombre, valor, 0.5..=10.0)?,
            "ralentizadores" => self.ralentizadores = numero(nombre, valor, 1..=99)?,
            "cadencia-ralentizador" => {
                self.cadencia_ralentizador = numero(nombre, valor, 0.2..=20.0)?
            }
            "freno-enemigos" => self.freno_enemigos = numero(nombre, valor, 0.0..=100.0)?,
            "tiempo-freno-enemigos" => {
                self.tiempo_freno_enemigos = numero(nombre, valor, 0.1..=60.0)?
            }
            "vidas" => self.vidas = numero(nombre, valor, 1..=99)?,
            "proteccion" => self.proteccion = numero(nombre, valor, 0.0..=30.0)?,
            "dano-choque" => self.dano_choque = numero(nombre, valor, 0..=20)?,
            "chispas-choque" => self.chispas_choque = numero(nombre, valor, 0.0..=300.0)?,
            "empuje" => self.empuje = numero(nombre, valor, 0.0..=5.0)?,
            "espera-curacion" => self.espera_curacion = numero(nombre, valor, 0.0..=600.0)?,
            "ritmo-curacion" => self.ritmo_curacion = numero(nombre, valor, 0.1..=600.0)?,
            "estela" => self.estela = numero(nombre, valor, 0.0..=3.0)?,
            "turbo" => self.turbo = numero(nombre, valor, 0.0..=30.0)?,
            "velocidad-turbo" => self.velocidad_turbo = numero(nombre, valor, 100.0..=300.0)?,
            "recarga-turbo" => self.recarga_turbo = numero(nombre, valor, 0.0..=20.0)?,
            "salto" => self.salto = numero(nombre, valor, 1.0..=20.0)?,
            "color-turbo" => self.color_turbo = color(valor)?,
            "color-ralentizador" => self.color_ralentizador = color(valor)?,
            "color-rompescudos" => self.color_rompescudos = color(valor)?,
            "color-disparos" => self.color_disparos = color(valor)?,
            "color" => self.color = color(valor)?,
            "color-aristas" => self.color_aristas = color(valor)?,
            "ancho-aristas" => self.ancho_aristas = numero(nombre, valor, 0.0..=12.0)?,
            "brillo-aristas" => self.brillo_aristas = numero(nombre, valor, 0.0..=200.0)?,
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
            _ => {
                return match DE_LA_FLOTA.iter().find(|(antes, ..)| *antes == nombre) {
                    Some((_, ahora, _)) => self.aplicar(ahora, nombre, valor),
                    None => Ok(false),
                };
            }
        }
        Ok(true)
    }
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
    if huecos == [None; HUECOS] {
        return Err(format!("'{nombre}' necesita alguna arma: '{valor}'"));
    }
    Ok(huecos)
}

/// Las auxiliares, como van en el fichero: "Rompescudos, Ninguna".
pub fn escribir_auxiliares(huecos: &Auxiliares) -> String {
    huecos
        .map(|h| h.map_or(NADA, Auxiliar::en_fichero))
        .join(", ")
}

pub fn leer_auxiliares(nombre: &str, valor: &str) -> Result<Auxiliares, String> {
    let mut huecos = [None; HUECOS_AUXILIARES];
    for (i, suya) in valor.split(',').map(|v| llano(v.trim())).enumerate() {
        if i >= HUECOS_AUXILIARES {
            return Err(format!(
                "en '{nombre}' caben {HUECOS_AUXILIARES} armas: '{valor}'"
            ));
        }
        if suya == llano(NADA) {
            continue;
        }
        let Some(cual) = (AUXILIARES.into_iter()).find(|a| llano(a.en_fichero()) == suya) else {
            let todas = AUXILIARES.map(Auxiliar::en_fichero).join(", ");
            return Err(format!("'{nombre}' lleva {todas} o {NADA}: '{valor}'"));
        };
        if huecos.contains(&Some(cual)) {
            return Err(format!("en '{nombre}' hay un arma repetida: '{valor}'"));
        }
        huecos[i] = Some(cual);
    }
    Ok(huecos)
}

/// El arma principal de un enemigo. Bombas no llevan.
pub fn leer_principal(nombre: &str, valor: &str) -> Result<Option<Arma>, String> {
    let suya = llano(valor);
    if suya == llano(NADA) {
        return Ok(None);
    }
    let vale = |a: &Arma| *a != Arma::Bombas && llano(a.en_fichero()) == suya;
    let arma = ARMAS.into_iter().find(vale);
    arma.map(Some).ok_or_else(|| {
        format!("'{nombre}' es Blaster, Rapida, Tridente, Canon o {NADA}: '{valor}'")
    })
}

pub fn escribir_principal(arma: Option<Arma>) -> String {
    arma.map_or(NADA, Arma::en_fichero).to_owned()
}

/// Pone algo en un hueco. Si ya estaba en otro, se cambia por lo que hubiera.
pub fn colocar<T: Copy + PartialEq, const N: usize>(
    mut huecos: [Option<T>; N],
    hueco: usize,
    que: T,
) -> [Option<T>; N] {
    if let Some(antes) = huecos.iter().position(|h| *h == Some(que)) {
        huecos[antes] = huecos[hueco];
    }
    huecos[hueco] = Some(que);
    huecos
}

/// Lo mismo, o lo deja vacío si no hay nada que poner.
pub fn colocar_o_quitar<T: Copy + PartialEq, const N: usize>(
    mut huecos: [Option<T>; N],
    hueco: usize,
    que: Option<T>,
) -> [Option<T>; N] {
    match que {
        Some(que) => colocar(huecos, hueco, que),
        None => {
            huecos[hueco] = None;
            huecos
        }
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
            let mut ficha = Ficha::de_fabrica(Modelo::Arrow);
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
