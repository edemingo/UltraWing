//! Parámetros del juego: del programa, del fichero, del mapa y de la línea de comandos.

use crate::aerodeslizador;
use crate::armas::{ARMAS, Arma, Auxiliar};
use crate::capitales::{CAPITALES, Capital};
use crate::caza;
use crate::construcciones::{EN_EL_CASCO, EN_LA_CUBIERTA};
use crate::corbetas;
use crate::corbetas::Propios;
use crate::corbetas::modelos::{
    CANONES, CUPULAS, LANZADERAS, LATERALES, MODELOS as MODELOS_DE_CORBETA, Modelo as Corbeta,
};
use crate::danos::Danos;
use crate::enemigos::{TIPOS, Tipo};
use crate::escena::rgb;
use crate::escena::{APERTURA_MAX, APERTURA_MIN};
use crate::fichas::{self, Auxiliares, CLAVES, DE_LA_FLOTA, DE_TODAS, Ficha};
use crate::idioma::Idioma;
use crate::mates::{Azar, V3, por};
use crate::nave::{Modelo, TODOS};
use crate::supercorbeta;
use crate::tablero::Cuadro;
use crate::torre::PUESTOS;
use crate::torre::cohetes::SALVA;
use crate::ventanas::{ESTILOS, Estilo, MEZCLADAS, Ventanas};
use crate::viaje::{DE_LOS_MECHAS, ESCENAS, Escena};
use std::fmt::Display;
use std::ops::RangeInclusive;
use std::str::FromStr;

/// El de la configuración, sellado: lo lee y lo escribe `sellado`.
pub const FICHERO: &str = "ultrawing.dat";
/// El mismo como texto, con sus comentarios: de aquí sale la configuración de fábrica.
const DE_FABRICA: &str = include_str!("../ultrawing.conf");
/// El de una serie de niveles, dentro de su carpeta.
const FICHERO_SERIE: &str = "serie.conf";

const USO: &str = "\
Uso: ultrawing [--nombre valor]...
Los nombres están en el manual, MANUAL.md, y en lo que se exporta desde SETUP";

/// Lo que se escribe para que cada nivel tenga una nave capital distinta.
pub const VARIADAS: &str = "Variadas";
/// Y para que se sorteen en cada partida.
pub const ALEATORIA: &str = "Aleatoria";

/// Cómo se llama en el fichero un estilo de ventanas, o que vayan mezclados.
fn nombre_de_ventanas(estilo: Option<Estilo>) -> &'static str {
    estilo.map_or(MEZCLADAS, Estilo::nombre)
}

/// Cómo se cuenta la destrucción de una nave: siempre igual, o cada vez de una manera.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EscenaFinal {
    Aleatoria,
    Una(Escena),
}

impl EscenaFinal {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Aleatoria => ALEATORIA,
            Self::Una(escena) => escena.nombre(),
        }
    }
}

/// Qué nave capital tiene un nivel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eleccion {
    /// La que le toca por su puesto.
    Variadas,
    Aleatoria,
    Una(Capital),
}

impl Eleccion {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Variadas => VARIADAS,
            Self::Aleatoria => ALEATORIA,
            Self::Una(capital) => capital.nombre(),
        }
    }

    /// La del nivel de ese puesto, si no depende del sorteo.
    pub fn fija(self, nivel: usize) -> Option<Capital> {
        match self {
            Self::Variadas => Some(CAPITALES[nivel % CAPITALES.len()]),
            Self::Aleatoria => None,
            Self::Una(capital) => Some(capital),
        }
    }
}

/// Lo que dice un nivel y una nave capital puede cambiar: cuántos enemigos de cada clase y su multiplicador, y la
/// vida de los puntos y de las luces.
#[derive(Clone, Copy, Debug)]
pub struct DelNivel {
    clases: [(usize, f32); TIPOS.len()],
    vida_puntos: usize,
    vida_luces: usize,
}

pub const COLORES: [(&str, u32); 10] = [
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
    /// El arma principal, y las dos auxiliares.
    pub principal: Option<Arma>,
    pub auxiliares: Auxiliares,
    /// El daño de cada proyectil de cada arma principal, en el orden de `ARMAS`, y los puntos de escudo que
    /// quita su rompescudos.
    pub danos: [usize; 4],
    pub rompe: usize,
    /// El tanto por ciento de ese daño que hace de verdad, a la vida y al escudo. Solo se cambia en los mechas ligeros y en los
    /// tanques bípedos.
    pub fuerza: f32,
    /// De los tanques bípedos: el arma de la ráfaga que va entre dos disparos de la principal, los disparos que tiene y los
    /// segundos entre uno y otro.
    pub segunda: Option<Arma>,
    pub rafaga: usize,
    pub ritmo: f32,
    /// Los puntos que aguanta su escudo.
    pub escudo: usize,
    pub color: u32,
    /// Los que salen de cada cien que diga el nivel. A los ortoedros no les afecta.
    pub multiplicador: f32,
    /// Lo que aguanta cada cara: impactos en los ortoedros, y en los demás, las caras que
    /// habría perdido uno de dureza 1.
    pub dureza: usize,
    /// Huecos a los que ve, y segundos entre dos de sus disparos.
    pub vision: f32,
    pub espera: f32,
}

/// Lo que es de cada modelo de caza.
#[derive(Clone, Debug)]
pub struct DeCaza {
    /// De lo que tienen todos los enemigos no usa `cuantos` ni `multiplicador`, que son de los tres juntos, ni `dureza`.
    pub clase: Clase,
    /// Los que salen de este por cada uno de los otros: con 0, ninguno.
    pub proporcion: usize,
    /// Cuánto más lento es que el jugador al perseguirlo, en tanto por ciento.
    pub persecucion: f32,
    /// El daño que aguanta antes de quedarse sin placas, y lo que para de cada golpe, en tanto por ciento.
    pub vida: usize,
    pub blindaje: f32,
    /// Los puntos de escudo que recupera por segundo.
    pub regeneracion: f32,
    /// El color de su casco. El de `clase` es el de sus disparos, su luz en el suelo y su punto en el radar.
    pub casco: u32,
}

/// Con los que viene cada uno.
fn cazas_de_fabrica() -> [DeCaza; 3] {
    caza::MODELOS.map(|modelo| {
        // El Dagger, equilibrado; el Red Scorpion, lento y duro; y el Aguijón, rápido y frágil.
        let ([lentitud, persecucion, blindaje], [vida, escudo], (arma, dano, espera), casco) =
            match modelo {
                caza::Modelo::Dagger => (
                    [52.0, 10.0, 0.0],
                    [12, 10],
                    (Arma::Normal, 2, 3.0),
                    0xFF750D,
                ),
                caza::Modelo::RedScorpion => (
                    [58.0, 20.0, 20.0],
                    [18, 16],
                    (Arma::Canon, 2, 4.5),
                    0xFF3B30,
                ),
                caza::Modelo::Aguijon => {
                    ([44.0, 0.0, 0.0], [8, 6], (Arma::Rapida, 2, 1.5), 0xFFB317)
                }
            };
        DeCaza {
            clase: Clase {
                cuantos: 0,
                lentitud,
                principal: Some(arma),
                auxiliares: [Some(Auxiliar::Rompescudos), None],
                danos: [dano, 1, 1, 5],
                rompe: 2,
                fuerza: 100.0,
                segunda: None,
                rafaga: 1,
                ritmo: 0.15,
                escudo,
                color: 0xFF3B30,
                multiplicador: 100.0,
                dureza: 1,
                vision: 12.0,
                espera,
            },
            proporcion: 1,
            persecucion,
            vida,
            blindaje,
            regeneracion: 0.0,
            casco,
        }
    })
}

impl Clase {
    /// Lo que hay que escribir en el fichero de lo que tienen todos los enemigos.
    fn valor(&self, que: &str) -> Option<String> {
        Some(match que {
            "lentitud" => self.lentitud.to_string(),
            "dano" => self.danos[0].to_string(),
            "dano-rapida" => self.danos[1].to_string(),
            "dano-tridente" => self.danos[2].to_string(),
            "dano-canon" => self.danos[3].to_string(),
            "dano-rompescudos" => self.rompe.to_string(),
            "escudo" => self.escudo.to_string(),
            "arma" => fichas::escribir_principal(self.principal),
            "auxiliares" => fichas::escribir_auxiliares(&self.auxiliares),
            "espera" => self.espera.to_string(),
            "vision" => self.vision.to_string(),
            _ => return None,
        })
    }

    /// Pone uno de esos; `nombre` es el del fichero, y `lejos`, hasta dónde puede ver. Dice si es uno de ellos.
    fn aplicar(
        &mut self,
        que: &str,
        nombre: &str,
        valor: &str,
        lejos: f32,
    ) -> Result<bool, String> {
        match que {
            "lentitud" => self.lentitud = numero(nombre, valor, 0.0..=90.0)?,
            "dano" => self.danos[0] = numero(nombre, valor, 0..=20)?,
            "dano-rapida" => self.danos[1] = numero(nombre, valor, 0..=20)?,
            "dano-tridente" => self.danos[2] = numero(nombre, valor, 0..=20)?,
            "dano-canon" => self.danos[3] = numero(nombre, valor, 0..=50)?,
            "dano-rompescudos" => self.rompe = numero(nombre, valor, 1..=50)?,
            "escudo" => self.escudo = numero(nombre, valor, 0..=200)?,
            "arma" => self.principal = fichas::leer_principal(nombre, valor)?,
            "auxiliares" => self.auxiliares = fichas::leer_auxiliares(nombre, valor)?,
            "espera" => self.espera = numero(nombre, valor, 0.2..=60.0)?,
            "vision" => self.vision = numero(nombre, valor, 1.0..=lejos)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl DeCaza {
    /// Lo que hay que escribir en el fichero, sin el nombre del modelo.
    fn valor(&self, que: &str) -> Option<String> {
        Some(match que {
            "proporcion" => self.proporcion.to_string(),
            "lentitud-persecucion" => self.persecucion.to_string(),
            "vida" => self.vida.to_string(),
            "blindaje" => self.blindaje.to_string(),
            "regeneracion" => self.regeneracion.to_string(),
            "color" => nombre_de_color(self.casco),
            "color-disparos" => nombre_de_color(self.clase.color),
            _ => return self.clase.valor(que),
        })
    }

    fn aplicar(&mut self, que: &str, nombre: &str, valor: &str) -> Result<bool, String> {
        match que {
            "proporcion" => self.proporcion = numero(nombre, valor, 0..=10)?,
            "lentitud-persecucion" => self.persecucion = numero(nombre, valor, 0.0..=90.0)?,
            "vida" => self.vida = numero(nombre, valor, 1..=VIDA_DE_UN_CAZA)?,
            "blindaje" => self.blindaje = numero(nombre, valor, 0.0..=90.0)?,
            "regeneracion" => self.regeneracion = numero(nombre, valor, 0.0..=50.0)?,
            "color" => self.casco = color(valor)?,
            "color-disparos" => self.clase.color = color(valor)?,
            _ => return self.clase.aplicar(que, nombre, valor, 50.0),
        }
        Ok(true)
    }
}

impl Propios {
    /// Lo que hay que escribir en el fichero, sin el nombre del modelo.
    fn valor(&self, que: &str) -> Option<String> {
        Some(match que {
            "tamano" => self.tamano.to_string(),
            "velocidad" => self.velocidad.to_string(),
            "alcance" => self.alcance.to_string(),
            "vida" => self.vida.to_string(),
            "blindaje" => self.blindaje.to_string(),
            "escudo" => self.escudo.to_string(),
            "explosion" => self.explosion.to_string(),
            "trozos" => self.trozos.to_string(),
            "dano" => self.dano.to_string(),
            "dano-rompescudos" => self.rompe.to_string(),
            "cadencia" => self.cadencia.to_string(),
            "velocidad-disparos" => self.rapidez.to_string(),
            "correccion" => self.correccion.to_string(),
            "cohetes" => self.cohetes.to_string(),
            "dano-cohetes" => self.dano_cohetes.to_string(),
            "escudo-cohetes" => self.rompe_cohetes.to_string(),
            "ritmo-cohetes" => self.ritmo.to_string(),
            "recarga-cohetes" => self.recarga.to_string(),
            "velocidad-cohetes" => self.rapidez_cohetes.to_string(),
            "dano-torretas" => self.dano_torretas.to_string(),
            "escudo-torretas" => self.rompe_torretas.to_string(),
            "cadencia-torretas" => self.cadencia_torretas.to_string(),
            "giro-torretas" => self.giro_torretas.to_string(),
            "color" => nombre_de_color(self.color),
            "color-adorno" => nombre_de_color(self.color_adorno),
            "color-disparos" => nombre_de_color(self.color_disparos),
            "color-motores" => nombre_de_color(self.color_motores),
            "canones" => self.canones.to_string(),
            "lanzaderas" => self.lanzaderas.to_string(),
            "torretas" => self.torretas.to_string(),
            "cupulas" => self.cupulas.to_string(),
            _ => return None,
        })
    }

    /// Pone uno de sus parámetros; `nombre` es el del fichero. Dice si es uno de ellos.
    fn aplicar(&mut self, que: &str, nombre: &str, valor: &str) -> Result<bool, String> {
        match que {
            "tamano" => self.tamano = numero(nombre, valor, 2.0..=20.0)?,
            "velocidad" => self.velocidad = numero(nombre, valor, 1.0..=20.0)?,
            "alcance" => self.alcance = numero(nombre, valor, 20.0..=200.0)?,
            "vida" => self.vida = numero(nombre, valor, 1..=1000)?,
            "blindaje" => self.blindaje = numero(nombre, valor, 0.0..=90.0)?,
            "escudo" => self.escudo = numero(nombre, valor, 0..=1000)?,
            "explosion" => self.explosion = numero(nombre, valor, 1.0..=30.0)?,
            "trozos" => self.trozos = numero(nombre, valor, 0..=200)?,
            "dano" => self.dano = numero(nombre, valor, 0..=50)?,
            "dano-rompescudos" => self.rompe = numero(nombre, valor, 0..=50)?,
            "cadencia" => self.cadencia = numero(nombre, valor, 0.1..=10.0)?,
            "velocidad-disparos" => self.rapidez = numero(nombre, valor, 5.0..=60.0)?,
            "correccion" => self.correccion = numero(nombre, valor, 0.0..=100.0)?,
            "cohetes" => self.cohetes = numero(nombre, valor, 0..=corbetas::TUBOS)?,
            "dano-cohetes" => self.dano_cohetes = numero(nombre, valor, 0..=50)?,
            "escudo-cohetes" => self.rompe_cohetes = numero(nombre, valor, 0..=50)?,
            "ritmo-cohetes" => self.ritmo = numero(nombre, valor, 0.05..=2.0)?,
            "recarga-cohetes" => self.recarga = numero(nombre, valor, 0.5..=60.0)?,
            "velocidad-cohetes" => self.rapidez_cohetes = numero(nombre, valor, 2.0..=40.0)?,
            "dano-torretas" => self.dano_torretas = numero(nombre, valor, 0..=50)?,
            "escudo-torretas" => self.rompe_torretas = numero(nombre, valor, 0..=50)?,
            "cadencia-torretas" => self.cadencia_torretas = numero(nombre, valor, 0.1..=10.0)?,
            "giro-torretas" => self.giro_torretas = numero(nombre, valor, 10.0..=360.0)?,
            "color" => self.color = color(valor)?,
            "color-adorno" => self.color_adorno = color(valor)?,
            "color-disparos" => self.color_disparos = color(valor)?,
            "color-motores" => self.color_motores = color(valor)?,
            "canones" => self.canones = numero(nombre, valor, 0..=CANONES)?,
            "lanzaderas" => self.lanzaderas = numero(nombre, valor, 0..=LANZADERAS)?,
            "torretas" => self.torretas = numero(nombre, valor, 0..=LATERALES)?,
            "cupulas" => self.cupulas = numero(nombre, valor, 0..=CUPULAS)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// La vida más grande que puede tener un caza: la que daba la mayor dureza de antes a sus doce placas.
const VIDA_DE_UN_CAZA: usize = 50 * caza::piezas::PLACAS;

/// Lo que es solo de las torres de cohetes.
#[derive(Clone, Copy, Debug)]
pub struct Cohetes {
    /// Huecos a los que lanzan, y segundos que aún pueden hacerlo cuando el jugador las deja atrás.
    pub alcance: f32,
    pub atras: f32,
    /// Las que hay por el casco, además de las de la cubierta.
    pub fuera: usize,
    /// El daño que aguanta la caja de los tubos.
    pub vida_caja: usize,
    /// Los cohetes de una salva, y los segundos entre dos de ellos.
    pub salva: usize,
    pub ritmo: f32,
    /// Huecos por segundo de un cohete.
    pub velocidad: f32,
    /// Lo que se adelantan a lo que va a hacer el jugador, en tanto por ciento.
    pub correccion: f32,
    /// Los huecos a los que tiene que pasar de un cohete un disparo del jugador para derribarlo. También los de las
    /// corbetas. Con 0 no se pueden derribar.
    pub margen: f32,
    /// Las veces que son mayores que la de un mecha sus explosiones, y los trozos que saltan.
    pub explosion: f32,
    pub trozos: usize,
    pub explosion_caja: f32,
    pub trozos_caja: usize,
}

/// Los mechas que no son los de siempre.
const OTROS_MECHAS: [Tipo; 3] = [Tipo::Ligero, Tipo::Bipedo, Tipo::Acorazado];

/// Cómo se mueve un mecha, y cuántos andan por el casco.
#[derive(Clone, Copy, Debug)]
pub struct DeMecha {
    /// De cada cien, los que andan por los costados y la panza de la nave.
    pub fuera: f32,
    /// Radio de la zona que vigila.
    pub zona: f32,
    /// Huecos por segundo a los que trepa; hasta dónde llegan sus saltos y cuánto suben; y los segundos entre dos
    /// maniobras, más o menos. Con 0, no trepa o no salta.
    pub trepa: f32,
    pub salto: f32,
    pub alto_salto: f32,
    pub maniobra: f32,
}

impl DeMecha {
    fn valor(&self, que: &str) -> Option<f32> {
        Some(match que {
            "fuera" => self.fuera,
            "zona" => self.zona,
            "trepa" => self.trepa,
            "salto" => self.salto,
            "alto-salto" => self.alto_salto,
            "maniobra" => self.maniobra,
            _ => return None,
        })
    }

    fn aplicar(&mut self, que: &str, nombre: &str, valor: &str) -> Result<bool, String> {
        let (suyo, limites) = match que {
            "fuera" => (&mut self.fuera, 0.0..=100.0),
            "zona" => (&mut self.zona, 1.0..=20.0),
            "trepa" => (&mut self.trepa, 0.0..=8.0),
            "salto" => (&mut self.salto, 0.0..=15.0),
            "alto-salto" => (&mut self.alto_salto, 0.0..=10.0),
            "maniobra" => (&mut self.maniobra, 1.0..=60.0),
            _ => return Ok(false),
        };
        *suyo = numero(nombre, valor, limites)?;
        Ok(true)
    }
}

/// De qué habla un parámetro de un mecha: "trepa", "fuera"... El nombre va delante en el último.
fn de_un_mecha(nombre: &str, tipo: Tipo) -> Option<&str> {
    let suyo = tipo.nombre();
    let delante = || nombre.strip_prefix(suyo)?.strip_prefix('-');
    let detras = || nombre.strip_suffix(suyo)?.strip_suffix('-');
    delante().or_else(detras)
}

/// Lo que se puede cambiar de cada nave capital. Lo que no se dice es lo que diga el nivel.
#[derive(Clone, Copy, Default, Debug)]
pub struct Rasgos {
    /// Los enemigos de cada tipo que la defienden.
    pub cuantos: [Option<usize>; TIPOS.len()],
    /// El daño que aguantan cada punto estratégico y cada luz del puente.
    pub vida_puntos: Option<usize>,
    pub vida_luces: Option<usize>,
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
    /// Los que se ponen al azar, cada uno con su túnel.
    pub edificios: usize,
    /// Si se ponen los obstáculos bajos, los del mapa y los que salen al azar.
    pub con_obstaculos: bool,
    /// Si ocupa toda la pantalla. Si no, la ventana sale maximizada.
    pub pantalla_completa: bool,
    /// El de todo lo que se lee en el juego.
    pub idioma: Idioma,
    pub altura_muros: f32,
    /// En veces lo que mide la nave.
    pub altura_bloques: f32,
    pub altura_obstaculos: f32,
    pub dianas: usize,
    /// Los huecos por segundo de los que sale lo que corre cada enemigo.
    pub velocidad_enemigos: f32,
    pub sensibilidad: f32,
    /// Del sonido, de 0 a 100.
    pub volumen: f32,
    /// Grados que se ven en vertical al empezar; la rueda los cambia.
    pub apertura: f32,
    pub ancho: f32,
    pub alto: f32,
    /// El de los bordes, los títulos y los botones de los menús.
    pub color_menus: u32,
    pub color_suelo: u32,
    pub color_cielo: u32,
    pub color_muros: u32,
    /// Las aristas de los muros y de los edificios.
    pub color_aristas: u32,
    /// La nave que lleva el tablero, y las estrellas que hay alrededor.
    pub color_casco: u32,
    /// Si hay que destruir los puntos estratégicos y el puente, el daño que aguantan y su color.
    pub objetivos: bool,
    /// Si se puede volar alrededor de toda la nave capital, y los huecos que hay desde ella hasta el límite.
    /// Si la cubierta lleva los muros y los edificios del mapa, y si no, las construcciones que tiene en ella y en el
    /// resto del casco.
    pub laberinto: bool,
    pub construcciones: usize,
    pub construcciones_casco: usize,
    /// Si la cubierta lleva los hangares de los que salen los enemigos que reponen a los eliminados: cada cuántos
    /// segundos, por debajo de qué tanto por ciento empiezan, el color de su puerta, lo que aguantan y su explosión.
    pub hangares: bool,
    pub reponer_cada: f32,
    pub reponer_desde: f32,
    pub color_hangares: u32,
    /// Los de los cascos de los aerodeslizadores.
    pub color_cobra: u32,
    pub color_libelula: u32,
    pub escudo_hangares: usize,
    pub vida_hangares: usize,
    pub explosion_hangares: f32,
    pub trozos_hangares: usize,
    pub corbetas: corbetas::Ajustes,
    pub vuelo_libre: bool,
    pub margen_vuelo: f32,
    /// Si por fuera de la cubierta el casco es siempre abajo, y los grados por segundo que se gira como mucho al pasar
    /// de una cara a otra.
    pub gravedad_casco: bool,
    pub giro_gravedad: f32,
    /// Lo que hay por fuera: los objetivos pegados al casco, las torres de los costados y, de cada cien cazas, los
    /// que lo defienden.
    pub puntos_fuera: usize,
    pub torres_fuera: usize,
    pub cazas_fuera: f32,
    pub aerodeslizadores_fuera: f32,
    pub mechas_fuera: f32,
    pub vida_puntos: usize,
    pub vida_luces: usize,
    /// Lo que se ha pedido, y más abajo, la que ha salido.
    pub nave_capital: Eleccion,
    /// Lo que decía el nivel antes de ponerle su nave capital.
    pub del_nivel: Option<DelNivel>,
    /// La del nivel de esta configuración.
    pub capital: Capital,
    pub rasgos: [Rasgos; 5],
    /// Al estallar un punto: las veces que es mayor que un mecha, lo que se rompe de su columna, en tanto
    /// por ciento desde arriba, y los trozos que saltan.
    pub explosion_puntos: f32,
    pub rotura_puntos: f32,
    pub trozos_puntos: usize,
    pub color_objetivos: u32,
    /// La combustión de los motores: la de la nave, la de los enemigos y la de los enemigos rojos.
    pub color_motores: u32,
    pub color_motores_enemigos: u32,
    pub color_motores_rojos: u32,
    /// El daño que aguanta el cañón de una torre.
    pub vida_canones: usize,
    /// Al estallar una torre, y su cañón: las veces que es mayor que un mecha, y los trozos que saltan.
    pub explosion_torres: f32,
    pub trozos_torres: usize,
    pub explosion_canones: f32,
    pub trozos_canones: usize,
    pub estrellas: usize,
    /// Si se ven a lo lejos las naves de los demás niveles, y a cuántos metros están.
    pub flota: bool,
    pub distancia_flota: f32,
    /// Las vueltas por minuto que dan las turbinas de proa de las naves.
    pub giro_turbinas: f32,
    /// El color de lo que arde dentro, y lo que brilla, en tanto por ciento.
    pub color_turbinas: u32,
    pub fuego_turbinas: f32,
    pub ventanas: Ventanas,
    /// Cómo se ve el daño de todos.
    pub danos: Danos,
    /// Si al destruir una nave se la ve reventar y se pone rumbo a la siguiente. Si no, hay una cuenta atrás.
    pub secuencia: bool,
    /// Y cuál de las escenas es.
    pub escena_final: EscenaFinal,
    pub escena_final_mechas: EscenaFinal,
    /// Lo que se ven, de 0 a 100, y lo anchas que son, en centésimas de hueco.
    pub intensidad_aristas: f32,
    pub ancho_aristas: f32,
    /// Lo que miden los disparos, en huecos, y su ancho, en centésimas.
    pub largo_disparos: f32,
    pub ancho_disparos: f32,
    pub color_bloques: u32,
    pub color_obstaculos: u32,
    pub color_dianas: u32,
    /// Huecos que alcanza el radar; 0, sin él.
    pub radar: f32,
    /// La que lleva el jugador, y la ficha de cada una, en el orden de `TODOS`.
    pub nave: Modelo,
    pub fichas: [Ficha; TODOS.len()],
    /// La Super Corbeta, de la que se es artillero en lugar de llevar una nave.
    pub super_corbeta: supercorbeta::Ajustes,
    /// Los modelos de los enemigos.
    pub modelo_aerodeslizadores: aerodeslizador::Modelo,
    /// En el orden de `caza::MODELOS`.
    pub cazas: [DeCaza; 3],
    /// Lo que miden de alto los túneles por dentro.
    pub altura_tuneles: f32,
    /// Ayudas que salen en cada nivel, las que puede haber a la vez y los segundos que pasan
    /// más o menos entre una y otra.
    pub ayudas: usize,
    pub ayudas_a_la_vez: usize,
    pub espera_ayudas: f32,
    /// Caras que devuelve la salud.
    pub caras_salud: usize,
    /// Si las naves llevan auxiliares, con el botón derecho y aparte. Si no, ese botón dispara contra los escudos con
    /// el arma que se lleve.
    pub armas_avanzadas: bool,
    /// Los de la vida y el escudo de la nave en el marcador.
    pub color_vida: u32,
    pub color_escudo: u32,
    /// Lo que miden el círculo del estado y el del radar, en tanto por ciento.
    pub tamano_circulos: f32,
    /// Huecos a los que dispara una Torre, y segundos que aún puede hacerlo cuando el jugador la deja atrás.
    pub alcance_ortoedros: f32,
    pub atras_ortoedros: f32,
    pub cohetes: Cohetes,
    /// Por tipo de enemigo, en el orden de `TIPOS`.
    pub clases: [Clase; TIPOS.len()],
    /// Trucos: no recibir daño, y no gastar la barra de ningún arma.
    pub sin_dano: bool,
    pub sin_gasto: bool,
    /// Segundos que siguen en alerta después de recibir un disparo sin ver quién ha sido.
    pub alerta_enemigos: f32,
    /// Enemigos que pueden disparar al jugador a la vez. Los demás esperan su turno.
    pub atacantes: usize,
    /// Los grados que abarcan el frente de la nave y el de los enemigos. Solo disparan cara a cara.
    pub frente_nave: f32,
    pub frente_enemigos: f32,
    /// Los aerodeslizadores que pueden hacerlo, aparte de los demás. Cada disparo suyo hace ir más
    /// despacio: cuánto, en tanto por ciento, y los segundos que dura.
    pub atacantes_aerodeslizadores: usize,
    pub freno: f32,
    pub tiempo_freno: f32,
    /// Lo más lento que huye un aerodeslizador que la nave, en tanto por ciento.
    pub lentitud_huida: f32,
    /// Radio de la zona que vigila un mecha.
    pub zona_tanques: f32,
    /// Huecos por segundo a los que trepa un mecha; hasta dónde llegan sus saltos y cuánto suben; y los
    /// segundos entre dos maniobras, más o menos. Con 0, no trepa o no salta.
    pub trepa_tanques: f32,
    pub salto_tanques: f32,
    pub alto_salto_tanques: f32,
    pub maniobra_tanques: f32,
    /// Lo mismo, de los demás, en el orden de `OTROS_MECHAS`.
    pub otros_mechas: [DeMecha; OTROS_MECHAS.len()],
    /// Los cuerpos que dejan los enemigos entre ellos, y con la nave. Con 0 solo procuran no tocarse.
    pub separacion_enemigos: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            columnas: 20,
            filas: 80,
            divisiones: 5,
            cuadritos: 15,
            mapas: vec![String::new()],
            mapa: String::new(),
            bloqueados: 120,
            obstaculos: 60,
            edificios: 16,
            con_obstaculos: false,
            pantalla_completa: false,
            idioma: Idioma::INGLES,
            altura_muros: 7.2,
            altura_bloques: 16.0,
            altura_obstaculos: 0.25,
            dianas: 0,
            velocidad_enemigos: 5.0,
            sensibilidad: 1.0,
            volumen: 70.0,
            apertura: 75.0,
            ancho: 1280.0,
            alto: 720.0,
            color_menus: 0x35E07A,
            color_suelo: 0x9A9DA6,
            color_cielo: 0x000000,
            color_muros: 0xD9A3AE,
            color_aristas: 0xE53935,
            color_casco: 0x7C8696,
            objetivos: true,
            laberinto: false,
            construcciones: 10,
            construcciones_casco: 40,
            hangares: true,
            reponer_cada: 8.0,
            reponer_desde: 70.0,
            color_hangares: 0xFF1A12,
            color_cobra: 0xFFE63D,
            color_libelula: 0xF75C3D,
            escudo_hangares: 100,
            vida_hangares: 100,
            explosion_hangares: 14.0,
            trozos_hangares: 60,
            corbetas: corbetas::Ajustes::default(),
            vuelo_libre: true,
            margen_vuelo: 40.0,
            gravedad_casco: true,
            giro_gravedad: 110.0,
            puntos_fuera: 2,
            torres_fuera: 12,
            cazas_fuera: 50.0,
            aerodeslizadores_fuera: 50.0,
            mechas_fuera: 50.0,
            vida_puntos: 25,
            vida_luces: 20,
            nave_capital: Eleccion::Variadas,
            del_nivel: None,
            capital: Capital::Daga,
            rasgos: [Rasgos::default(); 5],
            explosion_puntos: 12.0,
            rotura_puntos: 60.0,
            trozos_puntos: 40,
            color_objetivos: 0xFFC72E,
            color_motores: 0xFFFFFF,
            color_motores_enemigos: 0xFF2A12,
            color_motores_rojos: 0x2F7BFF,
            vida_canones: 10,
            explosion_torres: 9.0,
            trozos_torres: 30,
            explosion_canones: 4.0,
            trozos_canones: 12,
            estrellas: 1500,
            flota: true,
            distancia_flota: 2000.0,
            giro_turbinas: 20.0,
            color_turbinas: 0xFF2A12,
            fuego_turbinas: 100.0,
            ventanas: Ventanas::default(),
            danos: Danos::default(),
            secuencia: true,
            escena_final: EscenaFinal::Aleatoria,
            escena_final_mechas: EscenaFinal::Aleatoria,
            intensidad_aristas: 100.0,
            ancho_aristas: 4.0,
            largo_disparos: 2.6,
            ancho_disparos: 5.0,
            color_bloques: 0xD9A3AE,
            color_obstaculos: 0xC79A5B,
            color_dianas: 0xF38B47,
            radar: 20.0,
            ayudas: 4,
            ayudas_a_la_vez: 2,
            espera_ayudas: 15.0,
            caras_salud: 5,
            armas_avanzadas: false,
            color_vida: 0x2F7BFF,
            color_escudo: 0x8CF4FF,
            tamano_circulos: 100.0,
            alcance_ortoedros: 28.0,
            atras_ortoedros: 0.5,
            cohetes: Cohetes {
                alcance: 22.0,
                atras: 0.5,
                fuera: 6,
                vida_caja: 10,
                salva: SALVA,
                ritmo: 0.12,
                velocidad: 11.0,
                correccion: 100.0,
                margen: 0.3,
                explosion: 6.0,
                trozos: 20,
                explosion_caja: 3.0,
                trozos_caja: 10,
            },
            nave: Modelo::Arrow,
            fichas: TODOS.map(Ficha::de_fabrica),
            super_corbeta: supercorbeta::Ajustes::default(),
            modelo_aerodeslizadores: aerodeslizador::Modelo::Cobra,
            cazas: cazas_de_fabrica(),
            altura_tuneles: 3.0,
            clases: TIPOS.map(|tipo| {
                let (cuantos, lentitud, dano, color) = match tipo {
                    Tipo::Aerodeslizador => (12, 55.0, 1, 0x3D8BFF),
                    Tipo::Mecha => (12, 52.0, 1, 0xDCDEE4),
                    Tipo::Caza => (4, 52.0, 2, 0xFF3B30),
                    Tipo::Ortoedro => (10, 30.0, 2, 0xF2F5F7),
                    Tipo::Lanzacohetes => (6, 30.0, 1, 0xF2F5F7),
                    Tipo::Ligero => (6, 10.0, 1, 0xDCDEE4),
                    Tipo::Bipedo => (4, 50.0, 2, 0xA9ADB1),
                    Tipo::Acorazado => (2, 68.0, 3, 0x9CA6B5),
                };
                Clase {
                    cuantos,
                    lentitud,
                    principal: Some(match tipo.con_rafaga() {
                        true => Arma::Canon,
                        false => Arma::Normal,
                    }),
                    auxiliares: [
                        Some(Auxiliar::Rompescudos),
                        (tipo.frena() || tipo.es_mecha() && !tipo.con_rafaga())
                            .then_some(Auxiliar::Ralentizador),
                    ],
                    danos: match tipo {
                        Tipo::Bipedo => [dano, 1, 2, 4],
                        Tipo::Acorazado => [dano, 1, 3, 6],
                        _ => [dano, 1, 1, 5],
                    },
                    rompe: match tipo {
                        Tipo::Lanzacohetes => 1,
                        Tipo::Bipedo => 3,
                        Tipo::Acorazado => 4,
                        _ => 2,
                    },
                    segunda: tipo.con_rafaga().then_some(Arma::Rapida),
                    rafaga: if tipo == Tipo::Acorazado { 6 } else { 4 },
                    ritmo: 0.15,
                    fuerza: if tipo == Tipo::Ligero { 60.0 } else { 100.0 },
                    escudo: match tipo {
                        Tipo::Lanzacohetes | Tipo::Ligero => 5,
                        Tipo::Bipedo => 12,
                        Tipo::Acorazado => 25,
                        _ => 10,
                    },
                    color,
                    multiplicador: 100.0,
                    dureza: match tipo {
                        Tipo::Ortoedro => 3,
                        Tipo::Lanzacohetes | Tipo::Bipedo => 2,
                        Tipo::Acorazado => 4,
                        _ => 1,
                    },
                    vision: match tipo {
                        Tipo::Ortoedro => 30.0,
                        Tipo::Lanzacohetes => 24.0,
                        // Un 30 % más que el pesado.
                        Tipo::Ligero => 15.6,
                        Tipo::Bipedo => 16.0,
                        Tipo::Acorazado => 18.0,
                        _ => 12.0,
                    },
                    espera: match tipo {
                        Tipo::Ortoedro => 1.2,
                        Tipo::Acorazado => 4.0,
                        _ => 3.0,
                    },
                }
            }),
            sin_dano: false,
            sin_gasto: false,
            alerta_enemigos: 20.0,
            atacantes: 2,
            frente_nave: 100.0,
            frente_enemigos: 100.0,
            atacantes_aerodeslizadores: 2,
            freno: 30.0,
            tiempo_freno: 3.5,
            lentitud_huida: 25.0,
            zona_tanques: 6.0,
            trepa_tanques: 2.4,
            salto_tanques: 7.0,
            alto_salto_tanques: 3.0,
            maniobra_tanques: 4.0,
            otros_mechas: [
                DeMecha {
                    fuera: 50.0,
                    zona: 9.0,
                    trepa: 3.6,
                    salto: 9.0,
                    alto_salto: 4.0,
                    maniobra: 3.0,
                },
                DeMecha {
                    fuera: 50.0,
                    zona: 7.0,
                    trepa: 2.0,
                    salto: 6.0,
                    alto_salto: 3.0,
                    maniobra: 6.0,
                },
                // Con lo que pesa, ni trepa ni salta.
                DeMecha {
                    fuera: 50.0,
                    zona: 5.0,
                    trepa: 0.0,
                    salto: 0.0,
                    alto_salto: 0.0,
                    maniobra: 6.0,
                },
            ],
            separacion_enemigos: 3.0,
        }
    }
}

impl Config {
    /// La luz de lo que arde dentro de las turbinas.
    pub fn fuego(&self) -> [f32; 3] {
        crate::escena::rgb(self.color_turbinas).map(|c| c * self.fuego_turbinas / 100.0)
    }

    /// Las auxiliares de la nave que se lleva. Sin las armas avanzadas, como si no existieran.
    pub fn auxiliares(&self) -> Auxiliares {
        match self.armas_avanzadas {
            true => self.ficha().auxiliares,
            false => Auxiliares::default(),
        }
    }

    /// La de la nave que lleva el jugador.
    pub fn ficha(&self) -> &Ficha {
        &self.fichas[self.nave as usize]
    }

    #[cfg(test)]
    pub fn ficha_mut(&mut self) -> &mut Ficha {
        &mut self.fichas[self.nave as usize]
    }

    /// Con la ficha de su nave cambiada.
    #[cfg(test)]
    pub fn con_ficha(mut self, cambia: impl Fn(&mut Ficha)) -> Self {
        cambia(&mut self.fichas[self.nave as usize]);
        self
    }

    /// Ni la nave ni los enemigos llevan escudo.
    #[cfg(test)]
    pub fn sin_escudos(mut self) -> Self {
        self.fichas.iter_mut().for_each(|f| f.escudo = 0);
        self.clases.iter_mut().for_each(|c| c.escudo = 0);
        self
    }

    /// Que las naves aparezcan sin la suya.
    #[cfg(test)]
    pub fn sin_proteccion(mut self) -> Self {
        self.fichas.iter_mut().for_each(|f| f.proteccion = 0.0);
        self
    }

    #[cfg(test)]
    pub fn sin_enemigos(mut self) -> Self {
        self.clases.iter_mut().for_each(|c| c.cuantos = 0);
        self.ayudas = 0;
        self.objetivos = false;
        (self.vuelo_libre, self.torres_fuera) = (false, 0);
        self.con_mapa()
    }

    /// Con los muros de su mapa, y sin nada más en la cubierta.
    #[cfg(test)]
    pub fn con_mapa(mut self) -> Self {
        (self.laberinto, self.construcciones_casco) = (true, 0);
        self
    }

    /// Sin laberinto, la cubierta es de la misma chapa que el resto de la nave. Sin mapa, siempre lo hay.
    pub fn color_de_la_cubierta(&self) -> V3 {
        match self.laberinto || self.mapa.is_empty() {
            true => rgb(self.color_suelo),
            false => por(rgb(self.color_casco), 0.75),
        }
    }

    /// Lo de cada mecha.
    pub fn de_mecha(&self, tipo: Tipo) -> DeMecha {
        match OTROS_MECHAS.iter().position(|t| *t == tipo) {
            Some(cual) => self.otros_mechas[cual],
            None => DeMecha {
                fuera: self.mechas_fuera,
                zona: self.zona_tanques,
                trepa: self.trepa_tanques,
                salto: self.salto_tanques,
                alto_salto: self.alto_salto_tanques,
                maniobra: self.maniobra_tanques,
            },
        }
    }

    /// Las Torres del borde de la cubierta.
    pub fn torres_de_cubierta(&self) -> usize {
        self.clases[Tipo::Ortoedro as usize].cuantos.min(PUESTOS)
    }

    /// Las de cohetes.
    pub fn lanzacohetes_de_cubierta(&self) -> usize {
        self.clases[Tipo::Lanzacohetes as usize]
            .cuantos
            .min(PUESTOS)
    }

    pub fn aplicar(&mut self, nombre: &str, valor: &str) -> Result<(), String> {
        let puesto = parametro_al_dia(nombre);
        let nombre = puesto.as_deref().unwrap_or(nombre);
        // Los mapas y las series de antes pueden llevarlos: no son un error.
        if retirado(nombre) {
            return Ok(());
        }
        match nombre {
            "horizontales" => self.columnas = numero(nombre, valor, 3..=100)?,
            "verticales" => self.filas = numero(nombre, valor, 3..=400)?,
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
            "bloqueados" => self.bloqueados = numero(nombre, valor, 0..=9999)?,
            "edificios" => self.edificios = numero(nombre, valor, 0..=40)?,
            "con-obstaculos" => self.con_obstaculos = numero(nombre, valor, 0..=1)? == 1,
            "obstaculos" => self.obstaculos = numero(nombre, valor, 0..=9999)?,
            // Un muro más bajo se podría saltar, y un obstáculo más alto, no.
            "altura-bloques" => self.altura_bloques = numero(nombre, valor, 1.5..=20.0)?,
            "altura-muros" => self.altura_muros = numero(nombre, valor, 0.8..=12.0)?,
            "altura-obstaculos" => self.altura_obstaculos = numero(nombre, valor, 0.05..=0.4)?,
            "dianas" => self.dianas = numero(nombre, valor, 0..=100)?,
            "velocidad-enemigos" => {
                self.velocidad_enemigos = numero(nombre, valor, 1.0..=15.0)?;
            }
            "apertura" => self.apertura = numero(nombre, valor, APERTURA_MIN..=APERTURA_MAX)?,
            "sensibilidad" => self.sensibilidad = numero(nombre, valor, 0.1..=10.0)?,
            "volumen" => self.volumen = numero(nombre, valor, 0.0..=100.0)?,
            "ancho" => self.ancho = numero(nombre, valor, 480.0..=7680.0)?,
            "alto" => self.alto = numero(nombre, valor, 360.0..=4320.0)?,
            "pantalla-completa" => self.pantalla_completa = numero(nombre, valor, 0..=1)? == 1,
            "idioma" => {
                self.idioma = Idioma::de(valor).ok_or_else(|| {
                    format!("idioma no válido: '{valor}' (usa un código, como es-ES)")
                })?;
            }
            "color-menus" => self.color_menus = color(valor)?,
            "color-suelo" => self.color_suelo = color(valor)?,
            // El suelo ya no tiene líneas, pero los ficheros de antes lo dicen: no es un error.
            "color-lineas" => drop(color(valor)?),
            "color-cielo" => self.color_cielo = color(valor)?,
            "color-bloques" => self.color_bloques = color(valor)?,
            "color-muros" => self.color_muros = color(valor)?,
            "color-aristas" => self.color_aristas = color(valor)?,
            "color-casco" => self.color_casco = color(valor)?,
            "objetivos" => self.objetivos = numero(nombre, valor, 0..=1)? == 1,
            "laberinto" => self.laberinto = numero(nombre, valor, 0..=1)? == 1,
            "construcciones" => {
                self.construcciones = numero(nombre, valor, 0..=EN_LA_CUBIERTA)?;
            }
            "construcciones-casco" => {
                self.construcciones_casco = numero(nombre, valor, 0..=EN_EL_CASCO)?;
            }
            "hangares" => self.hangares = numero(nombre, valor, 0..=1)? == 1,
            "reponer-cada" => self.reponer_cada = numero(nombre, valor, 0.5..=120.0)?,
            "reponer-desde" => self.reponer_desde = numero(nombre, valor, 0.0..=100.0)?,
            "color-hangares" => self.color_hangares = color(valor)?,
            "color-cobra" => self.color_cobra = color(valor)?,
            "color-libelula" => self.color_libelula = color(valor)?,
            "escudo-hangares" => self.escudo_hangares = numero(nombre, valor, 0..=1000)?,
            "vida-hangares" => self.vida_hangares = numero(nombre, valor, 1..=1000)?,
            "explosion-hangares" => {
                self.explosion_hangares = numero(nombre, valor, 1.0..=30.0)?;
            }
            "trozos-hangares" => self.trozos_hangares = numero(nombre, valor, 0..=200)?,
            "corbetas" => self.corbetas.hay = numero(nombre, valor, 0..=1)? == 1,
            "activar-corbetas" => self.corbetas.activar = numero(nombre, valor, 0.0..=100.0)?,
            "despiertan-corbetas" => self.corbetas.despiertan = numero(nombre, valor, 0..=1)? == 1,
            "altura-corbetas" => self.corbetas.altura = numero(nombre, valor, 20.0..=100.0)?,
            "distancia-corbetas" => self.corbetas.distancia = numero(nombre, valor, 5.0..=80.0)?,
            "separacion-corbetas" => self.corbetas.separacion = numero(nombre, valor, 1.0..=60.0)?,
            "encima-corbetas" => self.corbetas.encima = numero(nombre, valor, 2.0..=80.0)?,
            "cara-a-cara-corbetas" => {
                self.corbetas.cara_a_cara = numero(nombre, valor, 0..=1)? == 1
            }
            "tiempo-frente-corbetas" => {
                self.corbetas.de_frente = numero(nombre, valor, 0.0..=60.0)?
            }
            "tiempo-costado-corbetas" => {
                self.corbetas.de_perfil = numero(nombre, valor, 0.0..=60.0)?
            }
            "modelo-corbeta-izquierda" => {
                self.corbetas.modelos[0] = match llano(valor) == "azar" {
                    true => None,
                    false => Some(modelo(
                        "corbeta",
                        &MODELOS_DE_CORBETA,
                        Corbeta::nombre,
                        valor,
                    )?),
                }
            }
            "modelo-corbeta-derecha" => {
                self.corbetas.modelos[1] = match llano(valor) == "azar" {
                    true => None,
                    false => Some(modelo(
                        "corbeta",
                        &MODELOS_DE_CORBETA,
                        Corbeta::nombre,
                        valor,
                    )?),
                }
            }
            "vuelo-libre" => self.vuelo_libre = numero(nombre, valor, 0..=1)? == 1,
            "margen-vuelo" => self.margen_vuelo = numero(nombre, valor, 10.0..=100.0)?,
            "gravedad-casco" => self.gravedad_casco = numero(nombre, valor, 0..=1)? == 1,
            "giro-gravedad" => self.giro_gravedad = numero(nombre, valor, 30.0..=360.0)?,
            "puntos-fuera" => self.puntos_fuera = numero(nombre, valor, 0..=4)?,
            "torres-fuera" => self.torres_fuera = numero(nombre, valor, 0..=20)?,
            "cazas-fuera" => self.cazas_fuera = numero(nombre, valor, 0.0..=100.0)?,
            "helicopteros-fuera" => {
                self.aerodeslizadores_fuera = numero(nombre, valor, 0.0..=100.0)?;
            }
            "tanques-fuera" => self.mechas_fuera = numero(nombre, valor, 0.0..=100.0)?,
            "vida-puntos" => self.vida_puntos = numero(nombre, valor, 1..=500)?,
            "vida-luces" => self.vida_luces = numero(nombre, valor, 1..=500)?,
            "nave-capital" => {
                let fijas = [Eleccion::Variadas, Eleccion::Aleatoria];
                let mut todas = CAPITALES.map(Eleccion::Una).to_vec();
                todas.extend(fijas);
                self.nave_capital = modelo("nave capital", &todas, Eleccion::nombre, valor)?;
            }
            "explosion-puntos" => self.explosion_puntos = numero(nombre, valor, 1.0..=30.0)?,
            "rotura-puntos" => self.rotura_puntos = numero(nombre, valor, 0.0..=90.0)?,
            "trozos-puntos" => self.trozos_puntos = numero(nombre, valor, 0..=200)?,
            "color-objetivos" => self.color_objetivos = color(valor)?,
            "color-motores" => self.color_motores = color(valor)?,
            "color-motores-enemigos" => self.color_motores_enemigos = color(valor)?,
            "color-motores-rojos" => self.color_motores_rojos = color(valor)?,
            "vida-canones" => self.vida_canones = numero(nombre, valor, 1..=500)?,
            "explosion-torres" => self.explosion_torres = numero(nombre, valor, 1.0..=30.0)?,
            "trozos-torres" => self.trozos_torres = numero(nombre, valor, 0..=200)?,
            "explosion-canones" => self.explosion_canones = numero(nombre, valor, 1.0..=30.0)?,
            "trozos-canones" => self.trozos_canones = numero(nombre, valor, 0..=200)?,
            "estrellas" => self.estrellas = numero(nombre, valor, 0..=5000)?,
            "secuencia" => self.secuencia = numero(nombre, valor, 0..=1)? == 1,
            "escena-final" | "escena-final-mechas" => {
                let (suyas, escena) = match nombre {
                    "escena-final" => (ESCENAS, &mut self.escena_final),
                    _ => (DE_LOS_MECHAS, &mut self.escena_final_mechas),
                };
                let mut todas = vec![EscenaFinal::Aleatoria];
                todas.extend(suyas.map(EscenaFinal::Una));
                *escena = modelo("escena final", &todas, EscenaFinal::nombre, valor)?;
            }
            "color-turbinas" => self.color_turbinas = color(valor)?,
            "fuego-turbinas" => self.fuego_turbinas = numero(nombre, valor, 0.0..=100.0)?,
            "ventanas" => {
                let mut todas = vec![None];
                todas.extend(ESTILOS.map(Some));
                self.ventanas.estilo = modelo("ventanas", &todas, nombre_de_ventanas, valor)?;
            }
            "grosor-ventanas" => self.ventanas.grosor = numero(nombre, valor, 25.0..=200.0)?,
            "color-ventanas" => self.ventanas.color = color(valor)?,
            "color-ventanas-altas" => self.ventanas.color_altas = color(valor)?,
            "color-chispas" => self.danos.color_chispas = color(valor)?,
            "color-humo" => self.danos.color_humo = color(valor)?,
            "cantidad-chispas" => self.danos.chispas = numero(nombre, valor, 0.0..=100.0)?,
            "cantidad-humo" => self.danos.humo = numero(nombre, valor, 0.0..=100.0)?,
            "giro-turbinas" => self.giro_turbinas = numero(nombre, valor, 0.0..=120.0)?,
            "flota" => self.flota = numero(nombre, valor, 0..=1)? == 1,
            "distancia-flota" => {
                self.distancia_flota = numero(nombre, valor, 500.0..=10000.0)?;
            }
            "intensidad-aristas" => {
                self.intensidad_aristas = numero(nombre, valor, 0.0..=100.0)?;
            }
            "ancho-aristas" => self.ancho_aristas = numero(nombre, valor, 1.0..=30.0)?,
            "largo-disparos" => self.largo_disparos = numero(nombre, valor, 0.3..=6.0)?,
            "ancho-disparos" => self.ancho_disparos = numero(nombre, valor, 1.0..=20.0)?,
            "color-obstaculos" => self.color_obstaculos = color(valor)?,
            "color-dianas" => self.color_dianas = color(valor)?,
            "ayudas" => self.ayudas = numero(nombre, valor, 0..=50)?,
            "ayudas-a-la-vez" => self.ayudas_a_la_vez = numero(nombre, valor, 1..=20)?,
            "espera-ayudas" => self.espera_ayudas = numero(nombre, valor, 1.0..=600.0)?,
            "caras-salud" => self.caras_salud = numero(nombre, valor, 1..=20)?,
            "armas-avanzadas" => self.armas_avanzadas = numero(nombre, valor, 0..=1)? == 1,
            "color-vida" => self.color_vida = color(valor)?,
            "color-escudo" => self.color_escudo = color(valor)?,
            "tamano-circulos" => self.tamano_circulos = numero(nombre, valor, 50.0..=150.0)?,
            "alcance-ortoedros" => self.alcance_ortoedros = numero(nombre, valor, 1.0..=100.0)?,
            "atras-ortoedros" => self.atras_ortoedros = numero(nombre, valor, 0.0..=5.0)?,
            "alcance-lanzacohetes" => self.cohetes.alcance = numero(nombre, valor, 1.0..=100.0)?,
            "atras-lanzacohetes" => self.cohetes.atras = numero(nombre, valor, 0.0..=5.0)?,
            "lanzacohetes-fuera" => self.cohetes.fuera = numero(nombre, valor, 0..=20)?,
            "vida-caja" => self.cohetes.vida_caja = numero(nombre, valor, 1..=500)?,
            "cohetes-salva" => self.cohetes.salva = numero(nombre, valor, 1..=SALVA)?,
            "ritmo-cohetes" => self.cohetes.ritmo = numero(nombre, valor, 0.05..=2.0)?,
            "velocidad-cohetes" => self.cohetes.velocidad = numero(nombre, valor, 3.0..=30.0)?,
            "correccion-cohetes" => self.cohetes.correccion = numero(nombre, valor, 0.0..=100.0)?,
            "derribo-cohetes" => self.cohetes.margen = numero(nombre, valor, 0.0..=1.0)?,
            "explosion-lanzacohetes" => self.cohetes.explosion = numero(nombre, valor, 1.0..=30.0)?,
            "trozos-lanzacohetes" => self.cohetes.trozos = numero(nombre, valor, 0..=200)?,
            "explosion-caja" => self.cohetes.explosion_caja = numero(nombre, valor, 1.0..=30.0)?,
            "trozos-caja" => self.cohetes.trozos_caja = numero(nombre, valor, 0..=200)?,
            "nave" => {
                self.nave = match Modelo::de_antes(valor) {
                    Some(nave) => nave,
                    None => modelo("nave", &TODOS, Modelo::nombre, valor)?,
                }
            }
            "modelo-helicopteros" => {
                let (modelos, nombre) = (&aerodeslizador::MODELOS, aerodeslizador::Modelo::nombre);
                self.modelo_aerodeslizadores = modelo("aerodeslizador", modelos, nombre, valor)?;
            }
            // Ahora solo hay un mecha, pero los ficheros de antes lo dicen: no es un error.
            "modelo-tanques" => {}
            "modelo-cazas" => {
                // Los nombres de antes, que siguen en algunos ficheros, y el que se escribe sin el espacio.
                let valor = match llano(valor).as_str() {
                    "daga" => "Dagger",
                    "tenaza" | "redscorpion" | "red-scorpion" => "Red Scorpion",
                    _ => valor,
                };
                // De cuando solo salía uno: los otros no salen.
                let elegido = modelo("caza", &caza::MODELOS, caza::Modelo::nombre, valor)?;
                for (caza, m) in self.cazas.iter_mut().zip(caza::MODELOS) {
                    caza.proporcion = (m == elegido) as usize;
                }
            }
            "altura-tuneles" => self.altura_tuneles = numero(nombre, valor, 1.5..=6.0)?,
            "radar" => self.radar = numero(nombre, valor, 0.0..=100.0)?,
            "atacantes" => self.atacantes = numero(nombre, valor, 0..=300)?,
            "frente-nave" => self.frente_nave = numero(nombre, valor, 20.0..=360.0)?,
            "frente-enemigos" => self.frente_enemigos = numero(nombre, valor, 20.0..=360.0)?,
            "atacantes-helicopteros" => {
                self.atacantes_aerodeslizadores = numero(nombre, valor, 0..=300)?;
            }
            "freno-helicopteros" => self.freno = numero(nombre, valor, 0.0..=100.0)?,
            "tiempo-freno" => self.tiempo_freno = numero(nombre, valor, 0.1..=60.0)?,
            "lentitud-huida" => self.lentitud_huida = numero(nombre, valor, 0.0..=90.0)?,
            // Los trucos, con mayúsculas o sin ellas.
            n if n.eq_ignore_ascii_case("godMode") => {
                self.sin_dano = numero(nombre, valor, 0..=1)? == 1;
            }
            n if n.eq_ignore_ascii_case("noReload") => {
                self.sin_gasto = numero(nombre, valor, 0..=1)? == 1;
            }
            "alerta-enemigos" => self.alerta_enemigos = numero(nombre, valor, 0.0..=120.0)?,
            // Los de todos a la vez, menos los ortoedros. Los ficheros de antes solo dicen estos.
            "vision-enemigos" => {
                let vision = numero(nombre, valor, 1.0..=50.0)?;
                self.los_demas().for_each(|c| c.vision = vision);
                self.cazas.iter_mut().for_each(|c| c.clase.vision = vision);
            }
            "espera-enemigos" => {
                let espera = numero(nombre, valor, 0.2..=60.0)?;
                self.los_demas().for_each(|c| c.espera = espera);
                self.cazas.iter_mut().for_each(|c| c.clase.espera = espera);
            }
            "zona-tanques" => self.zona_tanques = numero(nombre, valor, 1.0..=20.0)?,
            "trepa-tanques" => self.trepa_tanques = numero(nombre, valor, 0.0..=8.0)?,
            "salto-tanques" => self.salto_tanques = numero(nombre, valor, 0.0..=15.0)?,
            "alto-salto-tanques" => {
                self.alto_salto_tanques = numero(nombre, valor, 0.0..=10.0)?;
            }
            "maniobra-tanques" => {
                self.maniobra_tanques = numero(nombre, valor, 1.0..=60.0)?;
            }
            "separacion-enemigos" => self.separacion_enemigos = numero(nombre, valor, 0.0..=6.0)?,
            _ => {
                if !self.super_corbeta.aplicar(nombre, valor)?
                    && !self.aplicar_ficha(nombre, valor)?
                    && !self.aplicar_rasgo(nombre, valor)?
                    && !self.aplicar_caza(nombre, valor)?
                    && !self.aplicar_corbeta(nombre, valor)?
                    && !self.aplicar_mecha(nombre, valor)?
                {
                    return self.aplicar_clase(nombre, valor);
                }
            }
        }
        Ok(())
    }

    /// El color de lo que hay en un cuadro de la cubierta.
    pub fn color_de(&self, cuadro: Cuadro) -> u32 {
        match cuadro {
            Cuadro::Muro | Cuadro::Tunel(false) => self.color_muros,
            Cuadro::Bloque | Cuadro::Tunel(true) => self.color_bloques,
            _ => self.color_obstaculos,
        }
    }

    /// Lo que hay que escribir en el fichero para que un parámetro valga lo que vale ahora.
    pub fn valor(&self, nombre: &str) -> Option<String> {
        Some(match nombre {
            "horizontales" => self.columnas.to_string(),
            "verticales" => self.filas.to_string(),
            "cuadritos" => self.cuadritos.to_string(),
            "divisiones" => self.divisiones.to_string(),
            "bloqueados" => self.bloqueados.to_string(),
            "edificios" => self.edificios.to_string(),
            "con-obstaculos" => (self.con_obstaculos as u8).to_string(),
            "obstaculos" => self.obstaculos.to_string(),
            "altura-bloques" => self.altura_bloques.to_string(),
            "altura-muros" => self.altura_muros.to_string(),
            "altura-obstaculos" => self.altura_obstaculos.to_string(),
            "dianas" => self.dianas.to_string(),
            "velocidad-enemigos" => self.velocidad_enemigos.to_string(),
            "apertura" => self.apertura.to_string(),
            "sensibilidad" => self.sensibilidad.to_string(),
            "volumen" => self.volumen.to_string(),
            "ancho" => self.ancho.to_string(),
            "alto" => self.alto.to_string(),
            "pantalla-completa" => (self.pantalla_completa as u8).to_string(),
            "idioma" => self.idioma.codigo().to_owned(),
            "color-menus" => nombre_de_color(self.color_menus),
            "color-suelo" => nombre_de_color(self.color_suelo),
            "color-cielo" => nombre_de_color(self.color_cielo),
            "color-bloques" => nombre_de_color(self.color_bloques),
            "color-muros" => nombre_de_color(self.color_muros),
            "color-aristas" => nombre_de_color(self.color_aristas),
            "color-casco" => nombre_de_color(self.color_casco),
            "objetivos" => (self.objetivos as u8).to_string(),
            "laberinto" => (self.laberinto as u8).to_string(),
            "construcciones" => self.construcciones.to_string(),
            "construcciones-casco" => self.construcciones_casco.to_string(),
            "hangares" => (self.hangares as u8).to_string(),
            "reponer-cada" => self.reponer_cada.to_string(),
            "reponer-desde" => self.reponer_desde.to_string(),
            "color-hangares" => nombre_de_color(self.color_hangares),
            "color-cobra" => nombre_de_color(self.color_cobra),
            "color-libelula" => nombre_de_color(self.color_libelula),
            "escudo-hangares" => self.escudo_hangares.to_string(),
            "vida-hangares" => self.vida_hangares.to_string(),
            "explosion-hangares" => self.explosion_hangares.to_string(),
            "trozos-hangares" => self.trozos_hangares.to_string(),
            "corbetas" => (self.corbetas.hay as u8).to_string(),
            "activar-corbetas" => self.corbetas.activar.to_string(),
            "despiertan-corbetas" => (self.corbetas.despiertan as u8).to_string(),
            "altura-corbetas" => self.corbetas.altura.to_string(),
            "distancia-corbetas" => self.corbetas.distancia.to_string(),
            "separacion-corbetas" => self.corbetas.separacion.to_string(),
            "encima-corbetas" => self.corbetas.encima.to_string(),
            "cara-a-cara-corbetas" => (self.corbetas.cara_a_cara as u8).to_string(),
            "tiempo-frente-corbetas" => self.corbetas.de_frente.to_string(),
            "tiempo-costado-corbetas" => self.corbetas.de_perfil.to_string(),
            "modelo-corbeta-izquierda" => {
                (self.corbetas.modelos[0].map_or("Azar", Corbeta::nombre)).to_owned()
            }
            "modelo-corbeta-derecha" => {
                (self.corbetas.modelos[1].map_or("Azar", Corbeta::nombre)).to_owned()
            }
            "vuelo-libre" => (self.vuelo_libre as u8).to_string(),
            "margen-vuelo" => self.margen_vuelo.to_string(),
            "gravedad-casco" => (self.gravedad_casco as u8).to_string(),
            "giro-gravedad" => self.giro_gravedad.to_string(),
            "puntos-fuera" => self.puntos_fuera.to_string(),
            "torres-fuera" => self.torres_fuera.to_string(),
            "cazas-fuera" => self.cazas_fuera.to_string(),
            "helicopteros-fuera" => self.aerodeslizadores_fuera.to_string(),
            "tanques-fuera" => self.mechas_fuera.to_string(),
            "vida-puntos" => self.vida_puntos.to_string(),
            "vida-luces" => self.vida_luces.to_string(),
            "nave-capital" => self.nave_capital.nombre().to_owned(),
            "explosion-puntos" => self.explosion_puntos.to_string(),
            "rotura-puntos" => self.rotura_puntos.to_string(),
            "trozos-puntos" => self.trozos_puntos.to_string(),
            "color-objetivos" => nombre_de_color(self.color_objetivos),
            "color-motores" => nombre_de_color(self.color_motores),
            "color-motores-enemigos" => nombre_de_color(self.color_motores_enemigos),
            "color-motores-rojos" => nombre_de_color(self.color_motores_rojos),
            "vida-canones" => self.vida_canones.to_string(),
            "explosion-torres" => self.explosion_torres.to_string(),
            "trozos-torres" => self.trozos_torres.to_string(),
            "explosion-canones" => self.explosion_canones.to_string(),
            "trozos-canones" => self.trozos_canones.to_string(),
            "estrellas" => self.estrellas.to_string(),
            "secuencia" => (self.secuencia as u8).to_string(),
            "escena-final" => self.escena_final.nombre().to_owned(),
            "escena-final-mechas" => self.escena_final_mechas.nombre().to_owned(),
            "giro-turbinas" => self.giro_turbinas.to_string(),
            "color-turbinas" => nombre_de_color(self.color_turbinas),
            "fuego-turbinas" => self.fuego_turbinas.to_string(),
            "ventanas" => nombre_de_ventanas(self.ventanas.estilo).to_owned(),
            "grosor-ventanas" => self.ventanas.grosor.to_string(),
            "color-ventanas" => nombre_de_color(self.ventanas.color),
            "color-ventanas-altas" => nombre_de_color(self.ventanas.color_altas),
            "color-chispas" => nombre_de_color(self.danos.color_chispas),
            "color-humo" => nombre_de_color(self.danos.color_humo),
            "cantidad-chispas" => self.danos.chispas.to_string(),
            "cantidad-humo" => self.danos.humo.to_string(),
            "flota" => (self.flota as u8).to_string(),
            "distancia-flota" => self.distancia_flota.to_string(),
            "intensidad-aristas" => self.intensidad_aristas.to_string(),
            "ancho-aristas" => self.ancho_aristas.to_string(),
            "largo-disparos" => self.largo_disparos.to_string(),
            "ancho-disparos" => self.ancho_disparos.to_string(),
            "color-obstaculos" => nombre_de_color(self.color_obstaculos),
            "color-dianas" => nombre_de_color(self.color_dianas),
            "ayudas" => self.ayudas.to_string(),
            "ayudas-a-la-vez" => self.ayudas_a_la_vez.to_string(),
            "espera-ayudas" => self.espera_ayudas.to_string(),
            "caras-salud" => self.caras_salud.to_string(),
            "armas-avanzadas" => (self.armas_avanzadas as u8).to_string(),
            "color-vida" => nombre_de_color(self.color_vida),
            "color-escudo" => nombre_de_color(self.color_escudo),
            "tamano-circulos" => self.tamano_circulos.to_string(),
            "alcance-ortoedros" => self.alcance_ortoedros.to_string(),
            "atras-ortoedros" => self.atras_ortoedros.to_string(),
            "alcance-lanzacohetes" => self.cohetes.alcance.to_string(),
            "atras-lanzacohetes" => self.cohetes.atras.to_string(),
            "lanzacohetes-fuera" => self.cohetes.fuera.to_string(),
            "vida-caja" => self.cohetes.vida_caja.to_string(),
            "cohetes-salva" => self.cohetes.salva.to_string(),
            "ritmo-cohetes" => self.cohetes.ritmo.to_string(),
            "velocidad-cohetes" => self.cohetes.velocidad.to_string(),
            "correccion-cohetes" => self.cohetes.correccion.to_string(),
            "derribo-cohetes" => self.cohetes.margen.to_string(),
            "explosion-lanzacohetes" => self.cohetes.explosion.to_string(),
            "trozos-lanzacohetes" => self.cohetes.trozos.to_string(),
            "explosion-caja" => self.cohetes.explosion_caja.to_string(),
            "trozos-caja" => self.cohetes.trozos_caja.to_string(),
            "altura-tuneles" => self.altura_tuneles.to_string(),
            "radar" => self.radar.to_string(),
            "atacantes" => self.atacantes.to_string(),
            "frente-nave" => self.frente_nave.to_string(),
            "frente-enemigos" => self.frente_enemigos.to_string(),
            "atacantes-helicopteros" => self.atacantes_aerodeslizadores.to_string(),
            "freno-helicopteros" => self.freno.to_string(),
            "tiempo-freno" => self.tiempo_freno.to_string(),
            "lentitud-huida" => self.lentitud_huida.to_string(),
            "alerta-enemigos" => self.alerta_enemigos.to_string(),
            "zona-tanques" => self.zona_tanques.to_string(),
            "trepa-tanques" => self.trepa_tanques.to_string(),
            "salto-tanques" => self.salto_tanques.to_string(),
            "alto-salto-tanques" => self.alto_salto_tanques.to_string(),
            "maniobra-tanques" => self.maniobra_tanques.to_string(),
            "separacion-enemigos" => self.separacion_enemigos.to_string(),
            "nave" => self.nave.nombre().to_owned(),
            "modelo-helicopteros" => self.modelo_aerodeslizadores.nombre().to_owned(),
            "godMode" => (self.sin_dano as u8).to_string(),
            "noReload" => (self.sin_gasto as u8).to_string(),
            _ => {
                return (self.super_corbeta.valor(nombre))
                    .or_else(|| self.valor_de_ficha(nombre))
                    .or_else(|| self.valor_de_rasgo(nombre))
                    .or_else(|| self.valor_de_caza(nombre))
                    .or_else(|| self.valor_de_corbeta(nombre))
                    .or_else(|| self.valor_de_mecha(nombre))
                    .or_else(|| self.valor_de_clase(nombre));
            }
        })
    }

    /// El color de los motores de un enemigo, según el suyo: en uno rojo no se distinguiría el fuego rojo.
    pub fn motores_de(&self, suyo: u32) -> u32 {
        match es_rojo(suyo) {
            true => self.color_motores_rojos,
            false => self.color_motores_enemigos,
        }
    }

    /// Los de cada nave del jugador: "velocidad-claw", "dano-canon-harpoon"...
    fn valor_de_ficha(&self, nombre: &str) -> Option<String> {
        (self.fichas.iter().zip(TODOS))
            .find_map(|(ficha, nave)| ficha.valor(nombre.strip_suffix(nave.clave())?))
    }

    /// Dice si es uno de ellos, o de los que valen para todas.
    fn aplicar_ficha(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        for (ficha, nave) in self.fichas.iter_mut().zip(TODOS) {
            if let Some(que) = nombre.strip_suffix(nave.clave()) {
                return ficha.aplicar(que, nombre, valor);
            }
        }
        let mut es = false;
        for ficha in &mut self.fichas {
            es = ficha.aplicar_de_antes(nombre, valor)?;
        }
        if nombre == "velocidad" {
            // Los enemigos corrían en proporción a la nave.
            self.velocidad_enemigos = self.ficha().velocidad;
        }
        Ok(es)
    }

    /// Los de cada nave capital: "cazas-manta", "vida-puntos-lanza"...
    fn valor_de_rasgo(&self, nombre: &str) -> Option<String> {
        self.rasgos
            .iter()
            .zip(CAPITALES)
            .find_map(|(rasgos, capital)| {
                let que = nombre.strip_suffix(capital.clave())?;
                let vida = |n: Option<usize>| n.unwrap_or(0).to_string();
                Some(match que {
                    "vida-puntos" => vida(rasgos.vida_puntos),
                    "vida-luces" => vida(rasgos.vida_luces),
                    _ => {
                        let cual = TIPOS.iter().position(|t| t.nombre() == que)?;
                        rasgos.cuantos[cual].map_or("-1".into(), |n| n.to_string())
                    }
                })
            })
    }

    /// Dice si es uno de ellos.
    fn aplicar_rasgo(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        for (rasgos, capital) in self.rasgos.iter_mut().zip(CAPITALES) {
            let Some(que) = nombre.strip_suffix(capital.clave()) else {
                continue;
            };
            let vida = || Ok::<_, String>(Some(numero(nombre, valor, 0..=500)?).filter(|n| *n > 0));
            match que {
                "vida-puntos" => rasgos.vida_puntos = vida()?,
                "vida-luces" => rasgos.vida_luces = vida()?,
                _ => {
                    let Some(cual) = TIPOS.iter().position(|t| t.nombre() == que) else {
                        continue;
                    };
                    let caben = if TIPOS[cual].vigila() {
                        PUESTOS as i32
                    } else {
                        50
                    };
                    let cuantos = numero(nombre, valor, -1..=caben)?;
                    rasgos.cuantos[cual] = usize::try_from(cuantos).ok();
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Le pone la nave capital que le toca a un nivel, con sus enemigos y su dureza. Los que diga la nave son
    /// justo esos: el multiplicador es para los del nivel.
    fn con_su_capital(mut self, nivel: usize) -> Self {
        // La que se sortea, de momento la que le tocaría.
        let suya = self.nave_capital.fija(nivel);
        self.poner_capital(suya.unwrap_or(CAPITALES[nivel % CAPITALES.len()]));
        self
    }

    /// Cambia la nave capital, y con ella lo que la defiende. Lo que había puesto otra se quita.
    pub fn poner_capital(&mut self, capital: Capital) {
        let del_nivel = *self.del_nivel.get_or_insert(DelNivel {
            clases: (self.clases.each_ref()).map(|c| (c.cuantos, c.multiplicador)),
            vida_puntos: self.vida_puntos,
            vida_luces: self.vida_luces,
        });
        for (clase, suyo) in self.clases.iter_mut().zip(del_nivel.clases) {
            (clase.cuantos, clase.multiplicador) = suyo;
        }
        self.capital = capital;
        let cual = CAPITALES.iter().position(|c| *c == self.capital);
        let rasgos = self.rasgos[cual.unwrap_or(0)];
        for (clase, cuantos) in self.clases.iter_mut().zip(rasgos.cuantos) {
            if let Some(cuantos) = cuantos {
                (clase.cuantos, clase.multiplicador) = (cuantos, 100.0);
            }
        }
        self.vida_puntos = rasgos.vida_puntos.unwrap_or(del_nivel.vida_puntos);
        self.vida_luces = rasgos.vida_luces.unwrap_or(del_nivel.vida_luces);
    }

    /// Cuántos de una clase pone una nave capital por su cuenta, sin mirar lo que diga el nivel.
    pub fn los_de(&self, capital: Capital, clase: usize) -> Option<usize> {
        let cual = CAPITALES.iter().position(|c| *c == capital)?;
        self.rasgos[cual].cuantos[clase]
    }

    /// Lo que es de todos los enemigos en uno de un tipo. De los cazas, el suyo.
    pub fn clase(&self, tipo: Tipo, modelo: caza::Modelo) -> &Clase {
        match tipo {
            Tipo::Caza => &self.cazas[modelo as usize].clase,
            _ => &self.clases[tipo as usize],
        }
    }

    /// Las de un tipo, para cambiarlas: de los cazas, las tres.
    #[cfg(test)]
    pub fn cada_clase(&mut self, tipo: Tipo) -> Vec<&mut Clase> {
        match tipo {
            Tipo::Caza => self.cazas.iter_mut().map(|c| &mut c.clase).collect(),
            _ => vec![&mut self.clases[tipo as usize]],
        }
    }

    /// Los de cada caza: "vida-dagger", "color-disparos-aguijon"...
    fn valor_de_caza(&self, nombre: &str) -> Option<String> {
        (self.cazas.iter().zip(caza::MODELOS))
            .find_map(|(caza, modelo)| caza.valor(nombre.strip_suffix(modelo.clave())?))
    }

    /// Dice si es uno de ellos, o de los de antes, que valen para los tres.
    fn aplicar_caza(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        for (caza, modelo) in self.cazas.iter_mut().zip(caza::MODELOS) {
            if let Some(que) = nombre.strip_suffix(modelo.clave()) {
                return caza.aplicar(que, nombre, valor);
            }
        }
        let Some(que) = de_los_tres_cazas(nombre) else {
            return Ok(false);
        };
        for (caza, modelo) in self.cazas.iter_mut().zip(caza::MODELOS) {
            match que {
                "dureza" => {
                    // Lo que aguantaba cada una de sus placas.
                    let dureza: usize = numero(nombre, valor, 1..=50)?;
                    caza.vida = dureza * caza::piezas::PLACAS;
                }
                "color" => {
                    caza.clase.color = color(valor)?;
                    // El Red Scorpion llevaba el de todos.
                    if modelo == caza::Modelo::RedScorpion {
                        caza.casco = caza.clase.color;
                    }
                }
                _ => {
                    caza.aplicar(que, nombre, valor)?;
                }
            }
        }
        Ok(true)
    }

    /// Los de cada corbeta: "vida-anvil", "canones-nautilus"...
    fn valor_de_corbeta(&self, nombre: &str) -> Option<String> {
        (self.corbetas.cada.iter().zip(MODELOS_DE_CORBETA))
            .find_map(|(suyo, modelo)| suyo.valor(nombre.strip_suffix(modelo.clave())?))
    }

    /// Dice si es uno de ellos, o de los de antes, que valen para las ocho.
    fn aplicar_corbeta(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        for (suyo, modelo) in self.corbetas.cada.iter_mut().zip(MODELOS_DE_CORBETA) {
            if let Some(que) = nombre.strip_suffix(modelo.clave()) {
                return suyo.aplicar(que, nombre, valor);
            }
        }
        if !DE_LAS_OCHO.contains(&nombre) {
            return Ok(false);
        }
        let que = nombre.strip_suffix("-corbetas").unwrap_or(nombre);
        for suyo in &mut self.corbetas.cada {
            if que == "torretas" {
                // Era llevarlas todas o ninguna.
                let hay = numero(nombre, valor, 0..=1)? == 1;
                (suyo.torretas, suyo.cupulas) = if hay { (LATERALES, CUPULAS) } else { (0, 0) };
            } else {
                suyo.aplicar(que, nombre, valor)?;
            }
        }
        Ok(true)
    }

    /// Lo que se mueve cada uno de los otros mechas: "trepa-ligeros", "bipedos-fuera"...
    fn valor_de_mecha(&self, nombre: &str) -> Option<String> {
        (self.otros_mechas.iter().zip(OTROS_MECHAS))
            .find_map(|(mecha, tipo)| mecha.valor(de_un_mecha(nombre, tipo)?))
            .map(|n| n.to_string())
    }

    /// Dice si es uno de ellos.
    fn aplicar_mecha(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        for (mecha, tipo) in self.otros_mechas.iter_mut().zip(OTROS_MECHAS) {
            if let Some(que) = de_un_mecha(nombre, tipo) {
                return mecha.aplicar(que, nombre, valor);
            }
        }
        Ok(false)
    }

    fn valor_de_clase(&self, nombre: &str) -> Option<String> {
        self.clases.iter().zip(TIPOS).find_map(|(clase, tipo)| {
            let que = nombre.strip_suffix(tipo.nombre())?;
            let de_uno = !["", "multiplicador-"].contains(&que);
            if tipo.solo_cohetes(que) || tipo == Tipo::Caza && de_uno {
                return None;
            }
            Some(match que {
                "" => clase.cuantos.to_string(),
                "fuerza-" if tipo.con_fuerza() => clase.fuerza.to_string(),
                "arma-rafaga-" if tipo.con_rafaga() => fichas::escribir_principal(clase.segunda),
                "rafaga-" if tipo.con_rafaga() => clase.rafaga.to_string(),
                "ritmo-rafaga-" if tipo.con_rafaga() => clase.ritmo.to_string(),
                "color-" => nombre_de_color(clase.color),
                "dureza-" => clase.dureza.to_string(),
                "multiplicador-" if !tipo.vigila() => clase.multiplicador.to_string(),
                _ => return clase.valor(que.strip_suffix('-')?),
            })
        })
    }

    /// Los enemigos que no son ortoedros.
    fn los_demas(&mut self) -> impl Iterator<Item = &mut Clase> {
        let clases = self.clases.iter_mut().zip(TIPOS);
        clases.filter(|(_, t)| !t.vigila()).map(|(c, _)| c)
    }

    /// Los parámetros de cada tipo de enemigo: "tanques", "lentitud-tanques", "dano-tanques"...
    fn aplicar_clase(&mut self, nombre: &str, valor: &str) -> Result<(), String> {
        for (clase, tipo) in self.clases.iter_mut().zip(TIPOS) {
            let Some(prefijo) = nombre.strip_suffix(tipo.nombre()) else {
                continue;
            };
            if tipo.solo_cohetes(prefijo) {
                continue;
            }
            match prefijo {
                "" => clase.cuantos = numero(nombre, valor, 0..=50)?,
                "fuerza-" if tipo.con_fuerza() => {
                    clase.fuerza = numero(nombre, valor, 0.0..=300.0)?;
                }
                "arma-rafaga-" if tipo.con_rafaga() => {
                    clase.segunda = fichas::leer_principal(nombre, valor)?;
                }
                "rafaga-" if tipo.con_rafaga() => {
                    clase.rafaga = numero(nombre, valor, 1..=12)?;
                }
                "ritmo-rafaga-" if tipo.con_rafaga() => {
                    clase.ritmo = numero(nombre, valor, 0.05..=2.0)?;
                }
                "color-" => clase.color = color(valor)?,
                "dureza-" => clase.dureza = numero(nombre, valor, 1..=50)?,
                "multiplicador-" if !tipo.vigila() => {
                    clase.multiplicador = numero(nombre, valor, 0.0..=300.0)?;
                }
                _ => {
                    let lejos = if tipo.vigila() { 100.0 } else { 50.0 };
                    let que = prefijo.strip_suffix('-').unwrap_or_default();
                    if !clase.aplicar(que, nombre, valor, lejos)? {
                        continue;
                    }
                }
            }
            return Ok(());
        }
        Err(format!("parámetro desconocido: '{nombre}'"))
    }

    pub fn aplicar_fichero(&mut self, texto: &str) -> Result<(), String> {
        self.aplicar_lineas(texto, FICHERO, Self::aplicar)
    }

    /// Lo que solo vale para los niveles de una carpeta, si tiene su fichero.
    pub fn aplicar_serie(&mut self) -> Result<(), String> {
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
            "plantilla" | "bloqueados" | "obstaculos" | "edificios" | "ancho" | "alto"
            | "pantalla-completa" | "idioma" | "volumen" => Err(format!(
                "'{nombre}' solo se puede usar en la configuración del juego"
            )),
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
            self.aplicar_linea(linea, &aplicar)
                .map_err(|e| format!("{fichero}, línea {}: {e}", i + 1))?;
        }
        Ok(())
    }

    fn aplicar_linea(
        &mut self,
        linea: &str,
        aplicar: impl Fn(&mut Self, &str, &str) -> Result<(), String>,
    ) -> Result<(), String> {
        let linea = linea.trim();
        if linea.is_empty() || linea.starts_with('#') {
            return Ok(());
        }
        (linea.split_once('='))
            .ok_or_else(|| format!("se esperaba 'nombre = valor': '{linea}'"))
            .and_then(|(nombre, valor)| aplicar(self, nombre.trim(), valor.trim()))
    }

    /// Aplica las líneas "nombre = valor" de un mapa. Las demás las lee `Tablero`.
    fn aplicar_mapa(&mut self, texto: &str) -> Result<(), String> {
        for (i, linea) in texto.lines().enumerate() {
            if let Some((nombre, valor)) = linea.split_once('=')
                && !linea.trim_start().starts_with('#')
            {
                match nombre.trim() {
                    n @ ("plantilla" | "bloqueados" | "obstaculos" | "edificios") => {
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
        let nivel = |(i, mapa): (usize, &String)| {
            if mapa.is_empty() {
                return Ok((con_args.clone().con_su_capital(i), None));
            }
            let texto = cargar(mapa)?;
            let mut config = config.clone();
            config.mapa = mapa.clone();
            config.aplicar_serie()?;
            config.aplicar_mapa(&texto)?;
            config.aplicar_args(args)?;
            Ok((config.con_su_capital(i), Some(texto)))
        };
        (expandir(&con_args.mapas)?.iter().enumerate())
            .map(nivel)
            .collect()
    }
}

/// Reparte las naves capitales que se sortean: no se repite ninguna hasta que han salido las cinco, ni sale dos veces
/// seguidas. Devuelve si había alguna.
pub fn sortear<'a>(niveles: impl Iterator<Item = &'a mut Config>, azar: &mut Azar) -> bool {
    let (mut bolsa, mut anterior) = (Vec::new(), None);
    let mut alguna = false;
    for config in niveles {
        if config.nave_capital == Eleccion::Aleatoria {
            if bolsa.is_empty() {
                bolsa = CAPITALES.to_vec();
                azar.barajar(&mut bolsa);
            }
            let otra = bolsa.iter().rposition(|c| Some(*c) != anterior);
            let capital = bolsa.remove(otra.unwrap_or(0));
            config.poner_capital(capital);
            alguna = true;
        }
        anterior = Some(config.capital);
    }
    alguna
}

/// La configuración con la que viene el juego. Los trucos, siempre apagados.
pub fn de_fabrica() -> String {
    let trucos = ["godMode", "noReload"];
    (trucos.iter()).fold(DE_FABRICA.to_owned(), |texto, truco| {
        escribir_en_mapa(&texto, truco, Some("0"))
    })
}

/// Donde empieza lo de las naves en el fichero de fábrica: va al final.
const DE_LAS_NAVES: &str = "# ===== TU NAVE";
/// Y el que explica sus fichas.
const DE_LAS_FICHAS: &str = "# La ficha de cada una:";

/// Donde empiezan los escudos y las armas de los enemigos: va justo delante.
const DE_LOS_ESCUDOS: &str = "# ===== LOS ESCUDOS";

/// Una configuración de otra versión, puesta al día. Nada, si ya lo está.
pub fn al_dia(texto: &str) -> Option<String> {
    let pasos = [
        torres_al_dia,
        nombres_al_dia,
        escudos_al_dia,
        naves_al_dia,
        barras_al_dia,
        mechas_al_dia,
        ligeros_al_dia,
        cazas_al_dia,
        flota_al_dia,
        cajas_al_dia,
        corbetas_al_dia,
        idioma_al_dia,
    ];
    pasos.into_iter().fold(None, |nuevo, paso| {
        paso(nuevo.as_deref().unwrap_or(texto)).or(nuevo)
    })
}

/// Los que en las versiones de antes eran de los cazas, fuera cual fuera el modelo, y lo que valían de fábrica. Ahora
/// valen para los tres a la vez.
const DE_LOS_TRES: [(&str, &str); 15] = [
    ("dureza-cazas", "1"),
    ("lentitud-cazas", "52"),
    ("lentitud-persecucion", "10"),
    ("vision-cazas", "12"),
    ("espera-cazas", "3"),
    ("color-cazas", "FF3B30"),
    ("escudo-cazas", "10"),
    ("arma-cazas", "Blaster"),
    ("auxiliares-cazas", "Rompescudos, Ninguna"),
    ("dano-cazas", "2"),
    ("dano-rapida-cazas", "1"),
    ("dano-tridente-cazas", "1"),
    ("dano-canon-cazas", "5"),
    ("dano-rompescudos-cazas", "2"),
    ("modelo-cazas", "Dagger"),
];

/// De qué habla uno de ellos: "vision", "dureza"... El modelo va aparte.
fn de_los_tres_cazas(nombre: &str) -> Option<&str> {
    let suyo = DE_LOS_TRES.iter().any(|(n, _)| *n == nombre) && nombre != "modelo-cazas";
    suyo.then(|| nombre.strip_suffix("-cazas").unwrap_or(nombre))
}

/// Donde empieza lo de cada caza en el fichero de fábrica: va delante de las naves.
const DE_LOS_CAZAS: &str = "# ===== LOS CAZAS";

/// Lo de cuando los tres cazas compartían sus números, y solo salía uno. Lo que se hubiera cambiado pasa a los tres; lo
/// que siguiera de fábrica, lo de ahora.
fn cazas_al_dia(texto: &str) -> Option<String> {
    // Unas líneas sueltas dicen justo lo que quieren.
    en_mapa(texto, "espera-cazas").and(en_mapa(texto, "vision-cazas"))?;
    let mut config = Config::default();
    let puesto = |nombre: &str| en_mapa(texto, nombre).map(str::to_owned);
    // Lo que no valga sale como de fábrica.
    for (nombre, de_fabrica) in DE_LOS_TRES {
        if let Some(valor) = puesto(nombre).filter(|v| llano(v) != llano(de_fabrica)) {
            let _ = config.aplicar(nombre, &valor);
        }
    }
    let cambiada = |n: &str| puesto(n).is_some_and(|v| DE_LOS_TRES.iter().all(|d| *d != (n, &*v)));
    if cambiada("arma-cazas") {
        // Con unas armas disparaban más deprisa que lo que se ponía, y con otras, más despacio: ahora es lo que se pone.
        let ponia: f32 = (puesto("espera-cazas")?.parse()).unwrap_or(3.0);
        for clase in config.cazas.iter_mut().map(|c| &mut c.clase) {
            let veces = match clase.principal {
                Some(Arma::Rapida) => 1.0 / 3.0,
                Some(Arma::Canon) => 2.0,
                _ => 1.0,
            };
            clase.espera = (10.0 * ponia * veces).round().clamp(2.0, 600.0) / 10.0;
        }
    }
    for modelo in caza::MODELOS {
        let nombre = format!("color{}", modelo.clave());
        if let Some(valor) = puesto(&nombre) {
            let _ = config.aplicar(&nombre, &valor);
        }
    }
    let parametro = |linea: &str| {
        let (nombre, _) = linea.split_once('=')?;
        (!linea.trim_start().starts_with('#')).then(|| nombre.trim().to_owned())
    };
    let quita = |linea: &str| {
        parametro(linea).is_some_and(|n| {
            let suyo = caza::MODELOS.iter().any(|m| n.ends_with(m.clave()));
            suyo || DE_LOS_TRES.iter().any(|(d, _)| *d == n)
        })
    };
    // Fuera los párrafos que solo hablaban de ellos, y las líneas sueltas.
    let parrafos: Vec<_> = (texto.split("\n\n"))
        .filter(|p| {
            let mut suyos = p.lines().filter(|l| parametro(l).is_some()).peekable();
            suyos.peek().is_none() || !suyos.all(quita)
        })
        .map(|p| {
            let quedan: Vec<_> = p.lines().filter(|l| !quita(l)).collect();
            quedan
                .join("\n")
                .replace(EXPLICABA_LA_PERSECUCION, EXPLICA_EL_EMPUJE)
        })
        .collect();
    let texto = parrafos.join("\n\n");
    let [desde, hasta] = [DE_LOS_CAZAS, DE_LAS_NAVES].map(|m| DE_FABRICA.find(m));
    let cazas = &DE_FABRICA[desde?..hasta?];
    // En una muy antigua ya se ha puesto su sección, con la de los escudos.
    let nuevo = if texto.contains(DE_LOS_CAZAS) {
        let (antes, resto) = texto.split_once(DE_LOS_CAZAS)?;
        let despues = resto.find(DE_LAS_NAVES).map_or("", |i| &resto[i..]);
        format!("{}\n\n{cazas}{despues}", antes.trim_end())
    } else {
        let (antes, despues) = texto.split_at(texto.find(DE_LAS_NAVES).unwrap_or(texto.len()));
        format!("{}\n\n{cazas}{despues}", antes.trim_end())
    };
    let cambios = crate::ajustes::cambios(&Config::default(), &config);
    let nuevo = nuevo.trim_end().to_owned() + "\n";
    Some(cambios.iter().fold(nuevo, |texto, (nombre, valor)| {
        escribir_en_mapa(&texto, nombre, Some(valor))
    }))
}

/// Lo de cuando las siete naves compartían su color, sus vidas, su turbo... Lo que se hubiera cambiado pasa a todas.
fn flota_al_dia(texto: &str) -> Option<String> {
    let parametro = |linea: &str| {
        let (nombre, _) = linea.split_once('=')?;
        (!linea.trim_start().starts_with('#')).then(|| nombre.trim().to_owned())
    };
    let viejo = |n: &str| DE_LA_FLOTA.iter().any(|(antes, ..)| *antes == n);
    // Unas líneas sueltas dicen justo lo que quieren.
    let desde = texto.find(DE_LAS_NAVES)?;
    if !(texto.lines().filter_map(parametro)).any(|n| viejo(&n)) {
        return None;
    }
    let mut config = Config::default();
    // Lo que no valga sale como de fábrica.
    for (nombre, _, de_fabrica) in DE_LA_FLOTA {
        if let Some(valor) = en_mapa(texto, nombre).filter(|v| llano(v) != llano(de_fabrica)) {
            let _ = config.aplicar(nombre, valor);
        }
    }
    let suyo = |n: &str| n == "nave" || TODOS.iter().any(|m| n.ends_with(m.clave()));
    // Lo que ya dijera de cada una manda, salvo lo que acaba de poner otro de estos pasos, que es lo de fábrica.
    let serie = Config::default();
    for nombre in (texto.lines().filter_map(parametro)).filter(|n| suyo(n)) {
        let valor = en_mapa(texto, &nombre).unwrap_or_default();
        if serie
            .valor(&nombre)
            .is_none_or(|v| llano(&v) != llano(valor))
        {
            let _ = config.aplicar(&nombre, valor);
        }
    }
    // Fuera los párrafos que solo hablaban de ellos, y las líneas sueltas. Lo que no era de las naves y se había
    // escrito al final, se queda.
    let quita = |linea: &str| parametro(linea).is_some_and(|n| viejo(&n) || suyo(&n));
    let parrafos: Vec<_> = (texto[..desde].trim_end().split("\n\n"))
        .filter(|p| {
            let mut suyos = p.lines().filter(|l| parametro(l).is_some()).peekable();
            p.starts_with("# =====") || suyos.peek().is_none() || !suyos.all(quita)
        })
        .map(|p| {
            let quedan: Vec<_> = p.lines().filter(|l| !quita(l)).collect();
            quedan.join("\n")
        })
        .collect();
    let sueltas: String = (texto[desde..].lines())
        .filter(|l| parametro(l).is_some() && !quita(l))
        .map(|l| format!("{l}\n"))
        .collect();
    let ellas = &DE_FABRICA[DE_FABRICA.find(DE_LAS_NAVES)?..];
    let mut nuevo = format!("{}\n\n{ellas}{sueltas}", parrafos.join("\n\n").trim_end());
    // Los que traían de fábrica los mechas de antes.
    for (color, antes) in [("color-tanques", "ff8a2b"), ("color-ligeros", "dbbd85")] {
        if en_mapa(&nuevo, color).is_some_and(|v| llano(v) == antes) {
            nuevo = escribir_en_mapa(&nuevo, color, serie.valor(color).as_deref());
        }
    }
    let cambios = crate::ajustes::cambios(&Config::default(), &config);
    Some(cambios.iter().fold(nuevo, |texto, (nombre, valor)| {
        escribir_en_mapa(&texto, nombre, Some(valor))
    }))
}

/// Los de cuando una torre de cohetes tenía dos lanzaderas y cada una aguantaba lo suyo, y cómo se llaman ahora.
const DE_LAS_DOS: [(&str, &str); 3] = [
    ("vida-cabezas", "vida-caja"),
    ("explosion-cabezas", "explosion-caja"),
    ("trozos-cabezas", "trozos-caja"),
];

/// Lo de cuando las torres de cohetes tenían dos lanzaderas: la caja de ahora aguanta lo de las dos. Y los colores que
/// traían de fábrica las dos clases de torres; los que se hubieran elegido se quedan.
fn cajas_al_dia(texto: &str) -> Option<String> {
    let mut cambia = false;
    let lineas: Vec<String> = (texto.lines())
        .map(|linea| {
            let nueva = (!linea.trim_start().starts_with('#'))
                .then(|| linea.split_once('='))
                .flatten()
                .and_then(|(nombre, valor)| {
                    let (nombre, valor) = (nombre.trim(), valor.split(" #").next()?.trim());
                    if let Some((_, ahora)) = DE_LAS_DOS.iter().find(|(n, _)| *n == nombre) {
                        let doble = valor.parse().ok().filter(|_| *ahora == "vida-caja");
                        let valor = doble.map(|n: usize| (2 * n).min(500).to_string());
                        let valor = valor.unwrap_or_else(|| {
                            (linea.split_once('=').map_or("", |(_, v)| v.trim())).to_owned()
                        });
                        return Some(format!("{ahora} = {valor}"));
                    }
                    let era = match nombre {
                        "color-ortoedros" => "a0a0be",
                        "color-lanzacohetes" => "8f9c58",
                        _ => return None,
                    };
                    (llano(valor).trim_start_matches('#') == era)
                        .then(|| format!("{nombre} = F2F5F7"))
                });
            cambia |= nueva.is_some();
            nueva.unwrap_or_else(|| linea.to_owned())
        })
        .collect();
    cambia.then(|| lineas.join("\n") + "\n")
}

/// Los que hasta la 1.54 eran de todas las corbetas.
const DE_LAS_OCHO: [&str; 28] = [
    "tamano-corbetas",
    "velocidad-corbetas",
    "alcance-corbetas",
    "vida-corbetas",
    "blindaje-corbetas",
    "escudo-corbetas",
    "explosion-corbetas",
    "trozos-corbetas",
    "dano-corbetas",
    "dano-rompescudos-corbetas",
    "cadencia-corbetas",
    "velocidad-disparos-corbetas",
    "correccion-corbetas",
    "cohetes-corbetas",
    "dano-cohetes-corbetas",
    "escudo-cohetes-corbetas",
    "ritmo-cohetes-corbetas",
    "recarga-cohetes-corbetas",
    "velocidad-cohetes-corbetas",
    "dano-torretas-corbetas",
    "escudo-torretas-corbetas",
    "cadencia-torretas-corbetas",
    "giro-torretas-corbetas",
    "color-corbetas",
    "color-adorno-corbetas",
    "color-disparos-corbetas",
    "color-motores-corbetas",
    "torretas-corbetas",
];

/// Donde empieza lo de las corbetas en el fichero de fábrica, y lo que va detrás.
const DE_LAS_CORBETAS: &str = "# ===== LAS CORBETAS";
const TRAS_LAS_CORBETAS: &str = "# Volar alrededor de toda la nave capital";

/// Lo de cuando las ocho corbetas compartían sus números. Lo que se hubiera cambiado pasa a todas.
fn corbetas_al_dia(texto: &str) -> Option<String> {
    // Unas líneas sueltas dicen justo lo que quieren.
    en_mapa(texto, "vida-corbetas").and(en_mapa(texto, "color-corbetas"))?;
    let mut config = Config::default();
    let parametro = |linea: &str| {
        let (nombre, _) = linea.split_once('=')?;
        (!linea.trim_start().starts_with('#')).then(|| nombre.trim().to_owned())
    };
    let suyo = |n: &str| DE_LAS_OCHO.contains(&n) || DE_LAS_DOS_CORBETAS.contains(&n);
    let nombres = (texto.lines().filter_map(parametro)).filter(|n| {
        // Lo que ya fuera de una sola se queda.
        suyo(n) || MODELOS_DE_CORBETA.iter().any(|m| n.ends_with(m.clave()))
    });
    // Lo que no valga sale como de fábrica.
    for nombre in nombres {
        if let Some(valor) = en_mapa(texto, &nombre) {
            let _ = config.aplicar(&nombre, valor);
        }
    }
    let [desde, hasta] = [DE_LAS_CORBETAS, TRAS_LAS_CORBETAS].map(|m| DE_FABRICA.find(m));
    let corbetas = &DE_FABRICA[desde?..hasta?];
    // Fuera su párrafo, y las líneas sueltas.
    let parrafos: Vec<_> = (texto.split("\n\n"))
        .map(|p| {
            if p.trim_start().starts_with(DE_LAS_CORBETAS) {
                return corbetas.trim_end().to_owned();
            }
            let quita = |l: &&str| !parametro(l).is_some_and(|n| suyo(&n));
            p.lines().filter(quita).collect::<Vec<_>>().join("\n")
        })
        .collect();
    let mut nuevo = parrafos.join("\n\n");
    if !nuevo.contains(DE_LAS_CORBETAS) {
        nuevo = format!("{}\n\n{corbetas}", nuevo.trim_end());
    }
    let nuevo = nuevo.trim_end().to_owned() + "\n";
    let cambios = crate::ajustes::cambios(&Config::default(), &config);
    Some(cambios.iter().fold(nuevo, |texto, (nombre, valor)| {
        escribir_en_mapa(&texto, nombre, Some(valor))
    }))
}

/// Los que son de las dos que salen, sean las que sean.
const DE_LAS_DOS_CORBETAS: [&str; 12] = [
    "activar-corbetas",
    "altura-corbetas",
    "cara-a-cara-corbetas",
    "corbetas",
    "despiertan-corbetas",
    "distancia-corbetas",
    "encima-corbetas",
    "modelo-corbeta-derecha",
    "modelo-corbeta-izquierda",
    "separacion-corbetas",
    "tiempo-costado-corbetas",
    "tiempo-frente-corbetas",
];

/// Lo que decía el fichero de la persecución y del empuje, que iban juntos, y lo que queda.
const EXPLICABA_LA_PERSECUCION: &str = "# Los cazas te persiguen al verte. Cuánto más lentos son entonces que esa velocidad, en tanto por ciento,
# de 0 a 90, y la fuerza con la que te aparta el choque con un enemigo, de 0 a 5";
const EXPLICA_EL_EMPUJE: &str =
    "# La fuerza con la que te aparta el choque con un enemigo, de 0 a 5";

/// Lo de cuando no había mechas ligeros: ven un 30 % más lejos que los pesados que tuviera puestos, y sus armas son las
/// mismas, que ya hacen menos daño.
fn ligeros_al_dia(texto: &str) -> Option<String> {
    // Unas líneas sueltas dicen justo lo que quieren.
    en_mapa(texto, "espera-tanques")?;
    let falta = en_mapa(texto, "vision-ligeros").is_none();
    let veia: f32 = (en_mapa(texto, "vision-tanques").filter(|_| falta)?)
        .parse()
        .ok()?;
    let ve = (veia * 13.0).round() / 10.0;
    let mut nuevas = format!("{veia}\nvision-ligeros = {}", ve.clamp(1.0, 50.0));
    for que in [
        "dano-",
        "dano-rompescudos-",
        "dano-rapida-",
        "dano-tridente-",
        "dano-canon-",
    ] {
        if let Some(n) = en_mapa(texto, &format!("{que}tanques")) {
            nuevas += &format!("\n{que}ligeros = {n}");
        }
    }
    Some(escribir_en_mapa(texto, "vision-tanques", Some(&nuevas)))
}

/// Lo de cuando las Torres disparaban a todo lo que veían: ahora ven la mitad más lejos de lo que tuvieran puesto, y
/// disparan a un 40 % más. Tampoco había de las de cohetes.
fn torres_al_dia(texto: &str) -> Option<String> {
    let [veia, alcance] = ["vision-ortoedros", "alcance-ortoedros"].map(|n| en_mapa(texto, n));
    // Unas líneas sueltas dicen justo lo que quieren.
    en_mapa(texto, "espera-ortoedros")?;
    let veia: f32 = veia.filter(|_| alcance.is_none())?.parse().ok()?;
    let mas = |veces: f32| (veia * veces).round().clamp(1.0, 100.0);
    let menos = |n: f32| (0.8 * n).round();
    // Las de cohetes, que no había, un 20 % menos que ellas.
    let nuevas = format!(
        "{}\nalcance-ortoedros = {}\nvision-lanzacohetes = {}\nalcance-lanzacohetes = {}",
        mas(1.5),
        mas(1.4),
        menos(mas(1.5)),
        menos(mas(1.4))
    );
    Some(escribir_en_mapa(texto, "vision-ortoedros", Some(&nuevas)))
}

/// Los nombres de cuando las naves los tenían en español: el que se escribe y como acaban sus parámetros.
const EN_ESPANOL: [(&str, &str); 5] = [
    ("Flecha", "-flecha"),
    ("Garra", "-garra"),
    ("Bastión", "-bastion"),
    ("Arpón", "-arpon"),
    ("Halcón", "-halcon"),
];

/// Un parámetro de una nave que se llamaba de otra manera, con el nombre de ahora: "vida-garra" es "vida-claw".
fn parametro_al_dia(nombre: &str) -> Option<String> {
    EN_ESPANOL.iter().find_map(|(antes, clave)| {
        let que = nombre.strip_suffix(clave)?;
        Some(format!("{que}{}", Modelo::de_antes(antes)?.clave()))
    })
}

/// Lo de cuando solo había dos idiomas, y se ponía su nombre.
fn idioma_al_dia(texto: &str) -> Option<String> {
    let cambiada = |linea: &str| -> Option<String> {
        if linea.trim() == "# El idioma de todo lo que se lee en el juego: Inglés o Español" {
            let es = |l: &&str| l.starts_with("# El idioma de todo lo que se lee");
            return DE_FABRICA.lines().find(es).map(str::to_owned);
        }
        let (nombre, valor) = linea.split_once('=')?;
        let valor = valor.split('#').next()?.trim();
        let idioma = Idioma::de(valor).filter(|i| nombre.trim() == "idioma" && i.codigo() != valor);
        Some(format!("idioma = {}", idioma?.codigo()))
    };
    if !texto.lines().any(|l| cambiada(l).is_some()) {
        return None;
    }
    let lineas = (texto.lines()).map(|l| cambiada(l).unwrap_or_else(|| l.to_owned()));
    Some(lineas.collect::<Vec<_>>().join("\n") + "\n")
}

/// Lo de cuando las naves tenían el nombre en español. También cambia en lo que explican los comentarios.
fn nombres_al_dia(texto: &str) -> Option<String> {
    let cambiada = |linea: &str| -> Option<String> {
        if linea.trim_start().starts_with('#') {
            let nueva = EN_ESPANOL.iter().fold(linea.to_owned(), |l, (antes, _)| {
                let ahora = Modelo::de_antes(antes).map_or(*antes, Modelo::nombre);
                l.replace(antes, ahora)
            });
            return (nueva != linea).then_some(nueva);
        }
        let (nombre, valor) = linea.split_once('=')?;
        let suelto = nombre.trim();
        if suelto == "nave" {
            let nave = Modelo::de_antes(valor.split('#').next()?.trim())?;
            return Some(format!("nave = {}", nave.nombre()));
        }
        Some(format!("{} ={valor}", parametro_al_dia(suelto)?))
    };
    let de_una_nave = |l: &str| !l.trim_start().starts_with('#') && cambiada(l).is_some();
    if !texto.lines().any(de_una_nave) {
        return None;
    }
    let lineas = texto
        .lines()
        .map(|l| cambiada(l).unwrap_or_else(|| l.to_owned()));
    Some(lineas.collect::<Vec<_>>().join("\n") + "\n")
}

/// Los de cuando las armas tenían munición, o tardaban unos segundos en recuperar cada disparo, el truco que las
/// daba todas, y lo que gastaban en un escudo las que no son el rompescudos.
fn retirado(nombre: &str) -> bool {
    let sin_nave = (TODOS.iter())
        .find_map(|m| nombre.strip_suffix(m.clave()))
        .unwrap_or(nombre);
    let de_un_arma = |prefijo: &str| {
        (sin_nave.strip_prefix(prefijo)).is_some_and(|clave| CLAVES.contains(&clave))
    };
    nombre.eq_ignore_ascii_case("AllWeapons")
        || de_un_arma("inicio-")
        || de_un_arma("municion-")
        || [
            "recarga-bombas",
            "recarga-ralentizador",
            "recarga-rompescudos",
            "desgaste-escudo",
        ]
        .contains(&sin_nave)
}

/// Lo que explicaba en el fichero de fábrica alguno de los retirados.
const EXPLICABAN: [&str; 2] = [
    "# Los puntos que le quita a un escudo, al tuyo o al de un enemigo, cada golpe que no es de un rompescudos",
    "# Con 0 solo los gasta el rompescudos: una nave que no lo lleve",
];

/// Lo de cuando no todas las armas tenían su barra, ni los menús su color.
fn barras_al_dia(texto: &str) -> Option<String> {
    let nombre_de = |linea: &str| {
        let (nombre, _) = linea.split_once('=')?;
        (!linea.trim_start().starts_with('#')).then(|| nombre.trim().to_owned())
    };
    let suyos: Vec<_> = texto.lines().filter_map(nombre_de).collect();
    let entera = texto.contains(DE_LAS_NAVES) && suyos.iter().any(|n| n == "recarga-lenta");
    let al_dia = !entera || suyos.iter().any(|n| n == "recarga-lenta-armas");
    if al_dia && !suyos.iter().any(|n| retirado(n)) {
        return None;
    }
    if al_dia {
        // Unas líneas sueltas: se quitan las que sobran.
        let quedan: Vec<_> = (texto.lines())
            .filter(|l| !nombre_de(l).is_some_and(|n| retirado(&n)))
            .filter(|l| !EXPLICABAN.iter().any(|e| l.starts_with(e)))
            .collect();
        return Some(quedan.join("\n") + "\n");
    }
    // La de ahora, con lo que decía la de antes.
    let fabrica = de_fabrica();
    let cambia = |n: &&String| !retirado(n) && en_mapa(texto, n) != en_mapa(&fabrica, n);
    Some(
        (suyos.iter().filter(cambia)).fold(fabrica.clone(), |nuevo, nombre| {
            escribir_en_mapa(&nuevo, nombre, en_mapa(texto, nombre))
        }),
    )
}

/// Lo de cuando los enemigos no tenían escudo ni armas para elegir.
fn escudos_al_dia(texto: &str) -> Option<String> {
    let dano = en_mapa(texto, "dano-helicopteros")?;
    if en_mapa(texto, "escudo-helicopteros").is_some() {
        return None;
    }
    // Sus disparos solo frenaban. Ahora para eso cambian de arma, y con la otra hacen daño.
    let texto = match dano {
        "0" => {
            let suyo = Config::default().valor("dano-helicopteros");
            escribir_en_mapa(texto, "dano-helicopteros", suyo.as_deref())
        }
        _ => texto.to_owned(),
    };
    let [desde, hasta] = [DE_LOS_ESCUDOS, DE_LAS_NAVES].map(|m| DE_FABRICA.find(m));
    let escudos = &DE_FABRICA[desde?..hasta?];
    let (antes, despues) = texto.split_at(texto.find(DE_LAS_NAVES).unwrap_or(texto.len()));
    let nuevo = format!("{}\n\n{escudos}{despues}", antes.trim_end());
    Some(nuevo.trim_end().to_owned() + "\n")
}

/// Lo de cuando los mechas eran tanques: tenían tres modelos y no frenaban.
fn mechas_al_dia(texto: &str) -> Option<String> {
    en_mapa(texto, "modelo-tanques")?;
    let explicaba = [
        "# Modelo de los tanques enemigos: ",
        "# dos cañones a los lados; o Antiaereo",
    ];
    let quedan: Vec<_> = (texto.lines())
        .filter(|l| !explicaba.iter().any(|e| l.starts_with(e)))
        .collect();
    let texto = escribir_en_mapa(&(quedan.join("\n") + "\n"), "modelo-tanques", None);
    // Si llevaban lo de fábrica, lo de ahora: usan las tres municiones.
    let suyas = "auxiliares-tanques";
    if en_mapa(&texto, suyas) != Some("Rompescudos, Ninguna") {
        return Some(texto);
    }
    let ahora = Config::default().valor(suyas);
    Some(escribir_en_mapa(&texto, suyas, ahora.as_deref()))
}

/// Hay tres cosas de antes:
/// - Cuando las naves no tenían ficha: lo que se había cambiado de la nave pasa a la que estaba elegida.
/// - Cuando no tenían huecos: llevaban todas las armas a las que les cabía munición.
/// - Cuando solo tenían un hueco para la auxiliar: pasa a ser el segundo.
fn naves_al_dia(texto: &str) -> Option<String> {
    let parametro = |linea: &str| {
        let (nombre, _) = linea.split_once('=')?;
        (!linea.trim_start().starts_with('#')).then(|| nombre.trim().to_owned())
    };
    let viejo = |linea: &str| parametro(linea).is_some_and(|n| DE_TODAS.contains(&n.as_str()));
    let que_de = |nombre: &str| -> Option<(String, &'static str)> {
        let clave = (TODOS.iter()).find_map(|m| nombre.ends_with(m.clave()).then(|| m.clave()))?;
        Some((nombre.strip_suffix(clave)?.to_owned(), clave))
    };
    let de_una = |nombre: &str| {
        que_de(nombre).is_some_and(|(que, _)| {
            que == "auxiliar" || Ficha::de_fabrica(Modelo::Arrow).valor(&que).is_some()
        })
    };
    let suyos: Vec<_> = (texto.lines().filter_map(parametro))
        .filter(|n| de_una(n))
        .collect();
    let sin_huecos = !suyos.is_empty() && !suyos.iter().any(|n| n.starts_with("armas-"));
    let sin_segunda = !suyos.is_empty() && !suyos.iter().any(|n| n.starts_with("auxiliares-"));
    if !texto.lines().any(viejo) && !sin_huecos && !sin_segunda {
        return None;
    }
    // Lo que valía de fábrica cada uno: si no se había tocado, manda la ficha de ahora.
    let de_fabrica = ["5", "2", "3", "1", "10", "5", "5"];
    let tocado = |nombre: &str| {
        let antes: f32 = de_fabrica[DE_TODAS.iter().position(|n| *n == nombre)?]
            .parse()
            .ok()?;
        en_mapa(texto, nombre).filter(|v| v.parse() != Ok(antes))
    };
    let mut config = Config::default();
    if let Some(nave) = en_mapa(texto, "nave") {
        let _ = config.aplicar("nave", nave);
    }
    // Si ya hablaba de cada nave, eso se queda. Lo que no valga sale como de fábrica.
    for nombre in &suyos {
        let _ = config.aplicar(nombre, en_mapa(texto, nombre).unwrap_or_default());
    }
    if sin_huecos {
        for (ficha, nave) in config.fichas.iter_mut().zip(TODOS) {
            let llevaba = |arma: Arma, si_no_lo_dice: bool| {
                let Some(clave) = (arma as usize).checked_sub(1).and_then(|i| CLAVES.get(i)) else {
                    return true;
                };
                let maximo = en_mapa(texto, &format!("maximo-{clave}{}", nave.clave()));
                maximo.map_or(si_no_lo_dice, |m| m.parse() != Ok(0))
            };
            // Las de serie que siguiera llevando y, en el sitio de las otras, las que le quedaran.
            let mut huecos = (ficha.principales).map(|h| h.filter(|a| llevaba(*a, true)));
            let otras: Vec<_> = (ARMAS.into_iter())
                .filter(|a| !huecos.contains(&Some(*a)) && llevaba(*a, false))
                .collect();
            for (hueco, arma) in huecos.iter_mut().filter(|h| h.is_none()).zip(otras) {
                *hueco = Some(arma);
            }
            ficha.principales = huecos;
        }
    }
    for nombre in DE_TODAS {
        let suya = &mut config.fichas[config.nave as usize];
        if let Some(valor) = tocado(nombre)
            && suya.aplicar_de_antes(nombre, valor) == Ok(true)
            && nombre == "velocidad"
        {
            config.velocidad_enemigos = suya.velocidad;
        }
    }
    // Fuera los párrafos que solo hablaban de ellos, y las líneas sueltas.
    let quita =
        |linea: &str| viejo(linea) || parametro(linea).is_some_and(|n| n == "nave" || de_una(&n));
    let parrafos: Vec<_> = (texto.split("\n\n"))
        .filter(|p| {
            // Lo que explica las fichas viene con las nuevas.
            if p.trim_start().starts_with(DE_LAS_FICHAS) {
                return false;
            }
            let mut suyos = p.lines().filter(|l| parametro(l).is_some()).peekable();
            suyos.peek().is_none() || !suyos.all(quita)
        })
        .map(|p| {
            p.lines()
                .filter(|l| !quita(l))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect();
    let ellas = &DE_FABRICA[DE_FABRICA.find(DE_LAS_NAVES)?..];
    let nuevo = format!("{}\n\n{ellas}", parrafos.join("\n\n").trim_end());
    let mut cambios = crate::ajustes::cambios(&Config::default(), &config);
    cambios.push(("nave", config.nave.nombre().to_owned()));
    // Se escriben a mano: el resto del fichero puede tener errores.
    Some(cambios.iter().fold(nuevo, |texto, (nombre, valor)| {
        escribir_en_mapa(&texto, nombre, Some(valor))
    }))
}

/// La primera línea de una configuración que no vale: su número, desde 1, lo que dice y por qué.
pub fn linea_mala(texto: &str) -> Option<(usize, &str, String)> {
    let mut config = Config::default();
    (texto.lines().enumerate()).find_map(|(i, linea)| {
        let error = config.aplicar_linea(linea, Config::aplicar).err()?;
        Some((i + 1, linea.trim(), error))
    })
}

/// Deja como comentarios las líneas que no valen, y dice cuántas eran.
pub fn sin_lineas_malas(texto: &str) -> (String, usize) {
    let (mut config, mut malas) = (Config::default(), 0);
    let lineas: Vec<_> = (texto.lines().enumerate())
        .map(
            |(i, linea)| match config.aplicar_linea(linea, Config::aplicar) {
                Ok(()) => linea.to_owned(),
                Err(e) => {
                    eprintln!("aviso: configuración, línea {}: {e}", i + 1);
                    malas += 1;
                    format!("# {linea}")
                }
            },
        )
        .collect();
    if malas == 0 {
        return (texto.to_owned(), 0);
    }
    (lineas.join("\n") + "\n", malas)
}

/// Lo que dice un mapa de un parámetro. Si lo dice varias veces, vale la última.
pub fn en_mapa<'a>(texto: &'a str, nombre: &str) -> Option<&'a str> {
    (texto.lines().rev())
        .filter(|l| !l.trim_start().starts_with('#'))
        .find_map(|l| l.split_once('=').filter(|(n, _)| n.trim() == nombre))
        .map(|(_, valor)| valor.trim())
}

/// El texto de un mapa con otro valor en un parámetro, o sin él. Lo demás se queda como está.
pub fn escribir_en_mapa(texto: &str, nombre: &str, valor: Option<&str>) -> String {
    let parametro = |l: &str| {
        let (n, _) = l.split_once('=')?;
        (!l.trim_start().starts_with('#')).then(|| n.trim().to_owned())
    };
    let mut lineas: Vec<String> = texto.lines().map(str::to_owned).collect();
    let primera = (lineas.iter()).position(|l| parametro(l).as_deref() == Some(nombre));
    let nueva = valor.map(|v| format!("{nombre} = {v}"));
    if let (Some(i), Some(nueva)) = (primera, &nueva) {
        lineas[i].clone_from(nueva);
    }
    let mut i = 0;
    lineas.retain(|l| {
        i += 1;
        (nueva.is_some() && Some(i - 1) == primera) || parametro(l).as_deref() != Some(nombre)
    });
    if let (None, Some(nueva)) = (primera, nueva) {
        // Detrás del último parámetro o, si no hay, delante de lo primero que no sea un comentario.
        let detras = lineas.iter().rposition(|l| parametro(l).is_some());
        let delante = || {
            let vale = |l: &String| !l.trim().is_empty() && !l.trim_start().starts_with('#');
            lineas.iter().position(vale).unwrap_or(lineas.len())
        };
        lineas.insert(detras.map_or_else(delante, |i| i + 1), nueva);
    }
    let salto = if texto.contains("\r\n") { "\r\n" } else { "\n" };
    let mut nuevo = lineas.join(salto);
    if texto.ends_with('\n') || texto.is_empty() {
        nuevo += salto;
    }
    nuevo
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

pub fn numero<T>(nombre: &str, valor: &str, rango: RangeInclusive<T>) -> Result<T, String>
where
    T: FromStr + PartialOrd + Display,
{
    (valor.parse().ok().filter(|n| rango.contains(n))).ok_or_else(|| {
        let (min, max) = rango.into_inner();
        format!("valor no válido para {nombre}: '{valor}' (debe ser de {min} a {max})")
    })
}

/// Un nombre en minúsculas y sin acentos, para compararlo.
pub fn llano(texto: &str) -> String {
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

/// Como se escribe un color: por su nombre, si lo tiene.
pub fn nombre_de_color(color: u32) -> String {
    match COLORES.iter().find(|(_, c)| *c == color) {
        Some((nombre, _)) => nombre.to_string(),
        None => format!("{color:06X}"),
    }
}

/// Los parámetros que dicen unos mapas, o el fichero de su serie: ahí no vale lo que ponga la
/// configuración.
pub fn los_que_fijan(mapas: &[String]) -> std::collections::HashSet<String> {
    let mut ficheros: Vec<_> = mapas.iter().map(std::path::PathBuf::from).collect();
    let series: std::collections::BTreeSet<_> = ficheros
        .iter()
        .map(|m| m.with_file_name(FICHERO_SERIE))
        .collect();
    ficheros.extend(series);
    let suyos: Vec<_> = (ficheros.iter())
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .flat_map(|texto| {
            (texto.lines())
                .filter(|l| !l.trim_start().starts_with('#'))
                .filter_map(|l| Some(l.split_once('=')?.0.trim().to_owned()))
                .collect::<Vec<_>>()
        })
        .collect();
    // Los que valen para todas las naves fijan el de cada una.
    let de_cada_una = suyos.iter().flat_map(|nombre| {
        let suyos: &[&str] = match nombre.as_str() {
            "dano" => &["dano", "dano-rapida", "dano-tridente", "dano-canon"],
            "potencia-canon" => &["dano-canon"],
            n => match DE_TODAS.iter().position(|d| *d == n) {
                Some(i) => &DE_TODAS[i..=i],
                None => match DE_LA_FLOTA.iter().find(|(antes, ..)| *antes == n) {
                    Some((_, ahora, _)) => std::slice::from_ref(ahora),
                    None => &[],
                },
            },
        };
        (TODOS.iter()).flat_map(move |m| suyos.iter().map(move |s| format!("{s}{}", m.clave())))
    });
    // Y los de antes de los cazas, el de los tres.
    let de_cada_caza = suyos.iter().flat_map(|nombre| {
        let que: &[&str] = match de_los_tres_cazas(nombre) {
            Some("dureza") => &["vida"],
            Some("color") => &["color-disparos"],
            Some(que) => &[que],
            None if nombre == "modelo-cazas" => &["proporcion"],
            None => &[],
        };
        let que: Vec<_> = que.iter().map(|q| q.to_string()).collect();
        (caza::MODELOS.iter()).flat_map(move |m| que.clone().into_iter().map(|q| q + m.clave()))
    });
    let de_cada_una: Vec<_> = de_cada_una.chain(de_cada_caza).collect();
    suyos.into_iter().chain(de_cada_una).collect()
}

/// Si un color es un rojo vivo. Ni el naranja ni el rosa lo son.
fn es_rojo(color: u32) -> bool {
    let [_, r, g, b] = color.to_be_bytes().map(|c| c as f32 / 255.0);
    let (mayor, menor) = (r.max(g).max(b), r.min(g).min(b));
    // Lo que se aparta del rojo hacia el amarillo o hacia el violeta: con 1 ya sería uno de ellos.
    r == mayor && r > 0.3 && menor < 0.5 * r && (g - b).abs() < 0.3 * (mayor - menor)
}

pub fn color(texto: &str) -> Result<u32, String> {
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

    /// La de la última versión en la que las naves compartían casi todo.
    const DE_LA_1_42: &str = include_str!("de_antes/1.42.0.conf");
    use std::collections::HashSet;

    fn leer(fichero: &str, mapa: &str, args: &[&str]) -> Result<Config, String> {
        let args: Vec<_> = args.iter().map(|a| a.to_string()).collect();
        Config::leer(fichero, &args, |_| Ok(mapa.into())).map(|mut niveles| niveles.remove(0).0)
    }

    #[test]
    fn el_idioma_de_antes_pasa_a_su_codigo() {
        let antes = "# El idioma de todo lo que se lee en el juego: Inglés o Español\nidioma = Español\nvidas = 4\n";
        let ahora = idioma_al_dia(antes).unwrap();
        assert!(ahora.contains("languages") && ahora.ends_with("\nidioma = es-ES\nvidas = 4\n"));
        assert_eq!(idioma_al_dia(&ahora), None);
        assert_eq!(idioma_al_dia(DE_FABRICA), None);
        let mut config = Config::default();
        config.aplicar("idioma", "pt-br").unwrap();
        assert_eq!(config.idioma.codigo(), "pt-BR");
        assert!(config.aplicar("idioma", "¿?").is_err());
    }

    #[test]
    fn la_nave_se_elige_por_su_nombre() {
        assert_eq!(leer("", "", &[]).unwrap().nave, Modelo::Arrow);
        for (texto, modelo) in [
            ("Arrow", Modelo::Arrow),
            ("Ala", Modelo::FlatWing),
            ("XWing", Modelo::Kross),
            ("xwing", Modelo::Kross),
        ] {
            let c = leer(&format!("nave = {texto}"), "", &[]).unwrap();
            assert_eq!(c.nave, modelo);
        }
        let error = leer("nave = 2", "", &[]).unwrap_err();
        assert!(error.contains("Arrow, Claw, Gunner"), "{error}");
    }

    #[test]
    fn cada_nivel_tiene_su_nave_capital_con_lo_suyo() {
        let mapas = "plantilla = a,b,c,d,e,f\n";
        let leer = |mas: &str, mapa: &str| {
            Config::leer(&format!("{mapas}{mas}"), &[], |_| Ok(mapa.into()))
                .map(|n| n.into_iter().map(|(c, _)| c).collect::<Vec<_>>())
        };
        let naves = |n: &[Config]| n.iter().map(|c| c.capital).collect::<Vec<_>>();
        let serie = leer("", "cazas = 7").unwrap();
        assert_eq!(naves(&serie)[..5], CAPITALES);
        assert_eq!(serie[5].capital, Capital::Daga);
        // Si no se dice nada, manda el nivel.
        assert!(serie.iter().all(|c| c.clases[2].cuantos == 7));
        assert!(
            serie
                .iter()
                .all(|c| (c.vida_puntos, c.vida_luces) == (25, 20))
        );
        // Lo de una nave manda sobre el nivel, sin multiplicarse, y solo en ella.
        let mas = "multiplicador-cazas = 200\ncazas-martillo = 9\ntanques-martillo = 0\n\
                   ortoedros-martillo = 2\nvida-puntos-martillo = 80\nvida-luces-martillo = 3";
        let serie = leer(mas, "cazas = 7\ntanques = 5").unwrap();
        let de = |i: usize| {
            let c = &serie[i];
            let clases = c.clases.each_ref().map(|c| (c.cuantos, c.multiplicador));
            (
                clases[1].0,
                clases[2],
                clases[3].0,
                c.vida_puntos,
                c.vida_luces,
            )
        };
        assert_eq!(de(1), (0, (9, 100.0), 2, 80, 3));
        assert_eq!(de(2), (5, (7, 200.0), 10, 25, 20));
        // Se puede fijar una para todos, o desde el mapa.
        let todas = leer("nave-capital = manta", "").unwrap();
        assert!(todas.iter().all(|c| c.capital == Capital::Manta));
        let todas = leer("nave-capital = manta", "nave-capital = Lanza").unwrap();
        assert!(todas.iter().all(|c| c.capital == Capital::Lanza));
        assert_eq!(
            naves(&leer("nave-capital = VARIADAS", "").unwrap())[4],
            Capital::Lanza
        );
        let error = leer("nave-capital = Pez", "").unwrap_err();
        assert!(
            error.contains("Daga, Martillo") && error.contains("Variadas"),
            "{error}"
        );
        for mal in [
            "cazas-daga = 51",
            "ortoedros-daga = 11",
            "vida-luces-daga = -1",
            "color-daga = rojo",
        ] {
            assert!(leer(mal, "").is_err(), "{mal}");
        }
    }

    #[test]
    fn las_naves_al_azar_se_reparten_sin_repetir_y_con_lo_suyo() {
        let conf = "plantilla = a,b,c,d,e,f,g,h,i,j,k,l\nnave-capital = aleatoria\ncazas-manta = 9";
        let cargar = |m: &str| {
            let suya = if m == "c" {
                "nave-capital = Lanza\n"
            } else {
                ""
            };
            Ok(format!("{suya}cazas = 4"))
        };
        let mut niveles: Vec<_> = (Config::leer(conf, &[], cargar).unwrap().into_iter())
            .map(|n| n.0)
            .collect();
        let (mut azar, mut primeras) = (Azar::new(), HashSet::new());
        for _ in 0..200 {
            assert!(sortear(niveles.iter_mut(), &mut azar));
            assert_eq!(niveles[2].capital, Capital::Lanza);
            let salen: Vec<_> = (niveles.iter().enumerate())
                .filter(|(i, _)| *i != 2)
                .map(|(_, c)| c.capital)
                .collect();
            for cinco in salen.chunks(5) {
                for (i, c) in cinco.iter().enumerate() {
                    assert!(!cinco[..i].contains(c), "{salen:?}");
                }
            }
            assert!(salen[3..].windows(2).all(|p| p[0] != p[1]), "{salen:?}");
            // Al cambiar de nave se quita lo que había puesto la otra.
            for c in &niveles {
                let cazas = if c.capital == Capital::Manta { 9 } else { 4 };
                assert_eq!(c.clases[2].cuantos, cazas);
            }
            primeras.insert(salen[0].nombre());
        }
        assert_eq!(primeras.len(), 5);
        let mut fijos: Vec<_> =
            Config::leer("plantilla = a,b", &[], |_| Ok(String::new())).unwrap();
        assert!(!sortear(fijos.iter_mut().map(|n| &mut n.0), &mut azar));
    }

    #[test]
    fn en_un_mapa_solo_cambia_el_parametro_que_se_pide() {
        let mapa = "# cazas = 1\nhorizontales = 40\n\ncazas = 6\n\n# Muros\n3-8,2 5,3-6\n";
        assert_eq!(en_mapa(mapa, "cazas"), Some("6"));
        assert_eq!(en_mapa(mapa, "tanques"), None);
        let otro = escribir_en_mapa(mapa, "cazas", Some("12"));
        assert_eq!(otro, mapa.replace("cazas = 6", "cazas = 12"));
        let otro = escribir_en_mapa(mapa, "nave-capital", Some("Manta"));
        assert_eq!(
            otro,
            mapa.replace("cazas = 6\n", "cazas = 6\nnave-capital = Manta\n")
        );
        assert_eq!(escribir_en_mapa(&otro, "nave-capital", None), mapa);
        // Si estaba dos veces, se queda en una; y sin parámetros, va delante de los muros.
        let doble = "cazas = 1\r\n5,5\r\ncazas = 2\r\n";
        assert_eq!(
            escribir_en_mapa(doble, "cazas", Some("3")),
            "cazas = 3\r\n5,5\r\n"
        );
        assert_eq!(
            escribir_en_mapa("# Nada\n5,5", "cazas", Some("3")),
            "# Nada\ncazas = 3\n5,5"
        );
    }

    #[test]
    fn el_modelo_de_los_cazas_de_antes_deja_solo_ese() {
        use caza::Modelo::*;
        let salen = |c: Config| c.cazas.map(|c| c.proporcion);
        assert_eq!(salen(leer("", "", &[]).unwrap()), [1; 3]);
        for (texto, modelo) in [
            ("Dagger", Dagger),
            ("Daga", Dagger),
            ("Red Scorpion", RedScorpion),
            ("redscorpion", RedScorpion),
            ("Tenaza", RedScorpion),
            ("Aguijon", Aguijon),
            ("Aguijón", Aguijon),
        ] {
            let c = leer(&format!("modelo-cazas = {texto}"), "", &[]).unwrap();
            assert_eq!(salen(c), caza::MODELOS.map(|m| (m == modelo) as usize));
        }
        // Un nivel puede llevar los suyos.
        let fichero = "plantilla = m.txt\nmodelo-cazas = Dagger";
        let c = leer(fichero, "proporcion-aguijon = 3\n1,1", &[]).unwrap();
        assert_eq!(salen(c), [1, 0, 3]);
        let error = leer("modelo-cazas = 2", "", &[]).unwrap_err();
        assert!(error.contains("Dagger, Red Scorpion, Aguijon"), "{error}");
    }

    #[test]
    fn cada_caza_tiene_lo_suyo_y_los_parametros_de_antes_valen_para_los_tres() {
        let c = leer(
            "vida-red-scorpion = 40\nblindaje-aguijon = 35\narma-dagger = Tridente\ncolor-dagger = 010203",
            "",
            &["--regeneracion-aguijon", "1.5"],
        )
        .unwrap();
        assert_eq!([0, 1, 2].map(|i| c.cazas[i].vida), [12, 40, 8]);
        assert_eq!([0, 1, 2].map(|i| c.cazas[i].blindaje), [0.0, 20.0, 35.0]);
        assert_eq!(c.cazas[0].clase.principal, Some(Arma::Tridente));
        assert_eq!((c.cazas[0].casco, c.cazas[2].regeneracion), (0x010203, 1.5));
        assert_eq!(c.valor("vida-red-scorpion").as_deref(), Some("40"));
        let c = leer(
            "dureza-cazas = 3\nlentitud-persecucion = 30\ncolor-cazas = verde\nescudo-cazas = 7\nvision-enemigos = 21",
            "",
            &[],
        )
        .unwrap();
        for caza in &c.cazas {
            assert_eq!((caza.vida, caza.persecucion), (36, 30.0));
            assert_eq!((caza.clase.escudo, caza.clase.vision), (7, 21.0));
            assert_eq!(caza.clase.color, c.cazas[1].casco);
        }
        assert_eq!(c.cazas[0].casco, 0xFF750D);
        for mala in [
            "vida-dagger = 0",
            "proporcion-dagger = 11",
            "nada-dagger = 1",
        ] {
            assert!(leer(mala, "", &[]).is_err(), "{mala}");
        }
    }

    /// Como la de la 1.40.0, con unos cuantos cambios.
    fn de_la_1_40(cambios: &[(&str, &str)]) -> String {
        let nueva = de_fabrica();
        let (antes, resto) = nueva.split_once(DE_LOS_CAZAS).unwrap();
        let naves = &resto[resto.find(DE_LAS_NAVES).unwrap()..];
        let suyos = DE_LOS_TRES.map(|(n, v)| {
            let puesto = cambios.iter().find(|(c, _)| *c == n);
            format!("{n} = {}\n", puesto.map_or(v, |(_, v)| v))
        });
        let antes = antes.replace(EXPLICA_EL_EMPUJE, EXPLICABA_LA_PERSECUCION);
        format!("{antes}{}color-dagger = 112233\n\n{naves}", suyos.concat())
    }

    #[test]
    fn una_configuracion_con_los_cazas_iguales_se_pone_al_dia() {
        let lee = |texto: &str| {
            let nueva = al_dia(texto).unwrap();
            assert_eq!((al_dia(&nueva), linea_mala(&nueva)), (None, None));
            for (nombre, _) in DE_LOS_TRES {
                assert_eq!(en_mapa(&nueva, nombre), None, "{nombre}");
            }
            assert!(!nueva.contains("Los cazas te persiguen al verte"));
            assert_eq!(nueva.matches(DE_LOS_CAZAS).count(), 1);
            leer(&nueva, "", &[]).unwrap()
        };
        // Sin cambiar nada, cada uno sale con lo suyo, y los tres mezclados.
        let c = lee(&de_la_1_40(&[]));
        let mut serie = leer(&de_fabrica(), "", &[]).unwrap();
        serie.cazas[0].casco = 0x112233;
        assert_eq!(format!("{c:?}"), format!("{serie:?}"));
        // Lo cambiado pasa a los tres, y lo demás es de cada uno.
        let c = lee(&de_la_1_40(&[
            ("vision-cazas", "30"),
            ("dureza-cazas", "2"),
        ]));
        assert!(
            c.cazas
                .iter()
                .all(|c| c.clase.vision == 30.0 && c.vida == 24)
        );
        assert_eq!([0, 1, 2].map(|i| c.cazas[i].clase.escudo), [10, 16, 6]);
        // Con otra arma siguen disparando al mismo ritmo, y con otro modelo, solo sale ese.
        let c = lee(&de_la_1_40(&[
            ("arma-cazas", "Canon"),
            ("modelo-cazas", "Red Scorpion"),
        ]));
        assert!(c.cazas.iter().all(|c| c.clase.espera == 6.0));
        assert_eq!(c.cazas.map(|c| c.proporcion), [0, 1, 0]);
        // Unas líneas sueltas se quedan como están.
        assert_eq!(al_dia("vision-cazas = 9\n"), None);
    }

    #[test]
    fn cada_corbeta_tiene_lo_suyo_y_los_parametros_de_antes_valen_para_las_ocho() {
        let texto = "vida-corbetas = 70\nvida-moray = 250\ncanones-moray = 1\ntorretas-corbetas = 0\ncupulas-anvil = 1\n";
        let config = leer(texto, "", &[]).unwrap();
        let de = |m: Corbeta| *config.corbetas.de(m);
        assert_eq!(
            (de(Corbeta::Moray).vida, de(Corbeta::Moray).canones),
            (250, 1)
        );
        assert_eq!(
            (de(Corbeta::Anvil).vida, de(Corbeta::Anvil).canones),
            (70, 4)
        );
        assert_eq!(
            (de(Corbeta::Anvil).torretas, de(Corbeta::Anvil).cupulas),
            (0, 1)
        );
        assert_eq!(
            (de(Corbeta::Moray).torretas, de(Corbeta::Moray).cupulas),
            (0, 0)
        );
        for mal in [
            "canones-anvil = 5",
            "lanzaderas-anvil = 3",
            "torretas-anvil = 5",
            "cupulas-anvil = 3",
        ] {
            assert!(leer(mal, "", &[]).is_err(), "{mal}");
        }
    }

    #[test]
    fn una_configuracion_con_las_corbetas_iguales_se_pone_al_dia() {
        let texto = "vidas = 7\n\n# ===== LAS CORBETAS: dos naves\ncorbetas = 1\nactivar-corbetas = 25\nvida-corbetas = 333\n\
                     torretas-corbetas = 0\ncolor-corbetas = verde\nmodelo-corbeta-izquierda = Moray\n\n# Otra cosa\nbrillo = 1\n";
        let nuevo = corbetas_al_dia(texto).unwrap();
        assert!(corbetas_al_dia(&nuevo).is_none());
        for viejo in DE_LAS_OCHO {
            assert!(en_mapa(&nuevo, viejo).is_none(), "{viejo}");
        }
        for (nombre, valor) in [
            ("vidas", "7"),
            ("brillo", "1"),
            ("activar-corbetas", "25"),
            ("modelo-corbeta-izquierda", "Moray"),
            ("vida-anvil", "333"),
            ("vida-nautilus", "333"),
            ("torretas-javelin", "0"),
            ("cupulas-javelin", "0"),
            ("escudo-anvil", "50"),
        ] {
            assert_eq!(en_mapa(&nuevo, nombre), Some(valor), "{nombre}");
        }
        assert_eq!(nuevo.matches(DE_LAS_CORBETAS).count(), 1);
    }

    #[test]
    fn los_tanques_de_antes_pasan_a_ser_mechas_con_sus_tres_municiones() {
        let ahora = de_fabrica();
        let vieja = |suyas: &str| {
            let texto = escribir_en_mapa(&ahora, "auxiliares-tanques", Some(suyas));
            let modelo =
                "# Modelo de los tanques enemigos: Clasico, con torreta\nmodelo-tanques = Cuña\n";
            format!("{modelo}{texto}")
        };
        assert_eq!(al_dia(&vieja("Rompescudos, Ninguna")).unwrap(), ahora);
        // Lo que se hubiera elegido se queda.
        let suya = al_dia(&vieja("Ninguna, Ninguna")).unwrap();
        assert_eq!(
            en_mapa(&suya, "auxiliares-tanques"),
            Some("Ninguna, Ninguna")
        );
        assert_eq!(en_mapa(&suya, "modelo-tanques"), None);
    }

    #[test]
    fn el_modelo_de_los_tanques_de_antes_no_es_un_error() {
        for texto in ["modelo-tanques = Cuña", "modelo-tanques = Clasico"] {
            assert!(leer(texto, "", &[]).is_ok());
        }
    }

    #[test]
    fn los_aerodeslizadores_se_eligen_por_su_nombre() {
        use aerodeslizador::Modelo::*;
        assert_eq!(leer("", "", &[]).unwrap().modelo_aerodeslizadores, Cobra);
        for (texto, modelo) in [
            ("cobra", Cobra),
            ("Libelula", Libelula),
            ("Libélula", Libelula),
        ] {
            let c = leer(&format!("modelo-helicopteros = {texto}"), "", &[]).unwrap();
            assert_eq!(c.modelo_aerodeslizadores, modelo);
        }
        let c = leer("color-cobra = 010203\ncolor-libelula = 040506", "", &[]).unwrap();
        assert_eq!((c.color_cobra, c.color_libelula), (0x010203, 0x040506));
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
        let suya = c.ficha();
        assert_eq!((suya.velocidad, c.dianas, suya.cadencia), (2.0, 3, 4.0));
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
                    c.ficha().velocidad,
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
        let niveles = con(
            "# Nada\nvelocidad = 3\ndano = 3\ncadencia = 3\nrecarga-lenta-armas = 40\n\
                 inicio-canon = 7",
        )
        .unwrap();
        // Manda sobre el fichero, pero no sobre el mapa ni la línea de comandos.
        let c = &niveles[0].0;
        assert_eq!(
            (
                c.ficha().velocidad,
                c.ficha().dano,
                c.ficha().cadencia,
                c.ficha().recarga_lenta_armas
            ),
            (3.0, 4, 9.0, 40.0)
        );
        // Y solo en su carpeta.
        let c = &niveles[1].0;
        assert_eq!(
            (c.ficha().velocidad, c.ficha().recarga_lenta_armas),
            (2.0, 90.0)
        );
        let errores = ["volumen = 3", "jefes = 1", "velocidad = 99"].map(|s| con(s).unwrap_err());
        std::fs::remove_dir_all(&carpeta).unwrap();
        assert!(errores[0].contains("serie.conf, línea 1") && errores[0].contains("solo se puede"));
        assert!(errores[1].contains("desconocido") && errores[2].contains("velocidad"));
    }

    #[test]
    fn los_trucos_se_activan_por_su_nombre() {
        let trucos = |c: Config| [c.sin_dano, c.sin_gasto];
        assert_eq!(trucos(leer("", "", &[]).unwrap()), [false; 2]);
        let fichero = "godMode = 1\nnoReload = 1";
        assert_eq!(trucos(leer(fichero, "", &[]).unwrap()), [true; 2]);
        // El de las armas ya no existe, pero los ficheros de antes lo llevan.
        let fichero = "godmode = 1\nallWeapons = 1\nnoreload = 0";
        assert_eq!(trucos(leer(fichero, "", &[]).unwrap()), [true, false]);
        assert!(leer("godMode = 2", "", &[]).is_err());
    }

    #[test]
    fn cada_tipo_de_enemigo_tiene_sus_parametros() {
        let fichero = "tanques = 1\nortoedros = 2\nlentitud-helicopteros = 30\n\
                       dano-cazas = 5\ncolor-ortoedros = 010203";
        let config = leer(fichero, "", &[]).unwrap();
        let c = config.clases;
        assert_eq!((c[1].cuantos, c[3].cuantos), (1, 2));
        assert_eq!(
            (c[0].lentitud, config.cazas[2].clase.danos[0], c[3].color),
            (30.0, 5, 0x010203)
        );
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
        let mut solo_fichero = Config::default();
        solo_fichero.aplicar_fichero(&de_fabrica()).unwrap();
        // El .conf trae los mismos valores que el programa, salvo los mapas.
        let programa = Config {
            mapas: solo_fichero.mapas.clone(),
            ..Config::default()
        };
        assert_eq!(format!("{solo_fichero:?}"), format!("{programa:?}"));
    }

    #[test]
    fn cada_nave_tiene_su_ficha_y_los_nombres_de_antes_valen() {
        let de = |nave: Modelo| nave as usize;
        let c = leer(
            "nave = harpoon\nvelocidad-claw = 9\ndano-canon-harpoon = 40\nblindaje-arrow = 45",
            "",
            &["--maximo-rapida-harpoon", "50"],
        )
        .unwrap();
        assert_eq!(c.nave, Modelo::Harpoon);
        assert_eq!(c.fichas[de(Modelo::Claw)].velocidad, 9.0);
        assert_eq!(
            (c.ficha().armas[2].dano, c.ficha().armas[0].maximo),
            (40, 50)
        );
        assert_eq!(c.fichas[de(Modelo::Arrow)].blindaje, 45.0);
        // Lo de una no toca a las demás.
        let serie = Ficha::de_fabrica(Modelo::Gunner);
        assert_eq!(c.fichas[de(Modelo::Gunner)], serie);
        // En un mapa, sin el nombre de la nave, vale para todas.
        let c = leer("plantilla = m.txt", "velocidad = 8\nblindaje = 4", &[]).unwrap();
        assert!((c.fichas.iter()).all(|f| (f.velocidad, f.blindaje) == (8.0, 75.0)));
        assert_eq!(c.velocidad_enemigos, 8.0);
        for mala in ["vida-claw = 0", "maximo-canon-nadie = 1", "nada-claw = 1"] {
            assert!(leer(mala, "", &[]).is_err(), "{mala}");
        }
        assert_eq!(c.valor("dano-canon-gunner").as_deref(), Some("30"));
    }

    #[test]
    fn la_configuracion_de_antes_pasa_a_la_nave_que_estaba_elegida() {
        assert_eq!(al_dia(&de_fabrica()), None);
        let antes = "# Mío\nvidas = 7\ngodMode = 1\n\n# La nave\nnave = XWing\n\n# Corre\nvelocidad = 8\n\n\
                     # Sin tocar\nblindaje = 1\n\n# Dos\ndisparos = 6\ncadencia = 4\n\n\
                     dano = 3\npotencia-canon = 10\nbombas = 9\ndano-bombas = 5\n";
        let nuevo = al_dia(antes).unwrap();
        // Con una vez basta.
        assert_eq!(al_dia(&nuevo), None);
        let mut c = Config::default();
        c.aplicar_fichero(&nuevo).unwrap();
        assert_eq!(
            (c.ficha().vidas, c.ficha().disparos, c.sin_dano),
            (7, 6, true)
        );
        assert_eq!((c.nave, c.velocidad_enemigos), (Modelo::Kross, 8.0));
        let serie = Ficha::de_fabrica(Modelo::Kross);
        let suya = c.ficha();
        assert_eq!((suya.velocidad, suya.cadencia, suya.dano), (8.0, 4.0, 3));
        assert_eq!(
            (suya.armas[0].dano, suya.armas[2].dano, suya.bombas),
            (3, 30, 9)
        );
        // Lo que no se había tocado es lo de su ficha de ahora, y las demás naves siguen igual, menos en lo que era de todas.
        assert_eq!((suya.vida, suya.blindaje), (serie.vida, serie.blindaje));
        let arrow = Ficha {
            vidas: 7,
            disparos: 6,
            ..Ficha::de_fabrica(Modelo::Arrow)
        };
        assert_eq!(c.fichas[0], arrow);
        assert!(nuevo.contains("# Mío") && !nuevo.contains("# Dos"));
        assert!(!nuevo.contains("# Corre") && !nuevo.contains("# Sin tocar"));
        // Si ya hablaba de cada nave, eso no se pierde.
        let nuevo = al_dia("nave = Claw\nvida-claw = 99\nvelocidad = 6\n").unwrap();
        let mut c = Config::default();
        c.aplicar_fichero(&nuevo).unwrap();
        assert_eq!(
            (c.nave, c.ficha().vida, c.ficha().velocidad),
            (Modelo::Claw, 99, 6.0)
        );
        assert_eq!(
            nuevo.lines().filter(|l| l.starts_with("vida-claw")).count(),
            1
        );
    }

    #[test]
    fn los_huecos_se_leen_y_se_escriben() {
        let c = leer(
            "",
            "",
            &[
                "--armas-claw",
                "cañon, Ninguna, BOMBAS",
                "--auxiliares-claw",
                "ninguna, rompescudos",
            ],
        )
        .unwrap();
        let ficha = &c.fichas[Modelo::Claw as usize];
        assert_eq!(
            ficha.principales,
            [Some(Arma::Canon), None, Some(Arma::Bombas)]
        );
        assert_eq!(ficha.auxiliares, [None, Some(Auxiliar::Rompescudos)]);
        assert!(!ficha.lleva(Arma::Normal));
        assert_eq!(
            c.valor("armas-claw").as_deref(),
            Some("Canon, Ninguna, Bombas")
        );
        assert_eq!(
            c.valor("auxiliares-claw").as_deref(),
            Some("Ninguna, Rompescudos")
        );
        for mala in [
            "armas-claw = Blaster, Blaster",
            "armas-claw = Ninguna, Ninguna",
            "armas-claw = Blaster, Rapida, Canon, Bombas",
            "armas-claw = Blaster, Laser",
            "auxiliares-claw = Canon",
            "auxiliares-claw = Rompescudos, Rompescudos",
            "auxiliares-claw = Ninguna, Ninguna, Ralentizador",
            "arma-tanques = Bombas",
            "arma-tanques = Blaster, Canon",
            "auxiliares-cazas = Blaster",
            "escudo-claw = 201",
            "escudo-cazas = -1",
            "regeneracion-claw = 51",
            "dano-rompescudos-claw = 0",
            "dano-rompescudos-tanques = 51",
        ] {
            assert!(leer(mala, "", &[]).is_err(), "{mala}");
        }
        // Colocar una que ya estaba las cambia de sitio.
        let ficha = Ficha::de_fabrica(Modelo::Claw);
        let puestas = [Arma::Bombas, Arma::Rapida, Arma::Normal].map(Some);
        assert_eq!(fichas::colocar(ficha.principales, 0, Arma::Bombas), puestas);
    }

    #[test]
    fn una_configuracion_sin_huecos_se_pone_al_dia() {
        // Como la de la 1.16.0: las que no llevaban un arma tenían 0 disparos.
        let vieja: Vec<_> = (DE_LA_1_42.lines())
            .filter(|l| !l.starts_with("armas-") && !l.starts_with("auxiliares-"))
            .map(|l| match l {
                "maximo-canon-claw = 20" => "maximo-canon-claw = 0".to_owned(),
                "maximo-canon-gunner = 40" => "maximo-canon-gunner = 0".to_owned(),
                "vida-claw = 24" => "vida-claw = 77".to_owned(),
                "nave = Arrow" => "nave = Falcon".to_owned(),
                "vidas = 3" => "vidas = 8".to_owned(),
                _ => l.to_owned(),
            })
            .collect();
        let vieja = vieja.join("\n") + "\n";
        let nueva = al_dia(&vieja).unwrap();
        assert_eq!(al_dia(&nueva), None);
        let mut c = Config::default();
        c.aplicar_fichero(&nueva).unwrap();
        let ficha = |m: Modelo| c.fichas[m as usize];
        assert_eq!((c.nave, c.ficha().vidas), (Modelo::Falcon, 8));
        // Lo cambiado sigue, y lo que no llevaba tiene munición por si se le pone.
        let claw = ficha(Modelo::Claw);
        assert_eq!((claw.vida, claw.armas[2].maximo), (77, 20));
        assert_eq!(
            claw.principales,
            Ficha::de_fabrica(Modelo::Claw).principales
        );
        // A la Gunner le habían quitado los misiles: van otras de las que llevaba.
        assert_eq!(
            ficha(Modelo::Gunner).principales,
            [Arma::Normal, Arma::Tridente, Arma::Rapida].map(Some)
        );
        // Todo una sola vez, y con sus explicaciones nuevas.
        for linea in ["armas-claw", "vida-claw", "nave ", "# La ficha de cada una"] {
            let cuantas = nueva.lines().filter(|l| l.starts_with(linea)).count();
            assert_eq!(cuantas, 1, "{linea}");
        }
    }

    #[test]
    fn los_mechas_ligeros_ven_un_30_mas_que_los_pesados_que_hubiera() {
        let vieja = (DE_LA_1_42.lines())
            .filter(|l| !l.contains("ligeros"))
            .collect::<Vec<_>>()
            .join("\n")
            .replace("vision-tanques = 12", "vision-tanques = 14")
            .replace("dano-tanques = 1", "dano-tanques = 3");
        let nueva = al_dia(&vieja).unwrap();
        assert_eq!(al_dia(&nueva), None);
        let mut c = Config::default();
        c.aplicar_fichero(&nueva).unwrap();
        let ligero = &c.clases[Tipo::Ligero as usize];
        assert_eq!(
            (ligero.vision, ligero.danos[0], ligero.fuerza),
            (18.2, 3, 60.0)
        );
        assert_eq!(c.clases[Tipo::Mecha as usize].vision, 14.0);
    }

    /// Como la de la 1.17.0: un solo hueco para la auxiliar, y los enemigos sin escudo ni armas para elegir.
    fn de_la_1_17() -> String {
        let nueva = DE_LA_1_42;
        let (antes, resto) = nueva.split_once(DE_LOS_ESCUDOS).unwrap();
        let naves = &resto[resto.find(DE_LAS_NAVES).unwrap()..];
        let sin = ["escudo-", "regeneracion-"];
        let vieja = (antes.lines().chain(naves.lines()))
            .filter(|l| !sin.iter().any(|s| l.starts_with(s)))
            .filter(|l| !l.contains("-rompescudos-") && !l.contains("ligeros"))
            .map(|l| match l.strip_prefix("auxiliares-") {
                Some(l) => {
                    format!("auxiliar-{}", l.replace("Rompescudos, ", ""))
                }
                None => l.replace("dano-helicopteros = 1", "dano-helicopteros = 0"),
            });
        vieja.collect::<Vec<_>>().join("\n") + "\n"
    }

    #[test]
    fn una_configuracion_sin_escudos_se_pone_al_dia() {
        let vieja = de_la_1_17()
            .replace("vida-claw = 24", "vida-claw = 77")
            .replace("vidas = 3", "vidas = 8")
            .replace("dano-tanques = 1", "dano-tanques = 4")
            .replace(
                "auxiliar-falcon = Ralentizador",
                "auxiliar-falcon = Ninguna",
            );
        let nueva = al_dia(&vieja).unwrap();
        assert_eq!(al_dia(&nueva), None);
        let mut c = Config::default();
        c.aplicar_fichero(&nueva).unwrap();
        // Lo suyo sigue, y lo demás es como de fábrica.
        let ficha = |m: Modelo| c.fichas[m as usize];
        assert_eq!((c.ficha().vidas, ficha(Modelo::Claw).vida), (8, 77));
        assert_eq!((c.clases[1].danos[0], c.clases[0].danos[0]), (4, 1));
        let serie = Config::default();
        for (suya, de_serie) in c.clases.iter().zip(&serie.clases) {
            assert_eq!(suya.escudo, de_serie.escudo);
            assert_eq!(suya.auxiliares, de_serie.auxiliares);
        }
        assert_eq!(
            ficha(Modelo::Claw).auxiliares,
            [Auxiliar::Rompescudos, Auxiliar::Ralentizador].map(Some)
        );
        // Había quitado el ralentizador: sigue quitado.
        assert_eq!(
            ficha(Modelo::Falcon).auxiliares,
            [Some(Auxiliar::Rompescudos), None]
        );
        for linea in [
            "escudo-claw",
            "auxiliares-claw",
            "escudo-tanques",
            "arma-dagger",
            "color-rompescudos-claw",
            DE_LOS_ESCUDOS,
            DE_LAS_NAVES,
        ] {
            let cuantas = nueva.lines().filter(|l| l.starts_with(linea)).count();
            assert_eq!(cuantas, 1, "{linea}");
        }
        assert!(!nueva.contains("\nauxiliar-"));
        // Sin cambiar nada, queda como la de fábrica.
        let nueva = al_dia(&de_la_1_17()).unwrap();
        let mut c = Config::default();
        c.aplicar_fichero(&nueva).unwrap();
        let mut fabrica = Config::default();
        fabrica.aplicar_fichero(&de_fabrica()).unwrap();
        assert_eq!(format!("{c:?}"), format!("{fabrica:?}"));
    }

    #[test]
    fn las_torres_de_dos_lanzaderas_pasan_a_tener_una_caja_que_aguanta_lo_de_las_dos() {
        let vieja = "vida-cabezas = 7 # cada una\nexplosion-cabezas = 4\ntrozos-cabezas = 9\n\
                     color-ortoedros = A0A0BE\ncolor-lanzacohetes = gris\n";
        let nueva = al_dia(vieja).unwrap();
        assert_eq!((al_dia(&nueva), linea_mala(&nueva)), (None, None));
        let c = leer(&nueva, "", &[]).unwrap();
        let suyo = &c.cohetes;
        assert_eq!(
            (suyo.vida_caja, suyo.explosion_caja, suyo.trozos_caja),
            (14, 4.0, 9)
        );
        // Los colores de fábrica pasan a ser los de ahora; los elegidos se quedan.
        let de = |tipo: Tipo| c.clases[tipo as usize].color;
        assert_eq!(
            [de(Tipo::Ortoedro), de(Tipo::Lanzacohetes)],
            [0xF2F5F7, 0x9A9DA6]
        );
        // Como mucho, lo que cabe.
        let nueva = al_dia("vida-cabezas = 400\n").unwrap();
        assert_eq!(leer(&nueva, "", &[]).unwrap().cohetes.vida_caja, 500);
    }

    #[test]
    fn las_torres_de_antes_ven_y_disparan_mas_lejos_que_lo_que_tenian() {
        for (veia, ve, dispara, suyos) in [
            ("20", 30.0, 28.0, [24.0, 22.0]),
            ("25", 38.0, 35.0, [30.0, 28.0]),
            ("90", 100.0, 100.0, [80.0, 80.0]),
        ] {
            let vieja: String = (DE_LA_1_42.lines())
                .filter(|l| !l.starts_with("alcance-ortoedros") && !l.starts_with("atras-"))
                .filter(|l| {
                    !l.contains("cohetes") && !l.contains("-cabezas") && !l.contains("-caja")
                })
                .map(|l| match l.starts_with("vision-ortoedros") {
                    true => format!("vision-ortoedros = {veia}\n"),
                    false => format!("{l}\n"),
                })
                .collect();
            let nueva = al_dia(&vieja).unwrap();
            assert_eq!((al_dia(&nueva), linea_mala(&nueva)), (None, None));
            let mut c = Config::default();
            c.aplicar_fichero(&nueva).unwrap();
            let vision = c.clases[Tipo::Ortoedro as usize].vision;
            assert_eq!((vision, c.alcance_ortoedros), (ve, dispara));
            assert_eq!(c.atras_ortoedros, 0.5);
            let vision = c.clases[Tipo::Lanzacohetes as usize].vision;
            assert_eq!([vision, c.cohetes.alcance], suyos);
        }
        assert_eq!(al_dia("vision-ortoedros = 10\n"), None);
    }

    #[test]
    fn una_configuracion_con_municion_se_pone_al_dia() {
        // Como la de la 1.18.0.
        let vieja: String = (DE_LA_1_42.lines())
            .filter(|l| !l.starts_with("recarga-lenta-armas") && !l.starts_with("color-menus"))
            .map(|l| match l {
                "cadencia-rapida = 10" => "municion-rapida = 100\ncadencia-rapida = 12\n".into(),
                "color = verde" => "color = rojo\n".into(),
                "godMode = 0" => "godMode = 0\nAllWeapons = 1\n".into(),
                "cadencia-bombas = 1" => format!("{l}\nrecarga-bombas = 1.5\n"),
                "maximo-rapida-claw = 300" => {
                    "maximo-rapida-claw = 250\ninicio-rapida-claw = 100\n\
                     recarga-rompescudos-claw = 0.8\n"
                        .into()
                }
                l => format!("{l}\n"),
            })
            .collect();
        let nueva = al_dia(&vieja).unwrap();
        assert_eq!(al_dia(&nueva), None);
        assert!(
            !nueva
                .lines()
                .any(|l| { l.split_once(" = ").is_some_and(|(n, _)| retirado(n)) })
        );
        assert_eq!(linea_mala(&nueva), None);
        let mut c = Config::default();
        c.aplicar_fichero(&nueva).unwrap();
        // Lo suyo sigue. Los menús dejan de ir con la nave.
        assert_eq!(c.fichas[Modelo::Claw as usize].armas[0].maximo, 250);
        assert_eq!(
            (c.ficha().cadencia_rapida, c.ficha().recarga_lenta_armas),
            (12.0, 90.0)
        );
        assert_eq!(
            (c.ficha().color_disparos, c.color_menus),
            (color("rojo").unwrap(), color("verde").unwrap())
        );
        // De unas líneas sueltas solo se quita lo que sobra.
        let suelta = "# Mía\nvidas = 7\ninicio-canon = 3\nrecarga-ralentizador = 2\n";
        assert_eq!(al_dia(suelta).unwrap(), "# Mía\nvidas = 7\n");
    }

    #[test]
    fn los_nombres_en_espanol_de_las_naves_siguen_valiendo() {
        let mia = (DE_LA_1_42.replace("\nnave = Arrow\n", "\nnave = Falcon\n"))
            .replace("\nvida-claw = 24\n", "\nvida-claw = 77\n");
        // La misma, como la de la 1.23.0.
        let vieja = EN_ESPANOL
            .iter()
            .fold(mia.clone(), |texto, (antes, clave)| {
                let nave = Modelo::de_antes(antes).unwrap();
                (texto.replace(nave.nombre(), antes)).replace(nave.clave(), clave)
            });
        assert!(vieja.contains("\nnave = Halcón\n") && vieja.contains("\nvida-garra = 77\n"));
        assert!(!vieja.contains("-claw") && !vieja.contains("Arrow"));
        let mia = al_dia(&mia).unwrap();
        assert_eq!(al_dia(&vieja).unwrap(), mia);
        assert_eq!(al_dia(&mia), None);
        // En un mapa, en una serie o al arrancar, también.
        let fichero = "nave = arpon\nvida-bastion = 50";
        let mut c = leer(fichero, "", &["--escudo-halcon", "7"]).unwrap();
        c.aplicar_mapa("dano-canon-flecha = 33").unwrap();
        let de = |m: Modelo| &c.fichas[m as usize];
        assert_eq!((c.nave, de(Modelo::Gunner).vida), (Modelo::Harpoon, 50));
        assert_eq!(de(Modelo::Arrow).armas[2].dano, 33);
        assert_eq!(de(Modelo::Falcon).escudo, 7);
    }

    #[test]
    fn los_motores_de_los_enemigos_rojos_son_azules_y_los_de_los_demas_rojos() {
        let mut c = Config::default();
        let [blanco, rojo, azul] = [0xFFFFFF, 0xFF2A12, 0x2F7BFF];
        assert_eq!(c.color_motores, blanco);
        let de = |c: &Config, tipo: usize| c.motores_de(c.clases[tipo].color);
        assert_eq!([0, 1, 2].map(|t| de(&c, t)), [rojo, rojo, azul]);
        for (nombre, color) in COLORES {
            assert_eq!(es_rojo(color), nombre == "rojo", "{nombre}");
        }
        // Si se les cambia el color, cambia el de sus motores.
        c.aplicar("color-tanques", "8B0000").unwrap();
        c.aplicar("color-helicopteros", "8B0000").unwrap();
        assert_eq!([0, 1].map(|t| de(&c, t)), [azul, azul]);
        c.aplicar("color-motores-rojos", "blanco").unwrap();
        assert_eq!(de(&c, 0), blanco);
    }

    #[test]
    fn el_desgaste_de_los_escudos_se_quita_y_lo_demas_sigue() {
        // Como la de la 1.23.0, con algo cambiado.
        let mia = DE_LA_1_42.replace("\nvidas = 3\n", "\nvidas = 7\n");
        assert!(mia.contains("\nvidas = 7\n"));
        let antes = "color-rompescudos = ";
        let explica = EXPLICABAN.join(", de 0 a 50.\n");
        let vieja = mia.replace(
            &format!("\n{antes}"),
            &format!("\n{explica}\ndesgaste-escudo = 1\n{antes}"),
        );
        assert_ne!(vieja, mia);
        let mia = al_dia(&mia).unwrap();
        assert_eq!(al_dia(&vieja).unwrap(), mia);
        assert_eq!(al_dia(&mia), None);
        // En un mapa o al arrancar no es un error, y no hace nada.
        assert!(Config::default().aplicar("desgaste-escudo", "5").is_ok());
    }

    #[test]
    fn los_escudos_y_las_armas_de_los_enemigos_se_leen() {
        let c = leer(
            "escudo-tanques = 25\narma-tanques = Cañon\nauxiliares-tanques = Ralentizador\n\
             dano-canon-tanques = 9\ndano-rompescudos-tanques = 4\narma-cazas = Ninguna",
            "",
            &["--escudo-claw", "0"],
        )
        .unwrap();
        let mecha = &c.clases[1];
        assert_eq!((mecha.escudo, mecha.rompe, mecha.danos[3]), (25, 4, 9));
        assert_eq!(mecha.principal, Some(Arma::Canon));
        assert_eq!(mecha.auxiliares, [Some(Auxiliar::Ralentizador), None]);
        assert!(c.cazas.iter().all(|c| c.clase.principal.is_none()));
        assert_eq!(c.fichas[Modelo::Claw as usize].escudo, 0);
        assert_eq!(c.valor("arma-tanques").as_deref(), Some("Canon"));
    }

    #[test]
    fn lo_que_era_de_todas_las_naves_pasa_a_cada_una() {
        // Sin tocar nada, queda como la de fábrica.
        let nueva = al_dia(DE_LA_1_42).unwrap();
        assert_eq!((al_dia(&nueva), linea_mala(&nueva)), (None, None));
        let leida = |texto: &str| {
            let mut c = Config::default();
            c.aplicar_fichero(texto).unwrap();
            c
        };
        assert_eq!(
            format!("{:?}", leida(&nueva)),
            format!("{:?}", leida(&de_fabrica()))
        );
        // Lo cambiado, en todas, y lo de cada una, en la suya.
        let mia = DE_LA_1_42
            .replace("\nescudo = 3\n", "\nescudo = 8\n")
            .replace("\ncolor = verde\n", "\ncolor = rojo\n")
            .replace("\nturbo = 4\n", "\nturbo = 9\n")
            .replace("\nvida-claw = 24\n", "\nvida-claw = 77\n")
            .replace("\nnave = Arrow\n", "\nnave = Kross\n")
            + "cazas = 9\n";
        let nueva = al_dia(&mia).unwrap();
        assert_eq!((al_dia(&nueva), linea_mala(&nueva)), (None, None));
        let c = leida(&nueva);
        for (ficha, modelo) in c.fichas.iter().zip(TODOS) {
            let serie = Ficha::de_fabrica(modelo);
            assert_eq!((ficha.proteccion, ficha.turbo), (8.0, 9.0));
            assert_eq!(ficha.color_disparos, color("rojo").unwrap());
            assert_eq!((ficha.color, ficha.escudo), (serie.color, serie.escudo));
        }
        assert_eq!(c.fichas[Modelo::Claw as usize].vida, 77);
        assert_eq!(c.nave, Modelo::Kross);
        assert_eq!(c.clases[Tipo::Caza as usize].cuantos, 9);
        for (antes, ..) in DE_LA_FLOTA {
            assert_eq!(en_mapa(&nueva, antes), None, "{antes}");
        }
        // En unas líneas sueltas, como las de un mapa, siguen valiendo para todas.
        assert_eq!(al_dia("vidas = 7\n"), None);
        let c = leida("vidas = 7\nescudo = 1\nvidas-claw = 2\n");
        let vidas = c.fichas.map(|f| f.vidas);
        assert_eq!(
            (vidas, c.fichas[3].proteccion),
            ([7, 2, 7, 7, 7, 7, 7, 7, 7, 7, 7], 1.0)
        );
    }
}
