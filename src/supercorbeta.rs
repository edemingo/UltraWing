//! La Super Corbeta, de nuestra flota: no se pilota. Da vueltas sola alrededor de la nave capital, y quien juega es el
//! artillero de una de sus seis torretas, que ve lo que se ve desde los cañones. Cada torreta tiene su escudo y su vida.

use crate::armas::Arma;
use crate::config::{Config, color, nombre_de_color, numero};
use crate::corbetas::torretas::{Mueve, Soporte};
use crate::corbetas::{Bulto, nuestra};
use crate::enemigos::TIPOS;
use crate::mates::*;
use crate::nave::{Modelo, TAMANO, direccion};
use crate::tablero::Tablero;
use crate::viaje;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

/// Lo que se elige para jugar: una de las naves y los mechas, o la Super Corbeta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Elegida {
    Nave(Modelo),
    Super,
}

/// Como se escribe.
const NOMBRE: &str = "SuperCorbeta";

impl Elegida {
    pub fn de(config: &Config) -> Self {
        match config.super_corbeta.usar {
            true => Self::Super,
            false => Self::Nave(config.nave),
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Nave(nave) => nave.nombre(),
            Self::Super => NOMBRE,
        }
    }

    pub fn llamado(nombre: &str) -> Option<Self> {
        match nombre == NOMBRE {
            true => Some(Self::Super),
            false => Modelo::llamado(nombre).map(Self::Nave),
        }
    }

    /// La pone en una configuración.
    pub fn poner(self, config: &mut Config) {
        config.super_corbeta.usar = self == Self::Super;
        if let Self::Nave(nave) = self {
            config.nave = nave;
        }
    }
}

pub const TORRETAS: usize = 6;
/// Las claves de sus nombres, en el orden de `nuestra::soportes`.
pub const NOMBRES: [&str; TORRETAS] = [
    "super.delantera-derecha",
    "super.trasera-derecha",
    "super.delantera-izquierda",
    "super.trasera-izquierda",
    "super.la-de-arriba",
    "super.la-de-abajo",
];
/// Lo que rodea a una bola y cuenta como la torreta, en veces su radio, y ese radio en las medidas de la nave.
const ALCANZA: f32 = 1.9;
const BOLA: f32 = 0.0208;
/// Dónde está el ojo del artillero, en radios de la bola.
const OJO: V3 = [0.0, 0.0, 0.1];
/// Las veces que sube y baja en cada vuelta, y lo que baja por debajo de la cubierta, en partes de lo que sube.
const SUBIDAS: f32 = 2.0;
const HONDO: f32 = 0.35;
/// Lo que se ladea en las curvas, y los segundos en los que lo hace.
const LADEO: f32 = 0.16;
const LADEARSE: f32 = 2.5;
/// Cada cuántos segundos cambian de blanco los enemigos, y la parte de las veces que es la nave y no una torreta.
const CAMBIAR: f32 = 5.0;
const A_LA_NAVE: f32 = 0.5;
const A_LA_TUYA: f32 = 0.6;
/// Los segundos que tardan los cañones en volver a su sitio tras disparar, y lo que retroceden, en radios.
const RETROCESO: f32 = 0.35;
const CULATAZO: f32 = 0.45;

/// Lo que se puede cambiar de ella.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ajustes {
    /// Si se juega con ella en lugar de con una nave.
    pub usar: bool,
    /// Las veces que es mayor que las otras naves, y los huecos por segundo.
    pub tamano: f32,
    pub velocidad: f32,
    /// Los huecos que deja hasta la nave capital, y los que sube sobre su cubierta.
    pub distancia: f32,
    pub altura: f32,
    pub vida: usize,
    pub escudo: usize,
    pub regeneracion: f32,
    /// Desde dónde la ven los cazas, los aerodeslizadores y las torres.
    pub vision: f32,
    /// De cada torreta.
    pub vida_torretas: usize,
    pub escudo_torretas: usize,
    /// Los segundos entre dos disparos, y lo que hacen los dos proyectiles juntos, a lo que sea y a un escudo.
    pub espera: f32,
    pub dano: usize,
    pub rompe: usize,
    pub rapidez: f32,
    pub color: u32,
    pub color_luces: u32,
    pub color_motores: u32,
    pub color_disparos: u32,
    pub color_rompescudos: u32,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            usar: false,
            tamano: 64.0,
            velocidad: 6.0,
            distancia: 22.0,
            altura: 45.0,
            vida: 400,
            escudo: 300,
            regeneracion: 2.0,
            vision: 80.0,
            vida_torretas: 200,
            escudo_torretas: 150,
            espera: 1.3,
            dano: 30,
            rompe: 30,
            rapidez: 60.0,
            color: 0xEDF2FF,
            color_luces: 0x4DEBFF,
            color_motores: 0xB8EDFF,
            color_disparos: 0x3DFF7A,
            color_rompescudos: 0xFF5FA8,
        }
    }
}

impl Ajustes {
    /// Lo que hay que escribir en el fichero.
    pub fn valor(&self, nombre: &str) -> Option<String> {
        Some(match nombre {
            "super-corbeta" => (self.usar as u8).to_string(),
            "tamano-super" => self.tamano.to_string(),
            "velocidad-super" => self.velocidad.to_string(),
            "distancia-super" => self.distancia.to_string(),
            "altura-super" => self.altura.to_string(),
            "vida-super" => self.vida.to_string(),
            "escudo-super" => self.escudo.to_string(),
            "regeneracion-super" => self.regeneracion.to_string(),
            "vision-super" => self.vision.to_string(),
            "vida-torretas-super" => self.vida_torretas.to_string(),
            "escudo-torretas-super" => self.escudo_torretas.to_string(),
            "espera-torretas-super" => self.espera.to_string(),
            "dano-torretas-super" => self.dano.to_string(),
            "rompescudos-torretas-super" => self.rompe.to_string(),
            "velocidad-disparos-super" => self.rapidez.to_string(),
            "color-super" => nombre_de_color(self.color),
            "color-luces-super" => nombre_de_color(self.color_luces),
            "color-motores-super" => nombre_de_color(self.color_motores),
            "color-disparos-super" => nombre_de_color(self.color_disparos),
            "color-rompescudos-super" => nombre_de_color(self.color_rompescudos),
            _ => return None,
        })
    }

    /// Pone uno de sus parámetros. Dice si es uno de ellos.
    pub fn aplicar(&mut self, nombre: &str, valor: &str) -> Result<bool, String> {
        match nombre {
            "super-corbeta" => self.usar = numero(nombre, valor, 0..=1)? == 1,
            "tamano-super" => self.tamano = numero(nombre, valor, 20.0..=100.0)?,
            "velocidad-super" => self.velocidad = numero(nombre, valor, 1.0..=20.0)?,
            "distancia-super" => self.distancia = numero(nombre, valor, 15.0..=100.0)?,
            "altura-super" => self.altura = numero(nombre, valor, 10.0..=100.0)?,
            "vida-super" => self.vida = numero(nombre, valor, 1..=5000)?,
            "escudo-super" => self.escudo = numero(nombre, valor, 0..=5000)?,
            "regeneracion-super" => self.regeneracion = numero(nombre, valor, 0.0..=50.0)?,
            "vision-super" => self.vision = numero(nombre, valor, 20.0..=300.0)?,
            "vida-torretas-super" => self.vida_torretas = numero(nombre, valor, 1..=5000)?,
            "escudo-torretas-super" => self.escudo_torretas = numero(nombre, valor, 0..=5000)?,
            "espera-torretas-super" => self.espera = numero(nombre, valor, 0.1..=10.0)?,
            "dano-torretas-super" => self.dano = numero(nombre, valor, 1..=500)?,
            "rompescudos-torretas-super" => self.rompe = numero(nombre, valor, 0..=500)?,
            "velocidad-disparos-super" => self.rapidez = numero(nombre, valor, 18.0..=150.0)?,
            "color-super" => self.color = color(valor)?,
            "color-luces-super" => self.color_luces = color(valor)?,
            "color-motores-super" => self.color_motores = color(valor)?,
            "color-disparos-super" => self.color_disparos = color(valor)?,
            "color-rompescudos-super" => self.color_rompescudos = color(valor)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub fn escala(&self) -> f32 {
        TAMANO * self.tamano
    }
}

/// Lo que ocupa, sin las torretas, que van aparte.
fn bulto() -> &'static Bulto {
    static BULTO: OnceLock<Bulto> = OnceLock::new();
    BULTO.get_or_init(|| Bulto::new(nuestra::piezas(), &[]))
}

/// La configuración con la que se juega con ella. Nada, si se juega con otra nave. Hacerlo dos veces da lo mismo.
pub fn preparar(config: &Config) -> Option<Config> {
    let suyo = config.super_corbeta;
    if !suyo.usar {
        return None;
    }
    let mut c = config.clone();
    // Hace falta sitio para dar la vuelta entera.
    c.vuelo_libre = true;
    let ancho = 2.0 * bulto().medio() * suyo.escala();
    c.margen_vuelo = c.margen_vuelo.max(suyo.distancia + ancho + 12.0);
    c.armas_avanzadas = false;
    let ficha = &mut c.fichas[c.nave as usize];
    ficha.velocidad = suyo.velocidad;
    (ficha.vida, ficha.blindaje) = (suyo.vida, 0.0);
    (ficha.escudo, ficha.regeneracion) = (suyo.escudo, suyo.regeneracion);
    ficha.vidas = 1;
    ficha.principales = [Some(Arma::Normal), None, None];
    ficha.auxiliares = [None; 2];
    (ficha.dano, ficha.cadencia) = (suyo.dano, 1.0 / suyo.espera);
    (ficha.turbo, ficha.estela) = (0.0, 0.0);
    ficha.color = suyo.color;
    ficha.color_disparos = suyo.color_disparos;
    ficha.color_rompescudos = suyo.color_rompescudos;
    // Es enorme: la ven desde lejos, por donde sea que mire el artillero, y le disparan más a la vez.
    c.frente_nave = 360.0;
    c.radar = c.radar.max(if c.radar > 0.0 { suyo.vision } else { 0.0 });
    for (clase, tipo) in c.clases.iter_mut().zip(TIPOS) {
        if !tipo.es_mecha() {
            clase.vision = clase.vision.max(suyo.vision);
        }
    }
    for caza in &mut c.cazas {
        caza.clase.vision = caza.clase.vision.max(suyo.vision);
    }
    c.alcance_ortoedros = c.alcance_ortoedros.max(suyo.vision);
    c.cohetes.alcance = c.cohetes.alcance.max(suyo.vision);
    c.atacantes = c.atacantes.max(6);
    c.atacantes_aerodeslizadores = c.atacantes_aerodeslizadores.max(3);
    c.corbetas.distancia = c.corbetas.distancia.max(60.0);
    for corbeta in &mut c.corbetas.cada {
        corbeta.alcance = corbeta.alcance.max(suyo.vision);
    }
    Some(c)
}

/// Por dónde da la vuelta: a la misma distancia de la caja en la que cabe la nave capital, con las esquinas redondas.
#[derive(Clone, Copy, Debug)]
struct Ruta {
    min: [f32; 2],
    max: [f32; 2],
    radio: f32,
    alturas: [f32; 2],
}

impl Ruta {
    fn new(tablero: &Tablero, suyo: &Ajustes) -> Option<Self> {
        let chapa = &tablero.fuera.as_ref()?.chapa;
        Some(Self {
            min: [chapa.min[0], chapa.min[2]],
            max: [chapa.max[0], chapa.max[2]],
            radio: suyo.distancia + bulto().medio() * suyo.escala(),
            alturas: [-HONDO * suyo.altura, suyo.altura],
        })
    }

    fn entera(&self) -> f32 {
        let [ancho, largo] = [0, 1].map(|i| self.max[i] - self.min[i]);
        2.0 * (ancho + largo) + TAU * self.radio
    }

    /// Dónde está y hacia dónde va después de recorrer cierta distancia. La nave capital le queda siempre a la derecha.
    fn en(&self, recorrido: f32) -> (V3, f32) {
        let entera = self.entera();
        let parte = recorrido.rem_euclid(entera) / entera;
        let [[x0, z0], [x1, z1]] = [self.min, self.max];
        let (r, curva) = (self.radio, FRAC_PI_2 * self.radio);
        // Cada lado, con la esquina que lo sigue: de dónde sale, hacia dónde va y lo que mide.
        let lados = [
            ([x0 - r, z1], [0.0, -1.0], z1 - z0),
            ([x0, z0 - r], [1.0, 0.0], x1 - x0),
            ([x1 + r, z0], [0.0, 1.0], z1 - z0),
            ([x1, z1 + r], [-1.0, 0.0], x1 - x0),
        ];
        let mut queda = recorrido.rem_euclid(entera);
        let mut llano = ([x0 - r, z1], 0.0);
        for (i, (sale, [dx, dz], mide)) in lados.into_iter().enumerate() {
            let rumbo = i as f32 * FRAC_PI_2;
            if queda <= mide {
                llano = ([sale[0] + dx * queda, sale[1] + dz * queda], rumbo);
                break;
            }
            queda -= mide;
            if queda <= curva {
                let a = queda / r;
                let (s, c) = a.sin_cos();
                // El centro de la curva, a su derecha.
                let centro = [sale[0] + dx * mide - dz * r, sale[1] + dz * mide + dx * r];
                let sitio = [
                    centro[0] + r * (dz * c + dx * s),
                    centro[1] + r * (-dx * c + dz * s),
                ];
                llano = (sitio, rumbo + a);
                break;
            }
            queda -= curva;
        }
        let ([x, z], rumbo) = llano;
        let sube = 0.5 + 0.5 * (TAU * SUBIDAS * parte).cos();
        let [abajo, arriba] = self.alturas;
        ([x, abajo + (arriba - abajo) * sube, z], rumbo)
    }
}

/// Una torreta: a dónde apunta, lo que le queda y cuándo puede volver a disparar.
#[derive(Clone, Copy, Debug)]
pub struct Torreta {
    pub angulos: [f32; 2],
    pub escudo: f32,
    pub vida: f32,
    /// Segundos que faltan para el siguiente disparo, y la pareja de cañones que lo hará.
    pub espera: f32,
    pareja: usize,
    /// Segundos desde que disparó, y desde el último impacto.
    disparo: f32,
    pub tocada: f32,
}

impl Torreta {
    pub fn viva(&self) -> bool {
        self.vida > 0.0
    }
}

/// Lo que toca un disparo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parte {
    Casco,
    Torreta(usize),
}

pub struct SuperCorbeta {
    pub ajustes: Ajustes,
    escala: f32,
    ruta: Ruta,
    recorrido: f32,
    pub centro: V3,
    rumbo: f32,
    alza: f32,
    alabeo: f32,
    pub velocidad: V3,
    pub torretas: [Torreta; TORRETAS],
    /// La que lleva el artillero.
    pub actual: usize,
    /// A qué disparan ahora los enemigos, dónde, y los segundos que faltan para que cambien.
    blanco: (Parte, V3),
    cambia: f32,
    /// Si se ve desde fuera: en la escena final, o al perderla.
    pub desde_fuera: bool,
    escapada: Option<Escapada>,
}

/// La escena final: dónde estaba al empezarla.
#[derive(Clone, Copy)]
struct Escapada {
    desde: V3,
    hacia: V3,
    afuera: V3,
    destino: Option<V3>,
}

fn vuelta(desde: f32, hasta: f32) -> f32 {
    (hasta - desde + PI).rem_euclid(TAU) - PI
}

fn suave(t: f32, de: f32, a: f32) -> f32 {
    let parte = ((t - de) / (a - de)).clamp(0.0, 1.0);
    parte * parte * (3.0 - 2.0 * parte)
}

impl SuperCorbeta {
    /// Nada, si no se puede volar alrededor de la nave capital.
    pub fn new(ajustes: Ajustes, tablero: &Tablero) -> Option<Self> {
        let ruta = Ruta::new(tablero, &ajustes)?;
        let mut nueva = Self {
            ajustes,
            escala: ajustes.escala(),
            ruta,
            recorrido: 0.0,
            centro: [0.0; 3],
            rumbo: 0.0,
            alza: 0.0,
            alabeo: 0.0,
            velocidad: [0.0; 3],
            torretas: [Torreta {
                angulos: [0.0; 2],
                escudo: ajustes.escudo_torretas as f32,
                vida: ajustes.vida_torretas as f32,
                espera: 0.0,
                pareja: 0,
                disparo: RETROCESO,
                tocada: f32::INFINITY,
            }; TORRETAS],
            // La de delante a la derecha: la nave capital le queda enfrente.
            actual: 0,
            blanco: (Parte::Casco, [0.0; 3]),
            cambia: 0.0,
            desde_fuera: false,
            escapada: None,
        };
        nueva.avanzar(0.0);
        nueva.mirar_a(tablero);
        Some(nueva)
    }

    /// Las laterales de la derecha y las de en medio empiezan mirando a la cubierta.
    fn mirar_a(&mut self, tablero: &Tablero) {
        let cubierta = [
            tablero.columnas as f32 / 2.0,
            0.0,
            tablero.filas as f32 / 2.0,
        ];
        for i in 0..TORRETAS {
            let hacia = resta(cubierta, self.sitio_de(i));
            let soporte = self.soporte(i);
            let suyos = soporte.angulos(self.giro().al_reves().girar(hacia));
            // Las del otro costado le dan la espalda.
            if i != 2 && i != 3 {
                self.torretas[i].angulos = con_topes(soporte, suyos);
            }
        }
    }

    pub fn escala(&self) -> f32 {
        self.escala
    }

    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 0.0, 1.0], self.alabeo)
            .luego(Giro::new([1.0, 0.0, 0.0], self.alza))
            .luego(Giro::new([0.0, 1.0, 0.0], -self.rumbo))
    }

    pub fn soporte(&self, cual: usize) -> &'static Soporte {
        &nuestra::soportes()[cual]
    }

    /// Dónde está un punto de sus piezas.
    pub fn en(&self, punto: V3) -> V3 {
        suma(self.centro, por(self.giro().girar(punto), self.escala))
    }

    /// El centro de una de sus torretas.
    pub fn sitio_de(&self, cual: usize) -> V3 {
        self.en(self.soporte(cual).sitio)
    }

    /// El radio con el que cuenta una torreta.
    pub fn radio_de_torreta(&self) -> f32 {
        ALCANZA * BOLA * self.escala
    }

    pub fn la_suya(&self) -> &Torreta {
        &self.torretas[self.actual]
    }

    /// Sigue su vuelta, y se recargan los cañones.
    pub fn avanzar(&mut self, segundos: f32) {
        for t in &mut self.torretas {
            t.espera = (t.espera - segundos).max(0.0);
            t.disparo += segundos;
            t.tocada += segundos;
        }
        self.cambia -= segundos;
        self.recorrido += self.ajustes.velocidad * segundos;
        let (sitio, rumbo) = self.ruta.en(self.recorrido);
        let (luego, gira) = self.ruta.en(self.recorrido + 1.0);
        let va = resta(luego, sitio);
        self.velocidad = por(unitario(va), self.ajustes.velocidad);
        (self.centro, self.rumbo) = (sitio, rumbo);
        self.alza = va[1].atan2(va[0].hypot(va[2]));
        // Se ladea hacia dentro de la curva, que es hacia la nave capital.
        let quiere = -LADEO * (vuelta(rumbo, gira) * self.ruta.radio).clamp(0.0, 1.0);
        let parte = 1.0 - (-segundos / LADEARSE).exp();
        self.alabeo += (quiere - self.alabeo) * parte;
    }

    /// Pasa a la siguiente torreta que quede, o a la anterior. Devuelve si hay otra.
    pub fn pasar(&mut self, adelante: bool) -> bool {
        let paso = if adelante { 1 } else { TORRETAS - 1 };
        let otra = (1..TORRETAS)
            .map(|i| (self.actual + i * paso) % TORRETAS)
            .find(|i| self.torretas[*i].viva());
        if let Some(otra) = otra {
            self.actual = otra;
        }
        otra.is_some()
    }

    pub fn quedan(&self) -> usize {
        self.torretas.iter().filter(|t| t.viva()).count()
    }

    /// Hacia dónde apunta la que se lleva: el rumbo y lo que sube.
    pub fn punteria(&self) -> [f32; 2] {
        let apunta = (self.soporte(self.actual)).giro(Mueve::Apunta, self.la_suya().angulos);
        let [x, y, z] = self.giro().girar(apunta.girar([0.0, 0.0, -1.0]));
        [x.atan2(-z), y.clamp(-1.0, 1.0).asin()]
    }

    /// Apunta la que se lleva hacia donde se pide, sin pasar de sus topes. Devuelve hacia dónde queda.
    pub fn apuntar(&mut self, [frente, alza]: [f32; 2]) -> [f32; 2] {
        let hacia = self.giro().al_reves().girar(direccion(frente, alza));
        let soporte = self.soporte(self.actual);
        let quiere = soporte.angulos(hacia);
        let suyos = con_topes(soporte, quiere);
        self.torretas[self.actual].angulos = suyos;
        if suyos == quiere {
            return [frente, alza];
        }
        let [queda, alza] = self.punteria();
        // Sin dar la vuelta entera.
        [frente + vuelta(frente, queda), alza]
    }

    /// Desde dónde mira el artillero.
    pub fn ojo(&self) -> V3 {
        let soporte = self.soporte(self.actual);
        self.en(soporte.en(self.la_suya().angulos, OJO))
    }

    /// Las dos bocas de las que sale el siguiente disparo, si ya puede.
    pub fn disparar(&mut self) -> Option<[V3; 2]> {
        let t = self.torretas[self.actual];
        if t.espera > 0.0 || !t.viva() {
            return None;
        }
        let soporte = self.soporte(self.actual);
        let bocas = &soporte.clase.bocas()[2 * t.pareja..][..2];
        let bocas = [bocas[0], bocas[1]].map(|b| self.en(soporte.en(t.angulos, b)));
        let t = &mut self.torretas[self.actual];
        (t.espera, t.pareja, t.disparo) = (self.ajustes.espera, 1 - t.pareja, 0.0);
        Some(bocas)
    }

    /// Lo recargada que está la que se lleva, de 0 a 1.
    pub fn carga(&self) -> f32 {
        1.0 - self.la_suya().espera / self.ajustes.espera
    }

    /// Lo que están hacia atrás los cañones de una por su último disparo.
    pub fn retroceso(&self, cual: usize) -> f32 {
        let t = &self.torretas[cual];
        CULATAZO * BOLA * (1.0 - t.disparo / RETROCESO).max(0.0)
    }

    /// Lo que hay en un punto, o a menos de cierta distancia.
    pub fn que_toca(&self, punto: V3, margen: f32) -> Option<Parte> {
        let hasta = resta(punto, self.centro);
        if largo(hasta) > 1.5 * self.escala + margen {
            return None;
        }
        let radio = self.radio_de_torreta() + margen;
        let torreta = (0..TORRETAS)
            .find(|i| self.torretas[*i].viva() && largo(resta(punto, self.sitio_de(*i))) < radio);
        if let Some(i) = torreta {
            return Some(Parte::Torreta(i));
        }
        let suyo = por(self.giro().al_reves().girar(hasta), 1.0 / self.escala);
        (bulto().mas_cerca(suyo, margen / self.escala)).map(|_| Parte::Casco)
    }

    /// Las bolas que la cubren, para que los que vuelan no se metan en ella.
    pub fn bolas(&self) -> impl Iterator<Item = (V3, f32)> {
        let radio = 0.36 * self.escala;
        (-3..=3).map(move |i| (self.en([0.0, 0.0, i as f32 * 0.33]), radio))
    }

    /// A qué disparan los enemigos: a ratos a una torreta, casi siempre la del artillero, y a ratos a la nave.
    pub fn elegir_blanco(&mut self, azar: &mut Azar) {
        let roto = match self.blanco.0 {
            Parte::Torreta(i) => !self.torretas[i].viva(),
            Parte::Casco => false,
        };
        if self.cambia > 0.0 && !roto {
            return;
        }
        self.cambia = CAMBIAR;
        let vivas: Vec<_> = (0..TORRETAS).filter(|i| self.torretas[*i].viva()).collect();
        self.blanco = if azar.parte() < A_LA_NAVE || vivas.is_empty() {
            let z = 1.7 * azar.parte() - 0.85;
            (Parte::Casco, [0.0, 0.0, z])
        } else {
            let cual = match azar.parte() < A_LA_TUYA {
                true => self.actual,
                false => vivas[azar.menor(vivas.len())],
            };
            (Parte::Torreta(cual), self.soporte(cual).sitio)
        };
    }

    pub fn blanco(&self) -> (Parte, V3) {
        (self.blanco.0, self.en(self.blanco.1))
    }

    /// Lo que se ve al perderla: un ojo lejos, por fuera, y el centro.
    pub fn vista_de_fuera(&self) -> (V3, V3) {
        let lejos = por(self.giro().girar([-0.75, 0.55, -1.2]), 1.9 * self.escala);
        (suma(self.centro, lejos), self.centro)
    }

    /// Empieza la escena final: se aleja de la que revienta y, si hay otra, va hacia ella.
    pub fn escapar(&mut self, destino: Option<V3>) {
        let medio = [0, 1].map(|i| (self.ruta.min[i] + self.ruta.max[i]) / 2.0);
        let afuera = unitario([self.centro[0] - medio[0], 0.0, self.centro[2] - medio[1]]);
        self.desde_fuera = true;
        self.escapada = Some(Escapada {
            desde: self.centro,
            hacia: unitario([self.velocidad[0], 0.0, self.velocidad[2]]),
            afuera,
            destino,
        });
    }

    /// Un instante de ella: devuelve el ojo y a lo que mira. Con otra nave a la que ir hay un corte, y se la ve ya de
    /// camino.
    pub fn escena(&mut self, t: f32) -> (V3, V3) {
        let Some(e) = self.escapada else {
            return self.vista_de_fuera();
        };
        let largo_suyo = self.escala;
        if let Some(destino) = e.destino.filter(|_| t >= CORTE) {
            let hasta = resta(destino, e.desde);
            let llano = unitario([hasta[0], 0.0, hasta[2]]);
            let lejos = hasta[0].hypot(hasta[2]);
            // Ha dejado atrás la que ha reventado, y acelera hasta quedarse cerca de la otra.
            let sale = (0.35 * lejos).min(260.0);
            let llega = (lejos - 4.5 * largo_suyo).max(sale + 20.0);
            let corre = ((t - CORTE) / (FINAL - CORTE)).clamp(0.0, 1.0);
            let va = sale + (llega - sale) * corre * corre * (0.4 + 0.6 * corre);
            let sube = destino[1] - e.desde[1] + 1.1 * largo_suyo;
            self.centro = suma(e.desde, por(llano, va));
            self.centro[1] += sube;
            self.rumbo = llano[0].atan2(-llano[2]);
            self.alza = -0.04;
            self.alabeo = 0.1 * (1.0 - corre);
            let velocidad = (llega - sale) / (FINAL - CORTE);
            self.velocidad = por(llano, velocidad);
            let ojo = self.en([0.9 - 0.25 * corre, 0.55, 2.35 - 0.2 * corre]);
            return (ojo, self.en([0.0, 0.08, -0.9]));
        }
        // Sigue recta un poco y vira hacia fuera, subiendo.
        let gira = 0.9 * suave(t, 0.0, 9.0);
        let rumbo = [e.hacia, e.afuera].map(|[x, _, z]| x.atan2(-z));
        let rumbo = rumbo[0] + gira * vuelta(rumbo[0], rumbo[1]);
        let antes = self.centro;
        let corre = self.ajustes.velocidad + 9.0 * suave(t, 0.3, 4.0);
        let anda = t * corre;
        let medio = direccion(rumbo - 0.45 * (rumbo - e.hacia[0].atan2(-e.hacia[2])), 0.0);
        self.centro = suma(e.desde, por(medio, anda));
        self.centro[1] += 0.3 * largo_suyo * suave(t, 0.5, 8.0);
        self.rumbo = rumbo;
        self.alza = 0.1 * suave(t, 0.5, 3.0);
        self.alabeo = 0.12 * suave(t, 0.5, 4.0);
        self.velocidad = por(unitario(resta(self.centro, antes)), corre);
        // La cámara está fuera, por delante: la otra revienta detrás de ella.
        let ojo = suma(
            suma(e.desde, por(e.afuera, 1.75 * largo_suyo)),
            suma(
                por(e.hacia, 1.5 * largo_suyo),
                [0.0, 0.75 * largo_suyo, 0.0],
            ),
        );
        let mira = suma(
            self.centro,
            por(
                e.afuera,
                -0.7 * largo_suyo * (1.0 - 0.3 * suave(t, 0.0, 5.0)),
            ),
        );
        (ojo, mira)
    }
}

/// Cuándo se corta la escena final para verla ya de camino, y cuándo acaba.
const CORTE: f32 = viaje::ACELERA - 0.6;
const FINAL: f32 = viaje::LLEGA;

fn con_topes(soporte: &Soporte, [gira, alza]: [f32; 2]) -> [f32; 2] {
    let (giros, [baja, sube]) = soporte.clase.topes();
    [gira.clamp(-giros, giros), alza.clamp(baja, sube)]
}
