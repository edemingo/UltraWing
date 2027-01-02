//! Lo que pasa en la partida: el jugador, los disparos, los impactos y las vidas. Sin gráficos.

use crate::armas::{AUXILIARES, Arma, Arsenal, Auxiliar, Ayuda, PREMIOS, Premio, UN_DISPARO};
use crate::casco::{self, Plano};
use crate::caza::{Modelo as ModeloDeCaza, alrededor, reparto};
use crate::cohetes;
use crate::config::{Clase, Config};
use crate::construcciones::Lleva;
use crate::corbetas::modelos::CANONES;
use crate::corbetas::{self, Corbeta, Propios};
use crate::cuerpo::{Cuerpo, Estorbo, margen};
use crate::danos::{Cuadro, Heridas};
use crate::enemigos::{Enemigo, Jugador, TIPOS, Tipo, Tiro, buscar_trozo, repartir_turnos, se_ven};
use crate::estela::Estela;
use crate::fichas::{golpes, repartido};
use crate::freno::{Frenazo, Freno};
use crate::gravedad::{ARRIBA, Base};
use crate::hangares;
use crate::huella::{Foco, Huella};
use crate::mates::*;
use crate::mecha::Ruido;
use crate::mecha::pilotables;
use crate::nave::andar::{Andante, Fuerzas};
use crate::nave::{CASCO, DEPRISA, Modelo, Nave, TAMANO};
use crate::objetivos::{self, Meta, Objetivo};
use crate::solido::{Solido, media};
use crate::sonido::{Sonido, Suceso};
use crate::supercorbeta::{self, Parte, SuperCorbeta};
use crate::tablero::{CUERPO, Tablero};
use crate::torre::{CABEZA, PUESTOS, Torre};
use crate::turbo::Turbo;
use crate::viaje::Pose;

/// Distancia del centro de la nave a sus vértices, en huecos.
pub const RADIO: f32 = 0.4;
/// Lo que se acerca un disparo al centro de un cuerpo para darle.
pub const IMPACTO: f32 = 0.42;
/// Segundos que se ve la explosión antes de volver a empezar.
const ELIMINADO: f32 = 1.8;
/// Lo mismo, si es la Super Corbeta, y lo mayor que es su explosión que la de un mecha.
const PERDIDA: f32 = 3.2;
const EXPLOSION_SUPER: f32 = 15.0;
/// Lo que se alejan los enemigos de lo que defienden, y cada cuántos hay uno que no defiende nada.
const GUARDIA: f32 = 13.0;
const SUELTOS: usize = 5;
/// Lo que está quemado, y el cañón de las torres.
const QUEMADO: u32 = 0x171414;
const ROJO_CANON: u32 = 0xF25940;
/// Lo que pesan los trozos de lo que revienta, y los segundos que tardan en deshacerse al final.
const PESO_CASCOTE: f32 = 9.0;
const DESHACERSE: f32 = 0.6;
/// Lo que se espera, como mucho, a que se vea la explosión del último objetivo o enemigo.
const ULTIMA: f32 = 2.0;
/// Lo más cerca de la salida que aparece un enemigo.
const LEJOS_DE_LA_SALIDA: f32 = 5.5;
/// Segundos que se recuerda una orden dada un poco antes de tiempo.
const RECORDAR: f32 = 0.12;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.05;
/// Huecos por segundo y segundos de vida de un disparo.
pub const VELOCIDAD_DISPARO: f32 = 18.0;
const VIDA_DISPARO: f32 = 10.0;
/// Huecos que tarda, como poco, un disparo en ponerse en la línea de la mira.
const ENTRAR: f32 = 3.0;
pub const RADIO_DIANA: f32 = 0.32;
pub const ALTURA_DIANA: f32 = 1.2;
const TIEMPO_DESTELLO: f32 = 0.45;
/// Segundos que se ve lo que hace una bomba, y lo que se acelera al caer.
const TIEMPO_EXPLOSION: f32 = 0.75;
const GRAVEDAD: f32 = 20.0;
/// Huecos por segundo con los que se lanza hacia delante y hacia abajo. Con solo la velocidad de la nave
/// estallaría debajo de ella, donde no se ve.
/// Con lo que lanza una bomba un mecha: hacia delante y hacia arriba.
const LANZAR: [f32; 2] = [10.0, 3.2];
const IMPULSO: [f32; 2] = [5.0, 12.0];
/// Lo cerca que hay que pasar de una ayuda para recogerla.
const RECOGER: f32 = 1.4;
/// Lo cerca y lo lejos del jugador que sale una ayuda, si hay sitio.
const AYUDA_CERCA: f32 = 6.0;
const AYUDA_LEJOS: f32 = 28.0;
/// Lo que se separan de la mira los tres proyectiles del tridente, hacia la derecha y hacia arriba: en
/// triángulo, y tan juntos que caben los tres en un enemigo.
const TRIANGULO: [[f32; 2]; 3] = [[0.0, 0.2], [-0.1732, -0.1], [0.1732, -0.1]];
/// Huecos a los que tiene que pasar un disparo de un enemigo para que reaccione.
const ROZA: f32 = 1.3;
/// Lo que se separan de la mira, como mucho, los proyectiles de un disparo cuando ya van en paralelo.
const JUNTOS: f32 = 0.16;
/// Huecos a los que llega la luz de un enemigo en el suelo, y lo lejos que tiene que
/// estar este para que no se dibuje.
const HUELLA: f32 = 0.66;
const HUELLAS_LEJOS: f32 = 18.0;
/// Segundos entre un zumbido de los que flotan y el siguiente, que se funde con él, los huecos a los
/// que se oyen y cuántos de cada tipo a la vez: los más cercanos.
const ENTRE_ZUMBIDOS: f32 = 0.6;
/// Lo mismo, entre dos pasos de los mechas que tiene cerca.
const ENTRE_PASOS: f32 = 0.07;
/// Lo que cuenta como un largo para el alcance de las bombas, en huecos: el de los tanques que hubo antes.
const MEDIDA: f32 = 1.24;
/// El polvo que levanta un mecha al saltar y al caer.
const POLVO: u32 = 0x9A948E;
/// La munición de un mecha que quita vida: el rojo, que no se confunde con su cuerpo.
const COLOR_DANO: u32 = 0xFF4628;
const ZUMBIDO: f32 = 9.0;
const ZUMBAN: usize = 2;
/// Lo cerca que suenan los disparos de las torres, en partes de lo lejos que están.
const CERCANIA: f32 = 0.35;
/// Los radianes por segundo que se cuentan como mucho de lo que gira el jugador, y los segundos con los que se suaviza.
const VIRAJE: f32 = 2.5;
const SUAVE: f32 = 0.15;
/// Los segundos sin tocar nada para que otro roce suene a golpe, lo que hay entre dos raspados, y las chispas que
/// saltan al tocar y cada segundo que se resbala.
const SUELTA: f32 = 0.3;
const RASPA: f32 = 0.22;
const CHISPAS_GOLPE: f32 = 26.0;
const CHISPAS_ROCE: f32 = 110.0;
/// Color de la combustión en el centro de una explosión.
const FUEGO: u32 = 0xFF9A3C;
const CHISPA: u32 = 0xFFE9A8;
/// El del escudo del puente.
pub const ESCUDO: u32 = 0x59B8FF;

/// Los huecos por segundo a los que la aparta el choque con un enemigo.
const APARTADA: f32 = 6.0;

/// Lo que pide quien juega en un instante.
#[derive(Clone, Copy, Default)]
pub struct Ordenes {
    /// Deslizarse hacia la derecha y acelerar, de -1 a 1.
    pub mover: [f32; 2],
    /// Apretar el turbo.
    pub turbo: bool,
    pub disparar: bool,
    /// El botón derecho: disparar la auxiliar elegida, sin dejar el arma que se lleva. Sin las armas avanzadas, con
    /// la que se lleva, contra los escudos.
    pub disparar_auxiliar: bool,
    /// Elegir la auxiliar de un hueco.
    pub auxiliar: Option<usize>,
    /// Pasar a la siguiente arma, y a la siguiente auxiliar.
    pub otra_arma: bool,
    pub otra_auxiliar: bool,
    /// Pasar a un arma concreta.
    pub arma: Option<Arma>,
    /// Ángulo hacia el que se quiere ir, 0 es hacia el fondo (-z), y sobre el horizonte.
    pub frente: f32,
    pub alza: f32,
    pub mira: Mira,
}

/// La línea que va del ojo a lo que se ve en el punto de mira.
#[derive(Clone, Copy, Default)]
pub struct Mira {
    pub ojo: V3,
    pub rayo: V3,
    /// Distancia del ojo a lo que se apunta; infinita si es el cielo.
    pub hasta: f32,
}

/// Sale de la nave, se pone enseguida en la línea de la mira y sigue por ella: así va
/// exactamente a lo que se apunta y pasa por donde pasa la vista.
pub struct Disparo {
    pub sitio: V3,
    pub rumbo: V3,
    /// Punto de la línea de la mira que queda más cerca de la nave, y su dirección.
    origen: V3,
    rayo: V3,
    /// Lo que se separa de la línea al salir, y huecos en los que se junta con ella.
    desvio: V3,
    entrada: f32,
    pub recorrido: f32,
    vida: f32,
    pub color: u32,
    /// La parte de su daño que hace de verdad.
    parte: f32,
    /// Lo grande que se ve.
    pub tamano: f32,
    /// Lo que quita, si es de un enemigo.
    dano: Option<usize>,
    /// Si hace ir más despacio, como los de los aerodeslizadores.
    frena: bool,
    /// Los puntos que quita a un escudo, si es de los que van contra ellos: a lo demás no le hace nada.
    rompe: usize,
    /// Si es del jugador, el daño del disparo. De todos, entre cuántos proyectiles se reparte y qué disparo es.
    fuerza: usize,
    de: usize,
    andanada: u8,
    /// Si se ve como un misil.
    pub misil: bool,
    /// Si es un cohete de los de una torre: gasta el escudo o quita vida, según lo que haya cuando llega.
    pub cohete: bool,
    /// Huecos por segundo.
    rapidez: f32,
}

impl Disparo {
    /// El que entra con más suavidad en la línea de la mira sin chocar antes con nada: si la
    /// mira ve por encima de un muro, el disparo también lo pasa.
    fn new(centro: V3, mira: &Mira, tablero: &Tablero, color: u32) -> Self {
        let libre = |disparo: &Self| {
            let mut prueba = Self { ..*disparo };
            while prueba.recorrido < prueba.entrada {
                prueba.avanzar(PASO / 2.0);
                if tablero.choca(prueba.sitio) {
                    return false;
                }
            }
            true
        };
        let entero = Self::que_entra(centro, mira, color);
        ([1.0, 0.6, 0.35, 0.2, 0.1, 0.05].into_iter())
            .map(|parte| Self {
                entrada: entero.entrada * parte,
                ..entero
            })
            .find(libre)
            .unwrap_or(entero)
    }

    fn que_entra(centro: V3, mira: &Mira, color: u32) -> Self {
        let cerca = escalar(resta(centro, mira.ojo), mira.rayo);
        let origen = suma(mira.ojo, por(mira.rayo, cerca));
        let desvio = resta(centro, origen);
        // Antes de llegar a lo que se apunta ya tiene que estar en la línea.
        let entrada = (ENTRAR.max(largo(desvio) * 3.0)).min((mira.hasta - cerca) * 0.8);
        Self {
            sitio: centro,
            rumbo: mira.rayo,
            origen,
            rayo: mira.rayo,
            desvio,
            entrada: entrada.max(0.01),
            recorrido: 0.0,
            vida: VIDA_DISPARO,
            color,
            parte: 1.0,
            tamano: 1.0,
            dano: None,
            frena: false,
            rompe: 0,
            fuerza: 1,
            de: 1,
            andanada: 0,
            misil: false,
            cohete: false,
            rapidez: VELOCIDAD_DISPARO,
        }
    }

    /// El de un enemigo, derecho a su blanco.
    fn enemigo(centro: V3, blanco: V3, color: u32, dano: usize) -> Self {
        let hasta = resta(blanco, centro);
        let mira = Mira {
            ojo: centro,
            rayo: unitario(hasta),
            hasta: largo(hasta),
        };
        Self {
            dano: Some(dano),
            ..Self::que_entra(centro, &mira, color)
        }
    }

    fn avanzar(&mut self, paso: f32) {
        self.recorrido += paso;
        let falta = (1.0 - self.recorrido / self.entrada).max(0.0);
        let linea = suma(self.origen, por(self.rayo, self.recorrido));
        let nuevo = suma(linea, por(self.desvio, falta * falta));
        self.rumbo = unitario(resta(nuevo, self.sitio));
        self.sitio = nuevo;
    }
}

/// Sale con el impulso de la nave y cae.
#[derive(Clone, Copy)]
pub struct Bomba {
    pub sitio: V3,
    pub velocidad: V3,
    /// Su color, si solo gasta los escudos.
    pub rompe: Option<u32>,
    /// Hacia dónde tiene lo alto donde está, y los segundos que faltan para volver a mirarlo.
    alto: V3,
    mirar: f32,
}

/// Cada cuánto mira una bomba hacia dónde cae, y lo que tarda como mucho en darse con algo.
const MIRAR: f32 = 0.08;
const CAER: f32 = 12.0;
/// Lo que puede pasarse una del límite por arriba y seguir cayendo.
const LEJOS_DE_TODO: f32 = 20.0;

impl Bomba {
    fn avanzar(&mut self, segundos: f32, tablero: &Tablero) {
        self.mirar -= segundos;
        if self.mirar <= 0.0 {
            self.mirar = MIRAR;
            let alto = tablero.arriba(self.sitio);
            if alto != [0.0; 3] {
                self.alto = alto;
            }
        }
        let cae = por(self.alto, -GRAVEDAD * segundos);
        // Así cae igual con pasos cortos que largos.
        let media = suma(self.velocidad, por(cae, 0.5));
        self.sitio = suma(self.sitio, por(media, segundos));
        self.velocidad = suma(self.velocidad, cae);
    }

    /// Los pasos en los que hay que partir un tiempo para no saltarse nada, y lo que dura cada uno.
    fn pasos(&self, segundos: f32) -> (usize, f32) {
        let recorre = (largo(self.velocidad) + GRAVEDAD * segundos) * segundos;
        let pasos = (recorre / PASO).ceil().max(1.0);
        (pasos as usize, segundos / pasos)
    }
}

/// Lo que se ve al estallar una bomba: los rayos y la onda.
pub struct Explosion {
    pub sitio: V3,
    /// Hasta dónde llega el daño.
    pub radio: f32,
    pub edad: f32,
    /// El color de la bomba, si solo gasta los escudos.
    pub rompe: Option<u32>,
    /// Hacia dónde está lo alto donde estalla.
    pub base: Base,
}

impl Explosion {
    /// Parte de su tiempo que lleva, de 0 a 1.
    pub fn parte(&self) -> f32 {
        self.edad / TIEMPO_EXPLOSION
    }
}

/// Resplandor que crece y se apaga.
pub struct Destello {
    pub sitio: V3,
    pub color: u32,
    pub radio: f32,
    edad: f32,
    dura: f32,
}

impl Destello {
    /// Parte de su tiempo que lleva, de 0 a 1.
    pub fn parte(&self) -> f32 {
        self.edad / self.dura
    }
}

/// Trozo alargado que salta en una explosión.
pub struct Particula {
    pub sitio: V3,
    pub velocidad: V3,
    pub color: u32,
    /// Las veces que es mayor que uno normal.
    pub tamano: f32,
    /// Hacia dónde tiene lo alto: cae hacia el otro lado.
    alto: V3,
    edad: f32,
    vida: f32,
}

impl Particula {
    /// Lo que le queda, de 1 a 0.
    pub fn resto(&self) -> f32 {
        1.0 - self.edad / self.vida
    }
}

/// La barra de un arma auxiliar.
pub struct Cargador {
    cual: Auxiliar,
    /// Los disparos que hay en ella, con la parte que lleve del siguiente.
    pub queda: f32,
    /// Segundos que faltan para poder disparar otra vez, y que se recuerda que se ha apretado.
    espera: f32,
    quiere: f32,
}

impl Cargador {
    fn new(cual: Auxiliar, config: &Config) -> Self {
        Self {
            cual,
            queda: cual.numeros(config).0 as f32,
            espera: 0.0,
            quiere: 0.0,
        }
    }

    /// Devuelve si sale un disparo.
    fn avanzar(&mut self, segundos: f32, apretado: bool, config: &Config) -> bool {
        let (caben, cadencia) = self.cual.numeros(config);
        // Como las principales: solo se recarga cuando ya podría disparar.
        let parada = (segundos - self.espera).max(0.0);
        self.espera = (self.espera - segundos).max(0.0);
        self.queda = (self.queda + self.cual.recarga(config) * parada).min(caben as f32);
        self.quiere = if apretado {
            RECORDAR
        } else {
            self.quiere - segundos
        };
        let sale = self.quiere > 0.0 && self.espera == 0.0 && !self.agotado();
        if sale {
            self.quiere = 0.0;
            self.espera = 1.0 / cadencia;
            if !config.sin_gasto {
                self.queda = (self.queda - 1.0).max(0.0);
            }
        }
        sale
    }

    /// Si no le llega para un disparo.
    pub fn agotado(&self) -> bool {
        self.queda < UN_DISPARO
    }

    /// Lo llena que está, de 0 a 1.
    pub fn parte(&self, config: &Config) -> f32 {
        (self.queda / self.cual.numeros(config).0 as f32).min(1.0)
    }
}

/// Algo que salta en trozos: lo que mide, cuántos son, lo grande que es la explosión y sus colores.
struct Rotura {
    centro: V3,
    medios: V3,
    trozos: usize,
    veces: f32,
    colores: [u32; 4],
}

/// El mismo color, más oscuro.
fn oscuro(color: u32, parte: f32) -> u32 {
    let tono = |bits: u32| (((color >> bits & 0xFF) as f32 * parte) as u32) << bits;
    tono(16) | tono(8) | tono(0)
}

/// Un trozo de un punto estratégico, de una torre o de su cañón, que sale volando y cae.
pub struct Cascote {
    pub sitio: V3,
    velocidad: V3,
    medios: V3,
    pub color: u32,
    eje: V3,
    /// Hacia dónde tiene lo alto: cae hacia el otro lado.
    alto: V3,
    /// Lo que gira por segundo, y lo que lleva girado.
    gira: f32,
    angulo: f32,
    /// Segundos que faltan para que desaparezca.
    queda: f32,
}

impl Cascote {
    /// Sus ocho esquinas: las cuatro de una cara y las cuatro de la otra. Al final va menguando.
    pub fn caras(&self) -> [[V3; 4]; 2] {
        let giro = Giro::new(self.eje, self.angulo);
        let mengua = (self.queda / DESHACERSE).min(1.0);
        [-1.0, 1.0].map(|y| {
            [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, z]| {
                let [a, b, c] = self.medios;
                let esquina = por([x * a, y * b, z * c], mengua);
                suma(self.sitio, giro.girar(esquina))
            })
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Final {
    Victoria,
    Derrota,
}

/// Lo que puede haber en un punto.
enum Blanco {
    Tablero,
    Objetivo(usize),
    Hangar(usize),
    Corbeta(usize),
    Enemigo(usize),
    Diana(usize),
    Ayuda(usize),
}

pub struct Mundo {
    pub tablero: Tablero,
    pub cuerpo: Cuerpo,
    /// Los daños que se le ven al jugador.
    pub heridas: Heridas,
    pub nave: Nave,
    /// Las piernas, si el jugador lleva un mecha: entonces la nave solo dice dónde está y a dónde mira.
    pub andante: Option<Andante>,
    /// Si es artillero de la Super Corbeta: entonces el cuerpo es el de la torreta que lleva.
    pub super_corbeta: Option<SuperCorbeta>,
    /// Cómo lo pone la escena final, o cómo estaba al empezar.
    de_viaje: Option<Giro>,
    color: u32,
    /// La luz que deja en el aire, y las puntas de las alas de las que sale, sin girar.
    pub estela: Estela,
    pub turbo: Turbo,
    alas: [V3; 2],
    /// Segundos desde que la nave tocó algo, para el siguiente raspado, y la parte de una chispa que falta por saltar.
    sin_tocar: f32,
    raspado: f32,
    chispa: f32,
    /// La que dejan los enemigos en el suelo.
    pub huella_enemigos: Huella,
    quiere_disparar: f32,
    /// Si el que se quiere va contra los escudos.
    contra_escudos: bool,
    /// El último disparo, y los proyectiles que han dado en algo de cada uno de los últimos.
    andanadas: u8,
    aciertos: [usize; 256],
    velocidad: f32,
    /// Si los aerodeslizadores lo han ralentizado.
    freno: Freno,
    /// Segundos que le quedan de la protección de la salida.
    escudo: f32,
    /// Los puntos que le quedan de escudo, que se va regenerando, y los segundos desde el último impacto en él.
    barrera: f32,
    /// La velocidad que llevaba, y lo que gira: el eje, y los radianes por segundo.
    iba: V3,
    viraje: V3,
    pub tocada: f32,
    /// El daño que aguanta todavía, y el que ha parado a medias el blindaje.
    vida: usize,
    mella: f32,
    /// Los disparos por segundo del Blaster.
    cadencia: f32,
    /// Segundos que faltan para poder disparar otra vez.
    espera: f32,
    pub vidas: usize,
    /// Segundos que faltan para volver a empezar, si lo han eliminado.
    eliminado: Option<f32>,
    /// Segundos que lleva sin recibir daño.
    tranquilo: f32,
    espera_curacion: f32,
    ritmo_curacion: f32,
    /// Segundos desde el último impacto recibido.
    pub herido: f32,
    /// Lo que hay que destruir, también lo que ya lo está, y las paredes del puente.
    pub objetivos: Vec<Objetivo>,
    puente: Vec<[V3; 2]>,
    /// Segundos desde que cayó el escudo del puente.
    pub sin_escudo: Option<f32>,
    /// Segundos desde que se destruyó el último objetivo o enemigo.
    tras_ganar: f32,
    pub enemigos: Vec<Enemigo>,
    pub total_enemigos: usize,
    pub hangares: Vec<hangares::Estado>,
    /// Las que escoltan a la nave capital, y los segundos desde que se activaron.
    pub corbetas: Vec<Corbeta>,
    pub corbetas_activas: Option<f32>,
    /// Los enemigos de cada tipo que había en la cubierta: es lo que reponen los hangares. Y por dónde andaban los
    /// mechas.
    plazas: [usize; TIPOS.len()],
    casas: Vec<[f32; 2]>,
    /// Si están reponiendo, y los segundos para el siguiente.
    repone: Option<f32>,
    /// Segundos para el siguiente zumbido de los que flotan.
    zumbido: f32,
    /// Lo mismo, para el siguiente paso de un mecha.
    paso: f32,
    /// Y para el del motor.
    motor: f32,
    pub disparos: Vec<Disparo>,
    /// El hueco de la auxiliar elegida.
    auxiliar: usize,
    /// Las barras de las auxiliares, en el orden de `AUXILIARES`.
    cargadores: [Cargador; AUXILIARES.len()],
    /// Las que están cayendo, y las que han estallado.
    pub bombas: Vec<Bomba>,
    pub explosiones: Vec<Explosion>,
    pub dianas: Vec<[f32; 2]>,
    pub total_dianas: usize,
    pub arsenal: Arsenal,
    pub ayudas: Vec<Ayuda>,
    /// Lo que queda por salir, y los segundos que faltan para lo siguiente.
    premios: Vec<Premio>,
    espera_ayuda: f32,
    /// Lo último que se ha recogido, la vida que ha dado, y los segundos que hace.
    pub recogido: Option<(Premio, usize, f32)>,
    config: Config,
    color_dianas: u32,
    pub destellos: Vec<Destello>,
    pub particulas: Vec<Particula>,
    pub cascotes: Vec<Cascote>,
    /// Cómo es la nave que se ataca.
    pub plano: Plano,
    /// Lo que ha sonado desde la última vez que se escuchó.
    pub sucesos: Vec<Suceso>,
    pub reloj: f32,
    azar: Azar,
}

/// Vector horizontal que apunta hacia un ángulo.
pub fn hacia(angulo: f32) -> [f32; 2] {
    let (s, c) = angulo.sin_cos();
    [s, -c]
}

/// Los que salen de una clase. Si el nivel tiene alguno, al menos uno, salvo que se quiten todos.
fn multiplicados(clase: &Clase) -> usize {
    if clase.cuantos == 0 || clase.multiplicador == 0.0 {
        return 0;
    }
    let cuantos = clase.cuantos as f32 * clase.multiplicador / 100.0;
    (cuantos.round() as usize).max(1)
}

/// La nave entera, en la salida.
fn entera(config: &Config, tablero: &Tablero) -> Cuerpo {
    let mecha = config.nave.mecha();
    let mut solido = Solido::new(config.nave.forma(), mecha.map_or(TAMANO, |_| 1.0));
    solido.orientar(Giro::NINGUNO);
    let sale = match mecha {
        Some(_) => Andante::salida(tablero),
        None => Nave::salida(tablero),
    };
    Cuerpo::nave(solido, sale)
}

/// Las piernas, si es un mecha.
fn piernas(config: &Config, tablero: &Tablero) -> Option<Andante> {
    Some(Andante::new(config.nave.mecha()?, tablero.rumbo()))
}

/// La nave recién salida, mirando hacia donde toque.
fn en_la_salida(velocidad: f32, tablero: &Tablero) -> Nave {
    let mut nave = Nave::new(velocidad);
    nave.rumbo = tablero.rumbo();
    nave
}

/// Lo que defienden los enemigos: alrededor de cada punto estratégico que queda, y la popa, delante del
/// puente.
fn zonas(objetivos: &[Objetivo], tablero: &Tablero) -> Vec<([f32; 2], f32)> {
    if objetivos.is_empty() {
        return Vec::new();
    }
    let suyo = |o: &&Objetivo| o.clase == Meta::Punto && o.vivo() && o.fuera.is_none();
    let quedan = objetivos.iter().filter(suyo);
    let mut zonas: Vec<_> = quedan
        .map(|o| ([o.centro[0], o.centro[2]], GUARDIA))
        .collect();
    let [ancho, largo] = [tablero.columnas, tablero.filas].map(|n| n as f32);
    zonas.push(([ancho / 2.0, largo - 0.6 * GUARDIA], GUARDIA));
    zonas
}

/// Dónde empieza un enemigo: cuál de los sitios libres, a qué altura si vuela y lo que defiende.
struct Puesto {
    cual: usize,
    centro: Option<V3>,
    zona: Option<([f32; 2], f32)>,
}

impl Puesto {
    /// Alturas a las que prueba a empezar quien vuela.
    const ALTURAS: [f32; 7] = [crate::aerodeslizador::BAJO, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0];

    /// En su zona, separado de los demás. Si ahí no cabe, en cualquier otra parte, y si tampoco, en su zona lo
    /// más separado que se pueda.
    fn buscar(
        sitios: &[[f32; 2]],
        tablero: &Tablero,
        config: &Config,
        tipo: Tipo,
        zona: Option<([f32; 2], f32)>,
        ocupados: &[(V3, f32)],
    ) -> Option<Self> {
        let lejos = |s: &[f32; 2]| de_la_salida(tablero, *s) > LEJOS_DE_LA_SALIDA;
        let vuela = !tipo.es_mecha() && config.separacion_enemigos > 0.0;
        let alturas = if vuela { &Self::ALTURAS[..] } else { &[0.3] };
        let cabe = |en: V3| !vuela || !tablero.choca_bola(en, CASCO);
        // Lo que le sobra de separación con el que tiene más cerca.
        let holgura = |en: V3| {
            let sobra = |(otro, largo_suyo): &(V3, f32)| {
                let hace_falta = margen(config.separacion_enemigos, tipo.largo(), *largo_suyo);
                largo(resta(en, *otro)) - hace_falta
            };
            ocupados.iter().map(sobra).fold(f32::MAX, f32::min)
        };
        let mejor = |vale: &dyn Fn(&[f32; 2]) -> bool| {
            let mut mejor: Option<(f32, usize, V3)> = None;
            for (i, s) in sitios.iter().enumerate().filter(|(_, s)| vale(s)) {
                for en in alturas.iter().map(|y| [s[0], *y, s[1]]) {
                    let sobra = match config.separacion_enemigos {
                        0.0 => 0.0,
                        _ => holgura(en),
                    };
                    if mejor.is_none_or(|(antes, ..)| sobra > antes) && cabe(en) {
                        mejor = Some((sobra, i, en));
                        if sobra >= 0.0 {
                            return mejor;
                        }
                    }
                }
            }
            mejor
        };
        let suya = zona.and_then(|(centro, radio)| {
            mejor(&|s| (s[0] - centro[0]).hypot(s[1] - centro[1]) < radio && lejos(s))
        });
        let bien = |p: &(f32, usize, V3)| p.0 >= 0.0;
        let (elegido, zona) = match suya.filter(bien) {
            Some(suya) => (suya, zona),
            None => {
                let otra = mejor(&lejos).or_else(|| mejor(&|_| true));
                match (otra.filter(bien), suya) {
                    (None, Some(suya)) => (suya, zona),
                    (otra_bien, _) => (otra_bien.or(otra)?, None),
                }
            }
        };
        let (_, cual, centro) = elegido;
        Some(Self {
            cual,
            centro: vuela.then_some(centro),
            zona,
        })
    }
}

impl Mundo {
    pub fn new(config: &Config, mut tablero: Tablero) -> Self {
        let preparada = supercorbeta::preparar(config);
        let config = preparada.as_ref().unwrap_or(config);
        tablero.rodear(config);
        let super_corbeta = (config.super_corbeta.usar)
            .then(|| SuperCorbeta::new(config.super_corbeta, &tablero))
            .flatten();
        let mut sitios = huecos(&tablero, 1.5);
        let dianas = coger(&mut sitios, config.dianas, 0.0, &tablero, "dianas");
        let mut azar = Azar::new();
        let objetivos = objetivos::colocar(config, &tablero);
        let de_fuera: Vec<V3> = (objetivos.iter().filter(|o| o.fuera.is_some()))
            .map(|o| o.centro)
            .collect();
        if let Some(f) = &mut tablero.fuera {
            f.nudos.clone_from(&de_fuera);
        }
        let plano = Plano::new(config, &tablero);
        let sitios_del_casco = plano.sitios();
        // Por dónde rondan los de fuera: los puntos del casco y, entre ellos, lo que hay por toda la nave.
        let rondas = match tablero.fuera.is_some() {
            true => sitios_del_casco.iter().map(|s| s.marco.o).collect(),
            false => Vec::new(),
        };
        let zonas = zonas(&objetivos, &tablero);
        // Dónde hay ya alguien, y lo largo que es.
        let mut ocupados = vec![(entera(config, &tablero).centro(), 2.0 * TAMANO)];
        let mut enemigos: Vec<Enemigo> = Vec::new();
        // Los trozos del casco por los que ya anda un mecha.
        let mut trozos: Vec<V3> = Vec::new();
        for (clase, tipo) in config.clases.iter().zip(TIPOS) {
            if tipo.vigila() {
                if clase.cuantos > PUESTOS {
                    eprintln!("aviso: solo caben {PUESTOS} {}", tipo.nombre());
                }
                let de_cohetes = tipo == Tipo::Lanzacohetes;
                let total = match de_cohetes {
                    true => config.lanzacohetes_de_cubierta(),
                    false => config.torres_de_cubierta(),
                };
                enemigos.extend((0..total).map(|i| match de_cohetes {
                    true => Enemigo::lanzacohetes([i, total], config, &tablero),
                    false => Enemigo::torre([i, total], config, &tablero),
                }));
                if tablero.fuera.is_some() {
                    let suyas = sitios_del_casco.iter().filter(|s| match s.lleva {
                        Lleva::Torre => !de_cohetes,
                        Lleva::Lanzacohetes => de_cohetes,
                        Lleva::Grupo(_) => false,
                    });
                    enemigos.extend(suyas.enumerate().map(|(i, s)| match de_cohetes {
                        true => Enemigo::lanzacohetes_del_casco(i, s.marco, config),
                        false => Enemigo::torre_del_casco(i, s.marco, config),
                    }));
                }
                continue;
            }
            // Casi todos defienden algo, por turnos; los demás andan por toda la nave.
            let desde = enemigos.len();
            // Una parte de cada clase va por fuera de la cubierta.
            let parte = match tipo {
                Tipo::Caza => config.cazas_fuera,
                Tipo::Aerodeslizador => config.aerodeslizadores_fuera,
                _ => config.de_mecha(tipo).fuera,
            };
            let hay_fuera = match tipo {
                _ if tipo.es_mecha() => tablero.fuera.is_some(),
                _ => !(de_fuera.is_empty() && rondas.is_empty()),
            };
            let mut todos = multiplicados(clase);
            // El modelo de cada caza, según los que ya hay.
            let mut hay = [0; 3];
            let mut modelo = |azar: &mut Azar| {
                let toca = reparto(config.cazas.each_ref().map(|c| c.proporcion), hay, azar)?;
                hay[toca as usize] += 1;
                Some(toca)
            };
            if tipo == Tipo::Caza && config.cazas.iter().all(|c| c.proporcion == 0) {
                todos = 0;
            }
            let mut salen = match hay_fuera {
                true => (todos as f32 * parte / 100.0).round() as usize,
                false => 0,
            };
            if tipo.es_mecha() {
                let habia = trozos.len();
                for i in 0..salen {
                    let trozo = buscar_trozo(&tablero, i, &trozos, &mut azar);
                    let Some(trozo) = trozo else {
                        continue;
                    };
                    let mecha = Enemigo::en_el_casco(tipo, trozo, config);
                    trozos.push(trozo.o);
                    ocupados.push((mecha.cuerpo.centro(), tipo.largo()));
                    enemigos.push(mecha);
                }
                // El que no ha encontrado sitio, en la cubierta.
                salen = trozos.len() - habia;
            }
            for i in 0..if tipo.es_mecha() { 0 } else { salen } {
                // Unos defienden los puntos del casco y los otros lo demás.
                let defiende = rondas.is_empty() || i % 2 == 0 && !de_fuera.is_empty();
                let punto = match defiende {
                    true => de_fuera[i / 2 % de_fuera.len()],
                    false => rondas[(2 * i + 1) * rondas.len() / (2 * salen)],
                };
                let suyo = modelo(&mut azar).unwrap_or(ModeloDeCaza::Dagger);
                let mut enemigo = Enemigo::de(tipo, suyo, [0.0; 2], config);
                enemigo.fuera = Some(punto);
                // El sitio en el que queda más lejos de los demás, o el primero en el que ya basta.
                let mut mejor = (f32::MIN, punto);
                for _ in 0..40 {
                    let en = alrededor(&tablero, punto, &mut azar);
                    // Si no ha encontrado sitio devuelve el punto, que puede estar en el casco.
                    if tablero.choca(en) {
                        continue;
                    }
                    let sobra = |(otro, suyo): &(V3, f32)| {
                        let falta = margen(config.separacion_enemigos, tipo.largo(), *suyo);
                        largo(resta(en, *otro)) - falta
                    };
                    let sobra = ocupados.iter().map(sobra).fold(f32::MAX, f32::min);
                    if sobra > mejor.0 {
                        mejor = (sobra, en);
                    }
                    if sobra >= 0.0 {
                        break;
                    }
                }
                enemigo.cuerpo.poner(mejor.1);
                enemigo.asentar(tablero.arriba(mejor.1));
                ocupados.push((enemigo.cuerpo.centro(), tipo.largo()));
                enemigos.push(enemigo);
            }
            for i in salen..todos {
                let suelto = zonas.is_empty() || i % SUELTOS == SUELTOS - 1;
                let zona = (!suelto).then(|| zonas[(i + desde) % zonas.len()]);
                let puesto = Puesto::buscar(&sitios, &tablero, config, tipo, zona, &ocupados);
                let Some(Puesto { cual, centro, zona }) = puesto else {
                    let nombre = tipo.nombre();
                    eprintln!("aviso: solo caben {i} {nombre} de {todos}");
                    break;
                };
                let suyo = modelo(&mut azar).unwrap_or(ModeloDeCaza::Dagger);
                let mut enemigo = Enemigo::de(tipo, suyo, sitios.swap_remove(cual), config);
                enemigo.guardia = zona;
                if let Some(centro) = centro {
                    enemigo.cuerpo.poner(centro);
                }
                ocupados.push((enemigo.cuerpo.centro(), tipo.largo()));
                enemigos.push(enemigo);
            }
        }
        let mut plazas = [0; TIPOS.len()];
        for e in enemigos.iter().filter(|e| e.en_la_cubierta()) {
            plazas[e.tipo as usize] += 1;
        }
        let casas = (enemigos.iter().filter(|e| e.en_la_cubierta()))
            .filter_map(|e| Some(e.zona?.0))
            .collect();
        let ficha = *config.ficha();
        let mut nuevo = Self {
            hangares: (tablero.hangares.iter())
                .map(|hangar| hangares::Estado {
                    hangar: *hangar,
                    vida: config.vida_hangares,
                    escudo: config.escudo_hangares,
                    tocado: f32::INFINITY,
                })
                .collect(),
            corbetas: corbetas::escoltas(&config.corbetas, &tablero, &mut azar),
            corbetas_activas: None,
            plazas,
            casas,
            repone: None,
            cuerpo: entera(config, &tablero),
            heridas: Heridas::default(),
            nave: en_la_salida(ficha.velocidad, &tablero),
            andante: piernas(config, &tablero).filter(|_| super_corbeta.is_none()),
            super_corbeta,
            de_viaje: None,
            plano,
            puente: casco::puente(tablero.columnas as f32, tablero.filas as f32).to_vec(),
            objetivos,
            sin_escudo: None,
            tras_ganar: 0.0,
            color: config.ficha().color,
            estela: Estela::new(config.ficha().estela),
            turbo: Turbo::new(config),
            alas: {
                let [x, y, z] = por(config.nave.ala(), TAMANO);
                [[x, y, z], [-x, y, z]]
            },
            sin_tocar: SUELTA,
            raspado: 0.0,
            chispa: 0.0,
            huella_enemigos: Huella::new(&tablero, config.cuadritos, HUELLA, 1.8),
            quiere_disparar: 0.0,
            contra_escudos: false,
            andanadas: 0,
            aciertos: [0; 256],
            velocidad: ficha.velocidad,
            freno: Freno::default(),
            // La primera que lleve.
            auxiliar: (config.auxiliares().iter().position(Option::is_some)).unwrap_or(0),
            cargadores: AUXILIARES.map(|a| Cargador::new(a, config)),
            barrera: ficha.escudo as f32,
            iba: [0.0; 3],
            viraje: [0.0; 3],
            tocada: f32::INFINITY,
            escudo: config.ficha().proteccion,
            vida: ficha.vida,
            mella: 0.0,
            cadencia: ficha.cadencia,
            espera: 0.0,
            vidas: config.ficha().vidas,
            eliminado: None,
            tranquilo: 0.0,
            espera_curacion: config.ficha().espera_curacion,
            ritmo_curacion: config.ficha().ritmo_curacion,
            herido: f32::INFINITY,
            total_enemigos: enemigos.len(),
            zumbido: 0.0,
            paso: 0.0,
            motor: 0.0,
            enemigos,
            disparos: Vec::new(),
            bombas: Vec::new(),
            explosiones: Vec::new(),
            total_dianas: dianas.len(),
            arsenal: Arsenal::new(config),
            ayudas: Vec::new(),
            premios: repartir_premios(config, &mut azar),
            espera_ayuda: config.espera_ayudas * (0.5 + azar.parte()),
            recogido: None,
            config: config.clone(),
            dianas,
            color_dianas: config.color_dianas,
            destellos: Vec::new(),
            particulas: Vec::new(),
            cascotes: Vec::new(),
            sucesos: Vec::new(),
            reloj: 0.0,
            azar,
            tablero,
        };
        nuevo.ponerse_en_la_torreta();
        nuevo
    }

    /// La configuración con la que se juega.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// El artillero está donde la torreta que lleva, y mira a donde ella.
    fn ponerse_en_la_torreta(&mut self) {
        let Some(s) = &self.super_corbeta else {
            return;
        };
        self.cuerpo.poner(s.sitio_de(s.actual));
        [self.nave.rumbo, self.nave.alza] = s.punteria();
        (self.nave.base, self.nave.velocidad) = (Base::RECTA, s.velocidad);
    }

    /// Lo que hace el artillero: la corbeta va sola, y él cambia de torreta, apunta y dispara.
    fn artillar(&mut self, segundos: f32, ordenes: &Ordenes) {
        let Some(mut s) = self.super_corbeta.take() else {
            return;
        };
        s.avanzar(segundos);
        s.elegir_blanco(&mut self.azar);
        if (ordenes.otra_arma || ordenes.otra_auxiliar) && s.pasar(ordenes.otra_arma) {
            self.suena(Sonido::RecogeArma, s.sitio_de(s.actual), 1.0);
        } else {
            s.apuntar([ordenes.frente, ordenes.alza]);
        }
        let aprieta = ordenes.disparar || ordenes.disparar_auxiliar;
        self.quiere_disparar = match aprieta {
            true => {
                self.contra_escudos = ordenes.disparar_auxiliar;
                RECORDAR
            }
            false => self.quiere_disparar - segundos,
        };
        let bocas = match self.quiere_disparar > 0.0 {
            true => s.disparar(),
            false => None,
        };
        let suyo = s.ajustes;
        self.super_corbeta = Some(s);
        self.ponerse_en_la_torreta();
        if let Some(bocas) = bocas {
            self.quiere_disparar = 0.0;
            self.dos_canonazos(bocas, &ordenes.mira, &suyo);
        }
        self.motor = (self.motor - segundos).max(0.0);
        if self.motor == 0.0 {
            self.motor = ENTRE_ZUMBIDOS;
            self.suena(Sonido::Motor, self.centro(), 0.45);
        }
    }

    /// Los dos proyectiles de un disparo de torreta, en paralelo hasta donde apunta la mira.
    fn dos_canonazos(&mut self, bocas: [V3; 2], mira: &Mira, suyo: &supercorbeta::Ajustes) {
        let rompe = self.contra_escudos;
        let (color, fuerza) = match rompe {
            true => (suyo.color_rompescudos, suyo.rompe),
            false => (suyo.color_disparos, suyo.dano),
        };
        let andanada = self.nueva_andanada();
        for (boca, lado) in bocas.into_iter().zip([-1.0, 1.0]) {
            let mira = correr(mira, [lado * JUNTOS, 0.0], ARRIBA);
            let disparo = Disparo::new(boca, &mira, &self.tablero, color);
            self.disparos.push(Disparo {
                fuerza,
                rompe: if rompe { fuerza } else { 0 },
                de: 2,
                andanada,
                tamano: 2.6,
                rapidez: suyo.rapidez,
                ..disparo
            });
            self.destello(boca, color, 1.1);
        }
        let (sonido, tono) = match rompe {
            true => (Sonido::TiroRompescudos, 0.6),
            false => (Sonido::TiroCanon, 0.75),
        };
        self.suena(sonido, self.centro(), tono);
    }

    /// Un disparo de un enemigo le ha dado a la Super Corbeta. Como en las naves, el escudo solo lo gasta lo que va
    /// contra él; a lo demás lo para sin gastarse.
    fn golpear(&mut self, parte: Parte, d: &Disparo, punto: V3) {
        let centro = self.centro();
        if self.config.sin_dano || self.ganada() {
            self.destello(punto, d.color, 0.5);
            self.suena(Sonido::Choque, punto, 1.0);
            return;
        }
        let Some(mut s) = self.super_corbeta.take() else {
            return;
        };
        let escudo = match parte {
            Parte::Casco => self.barrera,
            Parte::Torreta(i) => s.torretas[i].escudo,
        };
        let protegida = escudo >= 1.0;
        let (dano, rompe) = match d.cohete {
            true if protegida => (0.0, d.rompe as f32),
            true => (d.dano.unwrap_or(0) as f32, 0.0),
            false => {
                let entero = if d.rompe > 0 {
                    d.rompe
                } else {
                    d.dano.unwrap_or(0)
                };
                let suyo = self.le_toca(d, entero) as f32 * d.parte;
                if d.rompe > 0 {
                    (0.0, suyo)
                } else {
                    (suyo, 0.0)
                }
            }
        };
        let queda = match escudo - rompe {
            n if n < 1.0 => 0.0,
            n => n,
        };
        let mut cae = false;
        let mut pierde = false;
        match parte {
            Parte::Casco if protegida => (self.barrera, self.tocada) = (queda, 0.0),
            Parte::Casco => {
                self.mella += dano;
                let quita = self.mella.floor();
                self.mella -= quita;
                self.vida = self.vida.saturating_sub(quita as usize);
                cae = self.vida == 0;
            }
            Parte::Torreta(i) => {
                let t = &mut s.torretas[i];
                t.tocada = 0.0;
                if protegida {
                    t.escudo = queda;
                } else {
                    t.vida = (t.vida - dano).max(0.0);
                    pierde = !t.viva();
                }
            }
        }
        let suya = parte == Parte::Torreta(s.actual);
        let sitio = match parte {
            Parte::Casco => punto,
            Parte::Torreta(i) => s.sitio_de(i),
        };
        let sin_ninguna = s.quedan() == 0;
        if pierde && suya {
            s.pasar(true);
        }
        self.super_corbeta = Some(s);
        if protegida {
            self.chispa_de_escudo(punto, sitio, queda == 0.0);
        } else if dano > 0.0 {
            (self.herido, self.tranquilo) = (0.0, 0.0);
            self.heridas.en(punto);
            self.destello(punto, d.color, 0.8);
            self.suena(Sonido::HierePropio, punto, 1.1 - 0.06 * dano.min(6.0));
        } else {
            self.destello(punto, d.color, 0.5);
            self.suena(Sonido::Choque, punto, 1.0);
        }
        if pierde {
            let radio = self
                .super_corbeta
                .as_ref()
                .map_or(1.0, |s| s.radio_de_torreta());
            self.reventar_mayor(sitio, self.color, 5.0);
            self.despedazar(&Rotura {
                centro: sitio,
                medios: [radio; 3],
                trozos: 14,
                veces: 1.0,
                colores: [self.color, oscuro(self.color, 0.45), self.color, QUEMADO],
            });
            self.suena(Sonido::EstallaPropio, sitio, 1.0);
            self.ponerse_en_la_torreta();
        }
        if cae || sin_ninguna {
            self.perder_la_corbeta(centro);
        }
    }

    /// Revienta entera, y con ella se acaba la partida.
    fn perder_la_corbeta(&mut self, centro: V3) {
        let Some(s) = &mut self.super_corbeta else {
            return;
        };
        s.desde_fuera = true;
        let (medio, escala) = (s.centro, s.escala());
        let trozos: Vec<V3> = s.bolas().step_by(3).map(|b| b.0).collect();
        for sitio in trozos {
            self.reventar_mayor(sitio, self.color, EXPLOSION_SUPER);
        }
        self.despedazar(&Rotura {
            centro: medio,
            medios: por([0.35, 0.2, 1.0], escala),
            trozos: 90,
            veces: 4.0,
            colores: [self.color, oscuro(self.color, 0.45), self.color, QUEMADO],
        });
        self.suena(Sonido::EstallaPropio, centro, 0.5);
        self.suena(Sonido::EstallaNave, centro, 1.0);
        self.vidas = self.vidas.saturating_sub(1);
        self.eliminado = Some(PERDIDA);
        self.disparos.clear();
        self.enemigos.iter_mut().for_each(Enemigo::olvidar);
    }

    /// Lo que hay del jugador a lo que de verdad le disparan: de la Super Corbeta, a veces es el casco u otra torreta.
    fn a_otra_parte(&self) -> V3 {
        (self.super_corbeta.as_ref()).map_or([0.0; 3], |s| resta(s.blanco().1, self.centro()))
    }

    /// Si a lo que le disparan lo para un escudo.
    fn lo_para(&self) -> bool {
        match self.super_corbeta.as_ref().map(|s| (s.blanco().0, s)) {
            Some((Parte::Torreta(i), s)) => s.torretas[i].escudo >= 1.0,
            _ => self.con_barrera(),
        }
    }

    /// La escena final de la Super Corbeta: se va sola.
    pub fn escapar(&mut self, segundos: f32, hace: f32) -> Option<(V3, V3)> {
        let vista = self.super_corbeta.as_mut()?.escena(hace);
        self.reloj += segundos;
        self.escudo = 0.0;
        self.disparos.clear();
        self.bombas.clear();
        let s = self.super_corbeta.as_ref()?;
        self.cuerpo.poner(s.centro);
        self.estela.borrar();
        self.poner_heridas(segundos);
        self.apagar(segundos);
        Some(vista)
    }

    /// Lo que brilla la nave, de 0 a 1: la parte de la barra del Blaster que está llena.
    pub fn brillo(&self) -> f32 {
        self.arsenal.parte(Arma::Normal, &self.config)
    }

    /// Si en la barra del arma que se lleva no queda para un disparo.
    pub fn agotado(&self) -> bool {
        self.arsenal.agotada(self.arsenal.actual)
    }

    /// Hasta dónde llega una bomba, en huecos.
    pub fn alcance_de_bombas(&self) -> f32 {
        self.config.ficha().alcance_bombas * MEDIDA
    }

    /// Dónde caería una bomba que se soltara ahora, si no le da a ningún enemigo, y los segundos que
    /// tardaría.
    pub fn donde_caeria(&self) -> (V3, f32) {
        let (mut bomba, mut tarda) = (self.bomba(false), 0.0);
        loop {
            let (pasos, paso) = bomba.pasos(1.0 / 60.0);
            for _ in 0..pasos {
                let antes = bomba.sitio;
                bomba.avanzar(paso, &self.tablero);
                if self.para_a_una_bomba(bomba.sitio) || tarda > CAER {
                    return (antes, tarda);
                }
                tarda += paso;
            }
        }
    }

    /// Con energía o bombas para un disparo.
    pub fn puede_disparar(&self) -> bool {
        !self.agotado()
    }

    /// Cómo ha acabado la partida, si ha acabado y ya se ha visto la última explosión. Se gana
    /// al destruir los objetivos, o si no los hay, al eliminar a todos los enemigos; las dianas solo
    /// cuentan si no había nada de eso.
    pub fn fin(&self) -> Option<Final> {
        if self.vidas == 0 {
            return (self.eliminado == Some(0.0)).then_some(Final::Derrota);
        }
        let quieto =
            self.destellos.is_empty() && self.particulas.is_empty() && self.explosiones.is_empty();
        // Si quedan enemigos disparando puede no haberla: basta con un rato.
        let visto = quieto || self.tras_ganar > ULTIMA;
        (self.ganada() && visto && self.vivo()).then_some(Final::Victoria)
    }

    /// Si el objetivo es eliminar a alguien o destruir la nave.
    pub fn hay_que_eliminar(&self) -> bool {
        self.total_enemigos > 0 || self.hay_objetivos()
    }

    /// Los enemigos que quedan. Una torre sin cañones ya está abatida, aunque su peana siga en pie.
    pub fn enemigos_en_pie(&self) -> usize {
        self.enemigos.iter().filter(|e| !e.desarmada()).count()
    }

    pub fn hay_objetivos(&self) -> bool {
        !self.objetivos.is_empty()
    }

    /// Los que quedan de una clase, y los que había.
    pub fn quedan(&self, clase: Meta) -> [usize; 2] {
        let suyos = || self.objetivos.iter().filter(|o| o.clase == clase);
        [suyos().filter(|o| o.vivo()).count(), suyos().count()]
    }

    /// Si el escudo protege el puente: mientras quede algún punto estratégico.
    pub fn puente_protegido(&self) -> bool {
        self.quedan(Meta::Punto)[0] > 0
    }

    /// Si ya se ha cumplido el objetivo.
    fn ganada(&self) -> bool {
        if self.hay_objetivos() {
            self.objetivos.iter().all(|o| !o.vivo())
        } else if self.hay_que_eliminar() {
            self.enemigos_en_pie() == 0
        } else {
            self.total_dianas > 0 && self.dianas.is_empty()
        }
    }

    /// El color con el que se pinta el casco de un caza o de un aerodeslizador.
    pub fn pintura(&self, e: &Enemigo) -> u32 {
        if let Some(a) = &e.aerodeslizador {
            return match a.modelo {
                crate::aerodeslizador::Modelo::Cobra => self.config.color_cobra,
                crate::aerodeslizador::Modelo::Libelula => self.config.color_libelula,
            };
        }
        (e.caza.as_ref()).map_or(e.color, |c| self.config.cazas[c.modelo as usize].casco)
    }

    pub fn ajustes_de_corbetas(&self) -> &corbetas::Ajustes {
        &self.config.corbetas
    }

    pub fn color_hangares(&self) -> u32 {
        self.config.color_hangares
    }

    /// Si está en el tablero, y no esperando a volver.
    pub fn vivo(&self) -> bool {
        self.eliminado.is_none()
    }

    /// Los puntos que le quedan de escudo y los que caben.
    pub fn barrera(&self) -> [f32; 2] {
        [self.barrera, self.config.ficha().escudo as f32]
    }

    /// Si el escudo para lo que le llegue: con menos de un punto todavía no.
    pub fn con_barrera(&self) -> bool {
        self.barrera >= 1.0
    }

    /// Lo largos y lo anchos que se ven los disparos, en huecos.
    pub fn aspecto_disparos(&self) -> [f32; 2] {
        [
            self.config.largo_disparos,
            self.config.ancho_disparos / 100.0,
        ]
    }

    /// El hueco de la auxiliar elegida, que es la que se dispara.
    pub fn auxiliar(&self) -> usize {
        self.auxiliar
    }

    /// Elige la de un hueco, si no está vacío.
    pub fn elegir_auxiliar(&mut self, hueco: usize) {
        if let Some(Some(_)) = self.config.auxiliares().get(hueco) {
            self.auxiliar = hueco;
        }
    }

    /// Pasa a la del siguiente hueco que no esté vacío, y del último al primero.
    pub fn siguiente_auxiliar(&mut self) {
        let huecos = self.config.auxiliares();
        let vuelta = (1..=huecos.len()).map(|i| (self.auxiliar + i) % huecos.len());
        if let Some(hueco) = vuelta.into_iter().find(|h| huecos[*h].is_some()) {
            self.auxiliar = hueco;
        }
    }

    pub fn cargador(&self, cual: Auxiliar) -> &Cargador {
        &self.cargadores[cual as usize]
    }

    /// Si le queda protección: ni la ven ni la alcanzan.
    pub fn a_salvo(&self) -> bool {
        self.escudo > 0.0
    }

    /// Los segundos que le quedan de escudo.
    pub fn escudo(&self) -> f32 {
        self.escudo
    }

    pub fn modelo(&self) -> Modelo {
        self.config.nave
    }

    /// El daño que aguanta todavía la nave, y el que aguantaba entera.
    pub fn vida(&self) -> [usize; 2] {
        [self.vida, self.config.ficha().vida]
    }

    /// Centro de la nave.
    pub fn centro(&self) -> V3 {
        self.cuerpo.centro()
    }

    /// Lo que empuja el motor, en veces lo normal.
    pub fn empuje(&self) -> f32 {
        self.nave.empuje(self.velocidad)
    }

    /// Lo que corre de más por el turbo, en huecos por segundo. Sus disparos lo llevan también: si no, los alcanzaría.
    fn de_mas(&self) -> f32 {
        (self.nave.empuje(1.0) - DEPRISA * self.velocidad).max(0.0)
    }

    /// Si va más despacio por un disparo: los segundos que lleva así y los que le quedan.
    pub fn frenado(&self) -> Option<(f32, f32)> {
        self.freno.tiempos().filter(|_| self.vivo())
    }

    /// Lo que va más despacio por ellos, de 0 a 1. Nunca llega a pararse.
    pub fn lentitud(&self) -> f32 {
        let c = &self.config;
        self.freno.lentitud([c.freno, c.tiempo_freno])
    }

    /// Los colores de la combustión: la de la nave, y la de un enemigo.
    pub fn motores(&self) -> u32 {
        self.config.color_motores
    }

    pub fn motores_de(&self, e: &Enemigo) -> u32 {
        if e.aerodeslizador.is_some() {
            // Con el casco amarillo o rojo, un fuego rojo no se distinguiría.
            return self.config.color_motores_rojos;
        }
        match self.config.motores_de(self.pintura(e)) {
            // Con el casco de otro color, según el de sus disparos.
            otro if otro == self.config.color_motores_enemigos => self.config.motores_de(e.color),
            suyo => suyo,
        }
    }

    pub fn color_ralentizador(&self) -> u32 {
        self.config.ficha().color_ralentizador
    }

    /// Lo que hace a un enemigo cada disparo del ralentizador.
    pub fn frenazo(&self) -> Frenazo {
        [
            self.config.ficha().freno_enemigos,
            self.config.ficha().tiempo_freno_enemigos,
        ]
    }

    pub fn avanzar(&mut self, segundos: f32, ordenes: &Ordenes) {
        self.reloj += segundos;
        self.herido += segundos;
        self.freno.avanzar(segundos);
        if let Some(falta) = self.eliminado {
            self.eliminado = Some((falta - segundos).max(0.0));
            if falta <= segundos && self.vidas > 0 {
                self.volver();
            }
        } else {
            self.escudo = (self.escudo - segundos).max(0.0);
            let [quedan, caben] = self.barrera();
            self.barrera = (quedan + self.config.ficha().regeneracion * segundos).min(caben);
            self.tocada += segundos;
            if self.super_corbeta.is_some() {
                self.artillar(segundos, ordenes);
            } else {
                if self.andante.is_some() {
                    self.andar(segundos, ordenes);
                } else {
                    self.volar(segundos, ordenes);
                }
                self.recoger();
                self.cambiar_arma(ordenes);
                self.disparar(segundos, ordenes);
                self.disparar_auxiliares(segundos, ordenes);
                self.curar(segundos);
            }
        }
        if let Some(hace) = &mut self.sin_escudo {
            *hace += segundos;
        }
        if self.hay_que_eliminar() && self.ganada() {
            self.tras_ganar += segundos;
        }
        self.sacar_ayudas(segundos);
        self.reponer_enemigos(segundos);
        self.mover_enemigos(segundos);
        self.mover_corbetas(segundos);
        self.alumbrar(segundos);
        self.mover_disparos(segundos);
        self.poner_heridas(segundos);
        self.apagar(segundos);
    }

    /// La nave va sola: la lleva otro a un sitio. Lo demás se queda como estaba.
    pub fn llevar(&mut self, segundos: f32, sitio: V3, angulos: [f32; 3], prisa: f32, pose: &Pose) {
        self.reloj += segundos;
        self.escudo = 0.0;
        self.freno = Freno::default();
        self.disparos.clear();
        self.bombas.clear();
        (self.nave).posar(angulos, prisa * self.velocidad, segundos);
        if let Some(andante) = &mut self.andante {
            andante.llevar(segundos, &pose.animo);
            self.de_viaje = Some(pose.giro);
            andante.cuerpo.ruidos.clear();
        }
        self.cuerpo.poner(sitio);
        self.cuerpo.solido.orientar(self.nave.giro());
        self.estela.borrar();
        self.poner_heridas(segundos);
        self.apagar(segundos);
    }

    /// Ya no queda nada encima de la nave que ha reventado.
    pub fn vaciar(&mut self) {
        self.enemigos.clear();
        self.corbetas.clear();
        self.ayudas.clear();
        self.cascotes.clear();
        self.particulas.clear();
        self.destellos.clear();
    }

    /// Los daños que se ven: cuantos más lleva cada uno, en más sitios, y los nuevos donde le acaban de dar.
    fn poner_heridas(&mut self, segundos: f32) {
        for e in &mut self.enemigos {
            let (dano, mas) = (e.danado(), if e.desarmada() { 2 } else { 0 });
            if dano > 0.0 || mas > 0 || e.heridas.hay() {
                let mut heridas = std::mem::take(&mut e.heridas);
                heridas.poner(dano, mas, || Cuadro::de_enemigo(e));
                heridas.mover(e.cuerpo.centro(), segundos);
                e.heridas = heridas;
            }
        }
        for c in &mut self.corbetas {
            let entera = self.config.corbetas.de(c.modelo).vida.max(1) as f32;
            let dano = 1.0 - c.vida as f32 / entera;
            if dano > 0.0 || c.heridas.hay() {
                let mut heridas = std::mem::take(&mut c.heridas);
                heridas.poner(dano, 0, || Some(Cuadro::de_corbeta(c)));
                heridas.mover(c.centro, segundos);
                c.heridas = heridas;
            }
        }
        let dano = 1.0 - self.vida as f32 / self.config.ficha().vida.max(1) as f32;
        let mut heridas = std::mem::take(&mut self.heridas);
        heridas.poner(dano, 0, || Some(Cuadro::del_jugador(self)));
        heridas.mover(self.centro(), segundos);
        self.heridas = heridas;
    }

    /// Lo que se va apagando solo: explosiones, destellos y trozos.
    fn apagar(&mut self, segundos: f32) {
        for explosion in &mut self.explosiones {
            explosion.edad += segundos;
        }
        self.explosiones.retain(|e| e.edad < TIEMPO_EXPLOSION);
        self.mover_bombas(segundos);
        for destello in &mut self.destellos {
            destello.edad += segundos;
        }
        self.destellos.retain(|d| d.edad < d.dura);
        for p in &mut self.particulas {
            p.edad += segundos;
            p.velocidad = suma(p.velocidad, por(p.alto, -5.0 * segundos));
            let desde = p.sitio;
            let antes = desde[1];
            p.sitio = suma(p.sitio, por(p.velocidad, segundos));
            if p.alto != ARRIBA {
                // Se queda en el casco.
                if self.tablero.choca(p.sitio) {
                    (p.sitio, p.velocidad) = (desde, [0.0; 3]);
                }
                continue;
            }
            // Se queda en lo que tenga debajo.
            let suelo = (self.tablero).debajo([p.sitio[0], antes, p.sitio[2]]);
            p.sitio[1] = p.sitio[1].max(suelo + 0.02);
        }
        self.particulas.retain(|p| p.edad < p.vida);
        self.mover_cascotes(segundos);
    }

    /// La estela de la nave, y el suelo encendido alrededor de los enemigos que no están muy lejos.
    fn alumbrar(&mut self, segundos: f32) {
        let (giro, centro) = (self.nave.giro(), self.centro());
        // El mecha la deja con los repulsores, mientras empujan.
        let repulsores = self.repulsores();
        let alas = match &self.andante {
            Some(andante) => {
                (andante.cuerpo.chorro > 0.6).then(|| [repulsores[0][0], repulsores[1][0]])
            }
            None if self.super_corbeta.is_some() => None,
            None => Some(self.alas.map(|p| suma(centro, giro.girar(p)))),
        };
        self.estela.avanzar(segundos, alas.filter(|_| self.vivo()));
        let [x, z] = self.cuerpo.sitio;
        let cerca = |c: &Cuerpo| (c.sitio[0] - x).hypot(c.sitio[1] - z) < HUELLAS_LEJOS;
        let suyos = (self.enemigos.iter())
            .filter(|e| !e.tipo.vigila() && e.cuerpo.marco.is_none() && cerca(&e.cuerpo))
            .map(|e| Foco {
                sitio: e.cuerpo.sitio,
                pies: e.cuerpo.pies,
                color: e.color,
            });
        (self.huella_enemigos).avanzar(segundos, &self.tablero, suyos);
    }

    /// Vuelve entero al punto de partida. Los enemigos siguen como estaban.
    fn volver(&mut self) {
        self.cuerpo = entera(&self.config, &self.tablero);
        self.heridas = Heridas::default();
        self.nave = en_la_salida(self.velocidad, &self.tablero);
        self.andante = match self.super_corbeta {
            Some(_) => None,
            None => piernas(&self.config, &self.tablero),
        };
        if let Some(s) = &self.super_corbeta {
            self.super_corbeta = SuperCorbeta::new(s.ajustes, &self.tablero);
        }
        self.de_viaje = None;
        (self.vida, self.mella) = (self.config.ficha().vida, 0.0);
        self.eliminado = None;
        self.tranquilo = 0.0;
        self.arsenal.llenar(&self.config);
        self.cargadores = AUXILIARES.map(|a| Cargador::new(a, &self.config));
        self.barrera = self.config.ficha().escudo as f32;
        self.turbo = Turbo::new(&self.config);
        (self.espera, self.quiere_disparar) = (0.0, 0.0);
        self.escudo = self.config.ficha().proteccion;
        self.ponerse_en_la_torreta();
    }

    /// El mecha: anda, se desliza y vuela un poco con los repulsores.
    fn andar(&mut self, segundos: f32, ordenes: &Ordenes) {
        let Some(mut andante) = self.andante.take() else {
            return;
        };
        let ficha = *self.config.ficha();
        let empuja = (self.turbo).avanzar(segundos, ordenes.turbo, &self.config);
        let fuerzas = Fuerzas {
            velocidad: self.velocidad * (1.0 - self.lentitud()),
            con_repulsores: ficha.velocidad_turbo / 100.0,
            salto: ficha.salto,
            empuja,
            de_hombros: pilotables::de_hombros(self.arsenal.actual),
        };
        let desde = self.centro();
        let (sitio, _) = andante.andar(
            &mut self.nave,
            segundos,
            desde,
            ordenes,
            &fuerzas,
            &self.tablero,
        );
        self.cuerpo.poner(sitio);
        self.cuerpo.solido.orientar(self.nave.giro());
        let ruidos = std::mem::take(&mut andante.cuerpo.ruidos);
        let (tono, chorro) = (andante.cuerpo.tono(), andante.cuerpo.chorro);
        self.andante = Some(andante);
        self.ruidos_de_mecha(&ruidos, self.pies(), tono);
        self.motor = (self.motor - segundos).max(0.0);
        if self.motor == 0.0 && chorro > 0.2 {
            self.motor = ENTRE_ZUMBIDOS;
            self.suena(Sonido::Motor, sitio, 1.25 + 0.3 * chorro);
        }
    }

    /// Lo que pisa: debajo del centro, si es un mecha.
    pub fn pies(&self) -> V3 {
        match &self.andante {
            Some(_) => {
                let arriba = self.giro_del_mecha().girar(ARRIBA);
                suma(self.centro(), por(arriba, -pilotables::CENTRO))
            }
            None => self.centro(),
        }
    }

    /// Cómo está puesto el mecha: con los pies hacia el casco. El rumbo lo llevan sus huesos, salvo en la escena final.
    pub fn giro_del_mecha(&self) -> Giro {
        self.de_viaje.unwrap_or_else(|| self.nave.base.giro())
    }

    /// Empieza la escena final: los ángulos, desde la cubierta.
    pub fn emprender(&mut self) {
        self.de_viaje = Some(self.nave.base.giro());
        self.nave.enderezar();
    }

    /// Hacia dónde tenía los pies un mecha al empezarla, y si los tenía en algo.
    pub fn como_estaba(&self) -> (Giro, bool) {
        let pisa = self.andante.as_ref().is_some_and(|a| a.pisa);
        (self.giro_del_mecha(), pisa)
    }

    /// Los repulsores del mecha: dónde están, y hacia dónde echan la luz.
    pub fn repulsores(&self) -> Vec<[V3; 2]> {
        let (giro, pies) = (self.giro_del_mecha(), self.pies());
        (self.andante.iter())
            .flat_map(|a| a.cuerpo.repulsores())
            .map(|[sitio, hacia]| [suma(pies, giro.girar(sitio)), giro.girar(hacia)])
            .collect()
    }

    /// Lo lejos que pasa un punto del cuerpo del jugador: el mecha es alto.
    fn lejos_de_mi(&self, punto: V3) -> f32 {
        let hasta = resta(punto, self.centro());
        if self.andante.is_none() {
            return largo(hasta);
        }
        let arriba = self.nave.base.arriba();
        let medio = pilotables::CENTRO - CASCO;
        let sube = escalar(hasta, arriba).clamp(-medio, medio);
        largo(resta(hasta, por(arriba, sube)))
    }

    /// Un punto de los suyos, contado desde el suelo que pisa, donde está de verdad.
    fn del_mecha(&self, punto: V3) -> V3 {
        suma(self.pies(), self.giro_del_mecha().girar(punto))
    }

    /// Avanza siempre. Contra una pared rebota y pierde placas; contra un enemigo, también.
    fn volar(&mut self, segundos: f32, ordenes: &Ordenes) {
        let velocidad = self.velocidad * (1.0 - self.lentitud());
        let desde = self.centro();
        let empuja = (self.turbo).avanzar(segundos, ordenes.turbo, &self.config);
        self.nave.turbo = empuja.then_some(self.config.ficha().velocidad_turbo / 100.0);
        let (sitio, golpe) = (self.nave).volar(segundos, desde, ordenes, velocidad, &self.tablero);
        self.cuerpo.poner(sitio);
        self.cuerpo.solido.orientar(self.nave.giro());
        self.rozar_algo(segundos, golpe.is_some());
        if let Some(normal) = golpe {
            self.destello(resta(sitio, por(normal, CASCO)), FUEGO, 0.6);
            self.herir(self.config.ficha().dano_choque, por(normal, -1.0));
        }
        self.motor = (self.motor - segundos).max(0.0);
        if self.motor == 0.0 {
            // Más agudo cuanto más corre.
            self.motor = ENTRE_ZUMBIDOS;
            let tono = 0.75 + 0.35 * self.nave.empuje(self.velocidad);
            self.suena(Sonido::Motor, sitio, tono);
        }
    }

    /// Lo que se oye y se ve si la nave toca el casco, el suelo o una pared: un golpe al llegar y, mientras resbala, un
    /// raspado y chispas por la parte que toca.
    fn rozar_algo(&mut self, segundos: f32, de_frente: bool) {
        self.raspado -= segundos;
        let Some(normal) = self.nave.toca else {
            self.sin_tocar += segundos;
            return;
        };
        let llega = self.sin_tocar >= SUELTA || de_frente;
        // Entre un golpecito y otro va resbalando: también cuenta.
        let roza = segundos + self.sin_tocar.min(SUELTA);
        self.sin_tocar = 0.0;
        let centro = self.centro();
        if llega {
            self.suena(Sonido::Golpe, centro, if de_frente { 0.8 } else { 1.0 });
            self.raspado = RASPA;
        } else if self.raspado <= 0.0 {
            let tono = 0.94 + 0.12 * self.azar.parte();
            self.suena(Sonido::Raspado, centro, tono);
            self.raspado = RASPA;
        }
        let destella = self.raspado == RASPA;
        let saltan = if llega {
            CHISPAS_GOLPE
        } else {
            CHISPAS_ROCE * roza
        };
        self.chispa += saltan * self.config.ficha().chispas_choque / 100.0;
        let cuantas = self.chispa as usize;
        self.chispa -= cuantas as f32;
        self.chispas(normal, cuantas, destella);
    }

    /// Saltan de lo que la nave tiene más cerca de una superficie, que mira hacia ese lado.
    fn chispas(&mut self, normal: V3, cuantas: usize, destella: bool) {
        if cuantas == 0 {
            return;
        }
        // La superficie, como la ve la nave sin girar.
        let giro = self.nave.giro();
        let suya = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
            .map(|eje| escalar(giro.girar(eje), normal));
        let puntos = || {
            (self.config.nave.piezas().iter())
                .flat_map(|p| &p.triangulos)
                .flat_map(|t| t.0)
        };
        let baja = |p: &V3| -escalar(*p, suya);
        let tope = puntos().map(|p| baja(&p)).fold(f32::MIN, f32::max);
        // Plana sobre el casco, toca con las dos alas.
        let tocan: Vec<V3> = puntos()
            .filter(|p| baja(p) > tope - 0.05 / TAMANO)
            .map(|p| suma(self.centro(), por(giro.girar(p), TAMANO)))
            .collect();
        if tocan.is_empty() {
            return;
        }
        let arrastra = por(self.nave.velocidad, 0.25);
        for i in 0..cuantas {
            let sitio = tocan[(self.azar.parte() * tocan.len() as f32) as usize % tocan.len()];
            let salta = suma(por(self.azar.flecha(), 1.9), por(normal, 1.5));
            self.particulas.push(Particula {
                sitio,
                velocidad: suma(arrastra, salta),
                color: [CHISPA, FUEGO, 0xFFFFFF][i % 3],
                tamano: 1.0,
                alto: normal,
                edad: 0.0,
                vida: 0.25 + 0.4 * self.azar.parte(),
            });
        }
        if destella {
            self.destello(tocan[0], FUEGO, 0.16);
        }
    }

    /// Choca con los enemigos que toca.
    fn chocar_con_enemigos(&mut self) {
        let yo = self.centro();
        // El mecha, a la altura de las rodillas y de la cabeza.
        let alto = por(self.nave.base.arriba(), 0.45);
        let toca = |e: &&Enemigo| match self.andante {
            Some(_) => e.toca(suma(yo, alto), 0.3) || e.toca(resta(yo, alto), 0.3),
            None => e.toca(yo, CASCO),
        };
        let Some(centro) = self.enemigos.iter().find(toca).map(|e| e.cuerpo.centro()) else {
            return;
        };
        if self.nave.aturdir() {
            self.arrollar(centro, self.config.ficha().dano_choque);
        }
    }

    fn disparar(&mut self, segundos: f32, ordenes: &Ordenes) {
        let arma = self.arsenal.actual;
        let parada = (segundos - self.espera).max(0.0);
        let sobra = if self.espera > 0.0 { parada } else { 0.0 };
        self.espera = (self.espera - segundos).max(0.0);
        self.arsenal.recargar(segundos, parada, &self.config);

        // Los dos botones disparan la misma arma. Con los dos a la vez, manda el derecho.
        let derecho = ordenes.disparar_auxiliar && !self.config.armas_avanzadas;
        self.quiere_disparar = if ordenes.disparar || derecho {
            self.contra_escudos = derecho;
            RECORDAR
        } else if arma == Arma::Rapida {
            // Al soltar no sale ni uno más.
            0.0
        } else {
            self.quiere_disparar - segundos
        };
        if self.quiere_disparar > 0.0 && self.espera == 0.0 && self.puede_disparar() {
            self.quiere_disparar = 0.0;
            // Lo que sobró del fotograma cuenta para el siguiente: si no, el tiro rápido iría más
            // despacio de lo que dice su cadencia.
            let sobra = if arma == Arma::Normal { 0.0 } else { sobra };
            self.espera = 1.0 / arma.cadencia(self.config.ficha()) - sobra;
            let tiro = match arma {
                Arma::Normal => Sonido::TiroNormal,
                Arma::Rapida => Sonido::TiroRapido,
                Arma::Tridente => Sonido::TiroTridente,
                Arma::Canon => Sonido::TiroCanon,
                Arma::Bombas => Sonido::TiroBomba,
            };
            let rompe = self.contra_escudos;
            let (tiro, tono) = match arma {
                _ if !rompe => (tiro, 1.0),
                // Seguidos, los otros se montarían.
                Arma::Rapida | Arma::Bombas => (tiro, 1.3),
                Arma::Canon => (Sonido::TiroRompescudos, 0.7),
                _ => (Sonido::TiroRompescudos, 1.0),
            };
            self.suena(tiro, self.centro(), tono);
            if arma == Arma::Bombas {
                let bomba = self.bomba(rompe);
                self.bombas.push(bomba);
                if let Some(andante) = &mut self.andante {
                    andante.cuerpo.dispara(true);
                }
            } else {
                self.soltar(arma, &ordenes.mira, rompe);
            }
            if !self.config.sin_gasto {
                self.arsenal.gastar();
            }
        }
    }

    /// Las auxiliares, que van aparte del arma que se lleve. Se recargan solas, también mientras disparan.
    fn disparar_auxiliares(&mut self, segundos: f32, ordenes: &Ordenes) {
        if ordenes.otra_auxiliar {
            self.siguiente_auxiliar();
        }
        if let Some(hueco) = ordenes.auxiliar {
            self.elegir_auxiliar(hueco);
        }
        let elegida = self.config.auxiliares()[self.auxiliar];
        for (i, cual) in AUXILIARES.into_iter().enumerate() {
            let aprieta = ordenes.disparar_auxiliar && elegida == Some(cual);
            if !self.cargadores[i].avanzar(segundos, aprieta, &self.config) {
                continue;
            }
            let (centro, color) = (self.centro(), cual.color(self.config.ficha()));
            // El mecha, con la primera de sus armas de los brazos.
            let sale = match &mut self.andante {
                Some(andante) => {
                    andante.cuerpo.dispara(false);
                    let boca = andante.cuerpo.bocas(false)[0];
                    self.boca(resta(self.del_mecha(boca), centro))
                }
                None => centro,
            };
            let mut disparo = Disparo::new(sale, &ordenes.mira, &self.tablero, color);
            disparo.rapidez += self.de_mas();
            let sonido = match cual {
                Auxiliar::Rompescudos => {
                    disparo.rompe = self.config.ficha().rompescudos.dano;
                    Sonido::TiroRompescudos
                }
                Auxiliar::Ralentizador => {
                    disparo.frena = true;
                    Sonido::TiroRalentizador
                }
            };
            self.disparos.push(disparo);
            self.suena(sonido, centro, 1.0);
        }
    }

    /// Desde donde está ahora la nave, cómo de lejos se vería estallar una bomba que se soltara: mientras
    /// cae, la nave sigue adelante.
    pub fn donde_se_vera_estallar(&self) -> V3 {
        let (cae, tarda) = self.donde_caeria();
        resta(cae, por(self.nave.velocidad, tarda))
    }

    /// Una bomba recién soltada, de las normales o de las que solo gastan los escudos.
    fn bomba(&self, rompe: bool) -> Bomba {
        if let Some(andante) = &self.andante {
            // El mecha las lanza por encima del hombro, hacia donde mira.
            let bocas = andante.cuerpo.bocas(true);
            let boca = bocas[self.bombas.len() % bocas.len()];
            let arriba = self.nave.base.arriba();
            let lanza = suma(por(self.nave.frente(), LANZAR[0]), por(arriba, LANZAR[1]));
            return Bomba {
                sitio: self.boca(resta(self.del_mecha(boca), self.centro())),
                velocidad: suma(self.nave.velocidad, lanza),
                rompe: rompe.then_some(self.config.ficha().color_rompescudos),
                alto: arriba,
                mirar: 0.0,
            };
        }
        let ([x, z], [adelante, abajo]) = (hacia(self.nave.rumbo), IMPULSO);
        let impulso = (self.nave.base).hacia([x * adelante, -abajo, z * adelante]);
        Bomba {
            sitio: self.centro(),
            velocidad: suma(self.nave.velocidad, impulso),
            rompe: rompe.then_some(self.config.ficha().color_rompescudos),
            alto: self.nave.base.arriba(),
            mirar: 0.0,
        }
    }

    /// Si en un punto hay algo del laberinto que detenga a una bomba. Fuera también hay un fondo.
    fn para_a_una_bomba(&self, sitio: V3) -> bool {
        match &self.tablero.fuera {
            // Muy lejos de la nave ya no hay nada a lo que dar.
            Some(f) => {
                let lejos = |i: usize| {
                    let [a, b] = f.limites()[i];
                    sitio[i] < a || sitio[i] > b + LEJOS_DE_TODO
                };
                (0..3).any(lejos) || self.tablero.choca(sitio)
            }
            None => sitio[1] <= 0.0 || self.tablero.choca(sitio),
        }
    }

    fn mover_bombas(&mut self, segundos: f32) {
        let mut bombas = std::mem::take(&mut self.bombas);
        bombas.retain_mut(|bomba| {
            let (pasos, paso) = bomba.pasos(segundos);
            for _ in 0..pasos {
                let antes = bomba.sitio;
                bomba.avanzar(paso, &self.tablero);
                let da = self.que_hay(bomba.sitio, 0.1);
                if da.is_some() || self.para_a_una_bomba(bomba.sitio) {
                    self.estallar(antes, bomba.rompe);
                    return false;
                }
            }
            true
        });
        self.bombas = bombas;
    }

    /// Una bomba estalla: alcanza a todo lo que tiene cerca, si no hay un muro en medio. A la nave no. Las que van contra
    /// los escudos, con su color, no hacen nada más que gastarlos.
    fn estallar(&mut self, sitio: V3, rompe: Option<u32>) {
        let radio = self.alcance_de_bombas();
        let dano = self.config.ficha().dano_bombas;
        let base = self.base_en(sitio);
        self.explosiones.push(Explosion {
            sitio,
            radio,
            edad: 0.0,
            rompe,
            base,
        });
        self.suena(Sonido::EstallaBomba, sitio, 1.0);
        let fuego = rompe.unwrap_or(FUEGO);
        self.destello(suma(sitio, base.hacia([0.0, 0.4, 0.0])), fuego, radio * 1.1);
        for i in 0..90 {
            let [x, y, z] = self.azar.flecha();
            let rumbo = base.hacia([x, y.abs() * 0.9 + 0.15, z]);
            self.particulas.push(Particula {
                sitio,
                velocidad: por(rumbo, radio * (1.6 + 1.9 * self.azar.parte())),
                color: [rompe.unwrap_or(CHISPA), fuego, 0xFFFFFF][i % 3],
                tamano: 1.0,
                alto: base.arriba(),
                edad: 0.0,
                vida: 0.35 + 0.5 * self.azar.parte(),
            });
        }

        // Un poco por encima: lo que apenas sobresale del suelo no protege.
        let desde = suma(sitio, base.hacia([0.0, 0.3, 0.0]));
        let (yo, alerta) = (self.centro(), self.config.alerta_enemigos);
        for i in 0..self.objetivos.len() {
            let o = &self.objetivos[i];
            if rompe.is_none() && o.vivo() && o.lejos(sitio) < radio {
                self.herir_objetivo(i, dano, sitio, yo);
            }
        }
        for i in 0..self.hangares.len() {
            let h = &self.hangares[i];
            if h.en_pie() && h.hangar.lejos(sitio) < radio {
                match rompe {
                    Some(_) => _ = self.para_el_del_hangar(i, dano, sitio),
                    None => self.herir_hangar(i, dano, sitio),
                }
            }
        }
        for i in (0..self.corbetas.len()).rev() {
            if let Some(punto) = self.corbetas[i].mas_cerca(sitio, radio) {
                match rompe {
                    Some(_) => _ = self.para_el_de_la_corbeta(i, dano, punto),
                    None => self.herir_corbeta(i, dano, punto),
                }
            }
        }
        // Del último al primero, porque al eliminar a uno los siguientes se corren.
        for i in (0..self.enemigos.len()).rev() {
            let e = &mut self.enemigos[i];
            let centro = e.cuerpo.mas_cerca(sitio);
            let hasta = resta(centro, sitio);
            // Los cañones de una torre quedan cerca del suelo: la que cae al lado le da a la base.
            let en_el_canon = e.canon > 0 && e.cuerpo.toca_canon(sitio, 0.5 * radio);
            if en_el_canon && e.escudo == 0 && rompe.is_none() {
                self.herir_canon(i, dano, sitio);
                continue;
            }
            // Lo más cerca de su centro a lo que llega la onda.
            let llega = suma(sitio, por(hasta, (radio / largo(hasta).max(1e-6)).min(1.0)));
            let llega_a_el = || e.toca(llega, 0.0) && se_ven(&self.tablero, desde, centro);
            // Si le ha caído encima, seguro.
            if !(en_el_canon || e.toca(sitio, 0.2) || llega_a_el()) {
                continue;
            }
            e.recibir(yo, alerta);
            let puntos = if rompe.is_some() { dano } else { 0 };
            if self.para_el_escudo(i, puntos, llega) || rompe.is_some() {
                continue;
            }
            let e = &self.enemigos[i];
            let (tipo, habia) = (e.tipo, self.enemigos.len());
            for _ in 0..dano {
                self.herir_enemigo(i, por(unitario(hasta), -1.0), llega, 1);
                if self.enemigos.len() < habia {
                    self.suena(Sonido::EstallaEnemigo, centro, tipo.tono());
                    break;
                }
            }
        }
        let alcanza = |[x, z]: [f32; 2]| {
            let centro = [x, ALTURA_DIANA, z];
            largo(resta(centro, sitio)) < radio + RADIO_DIANA
                && se_ven(&self.tablero, desde, centro)
        };
        let ayudas: Vec<_> = (0..self.ayudas.len())
            .filter(|i| !self.ayudas[*i].abierta && alcanza(self.ayudas[*i].sitio))
            .collect();
        let dianas: Vec<_> = (0..self.dianas.len())
            .filter(|i| alcanza(self.dianas[*i]))
            .collect();
        ayudas.into_iter().for_each(|i| self.abrir_ayuda(i));
        (dianas.into_iter().rev()).for_each(|i| self.romper_diana(i));
    }

    /// Se rompe y queda lo que tenía dentro.
    fn abrir_ayuda(&mut self, i: usize) {
        let ayuda = &mut self.ayudas[i];
        ayuda.abierta = true;
        let (color, [x, z]) = (ayuda.color, ayuda.sitio);
        let sitio = [x, ALTURA_DIANA, z];
        self.particulas(sitio, [0.0; 3], color, 30);
        self.destello(sitio, color, 1.0);
        self.suena(Sonido::Rompe, sitio, 1.0);
    }

    fn romper_diana(&mut self, i: usize) {
        let [x, z] = self.dianas.remove(i);
        self.destello([x, ALTURA_DIANA, z], self.color_dianas, 1.4);
        self.suena(Sonido::Rompe, [x, ALTURA_DIANA, z], 1.0);
    }

    /// Hacia dónde está lo alto en un punto. Dentro del casco, donde la nave.
    fn arriba_en(&self, sitio: V3) -> V3 {
        let suyo = self.tablero.arriba(sitio);
        if suyo == [0.0; 3] {
            return self.nave.base.arriba();
        }
        suyo
    }

    fn base_en(&self, sitio: V3) -> Base {
        let mut base = Base::RECTA;
        base.poner(self.arriba_en(sitio));
        base
    }

    /// Lo que hay del centro de la nave a uno de sus cañones.
    fn hasta_el_canon(&self, canon: V3) -> V3 {
        self.nave.giro().girar(por(canon, TAMANO))
    }

    /// Por dónde sale lo que dispara un cañón, que está a tanto del centro. Si está dentro de algo, o al otro lado, del
    /// centro.
    fn boca(&self, hasta: V3) -> V3 {
        let centro = self.centro();
        let libre = |parte: f32| {
            self.que_hay(suma(centro, por(hasta, parte)), 0.06)
                .is_none()
        };
        let sale = [0.25, 0.5, 0.75, 1.0].into_iter().all(libre);
        if sale { suma(centro, hasta) } else { centro }
    }

    /// Los de un mecha, desde su centro: salen del arma del brazo o de los cañones de los hombros, y el triGun, de las dos.
    fn andanada_del_mecha(&self, arma: Arma, andante: &Andante) -> Vec<(V3, [f32; 2])> {
        let bocas = |de_hombros: bool| {
            let suyas = andante.cuerpo.bocas(de_hombros).into_iter();
            suyas.map(|b| resta(self.del_mecha(b), self.centro()))
        };
        if arma == Arma::Tridente {
            let salen = bocas(false).take(1).chain(bocas(true));
            return salen.zip(TRIANGULO).collect();
        }
        let salen: Vec<_> = bocas(pilotables::de_hombros(arma)).collect();
        // Uno a cada lado de la mira, o por el medio si solo hay uno.
        let aparte = |i: usize| match salen.len() {
            1 => 0.0,
            _ => JUNTOS * (1.0 - 2.0 * i as f32),
        };
        (salen.iter().enumerate())
            .map(|(i, b)| (*b, [aparte(i), 0.0]))
            .collect()
    }

    /// Los proyectiles de un disparo: lo que hay del centro al cañón del que sale cada uno, y lo que va separado de la
    /// mira.
    fn andanada(&self, arma: Arma, mira: &Mira) -> Vec<(V3, [f32; 2])> {
        if let Some(andante) = &self.andante {
            return self.andanada_del_mecha(arma, andante);
        }
        let canones = self.config.nave.canones();
        if arma == Arma::Tridente {
            // El de arriba, por el cañón que haya en el medio, o del centro; los otros, por los de los lados.
            let medio = canones.iter().copied().find(|c| c[0] == 0.0);
            let salen = [medio.unwrap_or_default(), canones[1], canones[0]];
            let salen = salen.into_iter().map(|c| self.hasta_el_canon(c));
            return salen.zip(TRIANGULO).collect();
        }
        // Van en paralelo, colocados como los cañones pero más juntos: así todos dan en lo que se apunta. A lo ancho y
        // a lo alto se separan lo mismo, aunque los cañones estén casi pegados: así se ven todos.
        let extremos = |i: usize| {
            let suyos = canones.iter().map(|c| c[i]);
            let (menor, mayor) = (
                suyos.clone().fold(f32::INFINITY, f32::min),
                suyos.fold(f32::NEG_INFINITY, f32::max),
            );
            ((menor + mayor) / 2.0, (mayor - menor) / 2.0)
        };
        let ejes = [extremos(0), extremos(1)];
        let sitios: Vec<_> = (canones.iter())
            .map(|c| {
                [0, 1].map(|i| {
                    let (medio, llega) = ejes[i];
                    if llega < 0.03 {
                        0.0
                    } else {
                        (c[i] - medio) / llega
                    }
                })
            })
            .collect();
        // Los de un cañón doble, que están casi pegados, se separan para que se vean los dos.
        let separado = |x: f32| {
            if x.abs() < 1e-3 {
                0.0
            } else {
                x.signum() * x.abs().max(0.5)
            }
        };
        let sitios: Vec<_> = sitios.iter().map(|[x, y]| [separado(*x), *y]).collect();
        let mayor = sitios.iter().fold(1.0, |m: f32, [x, y]| m.max(x.hypot(*y)));
        // Si la nave se ladea, ellos también.
        let arriba = self.nave.base.arriba();
        let derecha = unitario(vectorial(mira.rayo, arriba));
        let arriba = vectorial(derecha, mira.rayo);
        let giro = self.nave.giro();
        let aparte = sitios.into_iter().map(|[x, y]| {
            let va = por(giro.girar([x, y, 0.0]), JUNTOS / mayor);
            [escalar(va, derecha), escalar(va, arriba)]
        });
        let salen = canones.iter().map(|c| self.hasta_el_canon(*c));
        salen.zip(aparte).collect()
    }

    /// El número de un disparo de varios proyectiles, del que aún no ha dado ninguno.
    fn nueva_andanada(&mut self) -> u8 {
        self.andanadas = self.andanadas.wrapping_add(1);
        self.aciertos[self.andanadas as usize] = 0;
        self.andanadas
    }

    /// Los proyectiles de un disparo, uno por cada cañón de la nave. El triGun son siempre tres. Los que van contra los
    /// escudos les quitan tanto como los otros de vida.
    fn soltar(&mut self, arma: Arma, mira: &Mira, rompe: bool) {
        let color = match rompe {
            true => self.config.ficha().color_rompescudos,
            false => arma.color(self.config.ficha()),
        };
        let salen = self.andanada(arma, mira);
        let entero = arma == Arma::Tridente || self.config.ficha().dano_entero;
        let andanada = self.nueva_andanada();
        let de = if entero { 1 } else { salen.len() };
        for (canon, aparte) in salen {
            let mira = correr(mira, aparte, self.nave.base.arriba());
            let boca = self.boca(canon);
            let mut disparo = Disparo::new(boca, &mira, &self.tablero, color);
            if self.andante.is_some() {
                let grande = if arma == Arma::Canon { 0.75 } else { 0.42 };
                self.destello(boca, color, grande);
            }
            disparo.fuerza = self.config.ficha().dano_de(arma);
            disparo.rapidez += self.de_mas();
            disparo.rompe = if rompe { disparo.fuerza } else { 0 };
            (disparo.de, disparo.andanada) = (de, andanada);
            match arma {
                Arma::Canon => {
                    disparo.tamano = 2.4;
                    disparo.misil = self.config.nave.con_misiles();
                }
                Arma::Rapida => disparo.tamano = 0.75,
                _ => {}
            }
            self.disparos.push(disparo);
        }
        if let Some(andante) = &mut self.andante {
            andante.cuerpo.dispara(pilotables::de_hombros(arma));
            if arma == Arma::Tridente {
                andante.cuerpo.dispara(true);
            }
        }
    }

    /// Lo que le toca a un proyectil que da en algo de lo que hace su disparo entero. Se reparte sin perder nada: si
    /// dan todos, suman el total.
    fn le_toca(&mut self, d: &Disparo, total: usize) -> usize {
        if d.de <= 1 {
            return total;
        }
        let dieron = &mut self.aciertos[d.andanada as usize];
        let hasta = |n: usize| (n * total).div_ceil(d.de);
        *dieron += 1;
        hasta(*dieron) - hasta(*dieron - 1)
    }

    fn cambiar_arma(&mut self, ordenes: &Ordenes) {
        let antes = self.arsenal.actual;
        if ordenes.otra_arma {
            self.arsenal.siguiente();
        }
        if let Some(arma) = ordenes.arma {
            self.arsenal.elegir(arma);
        }
        if self.arsenal.actual != antes {
            // No hereda la espera de un arma más lenta.
            self.espera = self.espera.min(1.0 / self.cadencia);
        }
    }

    /// Cada cierto tiempo sale una ayuda, si no hay ya demasiadas.
    fn sacar_ayudas(&mut self, segundos: f32) {
        if let Some((_, _, hace)) = &mut self.recogido {
            *hace += segundos;
        }
        if self.ayudas.len() >= self.config.ayudas_a_la_vez || self.ganada() {
            return;
        }
        self.espera_ayuda -= segundos;
        if self.espera_ayuda > 0.0 {
            return;
        }
        self.espera_ayuda = self.config.espera_ayudas * (0.5 + self.azar.parte());
        let yo = self.cuerpo.sitio;
        let lejos = |s: &[f32; 2]| (s[0] - yo[0]).hypot(s[1] - yo[1]);
        let mut sitios = huecos(&self.tablero, 1.5);
        sitios.retain(|s| self.ayudas.iter().all(|a| a.sitio != *s) && lejos(s) > 1.5);
        let buenos = |s: &&[f32; 2]| (AYUDA_CERCA..AYUDA_LEJOS).contains(&lejos(s));
        let Some(sitio) = sitios.iter().find(buenos).or(sitios.first()).copied() else {
            return;
        };
        if let Some(premio) = self.premios.pop() {
            let color = premio.color(&self.config);
            self.destello([sitio[0], ALTURA_DIANA, sitio[1]], color, 1.0);
            self.ayudas.push(Ayuda {
                sitio,
                premio,
                color,
                abierta: false,
            });
        }
    }

    /// Coge las ayudas por las que pasa. Las que no hacen falta se quedan ahí: la salud si está entera, y un arma
    /// si tiene la barra llena.
    fn recoger(&mut self) {
        while let Some(i) = self.ayudas.iter().position(|a| self.la_coge(a)) {
            let ayuda = self.ayudas.remove(i);
            let cuanto = match ayuda.premio {
                Premio::Salud => {
                    let falta = self.config.ficha().vida - self.vida;
                    let cura = falta.min(self.config.caras_salud);
                    self.vida += cura;
                    self.reponer();
                    cura
                }
                Premio::Arma(arma) => {
                    self.arsenal.coger(arma, &self.config);
                    0
                }
            };
            self.recogido = Some((ayuda.premio, cuanto, 0.0));
            self.destello(self.centro(), ayuda.color, 1.2);
            let sonido = match ayuda.premio {
                Premio::Salud => Sonido::RecogeSalud,
                Premio::Arma(_) => Sonido::RecogeArma,
            };
            self.suena(sonido, self.centro(), 1.0);
        }
    }

    fn la_coge(&self, ayuda: &Ayuda) -> bool {
        let [x, z] = ayuda.sitio;
        let falta = match ayuda.premio {
            Premio::Salud => self.vida < self.config.ficha().vida,
            Premio::Arma(arma) => self.arsenal.le_falta(arma, &self.config),
        };
        falta && self.lejos_de_mi([x, ALTURA_DIANA, z]) < RECOGER
    }

    /// Un rato sin recibir daño, y va recuperando placas.
    fn curar(&mut self, segundos: f32) {
        self.tranquilo += segundos;
        if self.tranquilo >= self.espera_curacion + self.ritmo_curacion {
            self.tranquilo -= self.ritmo_curacion;
            self.vida = (self.vida + 1).min(self.config.ficha().vida);
            for sitio in self.reponer() {
                self.destello(suma(self.centro(), sitio), self.color, 0.35);
            }
        }
    }

    /// Las placas que tiene que tener con la vida que le queda: solo se queda sin ninguna cuando no le queda nada.
    fn placas(&self) -> usize {
        (self.cuerpo.solido.total() * self.vida).div_ceil(self.config.ficha().vida)
    }

    /// Recupera las placas que le tocan con la vida que tiene. Devuelve dónde.
    fn reponer(&mut self) -> Vec<V3> {
        let faltan = self.placas().saturating_sub(self.cuerpo.solido.quedan());
        (0..faltan)
            .map_while(|_| self.cuerpo.solido.recuperar())
            .collect()
    }

    /// Lo que se tienen que separar los centros de un enemigo y de otra nave así de larga.
    fn separados(&self, tipo: Tipo, otra: f32) -> f32 {
        margen(self.config.separacion_enemigos, tipo.largo(), otra)
    }

    /// Lo que gira el jugador, sin los tirones de cada instante: para que los cohetes salgan hacia donde va a estar.
    fn seguir_viraje(&mut self, segundos: f32) {
        let (iba, va) = (self.iba, self.nave.velocidad);
        self.iba = va;
        let rapidez = largo(iba) * largo(va);
        let mut gira = [0.0; 3];
        if segundos > 0.0 && rapidez > 1.0 && escalar(iba, va) > 0.5 * rapidez {
            gira = por(vectorial(iba, va), 1.0 / (rapidez * segundos));
        }
        let gira = por(gira, (VIRAJE / largo(gira).max(1e-6)).min(1.0));
        let parte = 1.0 - (-segundos / SUAVE).exp();
        self.viraje = suma(self.viraje, por(resta(gira, self.viraje), parte));
    }

    /// Sale un cohete de su tubo, derecho a donde va a estar el jugador. Los de una salva van en paralelo: no todos dan.
    fn lanzar_cohete(&mut self, e: &Enemigo, jugador: Jugador) {
        let (Some((torre, lanzadera)), Some(tiro)) =
            (e.cuerpo.lanzadera(), e.tiro_de_cohete(jugador))
        else {
            return;
        };
        let Some(tubo) = lanzadera.sale else { return };
        let boca = e.cuerpo.desde_el_eje(torre.boca_de_tubo(tubo));
        if self.tablero.choca(boca) {
            return;
        }
        let hacia = suma(suma(boca, tiro), self.a_otra_parte());
        let mut cohete = Disparo::enemigo(boca, hacia, FUEGO, e.dano_de_cohete());
        (cohete.cohete, cohete.rapidez) = (true, lanzadera.velocidad);
        cohete.rompe = e.rompe();
        self.disparos.push(cohete);
        self.destello(boca, FUEGO, 0.6);
        let suena = suma(jugador.centro, por(resta(boca, jugador.centro), CERCANIA));
        self.suena(Sonido::TiroCohete, suena, 1.0);
    }

    /// Lo que los enemigos saben del jugador, si pueden ir a por él.
    fn jugador(&self) -> Option<Jugador> {
        (self.vivo() && !self.a_salvo()).then(|| Jugador {
            sitio: self.cuerpo.sitio,
            centro: self.centro(),
            velocidad: self.nave.velocidad,
            viraje: self.viraje,
            frente: self.nave.frente(),
            frentes: [self.config.frente_nave, self.config.frente_enemigos],
        })
    }

    fn mover_enemigos(&mut self, segundos: f32) {
        self.seguir_viraje(segundos);
        let jugador = self.jugador();
        let atacantes = [
            self.config.atacantes,
            self.config.atacantes_aerodeslizadores,
        ];
        repartir_turnos(&mut self.enemigos, atacantes, jugador);
        let mut enemigos = std::mem::take(&mut self.enemigos);
        for i in 0..enemigos.len() {
            let mut otros: Vec<_> = (enemigos.iter().enumerate())
                .filter(|(j, _)| *j != i)
                .filter_map(|(_, e)| {
                    e.cuerpo
                        .estorbo(self.separados(enemigos[i].tipo, e.tipo.largo()))
                })
                .collect();
            // Donde va a caer un mecha que salta, tampoco.
            let caen = (enemigos.iter().enumerate()).filter(|(j, _)| *j != i);
            otros.extend(caen.filter_map(|(_, e)| {
                let centro = e.caera()?;
                Some(Estorbo {
                    sitio: [centro[0], centro[2]],
                    pies: centro[1] - e.cuerpo.altura(),
                    centro,
                    margen: self.separados(enemigos[i].tipo, e.tipo.largo()),
                })
            }));
            if let Some(s) = &self.super_corbeta {
                otros.extend(s.bolas().map(|(centro, radio)| Estorbo {
                    sitio: [centro[0], centro[2]],
                    pies: centro[1] - radio,
                    centro,
                    margen: radio + enemigos[i].tipo.largo(),
                }));
            } else if self.vivo() {
                otros.push(Estorbo {
                    sitio: self.cuerpo.sitio,
                    pies: self.pies()[1].min(self.cuerpo.pies - CASCO),
                    centro: self.centro(),
                    margen: self.separados(enemigos[i].tipo, 2.0 * TAMANO),
                });
            }
            let e = &mut enemigos[i];
            // Al ralentizado le pasa el tiempo más despacio: se mueve, gira y dispara más lento.
            let lentitud = e.freno.lentitud([
                self.config.ficha().freno_enemigos,
                self.config.ficha().tiempo_freno_enemigos,
            ]);
            e.freno.avanzar(segundos);
            let suyos = segundos * (1.0 - lentitud);
            let dispara = e.avanzar(suyos, &self.tablero, jugador, &otros, &mut self.azar);
            if e.sorprendido {
                self.suena(Sonido::Alarma, e.cuerpo.centro(), e.tipo.tono());
            }
            let frenado = self.config.freno == 0.0 || self.freno.tiempos().is_some();
            let con_escudo = self.lo_para();
            // De una ráfaga no avisa.
            let va = (e.va_a_disparar(con_escudo, frenado))
                .filter(|t| !(e.de_la_rafaga() && matches!(t, Tiro::Dano(..))));
            if let Some(mecha) = &mut e.cuerpo.mecha {
                mecha.carga = va.map(|tiro| match tiro {
                    Tiro::Dano(..) => COLOR_DANO,
                    Tiro::Rompe(_) => self.config.ficha().color_rompescudos,
                    Tiro::Frena => self.config.ficha().color_ralentizador,
                });
                let ruidos = std::mem::take(&mut mecha.ruidos);
                let tono = mecha.talle.tono;
                self.ruidos_de_mecha(&ruidos, e.cuerpo.suelo(), tono);
            }
            if let (true, Some(jugador), Tipo::Lanzacohetes) = (dispara, jugador, e.tipo) {
                self.lanzar_cohete(e, jugador);
                continue;
            }
            if let (true, Some(jugador)) = (dispara, jugador) {
                if let Some(a) = &mut e.aerodeslizador {
                    a.cambiar_de_canon();
                }
                let dano = |t| matches!(t, Some(Tiro::Dano(..)));
                let rafaga = e.de_la_rafaga() && dano(e.le_conviene(con_escudo, frenado));
                let mut boca = match rafaga {
                    true => e.cuerpo.boca_de_rafaga(),
                    false => e.boca(),
                };
                let centro = e.cuerpo.centro();
                let pasa = largo(resta(jugador.centro, centro)) < largo(resta(boca, centro));
                if pasa || self.tablero.choca(boca) {
                    // El cañón se ha metido en una pared, o asoma al otro lado del jugador.
                    boca = e.cuerpo.centro();
                }
                let Some(tiro) = e.elegir(con_escudo, frenado) else {
                    continue;
                };
                let (color, dano) = match tiro {
                    // El del mecha, del color con el que ha avisado.
                    Tiro::Dano(_, dano) if e.tipo.es_mecha() => (COLOR_DANO, dano),
                    Tiro::Dano(_, dano) => (e.color, dano),
                    Tiro::Rompe(_) => (self.config.ficha().color_rompescudos, 0),
                    Tiro::Frena => (self.config.ficha().color_ralentizador, 0),
                };
                // Una torre dispara a la vez por sus dos cañones, hacia el mismo punto. Lo que hacen se reparte
                // entre los dos.
                let bocas = match e.cuerpo.bocas() {
                    Some(bocas) if boca == e.boca() => bocas.to_vec(),
                    _ => vec![boca],
                };
                let andanadas: [u8; 3] = std::array::from_fn(|_| match bocas.len() {
                    1 => 0,
                    _ => self.nueva_andanada(),
                });
                for sale in &bocas {
                    let blanco = suma(jugador.donde_estara(*sale), self.a_otra_parte());
                    let mut disparo = Disparo::enemigo(*sale, blanco, color, dano);
                    (disparo.de, disparo.andanada) = (bocas.len(), andanadas[0]);
                    disparo.parte = e.fuerza;
                    disparo.frena = tiro == Tiro::Frena;
                    if let Tiro::Rompe(puntos) = tiro {
                        disparo.rompe = puntos;
                    }
                    if e.tipo.vigila() {
                        disparo.tamano = 1.6;
                        self.destello(*sale, e.color, 1.1);
                    }
                    if let Some(caza) = &e.caza {
                        self.destello(suma(*sale, por(caza.frente(), 0.6)), e.color, 0.5);
                    }
                    if let Some(mecha) = &mut e.cuerpo.mecha {
                        // El cañón solo retrocede con lo suyo.
                        if !rafaga {
                            mecha.retroceder();
                        }
                        disparo.tamano = match e.tipo {
                            Tipo::Ligero => 1.0,
                            Tipo::Acorazado => 1.5,
                            _ => 1.3,
                        };
                        self.destello(*sale, color, 0.7);
                    }
                    if let Tiro::Dano(Arma::Tridente, dano) = tiro {
                        // Los tres, a la misma distancia de lo que apunta.
                        let hasta = resta(blanco, disparo.sitio);
                        let mira = Mira {
                            ojo: disparo.sitio,
                            rayo: unitario(hasta),
                            hasta: largo(hasta),
                        };
                        for (punta, andanada) in TRIANGULO.into_iter().zip(andanadas) {
                            let sale = correr(&mira, punta, e.cuerpo.arriba()).ojo;
                            let otro = Disparo::enemigo(sale, suma(sale, hasta), color, dano);
                            self.disparos.push(Disparo {
                                tamano: disparo.tamano,
                                parte: disparo.parte,
                                de: disparo.de,
                                andanada,
                                ..otro
                            });
                        }
                        continue;
                    }
                    match tiro {
                        Tiro::Dano(Arma::Canon, _) => disparo.tamano *= 1.8,
                        Tiro::Dano(Arma::Rapida, _) => disparo.tamano *= 0.75,
                        _ => {}
                    }
                    self.disparos.push(disparo);
                }
                if e.tipo.vigila() {
                    // Son cañones grandes: se oyen como si estuvieran más cerca.
                    boca = suma(jugador.centro, por(resta(boca, jugador.centro), CERCANIA));
                }
                let sonido = match tiro {
                    Tiro::Dano(..) => e.tipo.tiro(),
                    Tiro::Rompe(_) => Sonido::RompescudosEnemigo,
                    Tiro::Frena => Sonido::RalentizadorEnemigo,
                };
                let tono = match e.tipo {
                    _ if rafaga => 1.6,
                    Tipo::Ligero => 1.3,
                    Tipo::Bipedo => 0.8,
                    Tipo::Acorazado => 0.65,
                    _ => 1.0,
                };
                self.suena(sonido, boca, tono);
            }
        }
        self.enemigos = enemigos;
        if self.vivo() && self.super_corbeta.is_none() {
            self.chocar_con_enemigos();
        }
        self.zumbar(segundos);
    }

    /// Los pasos y los saltos de un mecha, si está cerca, y el polvo que levanta.
    fn ruidos_de_mecha(&mut self, ruidos: &[Ruido], sitio: V3, suyo: f32) {
        let lejos = largo(resta(sitio, self.centro()));
        for ruido in ruidos {
            match ruido {
                Ruido::Pisa | Ruido::Agarra if lejos < ZUMBIDO => {
                    if self.paso == 0.0 {
                        self.paso = ENTRE_PASOS;
                        let tono = if *ruido == Ruido::Pisa { 1.0 } else { 1.7 };
                        let tono = suyo * tono * (0.94 + 0.12 * self.azar.parte());
                        self.suena(Sonido::PisaMecha, sitio, tono);
                    }
                }
                Ruido::Despega | Ruido::Cae if lejos < 2.0 * ZUMBIDO => {
                    let sonido = match ruido {
                        Ruido::Cae => Sonido::CaeMecha,
                        _ => Sonido::SaltaMecha,
                    };
                    self.suena(sonido, sitio, suyo);
                    let polvo = self.particulas.len();
                    self.particulas(suma(sitio, [0.0, 0.08, 0.0]), [0.0; 3], POLVO, 14);
                    for p in &mut self.particulas[polvo..] {
                        // A ras de suelo, hacia los lados.
                        p.velocidad[1] = 0.25 * p.velocidad[1].abs();
                    }
                }
                _ => {}
            }
        }
    }

    /// Se oyen al pasar cerca, cada tipo a lo suyo.
    fn zumbar(&mut self, segundos: f32) {
        self.paso = (self.paso - segundos).max(0.0);
        self.zumbido = (self.zumbido - segundos).max(0.0);
        if self.zumbido > 0.0 {
            return;
        }
        let yo = self.centro();
        for sonido in TIPOS.into_iter().filter_map(Tipo::zumbido) {
            let mut pasan: Vec<_> = (self.enemigos.iter())
                .filter(|e| e.tipo.zumbido() == Some(sonido) && e.se_mueve)
                .map(|e| e.cuerpo.mas_cerca(yo))
                .map(|sitio| (largo(resta(sitio, yo)), sitio))
                .filter(|(lejos, _)| *lejos < ZUMBIDO)
                .collect();
            pasan.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, sitio) in pasan.into_iter().take(ZUMBAN) {
                self.zumbido = ENTRE_ZUMBIDOS;
                self.suena(sonido, sitio, 1.0);
            }
        }
    }

    /// Lo que hay en un punto, o a menos de cierta distancia si no es del tablero.
    fn que_hay(&self, punto: V3, margen: f32) -> Option<Blanco> {
        let cerca = |centro: V3, radio: f32| largo(resta(punto, centro)) < radio + margen;
        let enemigo = |e: &Enemigo| e.toca(punto, margen);
        let diana = |[a, b]: &[f32; 2]| cerca([*a, ALTURA_DIANA, *b], RADIO_DIANA);
        if let Some(i) = self.enemigos.iter().position(enemigo) {
            Some(Blanco::Enemigo(i))
        } else if let Some(i) = self.corbetas.iter().position(|c| c.toca(punto, margen)) {
            Some(Blanco::Corbeta(i))
        } else if let Some(i) = self.dianas.iter().position(diana) {
            Some(Blanco::Diana(i))
        } else if let Some(i) = (self.ayudas.iter()).position(|a| !a.abierta && diana(&a.sitio)) {
            Some(Blanco::Ayuda(i))
        } else if let Some(i) =
            (self.objetivos.iter()).position(|o| o.vivo() && o.toca(punto, margen))
        {
            Some(Blanco::Objetivo(i))
        } else {
            let pared =
                |[min, max]: &[V3; 2]| (0..3).all(|i| punto[i] >= min[i] && punto[i] <= max[i]);
            if !self.tablero.choca(punto) && !self.puente.iter().any(pared) {
                return None;
            }
            let hangar = self.tablero.hangar_en(punto);
            Some(match hangar.filter(|i| self.hangares[*i].en_pie()) {
                Some(i) => Blanco::Hangar(i),
                None => Blanco::Tablero,
            })
        }
    }

    /// Lo lejos que está lo primero que hay en una línea, entre dos distancias: a lo que se apunta.
    pub fn en_linea(&self, ojo: V3, rayo: V3, [desde, hasta]: [f32; 2]) -> Option<f32> {
        const PASITO: f32 = 0.04;
        let punto = |d: f32| suma(ojo, por(rayo, d));
        // Un poco más allá, para que el punto quede dentro.
        let muro = (self.tablero).alcanza(punto(desde), rayo, hasta - desde);
        let mut fin = muro.map_or(hasta, |d| desde + d + PASITO / 2.0);
        for caja in &self.puente {
            if let Some(d) = objetivos::entra(punto(desde), rayo, *caja) {
                fin = fin.min(desde + d + PASITO / 2.0);
            }
        }
        // De los demás, solo se recorre el trozo que pasa cerca de cada uno.
        let mut mirar = |centro: V3, abulta: f32, toca: &dyn Fn(V3) -> bool| {
            let medio = escalar(resta(centro, ojo), rayo);
            if largo(resta(centro, punto(medio))) > abulta {
                return;
            }
            let mut d = (medio - abulta).max(desde);
            while d < fin.min(medio + abulta) {
                if toca(punto(d)) {
                    fin = d;
                }
                d += PASITO;
            }
        };
        for e in &self.enemigos {
            let abulta = if e.tipo.vigila() { 8.0 } else { 2.0 };
            mirar(e.cuerpo.centro(), abulta, &|p| e.toca(p, 0.0));
        }
        for c in &self.corbetas {
            mirar(c.centro, 1.3 * c.escala(), &|p| c.toca(p, 0.0));
        }
        for o in self.objetivos.iter().filter(|o| o.vivo()) {
            mirar(o.centro, largo(o.medios), &|p| o.toca(p, 0.0));
        }
        let cerradas = self.ayudas.iter().filter(|a| !a.abierta).map(|a| &a.sitio);
        for [x, z] in self.dianas.iter().chain(cerradas) {
            let centro = [*x, ALTURA_DIANA, *z];
            let toca = |p| largo(resta(p, centro)) < RADIO_DIANA;
            mirar(centro, RADIO_DIANA, &toca);
        }
        (fin < hasta).then_some(fin)
    }

    fn mover_disparos(&mut self, segundos: f32) {
        let (columnas, filas) = (self.tablero.columnas, self.tablero.filas);
        let mut disparos = std::mem::take(&mut self.disparos);
        self.derribar_cohetes(&mut disparos, segundos);
        disparos.retain_mut(|d| {
            d.vida -= segundos;
            let pasos = (d.rapidez * segundos / PASO).ceil().max(1.0) as usize;
            let paso = d.rapidez * segundos / pasos as f32;
            for _ in 0..pasos {
                d.avanzar(paso);
                if self.impacta(d, paso) {
                    return false;
                }
                self.rozar(d);
            }
            // Los enemigos, fuera del tablero ya no tienen a qué darle.
            let [x, _, z] = d.sitio;
            let cerca = |n: f32, total: usize| n > -5.0 && n < total as f32 + 5.0;
            let dentro = match self.tablero.fuera {
                Some(_) => self.tablero.dentro(d.sitio, -5.0),
                None => cerca(x, columnas) && cerca(z, filas),
            };
            d.vida > 0.0 && (d.dano.is_none() || dentro)
        });
        // Volver a empezar puede haber dejado alguno nuevo.
        disparos.append(&mut self.disparos);
        self.disparos = disparos;
    }

    /// Un disparo cualquiera del jugador que se cruza con un cohete lo derriba, y se acaba en él.
    fn derribar_cohetes(&mut self, disparos: &mut Vec<Disparo>, segundos: f32) {
        // Lo que avanzan uno hacia el otro entre dos miradas.
        const TRECHO: f32 = 0.1;
        let margen = self.config.cohetes.margen;
        if margen <= 0.0 || !disparos.iter().any(|d| d.cohete) {
            return;
        }
        let (mut cohetes, mut otros): (Vec<_>, Vec<_>) =
            std::mem::take(disparos).into_iter().partition(|d| d.cohete);
        otros.retain(|d| {
            if d.dano.is_some() {
                return true;
            }
            let cae = cohetes.iter().position(|c| {
                let avanza = |d: &Disparo| por(d.rumbo, d.rapidez * segundos);
                let (suyo, mio) = (avanza(c), avanza(d));
                let acerca = largo(resta(mio, suyo));
                if largo(resta(d.sitio, c.sitio)) > acerca + cohetes::MEDIO + margen {
                    return false;
                }
                let pasos = (acerca / TRECHO).ceil().max(1.0) as usize;
                (0..=pasos).any(|i| {
                    let k = i as f32 / pasos as f32;
                    let [yo, el] = [(d.sitio, mio), (c.sitio, suyo)]
                        .map(|(sitio, va)| suma(sitio, por(va, k)));
                    // A través de un muro, no.
                    cohetes::lejos(yo, el, c.rumbo) < margen && se_ven(&self.tablero, d.sitio, el)
                })
            });
            if let Some(i) = cae {
                let sitio = cohetes.swap_remove(i).sitio;
                self.estallar_cohete(sitio);
            }
            cae.is_none()
        });
        otros.append(&mut cohetes);
        *disparos = otros;
    }

    /// Los enemigos por los que pasa cerca un disparo del jugador reaccionan como si les diera,
    /// si no hay un muro en medio.
    fn rozar(&mut self, d: &Disparo) {
        if d.dano.is_some() {
            return;
        }
        for e in &mut self.enemigos {
            let centro = e.cuerpo.mas_cerca(d.sitio);
            let roza = if e.tipo.vigila() { 2.0 * ROZA } else { ROZA };
            if largo(resta(centro, d.sitio)) < roza && se_ven(&self.tablero, d.sitio, centro) {
                e.recibir(suma(d.origen, d.desvio), self.config.alerta_enemigos);
            }
        }
    }

    /// Comprueba si un disparo ha dado en algo, y hace lo que toque.
    fn impacta(&mut self, d: &Disparo, paso: f32) -> bool {
        // Un paso atrás, para que el destello no quede dentro de un muro.
        let antes = suma(d.sitio, por(d.rumbo, -paso));
        if let Some(dano) = d.dano {
            // Los de los enemigos pasan entre ellos.
            if let Some(s) = self.super_corbeta.as_ref().filter(|_| self.vivo()) {
                if let Some(parte) = s.que_toca(d.sitio, 0.1) {
                    if d.cohete {
                        self.estallar_cohete(antes);
                    }
                    if self.a_salvo() {
                        self.destello(antes, d.color, 0.5);
                    } else {
                        self.golpear(parte, d, antes);
                    }
                    return true;
                }
            } else if self.vivo() && !self.a_salvo() && self.lejos_de_mi(d.sitio) < IMPACTO + 0.05 {
                // De los dos de una torre, solo frena el primero que da.
                if d.frena && self.le_toca(d, 1) == 1 {
                    self.frenar(d.color);
                }
                if d.cohete {
                    self.estallar_cohete(antes);
                    match self.con_barrera() {
                        true => self.desgastar(d.rompe as f32, por(d.rumbo, -1.0)),
                        false => self.herir(dano, por(d.rumbo, -1.0)),
                    }
                    return true;
                }
                let suyo = self.le_toca(d, if d.rompe > 0 { d.rompe } else { dano });
                match d.rompe {
                    0 => self.herir_con(suyo as f32 * d.parte, por(d.rumbo, -1.0)),
                    _ => self.desgastar(suyo as f32 * d.parte, por(d.rumbo, -1.0)),
                }
                return true;
            }
            let choca = self.tablero.choca(d.sitio);
            if choca && d.cohete {
                self.estallar_cohete(antes);
            } else if choca {
                self.destello(antes, d.color, 0.5);
                self.suena(Sonido::Choque, antes, 1.0);
            }
            return choca;
        }
        match self.que_hay(d.sitio, 0.06) {
            None => return false,
            Some(Blanco::Tablero) => {
                self.destello(antes, d.color, 0.5);
                // Un disparo mayor da un golpe más grave.
                self.suena(Sonido::Choque, antes, d.tamano.powf(-0.5));
            }
            Some(Blanco::Enemigo(i)) if d.rompe > 0 => {
                let origen = suma(d.origen, d.desvio);
                self.enemigos[i].recibir(origen, self.config.alerta_enemigos);
                let puntos = self.le_toca(d, d.rompe);
                if !self.para_el_escudo(i, puntos, antes) {
                    self.destello(antes, d.color, 0.5);
                    self.suena(Sonido::Choque, antes, 1.0);
                }
            }
            Some(Blanco::Enemigo(i)) if d.frena && !self.enemigos[i].desarmada() => {
                let origen = suma(d.origen, d.desvio);
                let frenazo = self.frenazo();
                let e = &mut self.enemigos[i];
                e.recibir(origen, self.config.alerta_enemigos);
                e.freno.otro(frenazo);
                self.destello(antes, d.color, 1.0);
                self.suena(Sonido::Frena, antes, 1.0);
            }
            Some(Blanco::Hangar(i)) if d.rompe > 0 => {
                let puntos = self.le_toca(d, d.rompe);
                if !self.para_el_del_hangar(i, puntos, antes) {
                    self.destello(antes, d.color, 0.5);
                    self.suena(Sonido::Choque, antes, 1.0);
                }
            }
            Some(Blanco::Corbeta(i)) if d.rompe > 0 => {
                let puntos = self.le_toca(d, d.rompe);
                if !self.para_el_de_la_corbeta(i, puntos, antes) {
                    self.destello(antes, d.color, 0.5);
                    self.suena(Sonido::Choque, antes, 1.0);
                }
            }
            Some(Blanco::Corbeta(i)) if d.frena => {
                let frenazo = self.frenazo();
                self.corbetas[i].freno.otro(frenazo);
                self.destello(antes, d.color, 1.0);
                self.suena(Sonido::Frena, antes, 1.0);
            }
            Some(Blanco::Corbeta(i)) => {
                let dano = self.le_toca(d, d.fuerza);
                self.herir_corbeta(i, dano, antes);
            }
            // A lo demás no le hace nada, pero abre las ayudas como cualquier disparo.
            Some(
                Blanco::Enemigo(_) | Blanco::Objetivo(_) | Blanco::Hangar(_) | Blanco::Diana(_),
            ) if d.frena || d.rompe > 0 => {
                self.destello(antes, d.color, 0.5);
                self.suena(Sonido::Choque, antes, 1.0);
            }
            Some(Blanco::Objetivo(i)) => {
                let origen = suma(d.origen, d.desvio);
                let dano = self.le_toca(d, d.fuerza);
                self.herir_objetivo(i, dano, antes, origen);
            }
            Some(Blanco::Hangar(i)) => {
                let dano = self.le_toca(d, d.fuerza);
                self.herir_hangar(i, dano, antes);
            }
            Some(Blanco::Enemigo(i)) if self.enemigos[i].escudo > 0 => {
                let origen = suma(d.origen, d.desvio);
                self.enemigos[i].recibir(origen, self.config.alerta_enemigos);
                self.para_el_escudo(i, 0, antes);
            }
            Some(Blanco::Enemigo(i))
                if self.enemigos[i].canon > 0
                    && self.enemigos[i].cuerpo.toca_canon(d.sitio, 0.06) =>
            {
                let origen = suma(d.origen, d.desvio);
                self.enemigos[i].recibir(origen, self.config.alerta_enemigos);
                let dano = self.le_toca(d, d.fuerza);
                self.herir_canon(i, dano, antes);
            }
            Some(Blanco::Enemigo(i)) => {
                let (habia, tipo) = (self.enemigos.len(), self.enemigos[i].tipo);
                // De donde salió el disparo, aunque el jugador ya no esté ahí.
                let origen = suma(d.origen, d.desvio);
                self.enemigos[i].recibir(origen, self.config.alerta_enemigos);
                // A una Torre le cuentan los golpes, y no lo fuertes que sean.
                let suyos: Vec<_> = if tipo.vigila() {
                    vec![1; self.le_toca(d, golpes(d.fuerza))]
                } else {
                    let suyo = self.le_toca(d, d.fuerza);
                    repartido(suyo).filter(|n| *n > 0).collect()
                };
                if suyos.is_empty() {
                    // Los de su mismo disparo ya le han hecho todo el daño.
                    self.destello(antes, d.color, 0.5);
                    return true;
                }
                for dano in suyos {
                    self.herir_enemigo(i, por(d.rumbo, -1.0), d.sitio, dano);
                    if self.enemigos.len() < habia {
                        break;
                    }
                }
                let sonido = if self.enemigos.len() < habia {
                    Sonido::EstallaEnemigo
                } else {
                    Sonido::HiereEnemigo
                };
                self.suena(sonido, antes, tipo.tono());
            }
            Some(Blanco::Ayuda(i)) => self.abrir_ayuda(i),
            Some(Blanco::Diana(i)) => self.romper_diana(i),
        }
        true
    }

    /// Un cohete que da en algo, o que derriban: una explosión pequeña, solo a la vista.
    fn estallar_cohete(&mut self, sitio: V3) {
        self.destello(sitio, FUEGO, 0.9);
        self.particulas(sitio, [0.0; 3], FUEGO, 8);
        self.suena(Sonido::Choque, sitio, 0.6);
    }

    /// Un objetivo recibe un daño en un punto. Los que lo defienden van a por quien ha sido.
    fn herir_objetivo(&mut self, i: usize, dano: usize, punto: V3, origen: V3) {
        let color = self.config.color_objetivos;
        let Objetivo {
            clase,
            centro,
            fuera,
            ..
        } = self.objetivos[i];
        if clase == Meta::Luz && self.puente_protegido() {
            self.destello(punto, ESCUDO, 1.4);
            self.suena(Sonido::Choque, punto, 1.8);
            return;
        }
        let o = &mut self.objetivos[i];
        o.vida = o.vida.saturating_sub(dano);
        let roto = !o.vivo();
        let suyos = |e: &&mut Enemigo| {
            let lejos = |[x, z]: [f32; 2]| (x - centro[0]).hypot(z - centro[2]);
            match fuera {
                Some(_) => e.fuera == Some(centro),
                None => (e.guardia).is_some_and(|(zona, radio)| lejos(zona) < 1.5 * radio),
            }
        };
        (self.enemigos.iter_mut().filter(suyos)).for_each(|e| e.acudir(origen));
        if !roto {
            self.particulas(punto, [0.0; 3], color, 12);
            self.destello(punto, color, 0.6);
            self.suena(Sonido::HiereEnemigo, punto, 0.6);
            return;
        }
        self.suena(Sonido::EstallaEnemigo, centro, 0.45);
        if clase == Meta::Luz {
            self.destello(centro, color, 4.0);
            self.reventar(centro, color);
            return;
        }
        self.suena(Sonido::EstallaBomba, centro, 0.6);
        self.reventar_cuerpo(
            centro,
            [objetivos::RADIO; 3],
            color,
            self.config.explosion_puntos,
        );
        if fuera.is_some() {
            self.caer_uno_de_fuera(centro);
        } else {
            self.caer_uno_de_cubierta(centro);
        }
        if !self.puente_protegido() {
            self.sin_escudo = Some(0.0);
            self.suena(Sonido::Superado, self.centro(), 1.0);
        }
    }

    /// Ha reventado uno de los pegados al casco: ya no estorba, y quienes lo defendían van a otro.
    fn caer_uno_de_fuera(&mut self, centro: V3) {
        if let Some(f) = &mut self.tablero.fuera {
            f.nudos.retain(|n| *n != centro);
        }
        self.despedazar(&Rotura {
            centro,
            medios: [objetivos::RADIO * 0.8; 3],
            trozos: self.config.trozos_puntos,
            veces: self.config.explosion_puntos,
            colores: [0x5C6373, 0x333845, 0x8C99AB, QUEMADO],
        });
        let quedan = self.objetivos.iter().filter(|o| o.vivo());
        let quedan: Vec<V3> = (quedan.filter(|o| o.fuera.is_some()))
            .map(|o| o.centro)
            .collect();
        // Si no queda ninguno fuera, los cazas patrullan por toda la cubierta. Los aerodeslizadores se quedan por ahí.
        let sigue = |e: &Enemigo| quedan.is_empty() && e.aerodeslizador.is_some();
        for e in self.enemigos.iter_mut().filter(|e| e.fuera == Some(centro)) {
            if sigue(e) {
                continue;
            }
            let lejos = |p: &V3| largo(resta(*p, centro));
            e.fuera = (quedan.iter().copied()).min_by(|a, b| lejos(a).total_cmp(&lejos(b)));
        }
    }

    fn caer_uno_de_cubierta(&mut self, centro: V3) {
        self.tablero.derribar([centro[0], centro[2]]);
        // Lo de arriba de la columna salta en trozos, y queda el tocón.
        let queda = Objetivo::tocon(self.config.rotura_puntos);
        let medio = (objetivos::ALTO - queda) / 2.0;
        if medio > 0.0 {
            let lado = objetivos::RADIO * 0.8;
            self.despedazar(&Rotura {
                centro: [centro[0], queda + medio, centro[2]],
                medios: [lado, medio, lado],
                trozos: self.config.trozos_puntos,
                veces: self.config.explosion_puntos,
                colores: [0x5C6373, 0x333845, 0x8C99AB, QUEMADO],
            });
        }
        // Quienes lo defendían pasan a defender lo más cercano que quede.
        let zonas = zonas(&self.objetivos, &self.tablero);
        for e in &mut self.enemigos {
            let Some((zona, _)) = e.guardia else {
                continue;
            };
            let lejos = |z: &[f32; 2]| (z[0] - zona[0]).hypot(z[1] - zona[1]);
            e.guardia = (zonas.iter().copied()).min_by(|a, b| lejos(&a.0).total_cmp(&lejos(&b.0)));
        }
    }

    /// Un impacto en un hangar que puede parar su escudo. Devuelve si lo ha parado.
    fn para_el_del_hangar(&mut self, i: usize, puntos: usize, punto: V3) -> bool {
        let h = &mut self.hangares[i];
        if h.escudo == 0 {
            return false;
        }
        (h.escudo, h.tocado) = (h.escudo.saturating_sub(puntos), 0.0);
        let (cae, [centro, _]) = (h.escudo == 0, h.hangar.bulto());
        self.chispa_de_escudo(punto, centro, cae);
        true
    }

    /// Un hangar recibe un daño en un punto. Sin vida, revienta: lo que salía de él ya no vuelve.
    fn herir_hangar(&mut self, i: usize, dano: usize, punto: V3) {
        if self.para_el_del_hangar(i, 0, punto) {
            return;
        }
        let color = self.config.color_hangares;
        let h = &mut self.hangares[i];
        (h.vida, h.tocado) = (h.vida.saturating_sub(dano), 0.0);
        if h.en_pie() {
            self.particulas(punto, [0.0; 3], color, 12);
            self.destello(punto, color, 0.6);
            self.suena(Sonido::HiereEnemigo, punto, 0.5);
            return;
        }
        let [centro, medios] = h.hangar.bulto();
        let [min, max] = h.hangar.rectangulo();
        self.tablero.arrasar(i);
        let veces = self.config.explosion_hangares;
        self.reventar_cuerpo(centro, medios, FUEGO, veces);
        self.despedazar(&Rotura {
            centro,
            medios,
            trozos: self.config.trozos_hangares,
            veces,
            colores: [0x3C4250, 0x262A33, 0x565E6E, QUEMADO],
        });
        self.suena(Sonido::EstallaEnemigo, centro, 0.4);
        self.suena(Sonido::EstallaBomba, centro, 0.55);
        // Los mechas que andaban por encima o trepaban por él caen con él.
        for i in (0..self.enemigos.len()).rev() {
            let e = &self.enemigos[i];
            let sitio = e.cuerpo.sitio;
            let encima = (0..2).all(|j| (min[j] - 1.0..=max[j] + 1.0).contains(&sitio[j]));
            if !(e.tipo.es_mecha() && e.en_la_cubierta() && encima && e.cuerpo.pies > 0.1) {
                continue;
            }
            let habia = self.enemigos.len();
            while self.enemigos.len() == habia {
                let en = self.enemigos[i].cuerpo.centro();
                self.herir_enemigo(i, ARRIBA, en, 1);
            }
        }
    }

    /// Las corbetas esperan a los lados de la nave capital hasta que caen bastantes puntos de la cubierta. Si no los
    /// hay, bastantes enemigos.
    fn mover_corbetas(&mut self, segundos: f32) {
        if let Some(hace) = &mut self.corbetas_activas {
            *hace += segundos;
        }
        if self.corbetas.is_empty() {
            return;
        }
        let ajustes = self.config.corbetas;
        let puntos =
            || (self.objetivos.iter()).filter(|o| o.clase == Meta::Punto && o.fuera.is_none());
        let (habia, quedan) = match puntos().count() {
            0 => (self.total_enemigos, self.enemigos_en_pie()),
            habia => (habia, puntos().filter(|o| o.vivo()).count()),
        };
        let caidos = habia.saturating_sub(quedan) as f32;
        // El margen, por el redondeo.
        if caidos + 1e-3 >= habia as f32 * ajustes.activar / 100.0 {
            (0..self.corbetas.len()).for_each(|i| self.despertar(i));
        }
        let jugador = self.jugador().filter(|_| !self.ganada());
        let frenazo = [
            self.config.ficha().freno_enemigos,
            self.config.ficha().tiempo_freno_enemigos,
        ];
        let mut corbetas = std::mem::take(&mut self.corbetas);
        for i in 0..corbetas.len() {
            let otra = (corbetas.len() == 2).then(|| corbetas[1 - i].vecina());
            let c = &mut corbetas[i];
            let suyos = segundos * (1.0 - c.freno.lentitud(frenazo));
            c.freno.avanzar(segundos);
            let tiros = c.avanzar(
                suyos,
                self.reloj,
                &self.config,
                &self.tablero,
                jugador,
                otra,
            );
            let Some(jugador) = jugador else { continue };
            let suyo = ajustes.de(c.modelo);
            let correccion = suyo.correccion / 100.0;
            if tiros.canones {
                let arma = [suyo.dano, suyo.rompe];
                let bocas = c.bocas(suyo);
                self.andanada_de_corbeta(suyo, (&bocas, CANONES), c.centro, arma, 1.5, jugador);
            }
            for cual in (0..tiros.torretas.len()).filter(|t| tiros.torretas[*t]) {
                let bocas: Vec<V3> = c.bocas_de_torreta(cual).collect();
                let arma = [suyo.dano_torretas, suyo.rompe_torretas];
                self.andanada_de_corbeta(
                    suyo,
                    (&bocas, bocas.len()),
                    media(&bocas),
                    arma,
                    1.1,
                    jugador,
                );
            }
            if let Some(boca) = tiros.cohete {
                let blanco = jugador.donde_girara(boca, suyo.rapidez_cohetes, correccion);
                let blanco = suma(blanco, self.a_otra_parte());
                let mut cohete = Disparo::enemigo(boca, blanco, FUEGO, suyo.dano_cohetes);
                (cohete.cohete, cohete.rapidez) = (true, suyo.rapidez_cohetes);
                (cohete.rompe, cohete.tamano) = (suyo.rompe_cohetes, 1.4);
                self.disparos.push(cohete);
                self.destello(boca, FUEGO, 0.8);
                let suena = suma(jugador.centro, por(resta(boca, jugador.centro), CERCANIA));
                self.suena(Sonido::TiroCohete, suena, 0.8);
            }
        }
        corbetas::separar(&mut corbetas);
        self.corbetas = corbetas;
        let yo = self.centro();
        if self.vivo()
            && self.super_corbeta.is_none()
            && let Some(golpe) = self.corbetas.iter().find_map(|c| c.mas_cerca(yo, CASCO))
            && self.nave.aturdir()
        {
            // Si se ha metido dentro, hacia fuera.
            let desde = if largo(resta(golpe, yo)) < 1e-3 {
                suma(yo, por(self.nave.frente(), 1.0))
            } else {
                golpe
            };
            self.arrollar(desde, self.config.ficha().dano_choque);
        }
    }

    /// Los cañones de su morro, o los de una torreta, a la vez, a donde va a estar el jugador. Si lleva escudo, contra él.
    /// Con las bocas va entre cuántas se reparte el daño: si lleva menos, hace menos.
    fn andanada_de_corbeta(
        &mut self,
        suyo: &Propios,
        (bocas, de): (&[V3], usize),
        desde: V3,
        [dano, rompe]: [usize; 2],
        tamano: f32,
        jugador: Jugador,
    ) {
        let contra = self.lo_para() && rompe > 0;
        let (color, dano, rompe) = match contra {
            true => (self.config.ficha().color_rompescudos, 0, rompe),
            false => (suyo.color_disparos, dano, 0),
        };
        let blanco = jugador.donde_girara(desde, suyo.rapidez, suyo.correccion / 100.0);
        let blanco = suma(blanco, self.a_otra_parte());
        let andanada = self.nueva_andanada();
        for boca in bocas {
            self.disparos.push(Disparo {
                de,
                andanada,
                rompe,
                tamano,
                rapidez: suyo.rapidez,
                ..Disparo::enemigo(*boca, blanco, color, dano)
            });
            self.destello(*boca, color, 0.8);
        }
        let suena = suma(jugador.centro, por(resta(desde, jugador.centro), CERCANIA));
        let sonido = match contra {
            true => Sonido::RompescudosEnemigo,
            false => Tipo::Ortoedro.tiro(),
        };
        self.suena(sonido, suena, 0.8);
    }

    fn despertar(&mut self, i: usize) {
        let c = &mut self.corbetas[i];
        if c.activa {
            return;
        }
        c.activa = true;
        let centro = c.centro;
        self.corbetas_activas.get_or_insert(0.0);
        let suena = suma(self.centro(), por(resta(centro, self.centro()), 0.1));
        self.suena(Sonido::Alarma, suena, 0.6);
    }

    /// Un impacto en una corbeta que puede parar su escudo. Devuelve si lo ha parado.
    fn para_el_de_la_corbeta(&mut self, i: usize, puntos: usize, punto: V3) -> bool {
        if self.config.corbetas.despiertan {
            self.despertar(i);
        }
        let c = &mut self.corbetas[i];
        if c.escudo == 0 {
            return false;
        }
        (c.escudo, c.tocado) = (c.escudo.saturating_sub(puntos), 0.0);
        let (cae, centro) = (c.escudo == 0, c.centro);
        self.chispa_de_escudo(punto, centro, cae);
        true
    }

    /// Una corbeta recibe un daño en un punto: su blindaje para una parte. Sin vida, revienta.
    fn herir_corbeta(&mut self, i: usize, dano: usize, punto: V3) {
        if self.para_el_de_la_corbeta(i, 0, punto) {
            return;
        }
        let a = *self.config.corbetas.de(self.corbetas[i].modelo);
        self.corbetas[i].heridas.en(punto);
        if self.corbetas[i].encajar(dano, a.blindaje) {
            self.particulas(punto, [0.0; 3], a.color, 10);
            self.destello(punto, FUEGO, 0.6);
            self.suena(Sonido::HiereEnemigo, punto, 0.55);
            return;
        }
        let c = self.corbetas.remove(i);
        let (centro, giro, suyos) = (c.centro, c.giro(), c.medios());
        // Lo que ocupa hacia cada lado, tal como está girada.
        let ejes = [[1.0, 0.0, 0.0], ARRIBA, [0.0, 0.0, 1.0]].map(|e| giro.girar(e));
        let medios = [0, 1, 2].map(|i| (0..3).map(|j| ejes[j][i].abs() * suyos[j]).sum());
        self.reventar_cuerpo(centro, medios, FUEGO, a.explosion);
        self.despedazar(&Rotura {
            centro,
            medios,
            trozos: a.trozos,
            veces: a.explosion,
            colores: [a.color, oscuro(a.color, 0.7), 0x2A2C30, QUEMADO],
        });
        self.suena(Sonido::EstallaEnemigo, centro, 0.5);
        self.suena(Sonido::EstallaBomba, centro, 0.7);
    }

    /// Los hangares sacan un enemigo cada cierto tiempo desde que en la cubierta quedan pocos y hasta que vuelven a
    /// estar todos. Solo cuentan los que puede reponer uno de los que siguen en pie.
    fn reponer_enemigos(&mut self, segundos: f32) {
        for h in &mut self.hangares {
            h.tocado += segundos;
        }
        if self.hangares.is_empty() || self.ganada() {
            return;
        }
        let mut hay = [0; TIPOS.len()];
        for e in self.enemigos.iter().filter(|e| e.en_la_cubierta()) {
            hay[e.tipo as usize] += 1;
        }
        let en_pie = |(_, h): &(usize, &hangares::Estado)| h.en_pie();
        // De cada tipo que se puede reponer, de cuál sale, cuántos caben y cuántos faltan.
        let mut faltan: Vec<(Tipo, usize, usize, usize)> = Vec::new();
        for (i, h) in self.hangares.iter().enumerate().filter(en_pie) {
            for tipo in TIPOS.into_iter().filter(|t| h.hangar.saca(*t)) {
                let caben = self.plazas[tipo as usize];
                if caben > 0 {
                    faltan.push((tipo, i, caben, caben.saturating_sub(hay[tipo as usize])));
                }
            }
        }
        let caben: usize = faltan.iter().map(|f| f.2).sum();
        let quedan = caben - faltan.iter().map(|f| f.3).sum::<usize>();
        if quedan == caben {
            self.repone = None;
            return;
        }
        let pocos = (quedan as f32) < self.config.reponer_desde / 100.0 * caben as f32;
        if self.repone.is_none() && !pocos {
            return;
        }
        let espera = self.repone.unwrap_or(self.config.reponer_cada) - segundos;
        self.repone = Some(espera.max(0.0));
        if espera > 0.0 {
            return;
        }
        // Del que más falta, si no hay nadie en la puerta.
        let parte = |f: &(Tipo, usize, usize, usize)| f.3 as f32 / f.2 as f32;
        faltan.retain(|f| f.3 > 0 && self.puerta_libre(f.1));
        faltan.sort_by(|a, b| parte(b).total_cmp(&parte(a)));
        if let Some((tipo, hangar, ..)) = faltan.first() {
            self.sacar(*tipo, *hangar);
            self.repone = Some(self.config.reponer_cada);
        }
    }

    /// Si no hay nadie saliendo de un hangar, ni parado delante.
    fn puerta_libre(&self, hangar: usize) -> bool {
        const HUECO: f32 = 2.5;
        let [_, hasta] = self.hangares[hangar].hangar.salida();
        let lejos = |p: V3| largo(resta(p, hasta)) > HUECO;
        (self.enemigos.iter())
            .all(|e| e.sale.is_none_or(|s| s.hangar != hangar) && lejos(e.cuerpo.mas_cerca(hasta)))
            && (!self.vivo() || lejos(self.centro()))
    }

    /// Sale un enemigo de un hangar, y va a defender lo que menos defensores tiene.
    fn sacar(&mut self, tipo: Tipo, hangar: usize) {
        let ocupada = |casa: &[f32; 2]| {
            self.enemigos
                .iter()
                .any(|e| e.zona.is_some_and(|z| z.0 == *casa))
        };
        let libres: Vec<_> = (self.casas.iter().copied())
            .filter(|c| !ocupada(c))
            .collect();
        let casas = if libres.is_empty() {
            &self.casas
        } else {
            &libres
        };
        let casa = match tipo.es_mecha() && !casas.is_empty() {
            true => Some(
                casas[((self.azar.parte() * casas.len() as f32) as usize).min(casas.len() - 1)],
            ),
            false => None,
        };
        let camino = self.hangares[hangar].hangar.salida();
        // Si es un caza, del modelo del que más falta.
        let mut hay = [0; 3];
        for caza in self.enemigos.iter().filter_map(|e| e.caza.as_ref()) {
            hay[caza.modelo as usize] += 1;
        }
        let proporcion = self.config.cazas.each_ref().map(|c| c.proporcion);
        let modelo = reparto(proporcion, hay, &mut self.azar).unwrap_or(ModeloDeCaza::Dagger);
        let quien = (tipo, modelo);
        let mut enemigo = Enemigo::de_un_hangar(quien, hangar, camino, casa, &self.config);
        let defienden = |zona: &([f32; 2], f32)| {
            let suyos = self.enemigos.iter().filter(|e| e.guardia == Some(*zona));
            suyos.count()
        };
        enemigo.guardia = zonas(&self.objetivos, &self.tablero)
            .into_iter()
            .min_by_key(defienden);
        self.enemigos.push(enemigo);
        self.suena(Sonido::SaleDelHangar, camino[0], tipo.tono().sqrt());
    }

    /// Un cuerpo salta en trozos. Entre todos hacen una parte de lo que medía: si son menos, son mayores.
    fn despedazar(&mut self, rotura: &Rotura) {
        let Rotura { centro, medios, .. } = *rotura;
        let volumen: f32 = medios.iter().map(|m| 2.0 * m).product();
        let lado = (volumen / rotura.trozos.max(1) as f32).cbrt();
        // Cuanto mayor es la explosión, con más fuerza salen.
        let fuerza = 2.4 * rotura.veces.sqrt();
        let alto = self.arriba_en(centro);
        for i in 0..rotura.trozos {
            let (hacia, eje) = (self.azar.flecha(), self.azar.flecha());
            let dentro = medios.map(|m| m * (2.0 * self.azar.parte() - 1.0));
            let empuje = fuerza * (0.5 + 0.6 * self.azar.parte());
            self.cascotes.push(Cascote {
                sitio: suma(centro, dentro),
                velocidad: suma(por(hacia, empuje), por(alto, 0.5 * fuerza)),
                medios: [0; 3].map(|_| lado * (0.1 + 0.24 * self.azar.parte())),
                color: rotura.colores[i % 4],
                eje: unitario(eje),
                alto,
                gira: 3.0 + 6.0 * self.azar.parte(),
                angulo: 0.0,
                queda: 2.5 + 2.0 * self.azar.parte(),
            });
        }
    }

    /// Los trozos de una torre entera, que desaparece.
    fn despedazar_torre(&mut self, centro: V3, medios: V3, color: u32, tipo: Tipo) {
        let (veces, trozos) = match tipo {
            Tipo::Lanzacohetes => (self.config.cohetes.explosion, self.config.cohetes.trozos),
            _ => (self.config.explosion_torres, self.config.trozos_torres),
        };
        self.reventar_cuerpo(centro, medios, FUEGO, veces);
        self.suena(Sonido::EstallaBomba, centro, 0.7);
        self.despedazar(&Rotura {
            centro,
            medios,
            trozos,
            veces,
            colores: [
                oscuro(color, 0.4),
                oscuro(color, 0.65),
                oscuro(color, 0.25),
                QUEMADO,
            ],
        });
    }

    /// Los de los cañones de una torre y la cabina en la que giran.
    fn despedazar_canon(&mut self, cabeza: V3, color: u32) {
        let gris = oscuro(color, 0.5);
        self.despedazar(&Rotura {
            centro: cabeza,
            medios: CABEZA,
            trozos: self.config.trozos_canones,
            veces: self.config.explosion_canones,
            colores: [ROJO_CANON, gris, ROJO_CANON, QUEMADO],
        });
    }

    /// Revienta la caja de una torre de cohetes.
    fn reventar_caja(&mut self, centro: V3, color: u32) {
        let (veces, trozos) = {
            let c = &self.config.cohetes;
            (c.explosion_caja, c.trozos_caja)
        };
        let medios = Torre::medios_de_la_caja();
        self.reventar_cuerpo(centro, medios, FUEGO, veces);
        self.despedazar(&Rotura {
            centro,
            medios,
            trozos,
            veces,
            colores: [
                oscuro(color, 0.7),
                oscuro(color, 0.5),
                oscuro(color, 0.9),
                QUEMADO,
            ],
        });
    }

    /// Los trozos vuelan, botan un poco en lo que tengan debajo y se paran.
    fn mover_cascotes(&mut self, segundos: f32) {
        for c in &mut self.cascotes {
            c.queda -= segundos;
            c.angulo += c.gira * segundos;
            c.velocidad = suma(c.velocidad, por(c.alto, -PESO_CASCOTE * segundos));
            let antes = c.sitio;
            c.sitio = suma(antes, por(c.velocidad, segundos));
            if c.alto != ARRIBA {
                // Lo que mide, hacia el casco.
                if (self.tablero).choca(suma(c.sitio, por(c.alto, -c.medios[1]))) {
                    let cae = escalar(c.velocidad, c.alto);
                    let llano = resta(c.velocidad, por(c.alto, cae));
                    c.velocidad = suma(por(llano, 0.5), por(c.alto, cae.abs() * 0.3));
                    (c.sitio, c.gira) = (antes, c.gira * 0.5);
                }
                continue;
            }
            let suelo = (self.tablero).debajo([c.sitio[0], antes[1], c.sitio[2]]) + c.medios[1];
            // Por fuera de la nave caen al espacio.
            let hay = self.tablero.fuera.is_some() || self.plano.debajo(c.sitio);
            if c.sitio[1] < suelo && hay {
                c.sitio[1] = suelo;
                let [vx, vy, vz] = c.velocidad;
                c.velocidad = [vx * 0.5, vy.abs() * 0.3, vz * 0.5];
                c.gira *= 0.5;
            }
        }
        self.cascotes.retain(|c| c.queda > 0.0);
    }

    /// Los cañones de una torre reciben un daño en un punto. Sin ellos, la torre no hace nada.
    fn herir_canon(&mut self, i: usize, dano: usize, punto: V3) {
        let (cabeza, color) = (self.enemigos[i].cuerpo.cabeza(), self.enemigos[i].color);
        self.enemigos[i].heridas.en(punto);
        let cuerpo = &self.enemigos[i].cuerpo;
        let caja = (cuerpo.lanzadera()).map(|(t, _)| cuerpo.desde_el_eje(t.centro_de_la_caja()));
        if self.enemigos[i].danar_canon(dano) {
            if let Some(centro) = caja {
                self.reventar_caja(centro, color);
            } else {
                self.reventar_cuerpo(cabeza, CABEZA, FUEGO, self.config.explosion_canones);
                self.despedazar_canon(cabeza, color);
            }
            self.suena(Sonido::EstallaEnemigo, cabeza, 0.8);
            self.suena(Sonido::EstallaBomba, cabeza, 1.2);
        } else {
            self.particulas(punto, [0.0; 3], FUEGO, 10);
            self.destello(punto, FUEGO, 0.5);
            self.suena(Sonido::HiereEnemigo, punto, 0.8);
        }
    }

    /// Un disparo de un aerodeslizador: no hace daño, pero va más despacio un tiempo. Con otro antes de que
    /// se le pase, más despacio todavía, pero sin llegar a pararse.
    fn frenar(&mut self, color: u32) {
        if self.config.freno == 0.0 || self.ganada() {
            return;
        }
        (self.freno).otro([self.config.freno, self.config.tiempo_freno]);
        self.suena(Sonido::Frena, self.centro(), 1.0);
        self.destello(self.centro(), color, 1.0);
    }

    /// Un enemigo golpea al jugador desde un sitio: le quita caras y lo aparta.
    fn arrollar(&mut self, desde: V3, dano: usize) {
        // Otro ha podido eliminarlo en este mismo instante.
        if self.ganada() || !self.vivo() {
            return;
        }
        let hacia = resta(desde, self.centro());
        self.nave
            .apartar(por(unitario(hacia), -APARTADA * self.config.ficha().empuje));
        self.suena(Sonido::Choque, desde, 0.5);
        self.herir(dano, unitario(hacia));
    }

    /// El jugador recibe un impacto que viene de una dirección.
    fn herir(&mut self, dano: usize, desde: V3) {
        self.herir_con(dano as f32, desde);
    }

    /// Lo mismo, con un daño que puede no ser entero.
    fn herir_con(&mut self, dano: f32, desde: V3) {
        let centro = self.centro();
        if dano <= 0.0 {
            return;
        }
        if self.config.sin_dano && !self.a_salvo() {
            // Con el truco da, pero no hace nada.
            self.suena(Sonido::Choque, centro, 1.0);
        }
        // Lo que aún vuele al eliminar al último ya no hace daño.
        if self.config.sin_dano || self.a_salvo() || self.ganada() {
            return;
        }
        if self.con_barrera() {
            // Lo para sin gastarse: solo lo gastan los disparos que van contra él.
            self.desgastar(0.0, desde);
            return;
        }
        (self.herido, self.tranquilo) = (0.0, 0.0);
        if self.vida == 0 {
            self.reventar(centro, self.color);
            self.suena(Sonido::EstallaPropio, centro, 1.0);
            self.vidas -= 1;
            self.eliminado = Some(ELIMINADO);
            self.disparos.clear();
            self.bombas.clear();
            self.freno = Freno::default();
            self.enemigos.iter_mut().for_each(Enemigo::olvidar);
            return;
        }
        // Cuanto más daño, más grave.
        self.suena(Sonido::HierePropio, centro, 1.1 - 0.06 * dano.min(6.0));
        // Lo que no para el blindaje, sin perder las fracciones.
        self.heridas.en(suma(centro, por(desde, RADIO)));
        self.mella += dano * (1.0 - self.config.ficha().blindaje / 100.0);
        let quita = (self.mella + 1e-3).floor();
        self.mella = (self.mella - quita).max(0.0);
        self.vida = self.vida.saturating_sub(quita as usize);
        for _ in self.placas()..self.cuerpo.solido.quedan() {
            if let Some((sitio, normal)) = self.cuerpo.solido.perder(desde) {
                self.saltar_cara(suma(centro, sitio), normal, self.color);
            }
        }
    }

    /// El escudo de la nave recibe un impacto que viene de una dirección. Si no queda, no pasa nada.
    fn desgastar(&mut self, puntos: f32, desde: V3) {
        let centro = self.centro();
        if self.a_salvo() || self.ganada() || !self.con_barrera() || self.config.sin_dano {
            self.suena(Sonido::Choque, centro, 1.0);
            return;
        }
        let queda = self.barrera - puntos;
        self.barrera = if queda < 1.0 { 0.0 } else { queda };
        self.tocada = 0.0;
        let punto = suma(centro, por(desde, RADIO * 1.4));
        self.chispa_de_escudo(punto, centro, !self.con_barrera());
    }

    /// Un enemigo recibe un impacto que puede parar su escudo. Devuelve si lo ha parado. Los puntos que le quita son
    /// los de los disparos que van contra ellos: lo demás no los gasta.
    fn para_el_escudo(&mut self, i: usize, puntos: usize, punto: V3) -> bool {
        let e = &mut self.enemigos[i];
        if !e.gastar_escudo(puntos) {
            return false;
        }
        let (cae, (centro, radio)) = (e.escudo == 0, e.bulto());
        // El destello, donde está el escudo y no en el casco. El de una torre es demasiado grande.
        let punto = match e.tipo.vigila() {
            true => punto,
            false => suma(centro, por(unitario(resta(punto, centro)), radio * 1.4)),
        };
        self.chispa_de_escudo(punto, centro, cae);
        true
    }

    /// Un impacto en un escudo, y si con él ha caído.
    fn chispa_de_escudo(&mut self, punto: V3, centro: V3, cae: bool) {
        self.destello(punto, ESCUDO, 0.8);
        self.suena(Sonido::Choque, punto, 1.8);
        if cae {
            self.particulas(centro, [0.0; 3], ESCUDO, 24);
            self.destello(centro, ESCUDO, 1.6);
            self.suena(Sonido::Rompe, centro, 0.8);
        }
    }

    /// Un impacto de los que quitan unas cuantas caras, que viene de una dirección y da en un punto.
    fn herir_enemigo(&mut self, i: usize, desde: V3, punto: V3, dano: usize) {
        let e = &mut self.enemigos[i];
        let (centro, color) = (e.cuerpo.centro(), e.color);
        e.heridas.en(punto);
        // Como al jugador: solo lo elimina un impacto cuando ya no le quedaban caras.
        let Some(quita) = e.encajar(dano) else {
            self.destello(punto, color, 0.35);
            return;
        };
        let caras: Vec<_> = (0..quita)
            .map_while(|_| e.cuerpo.perder(desde, punto))
            .collect();
        if caras.is_empty() {
            let e = self.enemigos.remove(i);
            if let Some(torre) = &e.cuerpo.torre {
                // Tumbada, ocupa hacia otros lados.
                let [x, y, z] = torre.medios();
                let medios = e.cuerpo.marco.map_or([x, y, z], |m| {
                    [0, 1, 2]
                        .map(|i| m.e[0][i].abs() * x + m.e[1][i].abs() * y + m.e[2][i].abs() * z)
                });
                self.despedazar_torre(centro, medios, color, e.tipo);
                if e.desarmada() {
                    // Los cañones o la caja ya no estaban.
                } else if torre.lanzadera.is_some() {
                    let sitio = e.cuerpo.desde_el_eje(torre.centro_de_la_caja());
                    self.reventar_caja(sitio, color);
                } else {
                    self.despedazar_canon(e.cuerpo.cabeza(), color);
                }
            } else {
                self.reventar(centro, color);
            }
        }
        for (sitio, normal) in caras {
            self.saltar_cara(suma(centro, sitio), normal, color);
        }
    }

    /// La pequeña explosión de una cara al perderla: trozos alargados y una llama en el centro.
    fn saltar_cara(&mut self, sitio: V3, normal: V3, color: u32) {
        self.particulas(sitio, por(normal, 1.6), color, 18);
        self.destello(sitio, FUEGO, 0.28);
    }

    /// La explosión de un cuerpo entero.
    fn reventar(&mut self, sitio: V3, color: u32) {
        self.reventar_mayor(sitio, color, 1.0);
    }

    /// La de algo grande: sale de su superficie, y no de dentro, que la taparía.
    fn reventar_cuerpo(&mut self, centro: V3, medios: V3, color: u32, veces: f32) {
        let trozos = self.particulas.len();
        self.reventar_mayor(centro, color, veces);
        for p in &mut self.particulas[trozos..] {
            let hacia = unitario(p.velocidad);
            p.sitio = suma(centro, [0, 1, 2].map(|i| hacia[i] * medios[i]));
        }
    }

    /// La misma, tantas veces más grande: llega más lejos y todo en ella es mayor. Dura más, pero no tanto,
    /// que es lo que hace que parezca grande y no cercana.
    fn reventar_mayor(&mut self, sitio: V3, color: u32, veces: f32) {
        let (trozos, destellos) = (self.particulas.len(), self.destellos.len());
        let cuantas = |n: f32| (n * veces) as usize;
        self.particulas(sitio, self.arriba_en(sitio), color, cuantas(60.0));
        self.particulas(sitio, [0.0; 3], FUEGO, cuantas(15.0));
        self.destello(sitio, color, 1.6);
        self.destello(sitio, FUEGO, 0.8);
        // Con el doble de velocidad y de tiempo se llega cuatro veces más lejos, y se cae otro tanto.
        let ritmo = veces.sqrt();
        for p in &mut self.particulas[trozos..] {
            p.velocidad = por(p.velocidad, ritmo);
            (p.vida, p.tamano) = (p.vida * ritmo, veces);
        }
        for d in &mut self.destellos[destellos..] {
            (d.radio, d.dura) = (d.radio * veces, d.dura * ritmo);
        }
    }

    fn suena(&mut self, sonido: Sonido, sitio: V3, tono: f32) {
        self.sucesos.push(Suceso {
            sonido,
            sitio,
            tono,
        });
    }

    fn destello(&mut self, sitio: V3, color: u32, radio: f32) {
        self.destellos.push(Destello {
            sitio,
            color,
            radio,
            edad: 0.0,
            dura: TIEMPO_DESTELLO,
        });
    }

    fn particulas(&mut self, sitio: V3, empuje: V3, color: u32, cuantas: usize) {
        let alto = self.arriba_en(sitio);
        for _ in 0..cuantas {
            let velocidad = suma(por(self.azar.flecha(), 2.4), empuje);
            self.particulas.push(Particula {
                sitio,
                velocidad,
                color,
                tamano: 1.0,
                alto,
                edad: 0.0,
                vida: 0.35 + 0.35 * self.azar.parte(),
            });
        }
    }
}

/// Las ayudas de un nivel, al azar: no se repite ninguna hasta que han salido todas. Las de las armas que la nave no
/// lleva no salen.
fn repartir_premios(config: &Config, azar: &mut Azar) -> Vec<Premio> {
    let (cuantos, ficha) = (config.ayudas, config.ficha());
    let sirve = |p: &Premio| !matches!(p, Premio::Arma(arma) if !ficha.lleva(*arma));
    let mut premios = Vec::new();
    while premios.len() < cuantos {
        let mut otros: Vec<_> = PREMIOS.into_iter().filter(sirve).collect();
        azar.barajar(&mut otros);
        premios.extend(otros);
    }
    // Se sacan por el final.
    premios.truncate(cuantos);
    premios
}

/// La misma línea de la mira, corrida hacia la derecha y hacia arriba según se ve.
fn correr(mira: &Mira, [lado, alto]: [f32; 2], arriba: V3) -> Mira {
    // También al apuntar hacia arriba: el plano es el de la vista.
    let derecha = unitario(vectorial(mira.rayo, arriba));
    let arriba = vectorial(derecha, mira.rayo);
    Mira {
        ojo: suma(mira.ojo, suma(por(derecha, lado), por(arriba, alto))),
        ..*mira
    }
}

/// Los centros de los huecos a los que se puede llegar, barajados, sin los más cercanos a la
/// salida.
fn huecos(tablero: &Tablero, lejos: f32) -> Vec<[f32; 2]> {
    let llega = tablero.alcanzables();
    let mitad = tablero.divisiones / 2;
    let mut sitios = Vec::new();
    for f in 0..tablero.filas {
        for c in 0..tablero.columnas {
            let (x, z) = (
                c * tablero.divisiones + mitad,
                f * tablero.divisiones + mitad,
            );
            let sitio = [c as f32 + 0.5, f as f32 + 0.5];
            // Encima de un obstáculo, un enemigo empezaría metido en él.
            let libre = tablero.tope(sitio, CUERPO) == 0.0;
            if libre && llega[z * tablero.ancho() + x] && de_la_salida(tablero, sitio) >= lejos {
                sitios.push(sitio);
            }
        }
    }
    Azar::new().barajar(&mut sitios);
    sitios
}

fn de_la_salida(tablero: &Tablero, [x, z]: [f32; 2]) -> f32 {
    let [a, b] = tablero.inicio();
    (x - a).hypot(z - b)
}

/// Saca de la lista unos cuantos sitios, a poder ser lejos de la salida.
fn coger(
    sitios: &mut Vec<[f32; 2]>,
    cuantos: usize,
    lejos: f32,
    tablero: &Tablero,
    nombre: &str,
) -> Vec<[f32; 2]> {
    let mut cogidos = Vec::new();
    for lejos in [lejos, 0.0] {
        sitios.retain(|s| {
            let vale = cogidos.len() < cuantos && de_la_salida(tablero, *s) >= lejos;
            if vale {
                cogidos.push(*s);
            }
            !vale
        });
    }
    if cogidos.len() < cuantos {
        eprintln!("aviso: solo caben {} {nombre} de {cuantos}", cogidos.len());
    }
    cogidos
}

/// Hasta dónde se puede alejar la cámara de un punto sin que un muro la tape.
pub fn despejado(tablero: &Tablero, desde: V3, rumbo: V3, distancia: f32) -> f32 {
    let hasta = suma(desde, por(rumbo, distancia));
    if tablero.fuera.is_some() && !(tablero.a_bordo(desde) && tablero.a_bordo(hasta)) {
        // Por fuera, el casco es liso: basta con una línea que llegue algo más allá.
        const AIRE: f32 = 0.35;
        let da = tablero.alcanza(desde, rumbo, distancia + AIRE);
        return da.map_or(distancia, |d| (d - AIRE).clamp(RADIO, distancia));
    }
    let mut d = RADIO;
    while d < distancia {
        let [x, y, z] = suma(desde, por(rumbo, d));
        if [-0.1, 0.1]
            .iter()
            .any(|alto| tablero.choca([x, y + alto, z]))
        {
            return (d - 0.1).max(RADIO);
        }
        d += PASO;
    }
    distancia
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armas::ARMAS;
    use crate::atencion::Senal;
    use crate::capitales::{CAPITALES, Capital};
    use crate::caza::Caza;
    use crate::nave::direccion;
    use crate::torre::{ALTO, FUERA, LADO};
    use std::f32::consts::{PI, TAU};

    const DT: f32 = 1.0 / 60.0;

    fn mundo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 11,
            filas: 11,
            con_obstaculos: true,
            // Las pruebas empiezan ya sin escudo: con él no pasaría nada.
            // En un tablero tan pequeño no se podrían separar.
            separacion_enemigos: 0.0,
            ..Config::default().sin_escudos().sin_proteccion()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some(mapa)).unwrap();
        parada(Mundo::new(&config, tablero))
    }

    /// Un mecha que solo anda: ni trepa ni salta.
    fn solo_anda() -> Config {
        Config {
            trepa_tanques: 0.0,
            salto_tanques: 0.0,
            otros_mechas: (Config::default().otros_mechas).map(|m| crate::config::DeMecha {
                trepa: 0.0,
                salto: 0.0,
                ..m
            }),
            ..Config::default().sin_escudos()
        }
    }

    /// Y que solo dispara lo que hace daño.
    fn sin_municiones() -> Config {
        let mut config = solo_anda();
        for tipo in MECHAS {
            config.clases[tipo as usize].auxiliares = [None; 2];
        }
        config
    }

    const MECHAS: [Tipo; 4] = [Tipo::Mecha, Tipo::Ligero, Tipo::Bipedo, Tipo::Acorazado];

    /// Un mundo de 11 x 11 con un mecha que trepa y salta.
    fn con_mecha(tipo: Tipo, mapa: &str, sitio: [f32; 2]) -> Mundo {
        let mut m = mundo(mapa);
        m.enemigos = vec![Enemigo::new(tipo, sitio, &Config::default().sin_escudos())];
        m.total_enemigos = 1;
        m.config.sin_dano = true;
        m
    }

    /// Con la nave quieta y casi en el suelo, para probar lo que hacen los demás.
    fn parada(mut m: Mundo) -> Mundo {
        (m.velocidad, m.nave) = (0.0, Nave::new(0.0));
        m.config.ficha_mut().empuje = 0.0;
        m.config.ficha_mut().dano_choque = 0;
        // Y que le disparen desde cualquier lado.
        (m.config.frente_nave, m.config.frente_enemigos) = (360.0, 360.0);
        let sitio = m.cuerpo.sitio;
        colocar(&mut m, sitio);
        m
    }

    fn colocar(m: &mut Mundo, [x, z]: [f32; 2]) {
        m.cuerpo.poner([x, 0.6, z]);
    }

    /// Un mundo de 11 x 11 con un enemigo en un sitio.
    fn con_enemigo(mapa: &str, tipo: Tipo, sitio: [f32; 2]) -> Mundo {
        let mut m = mundo(mapa);
        m.enemigos = vec![Enemigo::new(tipo, sitio, &sin_municiones())];
        m.total_enemigos = 1;
        m
    }

    /// Todos menos las torres y los cazas, que no pisan el tablero.
    fn de_suelo() -> impl Iterator<Item = Tipo> {
        TIPOS
            .into_iter()
            .filter(|t| !t.vigila() && *t != Tipo::Caza)
    }

    fn separacion(a: [f32; 2], b: [f32; 2]) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    fn pasar(m: &mut Mundo, segundos: f32, ordenes: Ordenes) {
        for _ in 0..(segundos / DT).round() as usize {
            m.avanzar(DT, &ordenes);
        }
    }

    /// La mira puesta en un punto, vista desde la nave.
    fn apunta(m: &Mundo, blanco: V3) -> Mira {
        let hasta = resta(blanco, m.centro());
        Mira {
            ojo: m.centro(),
            rayo: unitario(hasta),
            hasta: largo(hasta),
        }
    }

    #[test]
    fn la_barra_da_para_cinco_disparos_y_se_recarga_un_20_por_ciento_mas_despacio() {
        let mut m = mundo("");
        let dispara = Ordenes {
            disparar: true,
            mira: apunta(&m, [5.5, 50.0, 0.0]),
            ..Default::default()
        };
        let mut veces = Vec::new();
        for i in 0..150 {
            let antes = m.arsenal.queda(Arma::Normal);
            m.avanzar(DT, &dispara);
            if m.arsenal.queda(Arma::Normal) < antes - 0.5 {
                veces.push((i as f32 * DT, m.brillo()));
            }
        }
        // Cinco seguidos, uno cada tercio de segundo, y el brillo baja en proporción.
        for (n, (cuando, brillo)) in veces[..5].iter().enumerate() {
            assert!((cuando - n as f32 / 3.0).abs() < 0.04, "{veces:?}");
            assert!((brillo - (4.0 - n as f32) / 5.0).abs() < 0.01, "{veces:?}");
        }
        // El sexto espera a que se recargue uno entero: 1/3 y luego 1/(3 * 0.8) segundos.
        assert!((veces[5].0 - veces[4].0 - 0.75).abs() < 0.05, "{veces:?}");

        // Sin disparar, se llena en 5 / (3 * 0.8) segundos.
        let mut m = mundo("");
        m.arsenal.poner(Arma::Normal, 0.0);
        pasar(&mut m, 2.0, Ordenes::default());
        assert!(m.brillo() < 0.98);
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(m.brillo(), 1.0);
    }

    #[test]
    fn el_disparo_va_a_la_mira_rompe_la_diana_y_lo_para_un_muro() {
        for (mapa, queda) in [("", 0), ("4-8,3", 1), ("o4-8,3", 0)] {
            let mut m = mundo(mapa);
            m.dianas = vec![[6.5, 1.5]];
            m.total_dianas = 1;
            let mira = apunta(&m, [6.5, ALTURA_DIANA, 1.5]);
            m.avanzar(
                DT,
                &Ordenes {
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(m.dianas.len(), queda, "{mapa}");
            assert_eq!((m.vidas > 0 && m.dianas.is_empty()), queda == 0);
            // El segundo proyectil pasa por donde estaba la que ha roto el primero.
            assert_eq!(m.disparos.len(), 1 - queda, "{mapa}");
        }
    }

    #[test]
    fn reparte_las_dianas_donde_se_llega() {
        let config = Config {
            columnas: 5,
            filas: 5,
            dianas: 100,
            ..Config::default().sin_escudos()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some("2,1-5")).unwrap();
        let m = Mundo::new(&config, tablero);
        assert!(m.dianas.iter().all(|[x, _]| *x > 2.0));
        assert!((1..15).contains(&m.dianas.len()));
    }

    #[test]
    fn cada_impacto_quita_una_cara_y_el_siguiente_a_la_ultima_elimina() {
        let mut m = con_enemigo("", Tipo::Mecha, [3.5, 3.5]);
        for quedan in (0..20).rev() {
            m.herir(1, [1.0, 0.0, 0.0]);
            assert_eq!(m.cuerpo.solido.quedan(), quedan);
        }
        assert!(m.vivo() && !m.particulas.is_empty() && !m.destellos.is_empty());
        m.enemigos[0].cuerpo.solido.perder([1.0, 0.0, 0.0]);
        colocar(&mut m, [8.5, 8.5]);
        m.herir(1, [1.0, 0.0, 0.0]);
        assert!(!m.vivo() && m.vidas == 2 && m.fin().is_none());
        // Vuelve entero a la salida, y los enemigos siguen como estaban.
        pasar(&mut m, ELIMINADO + 0.1, Ordenes::default());
        assert!(m.vivo());
        assert_eq!(m.cuerpo.sitio, m.tablero.inicio());
        assert_eq!(m.cuerpo.solido.quedan(), 20);
        assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 5);
        for _ in 0..2 {
            m.herir(50, [1.0, 0.0, 0.0]);
            assert!(m.vivo(), "aunque quite muchas, falta un disparo más");
            m.herir(1, [1.0, 0.0, 0.0]);
            pasar(&mut m, ELIMINADO + 0.1, Ordenes::default());
        }
        assert_eq!((m.vidas, m.fin()), (0, Some(Final::Derrota)));
    }

    #[test]
    fn un_enemigo_pierde_dos_caras_por_disparo_y_cae_con_uno_mas() {
        for (tipo, caras) in TIPOS.into_iter().zip([4, 6, 12]).chain([(Tipo::Ligero, 4)]) {
            let mut m = con_enemigo("", tipo, [5.5, 2.5]);
            for disparos in 1..=caras / 2 {
                m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
                assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), caras - 2 * disparos);
            }
            assert!(m.fin().is_none());
            m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(m.fin(), Some(Final::Victoria));
        }
    }

    #[test]
    fn los_tanques_bipedos_aguantan_lo_que_dice_el_menu() {
        for (tipo, tiros) in [(Tipo::Bipedo, 5), (Tipo::Acorazado, 13)] {
            let mut m = con_enemigo("", tipo, [5.5, 2.5]);
            assert_eq!(tipo.aguanta(crate::caza::Modelo::Dagger, &m.config), tiros);
            for _ in 0..tiros {
                assert_eq!(m.enemigos.len(), 1);
                m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
            }
            assert!(m.enemigos.is_empty(), "{tipo:?}");
        }
    }

    /// La cubierta de una nave sin enemigos ni muros.
    fn cubierta() -> Mundo {
        let config = Config {
            objetivos: true,
            ..Config::default().sin_enemigos()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        Mundo::new(&config, tablero)
    }

    /// Dispara a un punto desde otro sin moverse, tantas veces.
    fn disparar_a(m: &mut Mundo, desde: V3, punto: V3, veces: usize) {
        for _ in 0..veces {
            m.cuerpo.poner(desde);
            let mira = Mira {
                ojo: desde,
                rayo: unitario(resta(punto, desde)),
                hasta: largo(resta(punto, desde)),
            };
            m.disparos = vec![Disparo {
                fuerza: 2,
                ..Disparo::que_entra(desde, &mira, 0)
            }];
            for _ in 0..300 {
                m.mover_disparos(DT);
            }
            assert!(m.disparos.is_empty());
        }
    }

    #[test]
    fn se_gana_al_destruir_los_puntos_y_despues_las_luces() {
        let mut m = cubierta();
        assert_eq!(m.quedan(Meta::Punto), [4, 4]);
        assert_eq!(m.quedan(Meta::Luz), [11, 11]);
        let luz = m.objetivos[4].centro;
        let delante = suma(luz, [0.0, 0.0, -9.0]);
        disparar_a(&mut m, delante, luz, 3);
        assert_eq!(m.objetivos[4].vida, 20, "lo protege el escudo");
        for i in 0..4 {
            let punto = m.objetivos[i].centro;
            let desde = suma(punto, [0.0, 0.0, -6.0]);
            // Son 25, y cada disparo quita dos.
            disparar_a(&mut m, desde, punto, 12);
            assert_eq!(m.objetivos[i].vida, 1);
            assert!(m.puente_protegido() && m.fin().is_none());
            disparar_a(&mut m, desde, punto, 1);
            assert!(!m.objetivos[i].vivo());
        }
        assert!(!m.puente_protegido() && m.sin_escudo.is_some());
        for i in 4..15 {
            assert!(m.fin().is_none());
            let luz = m.objetivos[i].centro;
            disparar_a(&mut m, suma(luz, [0.0, 0.0, -9.0]), luz, 10);
            assert!(!m.objetivos[i].vivo(), "{i}");
        }
        pasar(&mut m, 2.5, Ordenes::default());
        assert_eq!(m.fin(), Some(Final::Victoria));
    }

    #[test]
    fn un_punto_estalla_tantas_veces_mas_grande_que_un_mecha() {
        // Hasta dónde llegan los trozos de media, lo que mide el resplandor y cuántos trozos hay.
        let medir = |m: &mut Mundo| {
            let radio = m.destellos.iter().map(|d| d.radio).fold(0.0, f32::max);
            let cuantas = m.particulas.len();
            let llegan: f32 = (m.particulas.iter())
                .map(|p| largo(p.velocidad) * p.vida)
                .sum();
            m.particulas.clear();
            m.destellos.clear();
            (llegan / cuantas as f32, radio, cuantas)
        };
        let mut m = cubierta();
        let punto = m.objetivos[0].centro;
        m.reventar(punto, FUEGO);
        let (llega, radio, cuantas) = medir(&mut m);
        m.herir_objetivo(0, 25, punto, punto);
        let (lejos, mayor, mas) = medir(&mut m);
        assert_eq!((mayor, mas), (12.0 * radio, 12 * cuantas));
        assert!((9.6..14.4).contains(&(lejos / llega)), "{lejos} {llega}");
        // Y se rompe la columna: por donde estaba lo de arriba ya se puede pasar.
        assert_eq!(m.cascotes.len(), 40);
        assert!(!m.tablero.choca(punto) && m.tablero.choca([punto[0], 3.0, punto[2]]));
        pasar(&mut m, 5.0, Ordenes::default());
        assert!(m.cascotes.is_empty());
        // Con 0 se queda en pie.
        let mut m = cubierta();
        m.config.rotura_puntos = 0.0;
        m.config.trozos_puntos = 9;
        m.herir_objetivo(0, 25, punto, punto);
        assert!(m.cascotes.is_empty());
    }

    #[test]
    fn la_mira_da_con_un_punto_y_una_bomba_le_hace_dano() {
        let mut m = cubierta();
        let punto = m.objetivos[0].centro;
        m.cuerpo.poner(suma(punto, [0.0, 0.0, -8.0]));
        let mira = apunta(&m, punto);
        let da = m.en_linea(mira.ojo, mira.rayo, [0.0, 200.0]).unwrap();
        assert!((5.0..6.5).contains(&da), "{da}");
        m.estallar(suma(punto, [0.0, 0.0, -2.5]), None);
        assert_eq!(m.objetivos[0].vida, 25 - m.config.ficha().dano_bombas);
    }

    #[test]
    fn el_canon_de_una_torre_se_rompe_aparte() {
        let mut m = cubierta();
        m.enemigos = vec![Enemigo::torre(
            [0, 1],
            &Config::default().sin_escudos(),
            &m.tablero,
        )];
        m.total_enemigos = 1;
        let e = &m.enemigos[0];
        let (cabeza, caras) = (e.cuerpo.cabeza(), e.cuerpo.solido.quedan());
        let desde = suma(cabeza, [5.0, 0.5, 0.0]);
        // Son 10, y cada disparo quita dos.
        disparar_a(&mut m, desde, cabeza, 4);
        assert!(!m.enemigos[0].desarmada() && m.enemigos_en_pie() == 1);
        disparar_a(&mut m, desde, cabeza, 1);
        let e = &m.enemigos[0];
        assert!(e.desarmada() && e.cuerpo.solido.quedan() == caras);
        // Cuenta como abatida, y si no hay otra cosa que destruir, basta con eso.
        assert_eq!(m.enemigos_en_pie(), 0);
        let objetivos = std::mem::take(&mut m.objetivos);
        assert!(m.ganada());
        m.objetivos = objetivos;
        // Ya no dispara aunque lo tenga delante.
        m.cuerpo.poner(desde);
        for _ in 0..600 {
            m.sucesos.clear();
            let sitio = m.cuerpo.sitio;
            m.avanzar(DT, &Ordenes::default());
            m.cuerpo.poner([sitio[0], desde[1], sitio[1]]);
            assert!(m.sucesos.iter().all(|s| !s.sonido.de_enemigo()));
        }
    }

    #[test]
    fn una_torre_y_su_canon_estallan_segun_lo_que_miden() {
        let mut m = cubierta();
        m.enemigos = vec![Enemigo::torre(
            [0, 1],
            &Config::default().sin_escudos(),
            &m.tablero,
        )];
        let grueso = |m: &Mundo| {
            let suma: f32 = m.cascotes.iter().flat_map(|c| c.medios).sum();
            suma / (3 * m.cascotes.len()) as f32
        };
        let brillo = |m: &Mundo| m.destellos.iter().map(|d| d.radio).fold(0.0, f32::max);
        let cabeza = m.enemigos[0].cuerpo.cabeza();
        m.herir_canon(0, 10, cabeza);
        let canon = (m.cascotes.len(), grueso(&m), brillo(&m));
        (m.cascotes, m.destellos) = (Vec::new(), Vec::new());
        // Aguanta 42, y cae con uno más.
        for _ in 0..43 {
            assert_eq!(m.enemigos.len(), 1);
            m.herir_enemigo(0, [1.0, 0.0, 0.0], [0.0, 8.0, 40.0], 1);
        }
        let torre = (m.cascotes.len(), grueso(&m), brillo(&m));
        // El cañón, que ya no estaba, no vuelve a saltar.
        assert!(m.enemigos.is_empty() && (canon.0, torre.0) == (12, 30));
        assert!(torre.1 > 0.85 * canon.1, "{torre:?} {canon:?}");
        assert!((torre.2 / canon.2 - 9.0 / 4.0).abs() < 1e-3);
    }

    #[test]
    fn casi_todos_los_enemigos_de_la_cubierta_defienden_los_objetivos() {
        let mut config = Config::default().sin_escudos();
        (
            config.cazas_fuera,
            config.aerodeslizadores_fuera,
            config.mechas_fuera,
        ) = (0.0, 0.0, 0.0);
        config.otros_mechas.iter_mut().for_each(|m| m.fuera = 0.0);
        let tablero = Tablero::new(&config, Some("")).unwrap();
        let mut m = Mundo::new(&config, tablero);
        let moviles = |m: &Mundo| m.enemigos.iter().filter(|e| !e.tipo.vigila()).count();
        let guardias = |m: &Mundo| m.enemigos.iter().filter(|e| e.guardia.is_some()).count();
        assert_eq!(moviles(&m), 40);
        assert!(guardias(&m) >= 25, "{}", guardias(&m));
        // Sin ver a nadie, siguen cerca de lo suyo.
        m.config.sin_dano = true;
        m.cuerpo.poner([1.0, 15.0, 1.0]);
        for e in &mut m.enemigos {
            e.vision(0.0);
        }
        for _ in 0..60 * 20 {
            m.mover_enemigos(DT);
        }
        let lejos = |e: &Enemigo| {
            let (zona, radio) = e.guardia?;
            let [x, z] = e.cuerpo.sitio;
            Some((x - zona[0]).hypot(z - zona[1]) > radio + 4.0)
        };
        let fuera = m.enemigos.iter().filter(|e| lejos(e) == Some(true)).count();
        assert!(fuera <= 3, "{fuera}");
        // Al caer uno, pasan a otro.
        let punto = m.objetivos[0].centro;
        m.herir_objetivo(0, 25, punto, punto);
        let suyo = |e: &Enemigo| e.guardia.is_some_and(|(z, _)| z == [punto[0], punto[2]]);
        assert!(!m.objetivos[0].vivo() && !m.enemigos.iter().any(suyo));
    }

    #[test]
    fn se_gana_al_eliminar_al_ultimo_enemigo_aunque_queden_dianas() {
        let config = Config {
            dianas: 5,
            objetivos: false,
            ..Config::default().sin_escudos()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        let mut m = Mundo::new(&config, tablero);
        // Los de la configuración, y las del casco: doce Torres y seis de cohetes.
        assert_eq!((m.enemigos.len(), m.dianas.len()), (74, 5));
        m.config.sin_dano = true;
        while !m.enemigos.is_empty() {
            pasar(&mut m, 1.0, Ordenes::default());
            assert!(m.fin().is_none());
            m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
        }
        pasar(&mut m, 2.5, Ordenes::default());
        assert_eq!((m.fin(), m.dianas.len()), (Some(Final::Victoria), 5));
    }

    #[test]
    fn el_disparo_propio_da_al_enemigo() {
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 2.5]);
        let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
        let dispara = Ordenes {
            disparar: true,
            mira,
            ..Default::default()
        };
        m.avanzar(DT, &dispara);
        pasar(&mut m, 0.3, Ordenes::default());
        assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 4);
        // Si solo le queda una, la pierde, pero no cae hasta el siguiente.
        for _ in 0..3 {
            m.enemigos[0].cuerpo.solido.perder([0.0, 0.0, 1.0]);
        }
        m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
        assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 0);
        m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
        assert!(m.enemigos.is_empty());
    }

    #[test]
    fn los_que_disparan_quitan_sus_caras_cada_tres_segundos() {
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 2.0]);
        pasar(&mut m, 1.6, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 19);
        pasar(&mut m, 1.4, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 19);
        // Muy de vez en cuando falla uno, y es el siguiente el que le da.
        let mut espera = 0.0;
        while m.cuerpo.solido.quedan() == 19 && espera < 6.0 {
            m.avanzar(DT, &Ordenes::default());
            espera += DT;
        }
        assert_eq!(m.cuerpo.solido.quedan(), 20 - 2);
        // Detrás de un muro no ven ni disparan.
        let mut m = con_enemigo("1-11,4", Tipo::Mecha, [5.5, 2.0]);
        pasar(&mut m, 5.0, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 20);
    }

    #[test]
    fn solo_disparan_dos_a_la_vez_y_el_turno_pasa_a_otro() {
        let quien = |m: &Mundo| -> Vec<u32> {
            // Recién disparado es cuando menos brilla.
            let acaban = m.enemigos.iter().filter(|e| e.brillo() < 0.251);
            acaban.map(|e| e.color).collect()
        };
        let mut m = mundo("");
        let config = Config::default().sin_escudos();
        // Cinco que disparan alrededor, y cada uno con su color para reconocerlo.
        for (i, sitio) in [[5.5, 2.5], [2.5, 5.5], [8.5, 5.5], [5.5, 9.5], [1.5, 1.5]]
            .into_iter()
            .enumerate()
        {
            let mut e = Enemigo::new(Tipo::Mecha, sitio, &config);
            e.color = i as u32;
            m.enemigos.push(e);
        }
        let mut vistos = Vec::new();
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            vistos.extend(quien(&m));
        }
        vistos.sort();
        vistos.dedup();
        assert_eq!(vistos.len(), 2, "{vistos:?}");

        // Al eliminar a uno de los dos, entra otro.
        let fuera = vistos[0];
        m.enemigos.retain(|e| e.color != fuera);
        let mut nuevos = Vec::new();
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            nuevos.extend(quien(&m));
        }
        nuevos.sort();
        nuevos.dedup();
        assert_eq!(nuevos.len(), 2, "{nuevos:?}");
        assert!(nuevos.contains(&vistos[1]) && !nuevos.contains(&fuera));
    }

    /// Le da un disparo al primer enemigo desde donde está el jugador.
    fn acertar(m: &mut Mundo) {
        let caras = m.enemigos[0].cuerpo.solido.quedan();
        // Si se mueve, el primero puede fallar.
        for _ in 0..5 {
            let mira = apunta(m, m.enemigos[0].cuerpo.centro());
            m.espera = 0.0;
            let dispara = Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &dispara);
            for _ in 0..30 {
                if m.enemigos[0].cuerpo.solido.quedan() < caras {
                    return;
                }
                m.avanzar(DT, &Ordenes::default());
            }
        }
        panic!("no le ha dado");
    }

    fn con_vista(mapa: &str, tipo: Tipo, sitio: [f32; 2], vision: f32) -> Mundo {
        let mut m = con_enemigo(mapa, tipo, sitio);
        let mut config = Config::default().sin_escudos();
        for clase in config.cada_clase(tipo) {
            clase.vision = vision;
        }
        m.enemigos = vec![Enemigo::new(tipo, sitio, &config)];
        m
    }

    /// Si un enemigo a unos huecos de la nave le dispara en unos segundos, con la nave girada y con
    /// lo que abarca el frente de cada uno.
    fn le_tira(tipo: Tipo, mut rumbo: f32, frentes: [f32; 2]) -> bool {
        let mut m = con_enemigo("", tipo, [5.5, 2.5]);
        colocar(&mut m, [5.5, 8.5]);
        if tipo == Tipo::Ligero {
            // Corre tanto que daría la vuelta a la nave: que se quede en su lado.
            m.enemigos[0].zona = Some(([5.5, 2.5], 2.0));
        }
        (m.config.frente_nave, m.config.frente_enemigos) = (frentes[0], frentes[1]);
        m.config.sin_dano = true;
        if tipo.vigila() {
            m.enemigos = vec![Enemigo::torre(
                [0, 1],
                &Config::default().sin_escudos(),
                &m.tablero,
            )];
            // Está en un costado, y no al fondo, y sus cañones, en lo alto.
            m.cuerpo.poner([5.5, 5.0, 8.5]);
            rumbo += crate::caza::angulos(resta(m.enemigos[0].cuerpo.cabeza(), m.centro()))[0];
        }
        m.nave.rumbo = rumbo;
        let quieta = Ordenes {
            frente: rumbo,
            ..Ordenes::default()
        };
        (0..600).any(|_| {
            m.sucesos.clear();
            m.avanzar(DT, &quieta);
            m.sucesos.iter().any(|s| s.sonido.de_enemigo())
        })
    }

    #[test]
    fn un_aerodeslizador_sigue_a_la_nave_por_encima_de_los_muros() {
        // El único paso es un túnel, y la nave está al otro lado, en lo alto.
        let mut m = con_vista(
            "b1-11,5-6\nv5-7,5-6",
            Tipo::Aerodeslizador,
            [5.5, 1.5],
            30.0,
        );
        m.config.sin_dano = true;
        m.cuerpo.poner([5.5, 14.5, 9.5]);
        let mut tira = false;
        for _ in 0..60 * 30 {
            m.sucesos.clear();
            m.avanzar(DT, &Ordenes::default());
            tira |= m.sucesos.iter().any(|s| s.sonido.de_enemigo());
        }
        let [_, y, z] = m.enemigos[0].cuerpo.centro();
        assert!(tira && y > 14.0 && z > 6.0, "{tira} {y} {z}");
    }

    #[test]
    fn solo_disparan_a_quien_los_tiene_delante() {
        use std::f32::consts::PI;
        for tipo in TIPOS.into_iter().filter(|t| *t != Tipo::Caza) {
            // El enemigo está hacia el fondo, que es el rumbo 0.
            for rumbo in [0.0, 0.5, -0.5] {
                assert!(le_tira(tipo, rumbo, [100.0, 360.0]), "{tipo:?} {rumbo}");
            }
            assert!(!le_tira(tipo, PI, [100.0, 360.0]), "{tipo:?}");
            assert!(le_tira(tipo, PI, [360.0, 360.0]), "{tipo:?}");
        }
    }

    #[test]
    fn solo_disparan_a_quien_tienen_delante() {
        for tipo in TIPOS {
            let mut m = con_enemigo("", tipo, [5.5, 5.5]);
            if tipo.vigila() {
                m.enemigos = vec![Enemigo::torre(
                    [0, 1],
                    &Config::default().sin_escudos(),
                    &m.tablero,
                )];
            }
            let e = &m.enemigos[0];
            let centro = e.cuerpo.centro();
            let frente = match (&e.caza, &e.aerodeslizador, &e.cuerpo.mecha) {
                (Some(caza), ..) => caza.frente(),
                (_, Some(h), _) => h.frente(),
                (.., Some(mecha)) => mecha.frente(),
                _ => [1.0, 0.0, 0.0],
            };
            let ve = |angulo: f32, frentes: [f32; 2]| {
                let hacia = Giro::new([0.0, 1.0, 0.0], angulo.to_radians()).girar(frente);
                e.cara_a_cara(Jugador {
                    sitio: [0.0; 2],
                    centro: suma(centro, por(hacia, 4.0)),
                    velocidad: [0.0; 3],
                    viraje: [0.0; 3],
                    frente: por(hacia, -1.0),
                    frentes,
                })
            };
            for angulo in [0.0, 45.0, -45.0] {
                assert!(ve(angulo, [100.0; 2]), "{tipo:?} {angulo}");
            }
            for angulo in [55.0, -55.0, 180.0] {
                assert!(!ve(angulo, [100.0; 2]), "{tipo:?} {angulo}");
                assert!(ve(angulo, [100.0, 360.0]), "{tipo:?} {angulo}");
            }
        }
    }

    #[test]
    fn quien_no_esta_de_frente_no_quita_el_turno_a_los_demas() {
        let mut m = con_enemigo("", Tipo::Aerodeslizador, [5.5, 9.5]);
        let config = Config::default().sin_escudos();
        // Aerodeslizadores, que se quedan donde están: uno detrás, más cerca, y otro delante.
        (m.enemigos).push(Enemigo::new(Tipo::Aerodeslizador, [5.5, 2.5], &config));
        colocar(&mut m, [5.5, 7.5]);
        (m.config.frente_nave, m.config.atacantes_aerodeslizadores) = (100.0, 1);
        m.config.sin_dano = true;
        let mut tiros = Vec::new();
        for _ in 0..600 {
            m.sucesos.clear();
            m.avanzar(DT, &Ordenes::default());
            let suyos = m.sucesos.iter().filter(|s| s.sonido.de_enemigo());
            tiros.extend(suyos.map(|s| s.sitio[2]));
        }
        assert!(
            tiros.len() >= 2 && tiros.iter().all(|z| *z < 7.5),
            "{tiros:?}"
        );
    }

    #[test]
    fn al_ponerse_de_frente_tarda_en_disparar_lo_mismo_que_al_descubrir() {
        // Un aerodeslizador, que se queda enfrente: un mecha no se está quieto.
        let mut m = con_enemigo("", Tipo::Aerodeslizador, [5.5, 2.5]);
        colocar(&mut m, [5.5, 8.5]);
        (m.config.frente_nave, m.config.sin_dano) = (100.0, true);
        let espalda = Ordenes {
            frente: std::f32::consts::PI,
            ..Ordenes::default()
        };
        m.nave.rumbo = espalda.frente;
        pasar(&mut m, 5.0, espalda);
        m.sucesos.clear();
        m.nave.rumbo = 0.0;
        let tira = |m: &Mundo| m.sucesos.iter().any(|s| s.sonido.de_enemigo());
        pasar(&mut m, 0.5, Ordenes::default());
        assert!(!tira(&m));
        pasar(&mut m, 1.5, Ordenes::default());
        assert!(tira(&m));
    }

    #[test]
    fn al_recibir_un_disparo_de_lejos_ve_quien_ha_sido_y_contraataca() {
        {
            let mut m = con_vista("", Tipo::Mecha, [5.5, 1.5], 2.0);
            pasar(&mut m, 0.1, Ordenes::default());
            assert!(!m.enemigos[0].ve);
            acertar(&mut m);
            pasar(&mut m, 0.1, Ordenes::default());
            let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
            assert!(m.enemigos[0].ve);
            assert_eq!(senal(&m), Some(Senal::Descubre));
            m.sucesos.clear();
            pasar(&mut m, 1.2, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Ataca));
            let dispara = m.sucesos.iter().any(|s| s.sonido.de_enemigo());
            assert!(dispara);
        }
    }

    #[test]
    fn cada_caza_vuela_persigue_y_dispara() {
        for modelo in crate::caza::MODELOS {
            let config = Config::default().sin_escudos();
            let mut m = mundo("");
            m.enemigos = vec![Enemigo::de(Tipo::Caza, modelo, [5.5, 0.5], &config)];
            m.total_enemigos = 1;
            m.config.sin_dano = true;
            assert_eq!(m.enemigos[0].cuerpo.solido.total(), 12);
            let (mut alto, mut tiros, mut rapidez) = (0f32, 0, 0f32);
            for _ in 0..(20.0 / DT) as usize {
                let antes = m.enemigos[0].cuerpo.centro();
                m.avanzar(DT, &Ordenes::default());
                let centro = m.enemigos[0].cuerpo.centro();
                assert!(!m.tablero.choca_bola(centro, CASCO - 1e-3), "{centro:?}");
                alto = alto.max(centro[1]);
                if m.reloj > 0.5 {
                    rapidez = rapidez.max(largo(resta(centro, antes)) / DT);
                }
                tiros += (m.enemigos[0].brillo() < 0.251) as usize;
            }
            assert!(alto > 2.5 && (2..=7).contains(&tiros), "{alto} {tiros}");
            // Nunca más deprisa que la nave, salvo si algo lo aparta.
            assert!(rapidez > 4.0 && rapidez < 6.5, "{rapidez}");
        }
    }

    #[test]
    fn el_caza_al_que_disparan_de_lejos_va_a_buscar_a_quien_ha_sido() {
        let mut m = con_vista("", Tipo::Caza, [5.5, 0.5], 1.0);
        m.config.sin_dano = true;
        pasar(&mut m, 0.1, Ordenes::default());
        m.enemigos[0].vision(0.1);
        let origen = m.centro();
        m.enemigos[0].recibir(origen, 20.0);
        let mut cerca = f32::MAX;
        for _ in 0..(6.0 / DT) as usize {
            m.avanzar(DT, &Ordenes::default());
            cerca = cerca.min(largo(resta(m.enemigos[0].cuerpo.centro(), origen)));
        }
        assert!(cerca < 2.8, "{cerca}");
    }

    #[test]
    fn si_no_ve_quien_le_dispara_se_cubre_veinte_segundos() {
        let mut m = con_vista("2-3,3", Tipo::Aerodeslizador, [5.5, 1.5], 0.5);
        acertar(&mut m);
        let peligro = m.centro();
        let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(senal(&m), Some(Senal::Alerta));
        pasar(&mut m, 5.9, Ordenes::default());
        // Ya está detrás del muro, y ahí se queda.
        let sitio = m.enemigos[0].cuerpo.sitio;
        assert!(!se_ven(&m.tablero, peligro, m.enemigos[0].cuerpo.centro()));
        assert!(!m.enemigos[0].ve && sitio[1] < 2.0, "{sitio:?}");
        pasar(&mut m, 13.5, Ordenes::default());
        assert_eq!(senal(&m), Some(Senal::Alerta));
        assert_eq!(m.enemigos[0].cuerpo.sitio, sitio);
        pasar(&mut m, 0.8, Ordenes::default());
        assert_eq!(senal(&m), None);
        // Después vuelve a su ronda.
        pasar(&mut m, 4.0, Ordenes::default());
        assert_ne!(m.enemigos[0].cuerpo.sitio, sitio);
        // Sin nada detrás de lo que ponerse, se aleja.
        let mut m = con_vista("", Tipo::Aerodeslizador, [5.5, 2.5], 0.5);
        acertar(&mut m);
        pasar(&mut m, 6.0, Ordenes::default());
        assert!(separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio) > 5.0);
    }

    #[test]
    fn el_que_recibe_un_disparo_responde_aunque_otros_tengan_el_turno() {
        let mut m = mundo("");
        let config = sin_municiones();
        for (i, sitio) in [[5.5, 1.5], [3.5, 5.5], [7.5, 5.5]].into_iter().enumerate() {
            let mut e = Enemigo::new(Tipo::Mecha, sitio, &config);
            e.color = i as u32;
            m.enemigos.push(e);
        }
        m.total_enemigos = 3;
        m.config.sin_dano = true;
        let tiran = |m: &mut Mundo, segundos: f32| {
            let mut quienes = Vec::new();
            for _ in 0..(segundos / DT) as usize {
                m.avanzar(DT, &Ordenes::default());
                // Recién disparado es cuando menos brilla. Un tiro a bocajarro no se llega a ver.
                let acaban = m.enemigos.iter().filter(|e| e.brillo() < 0.251);
                quienes.extend(acaban.map(|e| e.color));
            }
            quienes.sort();
            quienes.dedup();
            quienes
        };
        // El primero es el más lejano, y le toca esperar. Alguno de los otros puede tardar algo más en apuntar.
        let quienes = tiran(&mut m, 2.8);
        assert!(!quienes.is_empty() && !quienes.contains(&0), "{quienes:?}");
        // Solo a él: con un disparo de verdad, a veces rozaría también a los otros, que podrían responder
        // igual.
        let origen = m.centro();
        m.enemigos[0].recibir(origen, 20.0);
        m.disparos.clear();
        // Puede tener que darle media vuelta al torso, y alguna vez le pilla a medio salto: entonces tarda más.
        let quienes = tiran(&mut m, 2.6);
        assert!(quienes.len() <= 2, "{quienes:?}");
        let responde = quienes.contains(&0) || tiran(&mut m, 4.0).contains(&0);
        assert!(responde, "{quienes:?}");
    }

    #[test]
    fn tambien_reaccionan_a_los_disparos_que_pasan_cerca() {
        // Dispara a un lado del enemigo, a cierta distancia.
        let tras = |mapa: &str, lado: f32| {
            let mut m = con_vista(mapa, Tipo::Aerodeslizador, [5.5, 1.5], 0.5);
            let [x, y, z] = m.enemigos[0].cuerpo.centro();
            let mira = apunta(&m, [x + lado, y, z]);
            let ordenes = Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &ordenes);
            pasar(&mut m, 0.4, Ordenes::default());
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 4);
            m.enemigos[0].atencion.senal().map(|s| s.0)
        };
        assert_eq!(tras("", 1.0), Some(Senal::Alerta));
        assert_eq!(tras("", 3.0), None);
        // Con un muro en medio no se entera.
        assert_eq!(tras("6.5,1-3", 1.0), None);
    }

    #[test]
    fn suenan_las_ayudas_al_recogerlas_y_los_enemigos_al_reventar() {
        for (premio, sonido) in [
            (Premio::Salud, Sonido::RecogeSalud),
            (Premio::Arma(Arma::Canon), Sonido::RecogeArma),
        ] {
            let mut m = mundo("");
            m.arsenal.poner(Arma::Canon, 0.0);
            (m.vida, _) = (m.vida - 1, m.cuerpo.solido.perder([0.0, 1.0, 0.0]));
            let aqui = ayuda(&m, premio, m.cuerpo.sitio);
            m.ayudas.push(aqui);
            m.avanzar(DT, &Ordenes::default());
            assert!(m.ayudas.is_empty() && m.sucesos.iter().any(|s| s.sonido == sonido));
        }
        for (tipo, sonido) in [(Tipo::Mecha, Sonido::EstallaEnemigo)] {
            let mut m = con_enemigo("", tipo, [5.5, 1.5]);
            while m.enemigos[0].cuerpo.solido.quedan() > 0 {
                m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3], m.config.ficha().dano);
            }
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            let ordenes = Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &ordenes);
            pasar(&mut m, 0.4, Ordenes::default());
            assert!(m.enemigos.is_empty() && m.sucesos.iter().any(|s| s.sonido == sonido));
        }
    }

    #[test]
    fn cada_uno_va_a_su_velocidad() {
        for (tipo, parte, tarda) in [(Tipo::Aerodeslizador, 0.45, 0.8), (Tipo::Mecha, 0.48, 0.1)] {
            let mut m = con_enemigo("", tipo, [5.5, 0.5]);
            // Lo que tarda en coger la suya.
            pasar(&mut m, tarda, Ordenes::default());
            let antes = m.enemigos[0].cuerpo.sitio;
            pasar(&mut m, 0.3, Ordenes::default());
            let rapidez = separacion(antes, m.enemigos[0].cuerpo.sitio) / 0.3;
            assert!((rapidez - 5.0 * parte).abs() < 0.05, "{tipo:?} {rapidez}");
        }
    }

    #[test]
    fn el_mecha_no_sale_de_su_zona_ni_se_para() {
        let mut m = con_enemigo("", Tipo::Mecha, [3.5, 3.5]);
        colocar(&mut m, [9.5, 9.5]);
        for _ in 0..1200 {
            m.avanzar(DT, &Ordenes::default());
            assert!(separacion(m.enemigos[0].cuerpo.sitio, [3.5, 3.5]) < 6.2);
        }
        // Nunca se queda quieto: ni en su ronda, ni en un rincón, ni si ve a alguien o le disparan.
        for (mapa, jugador, dispara) in [
            ("", [10.5, 10.5], false),
            ("1-5,5 5,1-5 3,2-3", [9.5, 9.5], false),
            ("", [4.5, 3.5], false),
            ("5,1-11", [9.5, 3.5], true),
        ] {
            let mut m = con_enemigo(mapa, Tipo::Mecha, [1.5, 1.5]);
            m.config.sin_dano = true;
            colocar(&mut m, jugador);
            let mut parado = 0;
            let mut lejos = 0f32;
            for i in 0..3600 {
                let antes = m.enemigos[0].cuerpo.centro();
                if dispara && i % 300 == 0 {
                    m.enemigos[0].recibir([9.5, 0.4, 3.5], 20.0);
                }
                m.avanzar(DT, &Ordenes::default());
                let e = &m.enemigos[0];
                lejos = lejos.max(separacion(e.cuerpo.sitio, [1.5, 1.5]));
                parado = if largo(resta(antes, e.cuerpo.centro())) > 0.005 {
                    0
                } else {
                    parado + 1
                };
                // Si topa con alguien, se da la vuelta enseguida.
                // Para saltar se agacha y se gira.
                assert!(parado < 70, "'{mapa}' {:?}", e.cuerpo.sitio);
            }
            assert!(lejos > 2.0, "'{mapa}' {lejos}");
        }
    }

    /// Le pone a la nave otras armas en los huecos, y la deja como al empezar.
    fn armar(m: &mut Mundo, armas: [Arma; 3]) {
        m.config.fichas[m.config.nave as usize].principales = armas.map(Some);
        m.arsenal = Arsenal::new(&m.config);
    }

    const SIN_BOMBAS: [Arma; 3] = [Arma::Rapida, Arma::Normal, Arma::Tridente];

    #[test]
    fn salen_cuatro_ayudas_por_nivel_y_nunca_mas_de_dos_a_la_vez() {
        let con_ayudas = || {
            let mut m = mundo("1-11,2");
            m.config.ayudas = 4;
            m.premios = repartir_premios(&m.config, &mut m.azar);
            m.total_enemigos = 1;
            m.enemigos = vec![Enemigo::new(Tipo::Mecha, [0.5, 0.5], &m.config)];
            m
        };
        let mut m = con_ayudas();
        // Sin recogerlas, se quedan en dos.
        for _ in 0..200 {
            m.sacar_ayudas(1.0);
            assert!(m.ayudas.len() <= 2);
        }
        assert_eq!((m.ayudas.len(), m.premios.len()), (2, 2));
        // Recogiéndolas salen las cuatro, distintas, y ninguna más.
        let mut m = con_ayudas();
        let mut vistas = Vec::new();
        for _ in 0..600 {
            m.sacar_ayudas(1.0);
            vistas.extend(m.ayudas.drain(..).map(|a| {
                assert!(m.tablero.cabe_en(a.sitio));
                a.premio
            }));
        }
        assert_eq!(vistas.len(), 4);
        let suya = |p: &Premio| !matches!(p, Premio::Arma(a) if !m.config.ficha().lleva(*a));
        for premio in PREMIOS {
            assert_eq!(vistas.contains(&premio), suya(&premio), "{premio:?}");
        }
    }

    fn ayuda(m: &Mundo, premio: Premio, sitio: [f32; 2]) -> Ayuda {
        let color = premio.color(&m.config);
        Ayuda {
            sitio,
            premio,
            color,
            abierta: false,
        }
    }

    #[test]
    fn la_diana_se_rompe_de_un_disparo_y_al_pasar_da_su_premio() {
        let mut m = mundo("");
        m.ayudas = vec![ayuda(&m, Premio::Arma(Arma::Canon), [5.5, 2.5])];
        m.arsenal.poner(Arma::Canon, 2.0);
        let mira = apunta(&m, [5.5, ALTURA_DIANA, 2.5]);
        m.avanzar(
            DT,
            &Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            },
        );
        pasar(&mut m, 0.5, Ordenes::default());
        assert!(m.ayudas[0].abierta && m.arsenal.queda(Arma::Canon) < 3.0);
        let sitio = m.ayudas[0].sitio;
        colocar(&mut m, sitio);
        pasar(&mut m, 0.1, Ordenes::default());
        assert!(m.ayudas.is_empty() && m.arsenal.queda(Arma::Canon) == 20.0);
        // Con la barra llena, se queda en el sitio.
        m.ayudas = vec![ayuda(&m, Premio::Arma(Arma::Canon), m.cuerpo.sitio)];
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(m.ayudas.len(), 1);
        // La salud devuelve cinco caras; entero, se queda en el sitio.
        m.ayudas = vec![ayuda(&m, Premio::Salud, m.cuerpo.sitio)];
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(m.ayudas.len(), 1);
        for _ in 0..7 {
            (m.vida, _) = (m.vida - 1, m.cuerpo.solido.perder([0.0, 1.0, 0.0]));
        }
        pasar(&mut m, 0.1, Ordenes::default());
        assert!(m.ayudas.is_empty());
        assert_eq!(m.cuerpo.solido.quedan(), m.cuerpo.solido.total() - 2);
    }

    #[test]
    fn cada_arma_gasta_su_barra_y_no_la_del_blaster() {
        // Contra el muro de al lado, para que no se acumulen.
        for (arma, segundos, tiros) in [
            (Arma::Rapida, 2.0, 20),
            (Arma::Tridente, 2.0, 6),
            (Arma::Canon, 2.0, 2),
        ] {
            let mut m = mundo("");
            armar(&mut m, [Arma::Normal, arma, Arma::Bombas]);
            let antes = m.arsenal.queda(arma);
            let mira = apunta(&m, [5.5, 40.0, 5.4]);
            m.avanzar(
                DT,
                &Ordenes {
                    arma: Some(arma),
                    mira,
                    ..Default::default()
                },
            );
            assert_eq!(m.arsenal.actual, arma);
            pasar(
                &mut m,
                segundos,
                Ordenes {
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            let gastados = (antes - m.arsenal.queda(arma)).round() as usize;
            assert!(gastados.abs_diff(tiros) <= 1, "{arma:?} {gastados}");
            let cada = if arma == Arma::Tridente { 3 } else { 2 };
            assert_eq!(m.disparos.len(), gastados * cada, "{arma:?}");
            assert_eq!(m.brillo(), 1.0);
        }
        // Al vaciarse se sigue con la misma, que tarda en recuperar cada disparo.
        let mut m = mundo("");
        m.arsenal.poner(Arma::Rapida, 3.0);
        let mira = apunta(&m, [5.5, 40.0, 5.4]);
        let tira = Ordenes {
            arma: Some(Arma::Rapida),
            disparar: true,
            mira,
            ..Default::default()
        };
        pasar(&mut m, 1.0, tira);
        assert!(m.arsenal.actual == Arma::Rapida && m.agotado());
        assert_eq!((m.disparos.len(), m.brillo()), (3 * 2, 1.0));
        // A un disparo por segundo: el 90 % más despacio.
        pasar(&mut m, 1.0, tira);
        assert!(m.arsenal.queda(Arma::Rapida) < 1.0);
        pasar(&mut m, 5.0, Ordenes::default());
        assert!((m.arsenal.queda(Arma::Rapida) - 5.4).abs() < 0.5);
    }

    #[test]
    fn el_tridente_va_en_triangulo_y_no_se_abre() {
        // De frente, y también hacia arriba.
        for blanco in [[5.5, 0.3, 0.5], [5.5, 6.0, 0.5]] {
            let mut m = mundo("");
            armar(&mut m, SIN_BOMBAS);
            let mira = apunta(&m, blanco);
            let tira = Ordenes {
                arma: Some(Arma::Tridente),
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &tira);
            let mut vistos = 0;
            for _ in 0..2 {
                pasar(&mut m, 0.11, Ordenes::default());
                let sitios: Vec<_> = m.disparos.iter().map(|d| d.sitio).collect();
                assert_eq!(sitios.len(), 3);
                if m.disparos.iter().any(|d| d.recorrido < d.entrada) {
                    continue;
                }
                // Los tres a la misma distancia unos de otros, y la mira en medio.
                let lado = 0.2 * 3f32.sqrt();
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    // De frente: unos cañones están más adelante que otros.
                    let hay = resta(sitios[a], sitios[b]);
                    let hay = largo(resta(hay, por(mira.rayo, escalar(hay, mira.rayo))));
                    assert!((hay - lado).abs() < 0.01, "{blanco:?} {hay}");
                }
                let medio = por(sitios.iter().fold([0.0; 3], |s, p| suma(s, *p)), 1.0 / 3.0);
                let hasta = resta(medio, mira.ojo);
                let fuera = largo(resta(hasta, por(mira.rayo, escalar(hasta, mira.rayo))));
                assert!(fuera < 0.01, "{blanco:?} {fuera}");
                // Uno arriba y dos abajo.
                assert!(sitios[0][1] > sitios[1][1] + 0.1);
                assert!((sitios[1][1] - sitios[2][1]).abs() < 0.01);
                vistos += 1;
            }
            assert!(vistos > 0, "{blanco:?}");
        }
    }

    #[test]
    fn el_tridente_acierta_con_los_tres_de_cerca_y_de_lejos() {
        for z in [3.5, 0.5] {
            let mut m = con_enemigo("", Tipo::Mecha, [5.5, z]);
            // Quieto: con lo que tarda en llegar, se podría apartar.
            let mut config = sin_municiones();
            config.clases[Tipo::Mecha as usize].lentitud = 100.0;
            m.enemigos = vec![Enemigo::new(Tipo::Mecha, [5.5, z], &config)];
            armar(&mut m, SIN_BOMBAS);
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            let tira = Ordenes {
                arma: Some(Arma::Tridente),
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &tira);
            while !m.disparos.is_empty() {
                m.avanzar(DT / 4.0, &Ordenes::default());
            }
            assert_eq!(
                m.enemigos[0].cuerpo.solido.quedan(),
                6 - 3 * m.config.ficha().dano,
                "{z}"
            );
        }
    }

    #[test]
    fn el_canon_vale_por_diez() {
        // El mecha cae con cuatro normales: diez de golpe lo eliminan.
        for (arma, queda) in [(Arma::Normal, 1), (Arma::Canon, 0)] {
            let mut m = con_enemigo("", Tipo::Mecha, [5.5, 2.5]);
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            m.avanzar(
                DT,
                &Ordenes {
                    arma: Some(arma),
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            pasar(&mut m, 0.4, Ordenes::default());
            assert_eq!(m.enemigos.len(), queda, "{arma:?}");
        }
    }

    #[test]
    fn los_trucos_quitan_el_dano_y_el_gasto() {
        let mut m = mundo("");
        // Sin truco pierde caras; con él, ni una.
        m.herir(3, [0.0, 1.0, 0.0]);
        assert_eq!(m.cuerpo.solido.quedan(), 17);
        m.config.sin_dano = true;
        for _ in 0..50 {
            m.herir(5, [0.0, 1.0, 0.0]);
        }
        assert!(m.cuerpo.solido.quedan() == 17 && m.vidas == 3);

        let mut m = mundo("");
        // Solo las que lleva la nave, que ya empiezan llenas.
        assert!(!m.arsenal.tiene(Arma::Tridente));
        assert_eq!(
            ARMAS.map(|a| m.arsenal.queda(a)),
            [5.0, 200.0, 100.0, 20.0, 5.0]
        );
        let mira = apunta(&m, [5.5, 40.0, 5.4]);
        let tira = |arma| Ordenes {
            arma: Some(arma),
            disparar: true,
            mira,
            ..Default::default()
        };
        // Las barras se gastan igual.
        pasar(&mut m, 1.5, tira(Arma::Canon));
        assert!((m.arsenal.queda(Arma::Canon) - 18.0).abs() < 0.05);
        m.config.sin_gasto = true;
        for arma in ARMAS {
            armar(
                &mut m,
                [
                    arma,
                    if arma == Arma::Normal {
                        Arma::Canon
                    } else {
                        Arma::Normal
                    },
                    if arma == Arma::Bombas {
                        Arma::Rapida
                    } else {
                        Arma::Bombas
                    },
                ],
            );
            let antes = m.arsenal.clone();
            assert!(m.arsenal.tiene(arma));
            m.disparos.clear();
            if arma == Arma::Bombas {
                pasar(&mut m, 8.5, tira(arma));
                let sueltas = |s: &&Suceso| s.sonido == Sonido::TiroBomba;
                assert_eq!(m.sucesos.iter().filter(sueltas).count(), 9);
                assert_eq!(m.arsenal.queda(arma), 5.0);
                continue;
            }
            pasar(&mut m, 3.0, tira(arma));
            assert_eq!(m.arsenal.queda(arma), antes.queda(arma));
            assert!(m.disparos.len() >= 3 && m.brillo() == 1.0, "{arma:?}");
        }
    }

    fn tira_bombas() -> Ordenes {
        Ordenes {
            arma: Some(Arma::Bombas),
            disparar: true,
            ..Default::default()
        }
    }

    #[test]
    fn salen_cinco_bombas_una_por_segundo_y_vuelven_una_cada_diez_segundos() {
        let mut m = parada(mundo(""));
        armar(&mut m, [Arma::Normal, Arma::Canon, Arma::Bombas]);
        let sueltas = |m: &Mundo| {
            let suya = |s: &&Suceso| s.sonido == Sonido::TiroBomba;
            m.sucesos.iter().filter(suya).count()
        };
        for i in 1..=5 {
            pasar(&mut m, if i == 1 { 0.5 } else { 1.0 }, tira_bombas());
            let queda = m.arsenal.queda(Arma::Bombas).round() as usize;
            assert_eq!((sueltas(&m), queda), (i, 5 - i));
        }
        // No quedan: no sale otra, pero siguen siendo el arma que se lleva.
        assert!(m.agotado() && m.arsenal.actual == Arma::Bombas);
        // Se recuperan aunque se lleve otra arma.
        let otra = Ordenes {
            arma: Some(Arma::Normal),
            ..Default::default()
        };
        pasar(&mut m, 9.8, otra);
        assert!(m.arsenal.agotada(Arma::Bombas));
        pasar(&mut m, 0.4, otra);
        assert!(!m.arsenal.agotada(Arma::Bombas));
        pasar(&mut m, 38.0, otra);
        assert!(m.arsenal.parte(Arma::Bombas, &m.config) < 1.0);
        pasar(&mut m, 2.0, otra);
        assert_eq!(m.arsenal.queda(Arma::Bombas), 5.0);
    }

    #[test]
    fn la_bomba_cae_donde_dice_el_visor() {
        for (mapa, alto, velocidad) in [
            ("", 9.0, [3.0, 0.0, -2.0]),
            ("", 1.0, [0.0; 3]),
            ("", 5.0, [-2.0, 3.0, 1.0]),
            ("1-11,3", 6.0, [0.0, -1.0, -3.0]),
        ] {
            let mut m = parada(mundo(mapa));
            m.cuerpo.poner([5.5, alto, 7.5]);
            m.nave.velocidad = velocidad;
            let (cae, tarda) = m.donde_caeria();
            m.bombas.push(m.bomba(false));
            let mut pasan = 0.0;
            while m.explosiones.is_empty() {
                m.mover_bombas(DT);
                pasan += DT;
            }
            assert!((pasan - tarda).abs() < 2.0 * DT, "{pasan} {tarda}");
            let [explosion] = &m.explosiones[..] else {
                panic!("no ha estallado");
            };
            assert!(largo(resta(explosion.sitio, cae)) < 0.12, "{mapa} {alto}");
        }
    }

    #[test]
    fn la_bomba_quita_cinco_placas_a_los_que_alcanza() {
        // Con la medida del tanque, llega a 1,86 huecos.
        let m = mundo("");
        assert!((m.alcance_de_bombas() - 1.86).abs() < 1e-3);
        let quedan = |mapa: &str, tipo, lejos: f32| {
            let mut m = con_enemigo(mapa, tipo, [5.5, 5.5]);
            let centro = m.enemigos[0].cuerpo.centro();
            m.estallar([5.5 - lejos, 0.05, 5.5], None);
            let quedan = (m.enemigos.first()).map(|e| e.cuerpo.solido.quedan());
            // Al que alcanza y sigue ahí lo pone sobre aviso.
            assert_eq!(centro[0], 5.5);
            quedan
        };
        for lejos in [0.0, 1.0, 1.8] {
            assert_eq!(quedan("", Tipo::Mecha, lejos), Some(1), "{lejos}");
        }
        assert_eq!(quedan("", Tipo::Mecha, 2.8), Some(6));
        // Detrás de un muro no llega.
        assert_eq!(quedan("5,1-11", Tipo::Mecha, 1.7), Some(6));

        // A varios a la vez, y a la nave no.
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 5.5]);
        for x in [4.4, 6.6, 9.5] {
            (m.enemigos).push(Enemigo::new(Tipo::Mecha, [x, 5.5], &m.config));
        }
        colocar(&mut m, [5.5, 6.5]);
        let placas = m.cuerpo.solido.quedan();
        m.estallar([5.5, 0.05, 5.5], None);
        let vida = |e: &Enemigo| e.cuerpo.solido.quedan();
        assert_eq!(
            m.enemigos.iter().map(vida).collect::<Vec<_>>(),
            [1, 1, 1, 6]
        );
        m.estallar([5.5, 0.05, 5.5], None);
        assert!(m.enemigos.len() == 1 && m.cuerpo.solido.quedan() == placas);
    }

    #[test]
    fn una_bomba_vale_por_cinco_impactos_en_una_torre_y_rompe_las_dianas() {
        let mut m = con_torres("", 31, 1, [15.5, 15.5]);
        let [x, _, z] = m.enemigos[0].cuerpo.suelo();
        m.estallar([x - 2.0, 0.1, z], None);
        assert!(m.enemigos[0].canon == Config::default().vida_canones);
        let total = m.enemigos[0].cuerpo.solido.total() * m.config.clases[3].dureza;
        assert!((m.enemigos[0].danado() - 5.0 / total as f32).abs() < 1e-3);

        let mut m = mundo("");
        m.dianas = vec![[5.5, 5.5], [6.0, 5.5], [9.5, 9.5]];
        let ayuda = ayuda(&m, Premio::Salud, [5.0, 5.5]);
        m.ayudas.push(ayuda);
        m.estallar([5.5, 0.05, 5.5], None);
        assert!(m.dianas == [[9.5, 9.5]] && m.ayudas[0].abierta);
    }

    #[test]
    fn suenan_los_disparos_los_impactos_y_las_explosiones() {
        let oido = |m: &mut Mundo| {
            let sonidos = m.sucesos.drain(..).map(|s| s.sonido);
            sonidos
                .filter(|s| ![Sonido::Alarma, Sonido::Motor, Sonido::PisaMecha].contains(s))
                .collect::<Vec<_>>()
        };
        // Cada arma, su disparo; el tridente, uno solo aunque salgan tres.
        for (arma, tiro) in [
            (Arma::Normal, Sonido::TiroNormal),
            (Arma::Rapida, Sonido::TiroRapido),
            (Arma::Tridente, Sonido::TiroTridente),
            (Arma::Canon, Sonido::TiroCanon),
        ] {
            let mut m = con_enemigo("", Tipo::Mecha, [5.5, 2.5]);
            if arma == Arma::Tridente {
                armar(&mut m, SIN_BOMBAS);
            }
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            m.avanzar(
                DT,
                &Ordenes {
                    arma: Some(arma),
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            assert_eq!(oido(&mut m), [tiro]);
            m.arsenal.actual = Arma::Normal;
            for _ in 0..30 {
                m.avanzar(DT, &Ordenes::default());
                m.sucesos.retain(|s| {
                    ![Sonido::Alarma, Sonido::Motor, Sonido::PisaMecha].contains(&s.sonido)
                });
                if !m.sucesos.is_empty() {
                    break;
                }
            }
            // El cañón lo elimina: suena la explosión, y no diez golpes.
            let da = if arma == Arma::Canon {
                Sonido::EstallaEnemigo
            } else {
                Sonido::HiereEnemigo
            };
            // Los tres del tridente pueden dar en el mismo instante.
            let mut suenan = oido(&mut m);
            suenan.dedup();
            assert_eq!(suenan, [da], "{arma:?}");
        }
        // Un disparo contra un muro.
        let mut m = mundo("1-11,3");
        let mira = apunta(&m, [5.5, 0.5, 2.5]);
        m.avanzar(
            DT,
            &Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            },
        );
        pasar(&mut m, 0.5, Ordenes::default());
        // Uno por cada cañón.
        let choques = [Sonido::TiroNormal, Sonido::Choque, Sonido::Choque];
        assert_eq!(oido(&mut m), choques);
        // Los golpes propios, y el que elimina.
        m.herir(20, [0.0, 1.0, 0.0]);
        m.herir(1, [0.0, 1.0, 0.0]);
        assert_eq!(oido(&mut m), [Sonido::HierePropio, Sonido::EstallaPropio]);
        // Los de un enemigo.
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 2.5]);
        pasar(&mut m, 1.5, Ordenes::default());
        let mut suenan = oido(&mut m);
        // Da vueltas por ahí, y puede rozar la nave.
        suenan.retain(|s| ![Sonido::PisaMecha, Sonido::Choque].contains(s));
        assert_eq!(suenan, [Sonido::TiroMecha, Sonido::HierePropio]);
    }

    #[test]
    fn al_descubrir_al_jugador_da_la_alarma_una_sola_vez() {
        let alarmas = |m: &mut Mundo| {
            let suenan = m.sucesos.drain(..).filter(|s| s.sonido == Sonido::Alarma);
            suenan.count()
        };
        for tipo in de_suelo() {
            let mut m = con_enemigo("", tipo, [5.5, 1.5]);
            m.config.sin_dano = true;
            pasar(&mut m, 1.0, Ordenes::default());
            let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
            assert_eq!(senal(&m), Some(Senal::Descubre));
            assert_eq!(alarmas(&mut m), 1);
            // Mientras lo ve, y si lo pierde un instante, no vuelve a hacerlo.
            pasar(&mut m, 2.0, Ordenes::default());
            m.enemigos[0].ve = false;
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(alarmas(&mut m), 0, "{tipo:?}");
            assert_eq!(senal(&m), Some(Senal::Ataca));
            // Con el escudo lo pierde: lo busca cinco segundos.
            m.escudo = 100.0;
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Busca));
            pasar(&mut m, 3.9, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Busca));
            pasar(&mut m, 0.3, Ordenes::default());
            assert_eq!(senal(&m), None);
            assert_eq!(alarmas(&mut m), 0);
            m.escudo = 0.0;
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 1.5], &m.config)];
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(alarmas(&mut m), 1);
            // Si se olvida de él y lo encuentra otra vez, sí.
            m.enemigos[0].olvidar();
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(alarmas(&mut m), 1, "{tipo:?}");
        }
        // Sin verlo, nada.
        let mut m = con_enemigo("1-11,3", Tipo::Mecha, [5.5, 1.5]);
        pasar(&mut m, 2.0, Ordenes::default());
        assert!(alarmas(&mut m) == 0 && m.enemigos[0].atencion.senal().is_none());
    }

    #[test]
    fn todos_pasan_por_encima_de_los_obstaculos_a_su_velocidad() {
        // Una fila de obstáculos de lado a lado: para llegar hay que subirse a ella.
        let mapa = (1..=11).map(|c| format!("o{c},5 ")).collect::<String>();
        for tipo in de_suelo() {
            let mut m = mundo(&mapa);
            colocar(&mut m, [5.5, 8.5]);
            // El mecha solo cruza si su zona llega al otro lado.
            let config = Config {
                zona_tanques: 20.0,
                ..Config::default().sin_escudos()
            };
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 2.5], &config)];
            let mut lejos: f32 = 0.0;
            for _ in 0..(6.0 / DT) as usize {
                m.avanzar(DT, &Ordenes::default());
                m.cuerpo.solido.recuperar();
                colocar(&mut m, [5.5, 8.5]);
                lejos = lejos.max(m.enemigos[0].cuerpo.sitio[1]);
            }
            assert!(lejos > 5.4, "{tipo:?} {lejos}");
        }
    }

    #[test]
    fn el_aerodeslizador_huye_si_le_disparan_y_se_esconde_hasta_que_se_le_pasa() {
        // Ve al jugador, y tiene un muro cerca para esconderse.
        let mut m = con_enemigo("2-4,3", Tipo::Aerodeslizador, [5.5, 1.5]);
        m.config.sin_dano = true;
        pasar(&mut m, 0.2, Ordenes::default());
        assert!(m.enemigos[0].ve);
        acertar(&mut m);
        let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
        // Huye sin responder, más deprisa que cuando persigue.
        let mut rapidez = 0f32;
        for _ in 0..60 {
            let antes = m.enemigos[0].cuerpo.sitio;
            m.avanzar(DT, &Ordenes::default());
            rapidez = rapidez.max(separacion(antes, m.enemigos[0].cuerpo.sitio) / DT);
        }
        assert!(rapidez > 3.1 && rapidez < 3.9, "{rapidez}");
        assert_eq!(senal(&m), Some(Senal::Alerta));
        pasar(&mut m, 5.0, Ordenes::default());
        let sitio = m.enemigos[0].cuerpo.sitio;
        assert!(!m.enemigos[0].ve && !m.sucesos.iter().any(|s| s.sonido.de_enemigo()));
        // De ahí no sale hasta que se le pasa.
        pasar(&mut m, 14.0, Ordenes::default());
        assert_eq!(m.enemigos[0].cuerpo.sitio, sitio);
        pasar(&mut m, 5.0, Ordenes::default());
        assert_ne!(m.enemigos[0].cuerpo.sitio, sitio);
    }

    #[test]
    fn el_aerodeslizador_hostigado_dispara_una_vez_y_sigue_huyendo() {
        // Sin escondite: solo puede alejarse.
        let mut m = con_enemigo("", Tipo::Aerodeslizador, [5.5, 2.5]);
        m.config.sin_dano = true;
        let tiros = |m: &Mundo| {
            let suyos = m.sucesos.iter().filter(|s| s.sonido.de_enemigo());
            suyos.count()
        };
        pasar(&mut m, 0.2, Ordenes::default());
        acertar(&mut m);
        pasar(&mut m, 4.0, Ordenes::default());
        assert!(m.enemigos[0].ve);
        assert_eq!(tiros(&m), 0);
        let lejos = separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio);
        assert!(lejos > 4.0, "{lejos}");
        // Le vuelve a dar mientras huye.
        let origen = m.centro();
        m.enemigos[0].recibir(origen, 20.0);
        pasar(&mut m, 1.5, Ordenes::default());
        assert_eq!(tiros(&m), 1);
        assert!(m.frenado().is_some());
        pasar(&mut m, 5.0, Ordenes::default());
        assert_eq!(tiros(&m), 1);
        assert!(separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio) > 4.0);
    }

    #[test]
    fn al_tocar_el_suelo_da_un_golpe_y_raspa_echando_chispas_por_donde_toca() {
        // Lo que suena en un rato: golpes y raspados.
        fn oye(m: &mut Mundo, segundos: f32, alza: f32) -> [usize; 2] {
            m.sucesos.clear();
            let ordenes = Ordenes {
                alza,
                ..Default::default()
            };
            pasar(m, segundos, ordenes);
            [Sonido::Golpe, Sonido::Raspado]
                .map(|s| m.sucesos.iter().filter(|x| x.sonido == s).count())
        }
        let mut m = en_vuelo("");
        // En el aire, nada, ni pegada al techo.
        assert_eq!(oye(&mut m, 0.3, 0.0), [0, 0]);
        assert_eq!(oye(&mut m, 0.3, 0.3), [0, 0]);
        assert!(m.particulas.is_empty());
        let [x, _, z] = m.centro();
        m.cuerpo.poner([x, 1.2, z]);
        // De refilón contra el suelo: un solo golpe, y luego raspa. No le hace daño.
        let vida = m.vida;
        let mut suenan = [0, 0];
        for _ in 0..120 {
            let suyos = oye(&mut m, DT, -0.35);
            suenan = [0, 1].map(|i| suenan[i] + suyos[i]);
            if suenan[0] > 0 {
                break;
            }
        }
        assert_eq!(suenan, [1, 0]);
        assert!(!m.particulas.is_empty());
        let suelo = m.centro()[1] - CASCO;
        for p in &m.particulas {
            let sitio = resta(p.sitio, m.centro());
            assert!(
                p.sitio[1] < suelo + 0.45 && largo(sitio) < 0.95,
                "{sitio:?}"
            );
        }
        let [golpes, raspados] = oye(&mut m, 0.7, -0.2);
        assert!(
            golpes == 0 && (2..=4).contains(&raspados),
            "{golpes} {raspados}"
        );
        assert_eq!(m.vida, vida);
        // Al levantarse deja de sonar.
        oye(&mut m, 0.3, 0.6);
        assert_eq!(oye(&mut m, 0.2, 0.6), [0, 0]);
    }

    #[test]
    fn el_turbo_dobla_lo_mas_que_corre_cada_nave_y_se_acaba() {
        for modelo in crate::nave::MODELOS {
            let mut m = en_vuelo(&format!("nave = {modelo:?}"));
            let tope = DEPRISA * m.velocidad;
            let ordenes = |turbo, gas| Ordenes {
                turbo,
                mover: [0.0, gas],
                ..Default::default()
            };
            pasar(&mut m, 1.0, ordenes(true, 1.0));
            assert!((m.nave.empuje(tope) - 2.0).abs() < 0.03, "{modelo:?}");
            // Sus disparos le sacan lo mismo que sin turbo.
            m.disparos.clear();
            let tira = Ordenes {
                disparar: true,
                mira: apunta(&m, suma(m.centro(), por(m.nave.frente(), 30.0))),
                ..ordenes(true, 1.0)
            };
            m.avanzar(DT, &tira);
            let saca = m.disparos[0].rapidez - m.nave.empuje(1.0);
            assert!(saca > VELOCIDAD_DISPARO - tope - 0.1, "{modelo:?} {saca}");
            // Al soltarlo vuelve a lo de antes, y se recarga.
            let queda = m.turbo.parte(&m.config);
            pasar(&mut m, 1.0, ordenes(false, 0.0));
            assert!(m.nave.empuje(tope) < 1.0 && m.turbo.parte(&m.config) > queda);
            // Con él apretado sin parar se acaba.
            pasar(&mut m, 6.0, ordenes(true, 0.0));
            assert!(m.nave.empuje(tope) < 0.7, "{modelo:?}");
        }
    }

    #[test]
    fn sin_chispas_no_salta_ninguna_pero_suena() {
        let mut m = en_vuelo("");
        m.config.ficha_mut().chispas_choque = 0.0;
        let [x, _, z] = m.centro();
        m.cuerpo.poner([x, 1.2, z]);
        let ordenes = Ordenes {
            alza: -0.35,
            ..Default::default()
        };
        pasar(&mut m, 1.5, ordenes);
        assert!(m.particulas.is_empty());
        assert!(m.sucesos.iter().any(|s| s.sonido == Sonido::Golpe));
    }

    #[test]
    fn la_nave_deja_la_estela_en_el_aire_y_no_en_el_suelo() {
        let mut m = en_vuelo("");
        pasar(&mut m, 0.5, Ordenes::default());
        for cual in 0..2 {
            let hilo: Vec<_> = m.estela.hilo(cual).collect();
            assert!(hilo.len() > 5);
            assert!(hilo.iter().all(|(p, _)| p[1] > 1.0));
        }
        m.llevar(DT, [5.0, 9.0, 5.0], [0.0; 3], 1.0, &Pose::default());
        assert!(m.estela.hilo(0).count() < 2);
    }

    #[test]
    fn los_enemigos_dejan_en_el_suelo_una_estela_de_su_color() {
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 0.8]);
        let color = m.enemigos[0].color.to_be_bytes();
        pasar(&mut m, 0.5, Ordenes::default());
        // La luz que hay en un sitio, de 0 a 255.
        let hay = |m: &Mundo, sitio: [f32; 2]| {
            let v = m.huella_enemigos.ventana();
            let d = m.config.cuadritos as f32;
            let [x, z] = [0, 1].map(|i| ((sitio[i] * d) as usize).checked_sub(v.desde[i]));
            let (Some(x), Some(z)) = (x, z) else { return 0 };
            if x >= v.lados[0] || z >= v.lados[1] {
                return 0;
            }
            let punto = &v.datos[(z * v.lados[0] + x) * 4..][..4];
            assert!(punto[3] == 0 || punto[..3] == color[1..]);
            punto[3]
        };
        let sitio = m.enemigos[0].cuerpo.sitio;
        assert!(hay(&m, sitio) > 220);
        // Al irse se apaga poco a poco.
        m.enemigos.clear();
        let mut antes = hay(&m, sitio);
        for _ in 0..6 {
            pasar(&mut m, 0.25, Ordenes::default());
            assert!(hay(&m, sitio) < antes);
            antes = hay(&m, sitio);
        }
        assert!(antes > 0);
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!(hay(&m, sitio), 0);
    }

    #[test]
    fn solo_disparan_dos_aerodeslizadores_a_la_vez_sin_quitar_el_turno_a_los_demas() {
        let mut m = mundo("");
        m.config.sin_dano = true;
        let sitios = [[5.5, 2.5], [2.5, 5.5], [8.5, 5.5], [5.5, 9.0], [2.5, 2.5]];
        for (i, sitio) in sitios.into_iter().enumerate() {
            for (tipo, color, z) in [(Tipo::Aerodeslizador, 100, 0.0), (Tipo::Mecha, 0, 0.8)] {
                let mut e = Enemigo::new(tipo, [sitio[0], sitio[1] + z], &m.config);
                e.color = color + i as u32;
                m.enemigos.push(e);
            }
        }
        m.total_enemigos = m.enemigos.len();
        let mut colores = std::collections::BTreeSet::new();
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            // Recién disparado es cuando menos brilla. Un tiro a bocajarro no se llega a ver.
            let acaban = m.enemigos.iter().filter(|e| e.brillo() < 0.251);
            colores.extend(acaban.map(|e| (e.color, e.tipo.frena())));
        }
        let frenan = colores.iter().filter(|c| c.1).count();
        assert_eq!((frenan, colores.len()), (2, 4), "{colores:?}");
        assert!(colores.iter().all(|c| c.1 == (c.0 >= 100)));
        assert!(m.frenado().is_none_or(|f| f.1 <= 10.5));
    }

    #[test]
    fn el_mecha_se_acerca_al_que_ve_en_su_zona_y_le_dispara() {
        for sitio in [[5.5, 0.5], [0.5, 5.5], [9.5, 9.5]] {
            let mut m = con_enemigo("", Tipo::Mecha, sitio);
            let mut cerca = f32::MAX;
            for _ in 0..180 {
                m.avanzar(DT, &Ordenes::default());
                cerca = cerca.min(separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio));
            }
            assert!(cerca < 2.6, "{sitio:?} {cerca}");
            assert!(m.sucesos.iter().any(|s| s.sonido.de_enemigo()));
        }
    }

    #[test]
    fn el_mecha_anda_sin_que_le_resbalen_los_pies() {
        MECHAS.into_iter().for_each(anda_sin_resbalar);
    }

    fn anda_sin_resbalar(tipo: Tipo) {
        let mut m = mundo("");
        m.enemigos = vec![Enemigo::new(tipo, [5.5, 2.5], &solo_anda())];
        m.total_enemigos = 1;
        m.config.sin_dano = true;
        m.escudo = 100.0;
        let (mut bien, mut anda, mut pasos) = (0, 0, 0);
        let mut antes: Option<([[f32; 3]; 2], [f32; 2])> = None;
        let (mut quietos, mut resbala) = (0, 0f32);
        let mut alza = Vec::new();
        for _ in 0..1200 {
            m.avanzar(DT, &Ordenes::default());
            let cuerpo = &m.enemigos[0].cuerpo;
            assert_eq!(cuerpo.pies, 0.0);
            let mecha = cuerpo.mecha.as_ref().unwrap();
            let pies = [0, 1].map(|i| mecha.huesos()[crate::mecha::piezas::PIE + i].1);
            // Nunca se meten en el suelo, y siempre hay uno pisando.
            assert!(pies.iter().all(|p| p[1] > 0.06), "{pies:?}");
            alza.push(pies[0][1].min(pies[1][1]));
            if let Some((suyos, sitio)) = antes {
                let mueve = [0, 1].map(|i| largo(resta(pies[i], suyos[i])));
                quietos += (mueve[0].min(mueve[1]) < 0.004) as usize;
                resbala = resbala.max(mueve[0].min(mueve[1]));
                let paso = [cuerpo.sitio[0] - sitio[0], cuerpo.sitio[1] - sitio[1]];
                let largo = paso[0].hypot(paso[1]);
                if largo > 0.5 * DT {
                    let [x, _, z] = mecha.frente();
                    anda += 1;
                    // De frente o, si se aleja de quien ve, hacia atrás.
                    bien += ((x * paso[0] + z * paso[1]).abs() > 0.9 * largo) as usize;
                }
            }
            antes = Some((pies, cuerpo.sitio));
            pasos += m
                .sucesos
                .iter()
                .filter(|s| s.sonido == Sonido::PisaMecha)
                .count();
            m.sucesos.clear();
        }
        assert!(
            anda > 600 && bien * 10 > anda * 6,
            "{tipo:?} {bien} de {anda}"
        );
        alza.sort_by(f32::total_cmp);
        // El que pisa solo levanta un poco el talón, y pocas veces.
        let suela = alza[0];
        let casi = if tipo == Tipo::Ligero { 0.06 } else { 0.04 };
        assert!(alza[1080] < suela + casi && alza[1199] < suela + 0.13);
        // Al ligero, que corre más, alguna vez se le va un poco, y al bípedo, que tiene las patas cortas, casi nada.
        let tope = match tipo {
            Tipo::Ligero => 0.12,
            Tipo::Bipedo => 0.07,
            _ => 0.05,
        };
        assert!(
            quietos > 980 && resbala < tope,
            "{tipo:?} {quietos} {resbala}"
        );
        // Entre dos y seis pasos por segundo; el ligero, hasta siete.
        let muchos = if tipo == Tipo::Ligero { 140 } else { 120 };
        assert!((40..=muchos).contains(&pasos), "{pasos}");
    }

    #[test]
    fn el_mecha_usa_la_municion_que_le_conviene_y_avisa_con_su_color() {
        let mut m = mundo("");
        m.config = m.config.clone().con_ficha(|f| f.escudo = 10);
        let config = solo_anda();
        m.enemigos = vec![Enemigo::new(Tipo::Mecha, [5.5, 1.5], &config)];
        m.total_enemigos = 1;
        m.config.sin_dano = true;
        let mut salen = Vec::new();
        for (escudo, frenada) in [(true, false), (false, false), (false, true)] {
            let mut avisa = None;
            m.disparos.clear();
            for _ in 0..20_000 {
                m.barrera = if escudo { 10.0 } else { 0.0 };
                m.freno = Freno::default();
                if frenada {
                    m.freno.otro([30.0, 3.5]);
                }
                m.avanzar(DT, &Ordenes::default());
                let e = &m.enemigos[0];
                if let Some(d) = m.disparos.last() {
                    let sale = largo(resta(d.sitio, e.boca()));
                    // Si lo tiene pegado, sale del cuerpo.
                    let pegado = separacion(e.cuerpo.sitio, m.cuerpo.sitio) < 1.6;
                    assert!(sale < 0.45 || pegado, "{sale}");
                    assert_eq!(avisa, Some(d.color));
                    salen.push((d.rompe > 0, d.frena, d.dano));
                    break;
                }
                avisa = e.cuerpo.mecha.as_ref().unwrap().carga.or(avisa);
            }
        }
        let bien = [
            (true, false, Some(0)),
            (false, true, Some(0)),
            (false, false, Some(1)),
        ];
        assert_eq!(salen, bien);
    }

    #[test]
    fn los_tanques_bipedos_alternan_el_canon_con_la_rafaga_y_gastan_el_escudo() {
        for tipo in [Tipo::Bipedo, Tipo::Acorazado] {
            let config = solo_anda();
            let suya = &config.clases[tipo as usize];
            let (tiros, espera, ritmo) = (suya.rafaga, suya.espera, suya.ritmo);
            let mut m = mundo("");
            m.config = m.config.clone().con_ficha(|f| f.escudo = 10);
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 1.5], &config)];
            m.total_enemigos = 1;
            m.config.sin_dano = true;
            // Cuándo sale cada uno, lo que hace, y si sale por la boca de la ráfaga.
            let mut salen: Vec<(f32, Option<usize>, usize, bool)> = Vec::new();
            for i in 0..(40.0 / DT) as usize {
                // Hasta el segundo 15 tiene el escudo.
                let r = i as f32 * DT;
                m.barrera = if r < 15.0 { 10.0 } else { 0.0 };
                // Lejos: si lo tuviera pegado, le daría en cuanto saliera.
                m.cuerpo.poner([5.5, 5.0, 9.5]);
                m.disparos.clear();
                m.avanzar(DT, &Ordenes::default());
                let c = &m.enemigos[0].cuerpo;
                for d in &m.disparos {
                    let [a, b] = [c.boca_de_rafaga(), c.boca()].map(|p| largo(resta(d.sitio, p)));
                    salen.push((r, d.dano, d.rompe, a < b));
                }
            }
            let corte = salen.partition_point(|s| s.0 < 15.0);
            let (con, sin) = salen.split_at(corte);
            assert!(con.len() > 2 && con.iter().all(|s| s.2 > 0), "{con:?}");
            assert!(sin.len() > 2 * tiros && sin.iter().all(|s| s.2 == 0));
            let [_, rapida, _, canon] = suya.danos;
            for (i, s) in sin.iter().enumerate() {
                let de_rafaga = i % (tiros + 1) > 0;
                let dano = if de_rafaga { rapida } else { canon };
                assert_eq!((s.1, s.3), (Some(dano), de_rafaga), "{tipo:?} {i}");
                if i > 0 {
                    let pasa = s.0 - sin[i - 1].0;
                    let toca = if i % (tiros + 1) > 1 { ritmo } else { espera };
                    assert!(pasa > toca - 0.02, "{tipo:?} {i} {pasa}");
                }
            }
        }
    }

    #[test]
    fn el_mecha_trepa_hasta_la_azotea_y_mientras_no_dispara() {
        trepa_sin_disparar(Tipo::Mecha, 2.0..6.0);
        // El ligero, bastante más deprisa.
        trepa_sin_disparar(Tipo::Ligero, 1.0..3.6);
        trepa_sin_disparar(Tipo::Bipedo, 2.0..7.0);
    }

    fn trepa_sin_disparar(tipo: Tipo, tarda: std::ops::Range<f32>) {
        // Un edificio en medio, y la nave volando por encima.
        let mut m = con_mecha(tipo, "4-8,3-5", [5.5, 6.5]);
        let alto = m.config.altura_muros;
        let (mut trepa, mut arriba) = (0, false);
        let mut antes = 0.0;
        for _ in 0..(40.0 / DT) as usize {
            m.cuerpo.poner([5.5, 9.0, 9.5]);
            let tiros = m.disparos.len();
            m.avanzar(DT, &Ordenes::default());
            let e = &m.enemigos[0];
            let [x, y, z] = e.cuerpo.centro();
            assert!(!m.tablero.choca([x, y, z]), "{:?}", [x, y, z]);
            if e.trepa() {
                trepa += 1;
                assert!(e.cuerpo.pies >= antes, "no baja");
                assert!(m.disparos.len() <= tiros, "dispara agarrado");
            }
            antes = e.cuerpo.pies;
            arriba |= !e.trepa() && e.cuerpo.pies == alto;
            if arriba {
                break;
            }
        }
        assert!(arriba, "no ha subido");
        let segundos = trepa as f32 * DT;
        assert!(tarda.contains(&segundos), "{tipo:?} {segundos}");
    }

    #[test]
    fn el_mecha_salta_y_cae_de_pie_donde_cabe() {
        salta_y_cae_de_pie(Tipo::Mecha, 2.0..7.5);
        salta_y_cae_de_pie(Tipo::Ligero, 2.0..9.5);
        salta_y_cae_de_pie(Tipo::Bipedo, 2.0..7.5);
    }

    fn salta_y_cae_de_pie(tipo: Tipo, salta: std::ops::Range<f32>) {
        let mut m = con_mecha(tipo, "1-3,3-9 7-11,3-9", [5.5, 2.0]);
        let (mut saltos, mut cae, mut lejos) = (0, 0, 0f32);
        let mut sale = [0.0; 2];
        for i in 0..(120.0 / DT) as usize {
            // Unas veces por arriba y otras a ras de suelo.
            let y = if i / 1200 % 2 == 0 { 9.0 } else { 0.8 };
            m.cuerpo.poner([5.5, y, 6.0]);
            m.sucesos.clear();
            m.avanzar(DT, &Ordenes::default());
            let e = &m.enemigos[0];
            let centro = e.cuerpo.centro();
            assert!(!m.tablero.choca(centro), "{centro:?}");
            assert!(m.tablero.tope(e.cuerpo.sitio, 0.05).is_finite());
            let suena = |s| m.sucesos.iter().any(|x| x.sonido == s);
            if suena(Sonido::SaltaMecha) {
                saltos += 1;
                sale = e.cuerpo.sitio;
            }
            if suena(Sonido::CaeMecha) {
                cae += 1;
                lejos = lejos.max(separacion(sale, e.cuerpo.sitio));
                let suelo = m.tablero.tope(e.cuerpo.sitio, CUERPO);
                assert_eq!(e.cuerpo.pies, suelo);
            }
        }
        assert!(saltos >= 5 && cae + 1 >= saltos, "{saltos} {cae}");
        assert!(salta.contains(&lejos), "{tipo:?} {lejos}");
    }

    #[test]
    fn el_mecha_ligero_es_mas_rapido_ve_mas_lejos_y_hace_menos_dano() {
        let c = Config::default();
        let dos = [Tipo::Mecha, Tipo::Ligero];
        let [pesado, ligero] = dos.map(|t| &c.clases[t as usize]);
        assert!(ligero.lentitud < pesado.lentitud - 30.0);
        assert!((ligero.vision - 1.3 * pesado.vision).abs() < 1e-3);
        // El mismo disparo hace un 40 % menos, a la vida y al escudo, y se nota aunque el daño sea entero.
        for barrera in [0.0, 50.0] {
            let quita = dos.map(|tipo| {
                let mut m = mundo("");
                let e = Enemigo::new(tipo, [5.5, 2.5], &c);
                (m.vida, m.barrera, m.escudo) = (50, barrera, 0.0);
                m.mella = 0.0;
                let antes = m.vida as f32 + m.barrera;
                for _ in 0..10 {
                    let golpe = 2.0 * e.fuerza;
                    match barrera > 0.0 {
                        true => m.desgastar(golpe, ARRIBA),
                        false => m.herir_con(golpe, ARRIBA),
                    }
                    m.escudo = 0.0;
                }
                antes - m.vida as f32 - m.barrera
            });
            assert!((quita[0] - 20.0).abs() < 1e-3, "{quita:?}");
            assert!((quita[1] - 12.0).abs() < 1.0, "{quita:?}");
        }
    }

    #[test]
    fn el_mecha_no_da_tirones() {
        MECHAS.into_iter().for_each(no_da_tirones);
    }

    fn no_da_tirones(tipo: Tipo) {
        // Ningún hueso recorre de golpe más de lo que puede en un fotograma.
        let mut m = con_mecha(tipo, "4-8,3-5", [5.5, 6.5]);
        let mut antes: Option<Vec<V3>> = None;
        let mut mayor = (0f32, 0, 0.0);
        for i in 0..(60.0 / DT) as usize {
            m.cuerpo
                .poner([5.5, if i / 1500 % 2 == 0 { 9.0 } else { 0.8 }, 9.5]);
            m.avanzar(DT, &Ordenes::default());
            let huesos = m.enemigos[0].cuerpo.mecha.as_ref().unwrap().huesos();
            let sitios: Vec<_> = huesos.iter().map(|h| h.1).collect();
            assert!(sitios.iter().flatten().all(|n| n.is_finite()));
            if let Some(antes) = &antes {
                for (cual, (a, b)) in antes.iter().zip(&sitios).enumerate() {
                    let d = largo(resta(*b, *a));
                    if d > mayor.0 {
                        mayor = (d, cual, i as f32 * DT);
                    }
                }
            }
            antes = Some(sitios);
        }
        // Al saltar va a unos ocho huecos por segundo. El ligero corre y trepa casi el doble de rápido que el otro.
        let tope = if tipo == Tipo::Ligero { 0.8 } else { 0.4 };
        assert!(mayor.0 < tope, "{tipo:?} {mayor:?}");
    }

    #[test]
    fn el_aerodeslizador_sigue_a_la_nave_se_para_en_el_aire_y_le_dispara_por_su_canon() {
        for modelo in crate::aerodeslizador::MODELOS {
            let config = Config {
                modelo_aerodeslizadores: modelo,
                ..Config::default().sin_escudos()
            };
            let mut m = mundo("");
            m.enemigos = vec![Enemigo::new(Tipo::Aerodeslizador, [5.5, 0.8], &config)];
            m.total_enemigos = 1;
            m.config.sin_dano = true;
            let [x, _, z] = m.centro();
            m.cuerpo.poner([x, 4.0, z]);
            let (mut tiros, mut cerca) = (0, f32::MAX);
            for _ in 0..(10.0 / DT) as usize {
                m.avanzar(DT, &Ordenes::default());
                let e = &m.enemigos[0];
                cerca = cerca.min(separacion(e.cuerpo.sitio, m.cuerpo.sitio));
                if e.brillo() < 0.251 {
                    tiros += 1;
                    let sale = m.disparos.last().unwrap();
                    assert!(largo(resta(sale.sitio, e.boca())) < 0.4);
                    // Uno la frena, y mientras le dura, el siguiente es del arma que hace daño.
                    assert_eq!(sale.frena, tiros % 2 == 1);
                    assert_eq!(sale.dano, Some(!sale.frena as usize));
                }
            }
            assert!((2..=4).contains(&tiros), "{modelo:?} {tiros}");
            assert!(cerca > 2.0 && cerca < 2.6, "{cerca}");
            let [x, y, z] = m.enemigos[0].cuerpo.centro();
            assert!((y - 4.0).abs() < 0.3, "{y}");
            // Ahí se queda, y entonces no zumba.
            m.sucesos.clear();
            pasar(&mut m, 2.0, Ordenes::default());
            let [x2, _, z2] = m.enemigos[0].cuerpo.centro();
            assert!((x2 - x).hypot(z2 - z) < 0.05);
            assert!(!m.sucesos.iter().any(|s| s.sonido == Sonido::Levita));
        }
    }

    /// Un nivel de verdad, con la nave yendo y viniendo a lo largo entre los edificios. Devuelve los disparos
    /// de los enemigos, lo que andan por segundo, los que se quedan parados un segundo entero y los que están
    /// demasiado cerca de la nave, de cada cien.
    fn volar_entre_ellos(nivel: usize, segundos: usize) -> [f32; 4] {
        let mapa = std::fs::read_to_string(format!("levels/default/mapa{nivel}.txt")).unwrap();
        let niveles = Config::leer("plantilla = m", &[], |_| Ok(mapa.clone())).unwrap();
        let (mut config, mapa) = niveles.into_iter().next().unwrap();
        config.ficha_mut().proteccion = 0.0;
        config.sin_dano = true;
        let tablero = Tablero::new(&config, mapa.as_deref()).unwrap();
        let mut m = Mundo::new(&config, tablero);
        let ligeros = |m: &Mundo| -> Vec<(Tipo, V3)> {
            (m.enemigos.iter().filter(|e| !e.tipo.vigila()))
                .map(|e| (e.tipo, e.cuerpo.centro()))
                .collect()
        };
        let (mut tiros, mut anda, mut parados, mut cerca) = (0, 0.0, 0, 0);
        let (mut total, mut arrimados, mut parejas) = (0, 0, 0);
        for s in 0..segundos {
            let antes = ligeros(&m);
            for paso in 0..60 {
                let r = s as f32 + paso as f32 * DT;
                // A unos 5 huecos por segundo.
                let z = 40.0 - 33.0 * (r * 0.15).cos();
                m.cuerpo.poner([10.0 + 3.0 * (r * 0.4).sin(), 7.0, z]);
                // Mirando al que tiene más cerca de los que ve.
                let yo = m.centro();
                let falta = |e: &Enemigo| largo(resta(e.cuerpo.centro(), yo));
                let vistos = m.enemigos.iter().filter(|e| e.ve && !e.tipo.vigila());
                if let Some(e) = vistos.min_by(|a, b| falta(a).total_cmp(&falta(b))) {
                    let [x, y, z] = resta(e.cuerpo.centro(), yo);
                    (m.nave.rumbo, m.nave.alza) = (x.atan2(-z), y.atan2(x.hypot(z)));
                }
                m.mover_enemigos(DT);
                tiros += m.disparos.len();
                m.disparos.clear();
            }
            let ahora = ligeros(&m);
            for (i, (tipo, a)) in ahora.iter().enumerate() {
                for (otro, b) in &ahora[..i] {
                    let (d, minimo) = (largo(resta(*a, *b)), m.separados(*tipo, otro.largo()));
                    // A un mecha que salta o que sube a una azotea se le puede cruzar alguien.
                    let salta = tipo.es_mecha() || otro.es_mecha();
                    arrimados += usize::from(salta && d < 0.98 * minimo);
                    parejas += 1;
                    assert!(
                        d > if salta { 0.5 } else { 0.98 } * minimo,
                        "{nivel} {s} {tipo:?} {otro:?} {d} {minimo}"
                    );
                }
                let lleva = largo(resta(*a, antes[i].1));
                anda += lleva;
                parados += usize::from(lleva < 0.05);
                let suyo = 0.95 * m.separados(*tipo, 2.0 * TAMANO);
                cerca += usize::from(largo(resta(*a, m.centro())) < suyo);
            }
            total += ahora.len();
        }
        assert!(arrimados * 100 < parejas, "{arrimados} de {parejas}");
        let de_cien = |n: usize| 100.0 * n as f32 / total as f32;
        [
            tiros as f32,
            anda / total as f32,
            de_cien(parados),
            de_cien(cerca),
        ]
    }

    #[test]
    fn los_enemigos_guardan_las_distancias_y_siguen_luchando() {
        for nivel in [1, 11] {
            let [tiros, anda, parados, cerca] = volar_entre_ellos(nivel, 12);
            println!(
                "nivel {nivel}: {tiros} tiros, {anda} por s, {parados} % parados, {cerca} % cerca"
            );
            assert!(anda > 1.0, "{nivel} {anda}");
            assert!(parados < 25.0 && cerca < 3.0, "{nivel} {parados} {cerca}");
        }
    }

    #[test]
    fn a_esa_distancia_todos_siguen_disparando() {
        for tipo in de_suelo().chain([Tipo::Caza]) {
            let config = Config {
                columnas: 30,
                filas: 30,
                ..Config::default().sin_escudos().sin_proteccion()
            }
            .sin_enemigos();
            let tablero = Tablero::new(&config, Some("")).unwrap();
            let mut m = parada(Mundo::new(&config, tablero));
            m.config.sin_dano = true;
            m.enemigos = vec![Enemigo::new(tipo, [15.5, 8.5], &config)];
            colocar(&mut m, [15.5, 17.5]);
            let (mut tiros, mut cerca) = (0, f32::MAX);
            // Un minuto: en medio, uno de cada cuatrocientos cazas dispara una sola vez.
            for _ in 0..(60.0 / DT) as usize {
                m.sucesos.clear();
                m.avanzar(DT, &Ordenes::default());
                tiros += m.sucesos.iter().filter(|s| s.sonido.de_enemigo()).count();
                cerca = cerca.min(largo(resta(m.enemigos[0].cuerpo.centro(), m.centro())));
            }
            assert!(tiros >= 2, "{tipo:?} {tiros}");
            assert!(
                cerca > 0.94 * m.separados(tipo, 2.0 * TAMANO),
                "{tipo:?} {cerca}"
            );
        }
    }

    #[test]
    fn el_enemigo_al_que_se_acerca_la_nave_se_aparta() {
        for tipo in de_suelo().chain([Tipo::Caza]) {
            let config = Config {
                columnas: 30,
                filas: 30,
                ..Config::default().sin_escudos().sin_proteccion()
            }
            .sin_enemigos();
            let tablero = Tablero::new(&config, Some("")).unwrap();
            let mut m = parada(Mundo::new(&config, tablero));
            m.config.sin_dano = true;
            let mut e = Enemigo::new(tipo, [15.5, 15.5], &config);
            if tipo == Tipo::Caza {
                e.cuerpo.poner([15.5, 3.0, 15.5]);
            }
            m.enemigos = vec![e];
            colocar(&mut m, [15.5, 17.5]);
            pasar(&mut m, 4.0, Ordenes::default());
            let queda = largo(resta(m.enemigos[0].cuerpo.centro(), m.centro()));
            let minimo = m.separados(tipo, 2.0 * TAMANO);
            assert!(queda > 0.94 * minimo, "{tipo:?} {queda} {minimo}");
        }
    }

    #[test]
    fn nadie_se_mete_en_otro_ni_en_un_muro() {
        // Con edificios y sin ellos.
        nadie_se_mete_en(12, 25);
        nadie_se_mete_en(20, 40);
    }

    fn nadie_se_mete_en(lado: usize, bloqueados: usize) {
        let mut config = Config {
            columnas: lado,
            filas: lado,
            bloqueados,
            obstaculos: 12,
            vuelo_libre: false,
            ..Config::default().sin_escudos().con_mapa()
        };
        for clase in &mut config.clases {
            clase.cuantos = 3;
        }
        config.clases[Tipo::Bipedo as usize].cuantos = 0;
        config.clases[Tipo::Acorazado as usize].cuantos = 0;
        config.clases[Tipo::Ortoedro as usize].cuantos = 0;
        config.clases[Tipo::Lanzacohetes as usize].cuantos = 0;
        let tablero = Tablero::new(&config, None).unwrap();
        let mut m = Mundo::new(&config, tablero);
        assert_eq!(m.enemigos.len(), 12);
        for i in 0..1800 {
            let frente = (i / 90) as f32;
            let ordenes = Ordenes {
                mover: [0.0, 1.0],
                frente,
                ..Default::default()
            };
            m.avanzar(DT, &ordenes);
            for (n, e) in m.enemigos.iter().enumerate() {
                let c = &e.cuerpo;
                if e.caza.is_some() || e.aerodeslizador.is_some() {
                    let centro = c.centro();
                    assert!(!m.tablero.choca_bola(centro, CUERPO - 1e-3), "{centro:?}");
                }
                // Al subirse a una azotea pasa por encima del borde con el centro ya por encima.
                let margen = if e.trepa() { 0.62 } else { 0.0 };
                let tope = if m.tablero.en_la_cubierta(c.centro(), CUERPO) {
                    m.tablero.tope(c.sitio, CUERPO - 1e-3) - margen
                } else {
                    assert!(e.caza.is_some(), "{:?} fuera de la cubierta", e.tipo);
                    continue;
                };
                assert!(
                    tope <= c.pies + 1e-3,
                    "{:?} {tope} {} {:?}",
                    e.tipo,
                    c.pies,
                    c.sitio
                );
                for otro in &m.enemigos[..n] {
                    let d = separacion(c.sitio, otro.cuerpo.sitio);
                    let alturas = (c.pies - otro.cuerpo.pies).abs();
                    // Los que vuelan se apartan poco a poco.
                    let vuela = |e: &Enemigo| e.caza.is_some() || e.aerodeslizador.is_some();
                    let roza = (vuela(e) || vuela(otro)) && d.hypot(alturas) > 0.4;
                    assert!(
                        d > 0.6 || alturas > 0.3 || roza,
                        "{d} {:?} {:?} {} {}",
                        otro.tipo,
                        e.tipo,
                        otro.cuerpo.pies,
                        c.pies
                    );
                }
            }
        }
    }

    /// Un mundo con las torres de los cuatro lados, o de menos, y el jugador en un sitio.
    fn con_torres(mapa: &str, lado: usize, cuantas: usize, sitio: [f32; 2]) -> Mundo {
        let mut config = Config {
            columnas: lado,
            filas: lado,
            ..Config::default().sin_escudos().sin_proteccion()
        }
        .sin_enemigos();
        config.clases[Tipo::Ortoedro as usize].cuantos = cuantas;
        let mut m = parada(Mundo::new(
            &config,
            Tablero::new(&config, Some(mapa)).unwrap(),
        ));
        colocar(&mut m, sitio);
        m
    }

    #[test]
    fn caben_diez_torres_y_ninguna_entra_en_el_tablero() {
        for cuantas in [1, 4, 10, 13] {
            let mut m = con_torres("", 31, cuantas, [15.5, 15.5]);
            m.config.sin_dano = true;
            assert_eq!(
                (m.enemigos.len(), m.total_enemigos),
                (cuantas.min(10), cuantas.min(10))
            );
            for _ in 0..1800 {
                m.avanzar(DT, &Ordenes::default());
                let sitios: Vec<_> = m.enemigos.iter().map(|e| e.cuerpo.sitio).collect();
                for (i, s) in sitios.iter().enumerate() {
                    let fuera = s.iter().any(|c| *c == -FUERA || *c == 31.0 + FUERA);
                    assert!(fuera, "{s:?}");
                    assert!(sitios[..i].iter().all(|o| separacion(*o, *s) > 2.5));
                }
                // Se apoyan en la cubierta.
                for e in &m.enemigos {
                    let base = e.cuerpo.centro()[1] - ALTO / 2.0;
                    assert!(base.abs() < 1e-3, "{base}");
                }
            }
        }
        assert_eq!(Tipo::Ortoedro.nombre(), "ortoedros");
    }

    #[test]
    fn la_torre_dispara_a_quien_ve_dos_proyectiles_que_quitan_dos_caras_entre_los_dos() {
        // La de arriba, y el jugador a su alcance.
        let mut m = con_torres("", 31, 1, [15.5, 9.5]);
        let mut salen = Vec::new();
        for _ in 0..(9.0 / DT) as usize {
            let habia = m.disparos.len();
            m.avanzar(DT, &Ordenes::default());
            if m.disparos.len() > habia {
                assert_eq!(m.disparos.len(), habia + 2);
                salen.push(m.reloj);
                // Salen de lo alto, uno por cada cañón.
                let [a, b] = [0, 1].map(|i| m.disparos[habia + i].sitio);
                assert!(a[1] > ALTO && b[1] > ALTO);
                assert!(largo(resta(a, b)) > LADO, "{a:?} {b:?}");
            }
        }
        assert!(salen.len() >= 5, "{salen:?}");
        for par in salen.windows(2) {
            let pasa = par[1] - par[0];
            assert!(
                (pasa - m.config.clases[Tipo::Ortoedro as usize].espera).abs() < 0.05,
                "{salen:?}"
            );
        }
        let quedan = m.cuerpo.solido.quedan();
        assert!(quedan <= 12 && quedan.is_multiple_of(2), "{quedan}");
    }

    #[test]
    fn los_dos_proyectiles_de_una_torre_se_reparten_lo_que_hacen() {
        for (dano, uno, dos) in [(1, 1, 1), (2, 1, 2), (5, 3, 5)] {
            for dan in 1..=2 {
                let mut m = con_torres("", 31, 1, [15.5, 9.5]);
                let mut config = Config::default().sin_escudos();
                config.clases[Tipo::Ortoedro as usize].danos = [dano; 4];
                m.enemigos = vec![Enemigo::torre([0, 1], &config, &m.tablero)];
                while m.disparos.is_empty() {
                    m.avanzar(DT, &Ordenes::default());
                }
                m.disparos.truncate(dan);
                let habia = m.vida;
                while !m.disparos.is_empty() {
                    m.mover_disparos(DT);
                }
                let quita = if dan == 1 { uno } else { dos };
                assert_eq!(habia - m.vida, quita, "{dano} {dan}");
            }
        }
    }

    #[test]
    fn la_torre_ve_a_30_huecos_y_dispara_a_28() {
        for (lejos, ve, dispara) in [
            (31.0, false, false),
            (29.0, true, false),
            (27.0, true, true),
        ] {
            let mut m = con_torres("", 61, 1, [lejos - FUERA, 30.5]);
            pasar(&mut m, 4.0, Ordenes::default());
            assert_eq!(m.enemigos[0].ve, ve, "{lejos}");
            assert_eq!(m.vida < m.config.ficha().vida, dispara, "{lejos}");
        }
    }

    #[test]
    fn la_torre_aun_dispara_medio_segundo_a_quien_la_deja_atras() {
        for (atras, espera) in [(0.5, 0.0), (0.5, 0.4), (0.5, 0.6), (0.0, 0.0), (2.0, 1.5)] {
            let mut m = con_torres("", 31, 1, [9.5, 15.5]);
            let mut config = Config::default().sin_escudos();
            config.atras_ortoedros = atras;
            m.enemigos = vec![Enemigo::torre([0, 1], &config, &m.tablero)];
            let mut j = Jugador {
                sitio: m.cuerpo.sitio,
                centro: m.centro(),
                velocidad: [0.0; 3],
                viraje: [0.0; 3],
                frente: [-1.0, 0.0, 0.0],
                frentes: [100.0; 2],
            };
            let (e, azar) = (&mut m.enemigos[0], &mut m.azar);
            for _ in 0..180 {
                e.avanzar(DT, &m.tablero, Some(j), &[], azar);
            }
            // Pasa de largo, con el siguiente disparo a falta de un rato.
            j.frente = [1.0, 0.0, 0.0];
            e.esperar(espera);
            let sale = (0..240).any(|_| e.avanzar(DT, &m.tablero, Some(j), &[], azar));
            assert_eq!(sale, espera < atras, "{atras} {espera}");
        }
    }

    #[test]
    fn la_torre_no_dispara_de_lejos_ni_a_traves_de_un_muro() {
        // A más de 30 huecos.
        let mut m = con_torres("", 61, 4, [30.5, 30.5]);
        pasar(&mut m, 6.0, Ordenes::default());
        assert!(m.enemigos.iter().all(|e| !e.ve) && m.cuerpo.solido.quedan() == 20);
        // Con un muro delante, pegado a él, tampoco.
        let mut m = con_torres("1-31,20", 31, 1, [15.5, 20.35]);
        pasar(&mut m, 10.0, Ordenes::default());
        assert!(!m.enemigos[0].ve && m.cuerpo.solido.quedan() == 20);
        // Pero si le dan, busca desde más lejos quién ha sido.
        let mut m = con_torres("", 61, 1, [30.5, 30.5]);
        let desde = m.centro();
        m.enemigos[0].recibir(desde, m.config.alerta_enemigos);
        pasar(&mut m, 6.0, Ordenes::default());
        assert!(m.enemigos[0].ve && m.cuerpo.solido.quedan() < 20);
    }

    #[test]
    fn las_torres_no_gastan_el_turno_de_los_demas() {
        let mut m = con_torres("", 31, 1, [15.5, 9.5]);
        m.config.sin_dano = true;
        m.config.atacantes = 1;
        (m.enemigos).push(Enemigo::new(
            Tipo::Mecha,
            [15.5, 14.0],
            &Config::default().sin_escudos(),
        ));
        let mut colores = std::collections::HashSet::new();
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            // Recién disparado es cuando menos brilla. Un tiro a bocajarro no se llega a ver.
            let acaban = m.enemigos.iter().filter(|e| e.brillo() < 0.251);
            colores.extend(acaban.map(|e| e.color));
        }
        assert_eq!(colores.len(), 2);
    }

    #[test]
    fn la_torre_aguanta_43_disparos_y_se_le_da_en_todo_su_alto() {
        for lado in 0..4 {
            let mut m = con_torres("", 31, 4, [15.5, 15.5]);
            m.config.sin_dano = true;
            m.enemigos.swap(0, lado);
            m.enemigos.truncate(1);
            m.total_enemigos = 1;
            for tiro in 0..43 {
                assert_eq!(m.enemigos.len(), 1, "{tiro}");
                let quedan = m.enemigos[0].cuerpo.solido.quedan();
                assert_eq!(quedan, 14 - tiro / 3);
                // Cada impacto lo agrieta un poco más.
                let danado = m.enemigos[0].danado();
                assert!(
                    (danado - tiro as f32 / 42.0).abs() < 1e-4,
                    "{tiro} {danado}"
                );
                // De abajo arriba, sin llegar a los cañones, que tienen su propia vida.
                let c = &m.enemigos[0].cuerpo;
                let alto = 0.2 + (tiro % 7) as f32 * 0.1;
                let blanco = [c.sitio[0], alto, c.sitio[1]];
                m.vaciar_y_disparar(blanco);
            }
            assert!(m.enemigos.is_empty());
        }
    }

    impl Mundo {
        /// Un disparo derecho a un punto, y espera a que llegue.
        fn vaciar_y_disparar(&mut self, blanco: V3) {
            self.disparos.clear();
            let mira = apunta(self, blanco);
            let mut tiro = Disparo::new(self.centro(), &mira, &self.tablero, 0);
            (tiro.fuerza, tiro.dano) = (2, None);
            self.disparos.push(tiro);
            for _ in 0..(3.0 / DT) as usize {
                self.mover_disparos(DT);
                if self.disparos.is_empty() {
                    return;
                }
            }
            panic!("no le da a {blanco:?}");
        }
    }

    /// Un mundo con la nave en marcha, sin nadie.
    fn en_vuelo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 31,
            filas: 31,
            ..Config::default().sin_escudos().sin_proteccion()
        }
        .sin_enemigos();
        Mundo::new(&config, Tablero::new(&config, Some(mapa)).unwrap())
    }

    #[test]
    fn la_nave_avanza_siempre_aunque_frene_o_la_frenen() {
        let recorre = |gas: f32, disparos: usize| {
            let mut m = en_vuelo("");
            (0..disparos).for_each(|_| m.frenar(0));
            let ordenes = Ordenes {
                mover: [0.0, gas],
                ..Default::default()
            };
            pasar(&mut m, 1.0, ordenes);
            15.5 - m.centro()[2]
        };
        let normal = recorre(0.0, 0);
        assert!((normal - 5.0).abs() < 0.2, "{normal}");
        assert!(recorre(1.0, 0) > normal * 1.2 && recorre(-1.0, 0) < normal * 0.9);
        assert!((1.0..normal * 0.8).contains(&recorre(-1.0, 9)));
    }

    #[test]
    fn la_nave_va_a_donde_apunta_y_no_pasa_del_techo_ni_del_suelo_ni_del_borde() {
        for (frente, alza) in [
            (0.0, 1.2),
            (1.0, -1.2),
            (2.0, 0.4),
            (-2.5, -0.1),
            (4.0, 1.0),
        ] {
            let mut m = en_vuelo("");
            let quiere = crate::nave::direccion(frente, alza);
            let ordenes = Ordenes {
                frente,
                alza,
                ..Default::default()
            };
            pasar(&mut m, 1.5, ordenes);
            let va = crate::nave::direccion(m.nave.rumbo, m.nave.alza);
            assert!(escalar(va, quiere) > 0.99, "{va:?} {quiere:?}");
            for _ in 0..1200 {
                m.config.sin_dano = true;
                m.avanzar(DT, &ordenes);
                let [x, y, z] = m.centro();
                assert!((CASCO - 1e-3..=m.tablero.techo - CASCO + 1e-3).contains(&y));
                assert!([x, z].iter().all(|n| (CASCO..31.0).contains(n)));
            }
            if alza > 0.3 {
                assert!(m.centro()[1] > m.tablero.techo - CASCO - 0.1);
            }
        }
        // El techo es lo alto de las torres, y todo lo demás queda por debajo.
        let c = Config::default().sin_escudos();
        let techo = en_vuelo("").tablero.techo;
        assert!((techo - 16.56).abs() < 1e-3);
        assert!(c.altura_muros < techo && c.altura_bloques * 2.0 * RADIO < techo - 2.0 * CASCO);
    }

    #[test]
    fn la_nave_cruza_un_edificio_por_su_tunel_y_por_encima_y_se_da_contra_el_por_fuera() {
        // La salida está delante del túnel.
        let mapa = "b10-22,5-10 ^15-17,11-13";
        let recto = Ordenes::default();
        let mut m = en_vuelo(mapa);
        pasar(&mut m, 3.0, recto);
        assert!(m.centro()[2] < 3.0 && m.cuerpo.solido.quedan() == 20);
        // Por encima.
        let mut m = en_vuelo(mapa);
        m.cuerpo.poner([12.5, 14.0, 15.5]);
        pasar(&mut m, 3.0, recto);
        assert!(m.centro()[2] < 3.0 && m.cuerpo.solido.quedan() == 20);
        // Más arriba del túnel, o a un lado: choca, pierde una placa y no lo atraviesa.
        for sitio in [[15.5, 5.0, 14.5], [12.0, 1.5, 14.5]] {
            let mut m = en_vuelo(mapa);
            m.cuerpo.poner(sitio);
            pasar(&mut m, 1.2, recto);
            assert!(
                m.centro()[2] > 10.0 && m.cuerpo.solido.quedan() == 19,
                "{sitio:?}"
            );
        }
        // Un disparo también pasa por el túnel, y se ve a través de él.
        let t = en_vuelo(mapa).tablero;
        assert!(se_ven(&t, [15.5, 1.5, 15.0], [15.5, 1.5, 2.0]));
        assert!(!se_ven(&t, [15.5, 4.0, 15.0], [15.5, 4.0, 2.0]));
    }

    #[test]
    fn el_escudo_protege_al_aparecer_y_se_acaba() {
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 3.0]);
        m.escudo = 3.0;
        pasar(&mut m, 2.9, Ordenes::default());
        m.herir(3, [1.0, 0.0, 0.0]);
        assert!(m.a_salvo() && !m.enemigos[0].ve && m.cuerpo.solido.quedan() == 20);
        pasar(&mut m, 0.5, Ordenes::default());
        assert!(!m.a_salvo() && m.enemigos[0].ve);
        // Y vuelve al reaparecer.
        m.config.ficha_mut().proteccion = 3.0;
        m.herir(50, [1.0, 0.0, 0.0]);
        m.herir(1, [1.0, 0.0, 0.0]);
        pasar(&mut m, ELIMINADO + 0.1, Ordenes::default());
        assert!(m.vivo() && m.a_salvo());
    }

    #[test]
    fn sin_recibir_dano_cinco_segundos_recupera_una_placa_cada_dos() {
        let mut m = en_vuelo("");
        m.herir(5, [0.0, 1.0, 0.0]);
        // Da vueltas sin tocar nada.
        let vuela = |m: &mut Mundo, segundos: f32| {
            for _ in 0..(segundos / DT).round() as usize {
                let frente = m.nave.rumbo + 1.0;
                m.avanzar(
                    DT,
                    &Ordenes {
                        frente,
                        ..Default::default()
                    },
                );
            }
        };
        vuela(&mut m, 6.9);
        assert_eq!(m.cuerpo.solido.quedan(), 15);
        vuela(&mut m, 0.2);
        assert_eq!(m.cuerpo.solido.quedan(), 16);
        vuela(&mut m, 2.0);
        assert_eq!(m.cuerpo.solido.quedan(), 17);
    }

    #[test]
    fn el_ralentizador_da_cinco_disparos_y_los_recupera_un_90_por_ciento_mas_despacio() {
        let mut m = en_vuelo("");
        m.config.armas_avanzadas = true;
        let dispara = Ordenes {
            disparar_auxiliar: true,
            auxiliar: Some(1),
            mira: apunta(&m, [15.5, 60.0, 15.5]),
            ..Default::default()
        };
        let tiros = |m: &Mundo| {
            let suyos = m
                .sucesos
                .iter()
                .filter(|s| s.sonido == Sonido::TiroRalentizador);
            suyos.count()
        };
        let queda = |m: &Mundo| m.cargador(Auxiliar::Ralentizador).queda;
        // Cinco en 1,4 segundos, y ni uno más.
        pasar(&mut m, 1.9, dispara);
        assert!(tiros(&m) == 5 && m.cargador(Auxiliar::Ralentizador).agotado());
        // Apretado sin parar, sale uno cada 3,7 segundos: lo que tarda en volver, y la espera.
        pasar(&mut m, 12.0, dispara);
        assert_eq!(tiros(&m), 8);
        assert_eq!(m.brillo(), 1.0, "no gasta la del Blaster");
        // Sin apretar vuelven los cinco, y no más.
        pasar(&mut m, 14.0, Ordenes::default());
        assert!(queda(&m) > 4.0 && queda(&m) < 5.0);
        pasar(&mut m, 5.0, Ordenes::default());
        assert_eq!(queda(&m), 5.0);
        m.config.sin_gasto = true;
        pasar(&mut m, 3.0, dispara);
        assert_eq!(queda(&m), 5.0);
    }

    #[test]
    fn el_ralentizador_frena_al_enemigo_sin_hacerle_dano() {
        let recorre = |tiros: usize| {
            let mut m = con_enemigo("", Tipo::Mecha, [5.5, 2.5]);
            m.config.sin_dano = true;
            let placas = m.enemigos[0].cuerpo.solido.quedan();
            for _ in 0..tiros {
                let blanco = m.enemigos[0].cuerpo.centro();
                let desde = suma(blanco, [0.0, 3.0, 0.0]);
                let mira = Mira {
                    ojo: desde,
                    rayo: [0.0, -1.0, 0.0],
                    hasta: 3.0,
                };
                let mut d = Disparo::que_entra(desde, &mira, 0);
                d.frena = true;
                m.disparos = vec![d];
                for _ in 0..60 {
                    m.mover_disparos(DT);
                }
                assert!(m.disparos.is_empty());
            }
            let lentitud = m.enemigos[0].freno.lentitud(m.frenazo());
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), placas);
            m.enemigos[0].olvidar();
            m.enemigos[0].vision(0.0);
            let mut anda = 0.0;
            for _ in 0..180 {
                let antes = m.enemigos[0].cuerpo.sitio;
                m.mover_enemigos(DT);
                anda += separacion(antes, m.enemigos[0].cuerpo.sitio);
            }
            (lentitud, anda)
        };
        let [libre, uno, cuatro] = [0, 1, 4].map(recorre);
        assert!(libre.0 == 0.0 && (uno.0 - 0.3).abs() < 1e-3 && (cuatro.0 - 0.7).abs() < 1e-3);
        assert!(
            libre.1 > 1.0 && cuatro.1 < 0.6 * libre.1,
            "{libre:?} {uno:?} {cuatro:?}"
        );
    }

    #[test]
    fn el_ralentizador_no_hace_nada_a_los_objetivos() {
        let mut m = cubierta();
        let punto = m.objetivos[0].centro;
        m.cuerpo.poner(suma(punto, [0.0, 0.0, -6.0]));
        let mira = apunta(&m, punto);
        let mut d = Disparo::que_entra(m.centro(), &mira, 0);
        d.frena = true;
        m.disparos = vec![d];
        for _ in 0..300 {
            m.mover_disparos(DT);
        }
        assert!(m.disparos.is_empty());
        assert_eq!(m.objetivos[0].vida, m.objetivos[0].total);
    }

    #[test]
    fn los_aerodeslizadores_frenan_sin_quitar_placas_ni_llegar_a_pararla() {
        let mut m = en_vuelo("");
        for lentitud in [0.3, 0.6, 0.7, 0.7] {
            m.frenar(0);
            assert!((m.lentitud() - lentitud).abs() < 1e-3);
        }
        assert_eq!(m.cuerpo.solido.quedan(), 20);
        m.nave = Nave::new(0.0);
        let dura = 3.0 * m.config.tiempo_freno;
        pasar(&mut m, dura + 0.1, Ordenes::default());
        assert_eq!(m.lentitud(), 0.0);
    }

    #[test]
    fn los_disparos_van_a_donde_estara_la_nave() {
        let jugador = Jugador {
            sitio: [0.0; 2],
            centro: [0.0, 5.0, 0.0],
            velocidad: [5.0, 0.0, 0.0],
            viraje: [0.0; 3],
            frente: [1.0, 0.0, 0.0],
            frentes: [360.0; 2],
        };
        let desde = [0.0, 0.0, 12.0];
        let blanco = jugador.donde_estara(desde);
        let tarda = largo(resta(blanco, desde)) / VELOCIDAD_DISPARO;
        assert!((blanco[0] - 5.0 * tarda).abs() < 0.05, "{blanco:?}");
    }

    #[test]
    fn el_multiplicador_cambia_los_que_salen() {
        for (cuantos, por_cien, salen) in [
            (4, 100.0, 4),
            (4, 150.0, 6),
            (1, 20.0, 1),
            (3, 0.0, 0),
            (0, 300.0, 0),
        ] {
            let mut config = Config::default().sin_enemigos();
            let clase = &mut config.clases[Tipo::Caza as usize];
            (clase.cuantos, clase.multiplicador) = (cuantos, por_cien);
            let tablero = Tablero::new(&config, Some("")).unwrap();
            assert_eq!(Mundo::new(&config, tablero).enemigos.len(), salen);
        }
    }

    #[test]
    fn la_dureza_alarga_lo_que_aguanta_cada_enemigo() {
        for tipo in TIPOS {
            for (dureza, dano) in [(1, 2), (3, 2), (2, 5), (5, 1), (1, 4), (3, 4)] {
                let mut config = Config::default().con_ficha(|f| f.dano = dano);
                config.clases[tipo as usize].dureza = dureza;
                config.cazas[0].vida = 12 * dureza;
                let mut e = Enemigo::new(tipo, [3.5, 3.5], &config);
                let mut tiros = 0;
                'tirar: loop {
                    tiros += 1;
                    for golpe in repartido(dano) {
                        if e.cuerpo.solido.quedan() == 0 {
                            break 'tirar;
                        }
                        for _ in 0..e.encajar(golpe).unwrap_or(0) {
                            e.cuerpo.solido.perder([1.0, 0.0, 0.0]);
                        }
                    }
                }
                assert_eq!(
                    tiros,
                    tipo.aguanta(ModeloDeCaza::Dagger, &config),
                    "{} {dureza} {dano}",
                    tipo.nombre()
                );
            }
        }
    }

    #[test]
    fn cada_caza_aguanta_su_vida_con_su_blindaje_y_recupera_su_escudo() {
        let mut config = Config::default().con_ficha(|f| f.dano = 1);
        config.cazas[2].regeneracion = 2.0;
        // El último golpe es el que lo destruye, ya sin placas.
        for (modelo, tiros) in crate::caza::MODELOS.into_iter().zip([13, 24, 9]) {
            assert_eq!(Tipo::Caza.aguanta(modelo, &config), tiros, "{modelo:?}");
            let mut m = mundo("");
            m.enemigos = vec![Enemigo::de(Tipo::Caza, modelo, [5.5, 2.0], &config)];
            assert_eq!(m.enemigos[0].cuerpo.solido.total(), 12);
            let mut dados = 0;
            while !m.enemigos.is_empty() {
                let en = m.enemigos[0].cuerpo.centro();
                m.herir_enemigo(0, [0.0, 0.0, 1.0], en, 1);
                dados += 1;
            }
            assert_eq!(dados, tiros, "{modelo:?}");
        }
        for (modelo, vuelve) in crate::caza::MODELOS.into_iter().zip([0, 0, 4]) {
            let mut m = mundo("");
            m.enemigos = vec![Enemigo::de(Tipo::Caza, modelo, [5.5, 0.5], &config)];
            assert!(m.enemigos[0].gastar_escudo(100));
            pasar(&mut m, 2.1, Ordenes::default());
            assert_eq!(m.enemigos[0].escudo, vuelve, "{modelo:?}");
        }
    }

    #[test]
    fn los_cazas_salen_mezclados_segun_su_proporcion() {
        for (proporcion, salen) in [
            ([1, 1, 1], [4, 4, 4]),
            ([2, 0, 1], [8, 0, 4]),
            ([0; 3], [0; 3]),
        ] {
            let mut config = Config::default().sin_enemigos();
            config.clases[Tipo::Caza as usize].cuantos = 12;
            for (caza, n) in config.cazas.iter_mut().zip(proporcion) {
                caza.proporcion = n;
            }
            let m = Mundo::new(&config, Tablero::new(&config, Some("")).unwrap());
            let de = |modelo| {
                let suyos = m.enemigos.iter().filter_map(|e| e.caza.as_ref());
                suyos.filter(|c| c.modelo == modelo).count()
            };
            assert_eq!(crate::caza::MODELOS.map(de), salen);
        }
    }

    #[test]
    fn con_blindaje_se_pierden_menos_placas() {
        for (blindaje, golpes, pierde) in [
            (0.0, 3, 6),
            (50.0, 3, 3),
            (80.0, 2, 0),
            (80.0, 3, 1),
            (90.0, 5, 1),
        ] {
            let config = Config {
                ..Config::default().sin_escudos().sin_proteccion()
            }
            .con_ficha(|f| f.blindaje = blindaje)
            .sin_enemigos();
            let tablero = Tablero::new(&config, Some("")).unwrap();
            let mut m = Mundo::new(&config, tablero);
            let antes = m.cuerpo.solido.quedan();
            (0..golpes).for_each(|_| m.herir(2, [1.0, 0.0, 0.0]));
            assert_eq!(antes - m.cuerpo.solido.quedan(), pierde);
        }
    }

    fn con_nave(nave: Modelo, mapa: &str) -> Mundo {
        let config = Config {
            nave,
            columnas: 11,
            filas: 11,
            ..Config::default().sin_escudos().sin_proteccion()
        }
        .sin_enemigos();
        Mundo::new(&config, Tablero::new(&config, Some(mapa)).unwrap())
    }

    #[test]
    fn cada_nave_aguanta_su_vida_con_su_blindaje() {
        for nave in crate::nave::MODELOS {
            let mut m = con_nave(nave, "");
            let ficha = *m.config.ficha();
            let mut golpes = 0;
            while m.vivo() {
                let [vida, _] = m.vida();
                // Sin placas solo cuando ya no le queda vida.
                assert_eq!(m.cuerpo.solido.quedan() == 0, vida == 0, "{nave:?}");
                m.herir(1, [1.0, 0.0, 0.0]);
                golpes += 1;
                assert!(golpes < 100);
            }
            let aguanta = ficha.vida as f32 / (1.0 - ficha.blindaje / 100.0);
            assert_eq!(golpes, aguanta.ceil() as usize + 1, "{nave:?}");
            // Al volver, entera.
            m.volver();
            assert_eq!((m.vida(), m.cuerpo.solido.quedan()), ([ficha.vida; 2], 20));
            // La salud cura lo que falte, y con ella vuelven las placas.
            m.herir(12, [1.0, 0.0, 0.0]);
            let [antes, _] = m.vida();
            let [x, _, z] = m.centro();
            let ayuda = Ayuda {
                sitio: [x, z],
                premio: Premio::Salud,
                color: 0,
                abierta: true,
            };
            m.ayudas = vec![ayuda];
            m.cuerpo.poner([x, ALTURA_DIANA, z]);
            m.recoger();
            assert_eq!(m.vida()[0], (antes + 5).min(ficha.vida), "{nave:?}");
            assert_eq!(m.cuerpo.solido.quedan(), m.placas());
        }
    }

    #[test]
    fn solo_salen_ayudas_de_las_armas_que_lleva_la_nave() {
        for nave in crate::nave::MODELOS {
            let config = Config {
                nave,
                ayudas: 40,
                ..Config::default().sin_escudos()
            };
            let premios = repartir_premios(&config, &mut Azar::new());
            assert_eq!(premios.len(), 40);
            for premio in PREMIOS {
                let lleva = match premio {
                    Premio::Salud => true,
                    Premio::Arma(arma) => config.ficha().lleva(arma),
                };
                assert_eq!(premios.contains(&premio), lleva, "{nave:?} {premio:?}");
            }
        }
    }

    #[test]
    fn cada_nave_dispara_a_la_vez_por_todos_sus_canones() {
        for (nave, cuantos) in [
            (Modelo::Arrow, 2),
            (Modelo::Claw, 4),
            (Modelo::Gunner, 4),
            (Modelo::Harpoon, 3),
            (Modelo::Falcon, 2),
            (Modelo::Kross, 4),
            (Modelo::FlatWing, 2),
        ] {
            // Cada cañón toca una pieza del diseño.
            for canon in nave.canones() {
                let cerca = (nave.piezas().iter().flat_map(|p| &p.triangulos))
                    .flat_map(|t| t.0)
                    .map(|p| largo(resta(p, *canon)))
                    .fold(f32::INFINITY, f32::min);
                assert!(cerca < 0.06, "{nave:?} {canon:?} {cerca}");
            }
            for arma in [Arma::Normal, Arma::Rapida, Arma::Canon, Arma::Tridente] {
                let mut m = con_nave(nave, "");
                m.cuerpo.poner([5.5, 5.0, 9.0]);
                let mira = apunta(&m, suma(m.centro(), [0.0, 0.0, -30.0]));
                m.soltar(arma, &mira, false);
                if arma == Arma::Tridente {
                    assert_eq!(m.disparos.len(), 3);
                    continue;
                }
                assert_eq!(m.disparos.len(), cuantos, "{nave:?} {arma:?}");
                for (d, canon) in m.disparos.iter().zip(nave.canones()) {
                    let sale = suma(m.centro(), m.hasta_el_canon(*canon));
                    assert_eq!(d.sitio, sale, "{nave:?}");
                    assert_eq!(d.misil, nave == Modelo::Gunner && arma == Arma::Canon);
                }
                // Después van en paralelo, separados y juntos a la mira.
                while m.disparos.iter().any(|d| d.recorrido < d.entrada) {
                    m.disparos.iter_mut().for_each(|d| d.avanzar(0.05));
                }
                let aparte = |d: &Disparo| {
                    let hasta = resta(d.sitio, mira.ojo);
                    resta(hasta, por(mira.rayo, escalar(hasta, mira.rayo)))
                };
                let sitios: Vec<_> = m.disparos.iter().map(aparte).collect();
                for (i, a) in sitios.iter().enumerate() {
                    assert!(largo(*a) < JUNTOS + 0.01, "{nave:?} {a:?}");
                    let separado = |b: &V3| largo(resta(*a, *b)) > 0.07;
                    assert!(sitios[..i].iter().all(separado), "{nave:?} {sitios:?}");
                }
            }
        }
    }

    #[test]
    fn los_proyectiles_de_un_disparo_dan_todos_y_se_reparten_su_dano() {
        for nave in crate::nave::MODELOS {
            for (arma, entero) in [
                (Arma::Normal, false),
                (Arma::Rapida, false),
                (Arma::Canon, false),
                (Arma::Normal, true),
            ] {
                for z in [6.0, 2.0] {
                    let mut m = parada(con_nave(nave, ""));
                    m.config.ficha_mut().dano_entero = entero;
                    let mut e = con_enemigo("", Tipo::Mecha, [5.5, z]).enemigos.remove(0);
                    // Que no caiga: así se cuenta todo lo que recibe.
                    e.dureza = 1000;
                    m.enemigos = vec![e];
                    let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
                    m.soltar(arma, &mira, false);
                    while !m.disparos.is_empty() {
                        m.mover_disparos(DT / 4.0);
                    }
                    let dano = m.config.ficha().dano_de(arma);
                    let veces = if entero { nave.canones().len() } else { 1 };
                    let lleva = m.enemigos[0].danado() * 6000.0;
                    assert_eq!(
                        lleva.round() as usize,
                        dano * veces,
                        "{nave:?} {arma:?} {z}"
                    );
                }
            }
        }
        // Si solo da una parte, hace su parte.
        let mut m = con_nave(Modelo::Claw, "");
        let mira = apunta(&m, suma(m.centro(), [0.0, 0.0, -30.0]));
        m.soltar(Arma::Canon, &mira, false);
        let salen = std::mem::take(&mut m.disparos);
        let hechos: Vec<_> = salen.iter().map(|d| m.le_toca(d, 30)).collect();
        assert_eq!(hechos, [8, 7, 8, 7]);
    }

    #[test]
    fn con_una_pared_delante_no_se_dispara_al_otro_lado() {
        // Con una pared delante de la boca, sale del centro.
        let mut m = con_nave(Modelo::Harpoon, "1-11,8");
        let [x, _, _] = m.centro();
        m.cuerpo.poner([x, 3.0, 8.5]);
        m.nave = Nave::new(5.0);
        let mira = apunta(&m, [x, 3.0, 7.9]);
        m.soltar(Arma::Normal, &mira, false);
        assert!(m.disparos.len() == 3 && m.disparos.iter().all(|d| d.sitio == m.centro()));
    }

    #[test]
    fn la_velocidad_de_los_enemigos_no_depende_de_la_nave() {
        let rapidez = |nave| {
            let config = Config {
                nave,
                ..Config::default().sin_escudos()
            };
            TIPOS.map(|t| Enemigo::new(t, [3.5, 3.5], &config).rapidez())
        };
        assert_eq!(rapidez(Modelo::Harpoon), rapidez(Modelo::Gunner));
    }

    #[test]
    fn sin_auxiliar_el_boton_derecho_no_hace_nada() {
        let aprieta = Ordenes {
            disparar_auxiliar: true,
            ..Default::default()
        };
        for lleva in [true, false] {
            let mut m = mundo("");
            m.config.armas_avanzadas = true;
            if !lleva {
                m.config.fichas[0].auxiliares = [None; 2];
            }
            let mira = apunta(&m, [5.5, 40.0, 5.4]);
            pasar(&mut m, 0.2, Ordenes { mira, ..aprieta });
            assert_eq!(m.disparos.is_empty(), !lleva);
        }
    }

    #[test]
    fn sin_blaster_se_empieza_con_la_primera_y_nunca_con_un_arma_que_no_se_lleva() {
        let mut m = parada(mundo(""));
        armar(&mut m, [Arma::Canon, Arma::Bombas, Arma::Tridente]);
        assert_eq!(m.arsenal.actual, Arma::Canon);
        m.arsenal.poner(Arma::Canon, 1.0);
        let mira = apunta(&m, [5.5, 40.0, 5.4]);
        let tira = Ordenes {
            arma: Some(Arma::Canon),
            disparar: true,
            mira,
            ..Default::default()
        };
        m.avanzar(DT, &tira);
        assert_eq!((m.disparos.len(), m.arsenal.actual), (2, Arma::Canon));
        assert!(m.agotado());
        // Ni pidiéndolo, ni con el tabulador.
        let pide = Ordenes {
            arma: Some(Arma::Normal),
            otra_arma: true,
            ..Default::default()
        };
        m.avanzar(DT, &pide);
        assert_eq!(m.arsenal.actual, Arma::Bombas);
    }

    /// Un enemigo quieto con el escudo entero, y uno que le tira desde arriba.
    fn con_escudo(tipo: Tipo) -> Mundo {
        let mut m = con_enemigo("", tipo, [5.5, 2.5]);
        m.enemigos = vec![Enemigo::new(tipo, [5.5, 2.5], &Config::default())];
        m.config.sin_dano = true;
        m
    }

    fn dar(m: &mut Mundo, prepara: impl Fn(&mut Disparo)) {
        let blanco = m.enemigos[0].cuerpo.centro();
        let desde = suma(blanco, [0.0, 3.0, 0.0]);
        let mira = Mira {
            ojo: desde,
            rayo: [0.0, -1.0, 0.0],
            hasta: 3.0,
        };
        let mut d = Disparo::que_entra(desde, &mira, 0);
        prepara(&mut d);
        m.disparos = vec![d];
        (0..60).for_each(|_| m.mover_disparos(DT));
        assert!(m.disparos.is_empty());
    }

    #[test]
    fn el_escudo_de_un_enemigo_se_gasta_y_despues_pierde_placas() {
        for tipo in [Tipo::Aerodeslizador, Tipo::Mecha, Tipo::Caza] {
            let mut m = con_escudo(tipo);
            let placas = |m: &Mundo| m.enemigos[0].cuerpo.solido.quedan();
            let antes = placas(&m);
            assert_eq!(m.enemigos[0].escudo, 10);
            // Un arma principal no le hace nada, por mucho daño que haga, ni una bomba. El rompescudos gasta dos.
            dar(&mut m, |d| d.fuerza = 30);
            assert_eq!((m.enemigos[0].escudo, placas(&m)), (10, antes), "{tipo:?}");
            m.estallar(m.enemigos[0].cuerpo.centro(), None);
            assert_eq!((m.enemigos[0].escudo, placas(&m)), (10, antes), "{tipo:?}");
            for queda in [8, 6, 4, 2, 0] {
                dar(&mut m, |d| d.rompe = 2);
                assert_eq!((m.enemigos[0].escudo, placas(&m)), (queda, antes));
            }
            // Sin escudo, el rompescudos ya no le hace nada, y las otras sí.
            dar(&mut m, |d| d.rompe = 2);
            assert_eq!(placas(&m), antes);
            dar(&mut m, |d| d.fuerza = 1);
            assert!(m.enemigos.is_empty() || placas(&m) < antes, "{tipo:?}");
        }
    }

    #[test]
    fn el_rompescudos_no_hace_nada_a_los_objetivos() {
        let mut m = cubierta();
        let punto = m.objetivos[0].centro;
        m.cuerpo.poner(suma(punto, [0.0, 0.0, -6.0]));
        let mira = apunta(&m, punto);
        let mut d = Disparo::que_entra(m.centro(), &mira, 0);
        d.rompe = 2;
        m.disparos = vec![d];
        (0..300).for_each(|_| m.mover_disparos(DT));
        assert!(m.disparos.is_empty());
        assert_eq!(m.objetivos[0].vida, m.objetivos[0].total);
    }

    #[test]
    fn el_escudo_de_la_nave_para_los_golpes_y_se_regenera() {
        let mut m = en_vuelo("");
        m.config = m.config.clone().con_ficha(|f| f.escudo = 4);
        m.barrera = 4.0;
        let placas = m.cuerpo.solido.quedan();
        let arriba = [0.0, 1.0, 0.0];
        m.herir(9, arriba);
        assert_eq!(
            (m.barrera(), m.cuerpo.solido.quedan()),
            ([4.0, 4.0], placas)
        );
        m.arrollar([0.0; 3], 3);
        assert_eq!((m.barrera()[0], m.cuerpo.solido.quedan()), (4.0, placas));
        m.desgastar(2.0, arriba);
        assert_eq!(m.barrera()[0], 2.0);
        m.desgastar(2.0, arriba);
        assert!(!m.con_barrera());
        // Medio punto por segundo: hasta que no tiene uno entero, no protege.
        pasar(&mut m, 1.0, Ordenes::default());
        assert!((m.barrera()[0] - 0.5).abs() < 0.02 && !m.con_barrera());
        pasar(&mut m, 1.1, Ordenes::default());
        assert!(m.con_barrera());
        pasar(&mut m, 20.0, Ordenes::default());
        assert_eq!(m.barrera(), [4.0, 4.0]);
        // Con 0, no vuelve.
        m.config = m.config.clone().con_ficha(|f| f.regeneracion = 0.0);
        m.barrera = 0.0;
        pasar(&mut m, 5.0, Ordenes::default());
        assert_eq!(m.barrera()[0], 0.0);
        m.herir(1, arriba);
        assert_eq!(m.cuerpo.solido.quedan(), placas - 1);
    }

    /// Con el botón derecho, sin las armas avanzadas.
    fn a_los_escudos(m: &Mundo, blanco: V3) -> Ordenes {
        Ordenes {
            disparar_auxiliar: true,
            mira: apunta(m, blanco),
            ..Default::default()
        }
    }

    #[test]
    fn el_boton_derecho_dispara_contra_los_escudos_con_la_misma_arma() {
        let arriba = [15.5, 60.0, 15.5];
        for arma in ARMAS {
            let salen = |derecho: bool| {
                let mut m = en_vuelo("");
                armar(&mut m, [arma, Arma::Normal, Arma::Bombas]);
                m.arsenal.elegir(arma);
                let orden = a_los_escudos(&m, arriba);
                let antes = m.arsenal.queda(arma);
                m.avanzar(
                    DT,
                    &Ordenes {
                        disparar: !derecho,
                        disparar_auxiliar: derecho,
                        ..orden
                    },
                );
                // Gastan la misma barra, y las auxiliares, nada.
                assert_eq!(antes - m.arsenal.queda(arma), 1.0, "{arma:?}");
                assert_eq!(m.cargador(Auxiliar::Rompescudos).queda, 10.0);
                m
            };
            let [normal, contra] = [false, true].map(salen);
            assert_eq!(normal.disparos.len(), contra.disparos.len());
            assert_eq!(normal.espera, contra.espera);
            let rosa = contra.config.ficha().color_rompescudos;
            if arma == Arma::Bombas {
                assert_eq!(normal.bombas[0].rompe, None);
                assert_eq!(contra.bombas[0].rompe, Some(rosa));
                continue;
            }
            assert!(!contra.disparos.is_empty());
            assert!(normal.disparos.iter().all(|d| d.rompe == 0));
            let suyo = contra.config.ficha().dano_de(arma);
            let bien = |d: &Disparo| d.rompe == suyo && d.color == rosa && !d.frena;
            assert!(contra.disparos.iter().all(bien));
        }
        // Con los dos apretados, manda el derecho. Y la E no hace nada.
        let mut m = en_vuelo("");
        let orden = a_los_escudos(&m, arriba);
        m.avanzar(
            DT,
            &Ordenes {
                disparar: true,
                otra_auxiliar: true,
                ..orden
            },
        );
        assert!(m.disparos.iter().all(|d| d.rompe > 0) && m.auxiliar() == 0);
    }

    #[test]
    fn los_del_boton_derecho_quitan_al_escudo_lo_que_los_otros_de_vida_y_nada_mas() {
        for (arma, quita) in [(Arma::Normal, 2), (Arma::Canon, 10), (Arma::Tridente, 6)] {
            let mut m = con_enemigo("", Tipo::Aerodeslizador, [5.5, 3.5]);
            armar(&mut m, [arma, Arma::Rapida, Arma::Bombas]);
            let mut config = sin_municiones();
            config.clases[Tipo::Aerodeslizador as usize].lentitud = 100.0;
            m.enemigos = vec![Enemigo::new(Tipo::Aerodeslizador, [5.5, 3.5], &config)];
            (m.enemigos[0].escudo, m.enemigos[0].escudo_entero) = (10, 10);
            let placas = m.enemigos[0].cuerpo.solido.quedan();
            let tira = |m: &mut Mundo| {
                m.espera = 0.0;
                let orden = a_los_escudos(m, m.enemigos[0].cuerpo.centro());
                m.avanzar(DT, &orden);
                assert!(!m.disparos.is_empty());
                while !m.disparos.is_empty() {
                    m.avanzar(DT / 4.0, &Ordenes::default());
                }
            };
            tira(&mut m);
            assert_eq!(m.enemigos[0].escudo, 10 - quita, "{arma:?}");
            // Sin escudo no le hacen nada.
            m.enemigos[0].escudo = 0;
            tira(&mut m);
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), placas, "{arma:?}");
        }
    }

    #[test]
    fn una_bomba_contra_los_escudos_solo_los_gasta() {
        let mut m = con_enemigo("", Tipo::Mecha, [5.5, 5.5]);
        let placas = m.enemigos[0].cuerpo.solido.quedan();
        (m.enemigos[0].escudo, m.enemigos[0].escudo_entero) = (10, 10);
        for queda in [5, 0, 0] {
            m.estallar([5.5, 0.05, 5.5], Some(0xFF5FA8));
            assert_eq!(m.enemigos[0].escudo, queda);
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), placas);
        }
        m.estallar([5.5, 0.05, 5.5], None);
        assert!(m.enemigos.is_empty() || m.enemigos[0].cuerpo.solido.quedan() < placas);
    }

    #[test]
    fn el_rompescudos_da_diez_disparos_y_se_dispara_con_su_boton() {
        let mut m = en_vuelo("");
        m.config.armas_avanzadas = true;
        let mira = apunta(&m, [15.5, 60.0, 15.5]);
        // Con el botón, y después de elegir un hueco.
        let con = |auxiliar| Ordenes {
            disparar_auxiliar: true,
            auxiliar,
            mira,
            ..Default::default()
        };
        m.avanzar(DT, &con(None));
        assert_eq!(m.disparos.len(), 1);
        assert!(m.disparos[0].rompe == 2 && !m.disparos[0].frena && m.disparos[0].dano.is_none());
        assert_eq!(m.cargador(Auxiliar::Rompescudos).queda, 9.0);
        assert_eq!(m.cargador(Auxiliar::Ralentizador).queda, 5.0);
        // Al elegir la otra, el mismo botón dispara esa, y el rompescudos se va recargando.
        pasar(&mut m, 0.5, con(Some(1)));
        assert_eq!(m.auxiliar(), 1);
        assert!(m.disparos.iter().any(|d| d.frena));
        assert!(m.cargador(Auxiliar::Ralentizador).queda < 5.0);
        assert!(m.cargador(Auxiliar::Rompescudos).queda > 9.0);
        // Un hueco vacío no se puede elegir, y si no se lleva ninguna, no sale nada.
        m.elegir_auxiliar(0);
        let cambia = |m: &mut Mundo, huecos| {
            m.config = m.config.clone().con_ficha(|f| f.auxiliares = huecos);
            pasar(m, 1.0, Ordenes::default());
            m.disparos.clear();
        };
        cambia(&mut m, [None, Some(Auxiliar::Rompescudos)]);
        m.avanzar(DT, &con(Some(1)));
        assert_eq!(m.disparos[0].rompe, 2);
        m.elegir_auxiliar(0);
        assert_eq!(m.auxiliar(), 1);
        // Al empezar está elegida la primera que haya.
        let otro = Mundo::new(&m.config, Tablero::new(&m.config, Some("")).unwrap());
        assert_eq!(otro.auxiliar(), 1);
        cambia(&mut m, [None; 2]);
        m.avanzar(DT, &con(Some(0)));
        assert!(m.disparos.is_empty());
    }

    #[test]
    fn los_enemigos_cambian_de_arma_segun_como_vaya_el_jugador() {
        use crate::enemigos::Tiro::{Dano, Frena, Rompe};
        let config = Config::default();
        let nuevo = |tipo| Enemigo::new(tipo, [5.5, 5.5], &config);
        let mut e = nuevo(Tipo::Aerodeslizador);
        let mut elige = |escudo, frenado| e.elegir(escudo, frenado);
        assert_eq!(elige(true, false), Some(Rompe(2)));
        assert_eq!(elige(true, true), Some(Rompe(2)));
        assert_eq!(elige(false, false), Some(Frena));
        assert_eq!(elige(false, true), Some(Dano(Arma::Normal, 1)));
        // Los cazas no llevan el ralentizador; los mechas, los tres.
        let mut caza = nuevo(Tipo::Caza);
        assert_eq!(caza.elegir(true, false), Some(Rompe(2)));
        assert!(matches!(caza.elegir(false, false), Some(Dano(..))));
        let mut mecha = nuevo(Tipo::Mecha);
        assert_eq!(mecha.elegir(true, false), Some(Rompe(2)));
        assert_eq!(mecha.elegir(false, false), Some(Frena));
        assert!(matches!(mecha.elegir(false, true), Some(Dano(..))));
        // Sin nada con que hacerlo, no disparan; y sin rompescudos, con la principal.
        let mut config = Config::default();
        config.clases[Tipo::Mecha as usize].auxiliares = [None; 2];
        let mut e = Enemigo::new(Tipo::Mecha, [5.5, 5.5], &config);
        assert!(matches!(e.elegir(true, false), Some(Dano(..))));
        config.clases[Tipo::Mecha as usize].principal = None;
        let mut e = Enemigo::new(Tipo::Mecha, [5.5, 5.5], &config);
        assert_eq!(e.elegir(false, false), None);
    }

    #[test]
    fn un_aerodeslizador_tira_el_escudo_frena_y_hace_dano() {
        let mut m = en_vuelo("");
        m.config = m.config.clone().con_ficha(|f| f.regeneracion = 0.0);
        let config = Config::default();
        let [x, _, z] = m.centro();
        m.cuerpo.poner([x, 4.0, z]);
        m.enemigos = vec![Enemigo::new(Tipo::Aerodeslizador, [x, z - 4.0], &config)];
        m.total_enemigos = 1;
        m.config = m.config.clone().con_ficha(|f| f.escudo = 10);
        m.barrera = 10.0;
        let placas = m.cuerpo.solido.quedan();
        let mut pasos = [false; 3];
        for _ in 0..(120.0 / DT) as usize {
            // La nave, quieta: solo se miran las armas.
            m.nave.velocidad = [0.0; 3];
            m.cuerpo.poner([x, 4.0, z]);
            m.avanzar(DT, &Ordenes::default());
            assert!(m.cuerpo.solido.quedan() == placas || !m.con_barrera());
            pasos[0] |= !m.con_barrera();
            pasos[1] |= pasos[0] && m.lentitud() > 0.0;
            pasos[2] |= pasos[1] && m.cuerpo.solido.quedan() < placas;
            if pasos[2] {
                return;
            }
        }
        panic!("{pasos:?}");
    }

    /// Un nivel de verdad, con una de las naves capitales, en el que se puede volar por fuera.
    fn alrededor_de(capital: Capital, [columnas, filas]: [usize; 2]) -> Mundo {
        let mut config = Config {
            columnas,
            filas,
            sin_dano: true,
            ..Config::default()
        };
        config.poner_capital(capital);
        config.clases[Tipo::Caza as usize].cuantos = 6;
        let tablero = Tablero::new(&config, Some("")).unwrap();
        Mundo::new(&config, tablero)
    }

    fn llevar(m: &mut Mundo, a: V3) {
        m.cuerpo.poner(a);
        m.nave.aturdir();
    }

    #[test]
    fn se_vuela_alrededor_de_las_cinco_naves_sin_meterse_en_ellas_ni_atascarse() {
        for capital in CAPITALES {
            for medidas in [[20, 80], [60, 240]] {
                let mut m = alrededor_de(capital, medidas);
                m.enemigos.clear();
                let mut azar = Azar::new();
                let (mut debajo, mut fuera, mut parada) = (0, 0, 0);
                let mut ordenes = Ordenes::default();
                for i in 0..9000 {
                    if i % 1500 == 0 {
                        let f = m.tablero.fuera.as_ref().unwrap();
                        let sitios = (0..200).map(|_| {
                            f.limites()
                                .map(|[a, b]| a + 2.0 + (b - a - 4.0) * azar.parte())
                        });
                        // Una de cada dos veces, desde debajo de la nave.
                        let hondo = f.chapa.min[1] - 3.0;
                        let sitios = sitios.map(|[x, y, z]| match i / 1500 % 2 {
                            0 => [x, y, z],
                            _ => [x, y.min(hondo), z],
                        });
                        let cabe = |p: &V3| !m.tablero.choca_bola(*p, 1.0);
                        let en = sitios.into_iter().find(cabe).unwrap();
                        llevar(&mut m, en);
                    }
                    if i % 250 == 0 {
                        // Da vueltas alrededor: hacia algún sitio de la caja que rodea a la nave.
                        let f = m.tablero.fuera.as_ref().unwrap();
                        let meta = f.limites().map(|[a, b]| a + (b - a) * azar.parte());
                        let [rumbo, alza] = crate::caza::angulos(resta(meta, m.centro()));
                        (ordenes.frente, ordenes.alza) = (rumbo, alza.clamp(-1.25, 1.25));
                    }
                    let antes = m.centro();
                    m.volar(DT, &ordenes);
                    let yo = m.centro();
                    let f = m.tablero.fuera.as_ref().unwrap();
                    assert!(!m.tablero.choca(yo), "{capital:?} {medidas:?} {yo:?}");
                    assert!(m.tablero.a_bordo(yo) || f.chapa.roza(yo, 0.3).is_none());
                    let bajo = yo[1] < f.chapa.min[1];
                    (debajo, fuera) = (
                        debajo + bajo as usize,
                        fuera + !m.tablero.a_bordo(yo) as usize,
                    );
                    // En el límite sí se puede quedar parada.
                    let lejos = m.tablero.al_limite(yo).unwrap() > 1.0;
                    let quieta = largo(resta(yo, antes)) < 0.05 * m.velocidad * DT;
                    parada = if quieta && lejos { parada + 1 } else { 0 };
                    assert!(parada < 200, "{capital:?} {medidas:?} atascada en {yo:?}");
                }
                assert!(debajo > 100 && fuera > 2000, "{capital:?} {debajo} {fuera}");
            }
        }
    }

    #[test]
    fn rasante_por_los_bordes_de_la_cubierta_ni_se_mete_en_el_casco_ni_se_atasca() {
        for (n, capital) in CAPITALES.into_iter().enumerate() {
            let medidas = [20, 80];
            let mut m = alrededor_de(capital, medidas);
            m.enemigos.clear();
            // Siempre las mismas vueltas: por ellas pasan los bordes en los que el casco asoma más alto que la cubierta.
            let mut azar = Azar::de(n as u64 + 1);
            let mut ordenes = Ordenes::default();
            let mut parada = 0;
            for i in 0..30_000 {
                if i % 1500 == 0 {
                    let en = loop {
                        let [x, y, z] = [0; 3].map(|_| azar.parte());
                        let p = [20.0 * x, 1.0 + 4.0 * y, 80.0 * z];
                        if !m.tablero.choca_bola(p, 1.0) {
                            break p;
                        }
                    };
                    llevar(&mut m, en);
                }
                if i % 200 == 0 {
                    let borde = if azar.menor(2) == 0 { 3.0 } else { 17.0 };
                    let [x, y, z] = [0; 3].map(|_| azar.parte());
                    let meta = [borde + 8.0 * (x - 0.5), 2.5 * y, 80.0 * z];
                    let [rumbo, alza] = crate::caza::angulos(resta(meta, m.centro()));
                    (ordenes.frente, ordenes.alza) = (rumbo, alza.clamp(-1.25, 1.25));
                    ordenes.mover = [azar.menor(3) as f32 - 1.0, azar.menor(2) as f32];
                    ordenes.turbo = azar.menor(3) == 0;
                }
                let antes = m.centro();
                m.volar(DT, &ordenes);
                let yo = m.centro();
                assert!(!m.tablero.en_el_casco(yo), "{capital:?} {i} {yo:?}");
                assert!(!m.tablero.choca(yo), "{capital:?} {i} {yo:?}");
                let lejos = m.tablero.al_limite(yo).unwrap() > 1.0;
                let quieta = largo(resta(yo, antes)) < 0.05 * m.velocidad * DT;
                parada = if quieta && lejos { parada + 1 } else { 0 };
                assert!(parada < 200, "{capital:?} {i} atascada en {yo:?}");
            }
        }
    }

    #[test]
    fn los_que_andan_por_la_cubierta_rodean_el_casco_que_asoma_por_los_bordes() {
        for (capital, medidas) in [
            (Capital::Martillo, [30, 120]),
            (Capital::Manta, [30, 120]),
            (Capital::Lanza, [20, 80]),
        ] {
            let mut config = Config {
                columnas: medidas[0],
                filas: medidas[1],
                sin_dano: true,
                mechas_fuera: 0.0,
                ..Config::default()
            };
            config.poner_capital(capital);
            config.clases[Tipo::Mecha as usize].cuantos = 30;
            let tablero = Tablero::new(&config, Some("")).unwrap();
            let mut m = Mundo::new(&config, tablero);
            m.enemigos
                .retain(|e| MECHAS.contains(&e.tipo) && e.cuerpo.marco.is_none());
            assert!(m.enemigos.len() > 20, "{}", m.enemigos.len());
            let mut ordenes = Ordenes::default();
            for i in 0..1800 {
                ordenes.frente = 0.01 * i as f32;
                m.avanzar(DT, &ordenes);
                for e in m.enemigos.iter().filter(|e| e.cuerpo.marco.is_none()) {
                    let centro = e.cuerpo.centro();
                    let chapa = &m.tablero.fuera.as_ref().unwrap().chapa;
                    assert!(
                        !chapa.dentro(centro),
                        "{capital:?} {i} {:?} {centro:?}",
                        e.tipo
                    );
                }
            }
        }
    }

    #[test]
    fn sin_vuelo_libre_no_se_sale_de_la_cubierta_ni_hay_nada_fuera() {
        let mut config = Config {
            vuelo_libre: false,
            ..Config::default()
        };
        config.clases[Tipo::Caza as usize].cuantos = 4;
        let tablero = Tablero::new(&config, Some("")).unwrap();
        let mut m = Mundo::new(&config, tablero);
        assert_eq!(m.quedan(Meta::Punto), [4, 4]);
        assert!(m.objetivos.iter().all(|o| o.fuera.is_none()));
        assert!(m.enemigos.iter().all(|e| e.fuera.is_none()));
        assert!(m.enemigos.iter().all(|e| e.cuerpo.marco.is_none()));
        let torres = m.enemigos.iter().filter(|e| e.tipo.vigila()).count();
        assert_eq!(torres, 16);
        for _ in 0..600 {
            let ordenes = Ordenes {
                frente: 1.5,
                ..Default::default()
            };
            m.volar(DT, &ordenes);
            assert!(m.tablero.en_la_cubierta(m.centro(), CASCO - 1e-3));
        }
    }

    #[test]
    fn hasta_que_no_caen_los_de_fuera_el_puente_sigue_protegido() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [20, 80]);
            assert_eq!(m.quedan(Meta::Punto), [6, 6]);
            let guardan = |m: &Mundo| m.enemigos.iter().filter(|e| e.fuera.is_some()).count();
            // La mitad de los seis cazas y de los doce aerodeslizadores.
            assert_eq!(guardan(&m), 9);
            let mios: Vec<V3> = (m.objetivos.iter())
                .filter(|o| o.fuera.is_some())
                .map(|o| o.centro)
                .collect();
            let cazas = |m: &Mundo| {
                (m.enemigos.iter())
                    .filter(|e| e.caza.is_some() && e.fuera.is_some_and(|f| mios.contains(&f)))
                    .count()
            };
            assert_eq!(cazas(&m), 2);
            for i in 0..m.objetivos.len() {
                let Objetivo {
                    clase,
                    centro,
                    fuera,
                    ..
                } = m.objetivos[i].clone();
                if clase == Meta::Luz {
                    continue;
                }
                assert!(m.puente_protegido());
                // Con un disparo desde delante se le da, y tapa.
                let hacia = fuera.unwrap_or([0.0, 0.0, -1.0]);
                let desde = suma(centro, por(hacia, 9.0));
                let da = m.en_linea(desde, por(hacia, -1.0), [0.0, 20.0]);
                assert!(da.is_some_and(|d| d < 8.0), "{capital:?} {i} {da:?}");
                assert!(m.tablero.choca(centro));
                m.herir_objetivo(i, 100, centro, desde);
                assert!(!m.objetivos[i].vivo());
                assert!(!m.tablero.choca(centro), "{capital:?} {i}");
            }
            assert!(!m.puente_protegido());
            assert_eq!(cazas(&m), 0);
        }
    }

    #[test]
    fn las_torres_del_casco_se_apoyan_en_el_por_todos_los_lados_y_ven_a_quien_pasa() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [60, 240]);
            let f = m.tablero.fuera.clone().unwrap();
            let suyas: Vec<usize> = (0..m.enemigos.len())
                .filter(|i| {
                    let e = &m.enemigos[*i];
                    e.tipo.vigila() && e.cuerpo.marco.is_some()
                })
                .collect();
            assert_eq!(suyas.len(), 18, "{capital:?}");
            // Hacia abajo, y hacia un lado y el otro.
            let miran = |vale: &dyn Fn(V3) -> bool| {
                let arriba = suyas.iter().map(|i| m.enemigos[*i].cuerpo.arriba());
                arriba.filter(|a| vale(*a)).count()
            };
            let lados = [
                miran(&|a| a[1] < -0.5),
                miran(&|a| a[0] < -0.3),
                miran(&|a| a[0] > 0.3),
            ];
            assert!(lados.iter().all(|n| *n > 0), "{capital:?} {lados:?}");
            for i in suyas {
                let (pies, arriba, cabeza) = {
                    let c = &m.enemigos[i].cuerpo;
                    (c.suelo(), c.arriba(), c.cabeza())
                };
                // Debajo tiene su base, y por encima, nada.
                assert!(f.chapa.roza(pies, 0.1).is_some(), "{capital:?} {pies:?}");
                let alto = m.enemigos[i].cuerpo.torre.as_ref().unwrap().medidas().eje;
                for parte in [0.55, 0.8, 1.0] {
                    let punto = suma(pies, por(arriba, parte * alto + 0.3));
                    assert!(!m.tablero.choca_bola(punto, 0.9), "{capital:?} {punto:?}");
                }
                llevar(&mut m, suma(cabeza, por(arriba, 5.0)));
                m.escudo = 0.0;
                pasar(&mut m, 0.2, Ordenes::default());
                assert!(m.enemigos[i].ve, "{capital:?}");
            }
        }
    }

    #[test]
    fn las_de_cohetes_de_la_cubierta_pisan_firme_y_no_se_meten_en_nada() {
        for capital in CAPITALES {
            for n in [51, 60, 83] {
                let m = alrededor_de(capital, [n, 4 * n]);
                let f = m.tablero.fuera.as_ref().unwrap();
                let de = |tipo: Tipo| -> Vec<V3> {
                    (m.enemigos.iter())
                        .filter(|e| e.tipo == tipo && e.cuerpo.marco.is_none())
                        .map(|e| e.cuerpo.suelo())
                        .collect()
                };
                let (torres, suyas) = (de(Tipo::Ortoedro), de(Tipo::Lanzacohetes));
                assert_eq!((torres.len(), suyas.len()), (10, 6));
                for c in suyas {
                    let donde = format!("{capital:?} {n} {c:?}");
                    assert!(torres.iter().all(|t| largo(resta(*t, c)) > 6.9), "{donde}");
                    for i in 0..16 {
                        let (s, co) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                        let en = [c[0] + 1.2 * s, 0.6, c[2] + 1.2 * co];
                        assert!(!f.chapa.dentro(en), "{donde}");
                    }
                    for [a, b] in [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]] {
                        let en = [c[0] + 1.45 * a, 1.7, c[2] + 1.45 * b];
                        // Sin quedar en el aire ni enterrada.
                        let alto = f.chapa.suelo(en) - c[1];
                        assert!((-1.8..0.1).contains(&alto), "{donde} {alto}");
                    }
                }
            }
        }
    }

    /// Un mundo ancho y vacío con una torre de cohetes en el borde y el jugador a unos huecos de ella.
    fn con_cohetes(lejos: f32, cambia: impl Fn(&mut Config)) -> Mundo {
        let mut m = con_torres("", 61, 1, [lejos - FUERA, 30.5]);
        let mut config = Config::default().sin_escudos();
        cambia(&mut config);
        m.enemigos = vec![Enemigo::lanzacohetes([0, 1], &config, &m.tablero)];
        m
    }

    #[test]
    fn la_de_cohetes_ve_a_24_huecos_lanza_a_22_y_va_por_salvas() {
        for (lejos, ve, lanza) in [
            (26.5, false, false),
            (24.0, true, false),
            (21.0, true, true),
        ] {
            let mut m = con_cohetes(lejos, |_| ());
            pasar(&mut m, 2.0, Ordenes::default());
            assert_eq!(m.enemigos[0].ve, ve, "{lejos}");
            assert_eq!(m.disparos.iter().any(|d| d.cohete), lanza, "{lejos}");
        }
        // Van más despacio que los rayos, rectos, y cada uno en paralelo a los demás.
        let mut m = con_cohetes(20.0, |_| ());
        while m.disparos.len() < 4 {
            m.avanzar(DT, &Ordenes::default());
        }
        let antes: Vec<_> = m.disparos.iter().map(|d| (d.sitio, d.rumbo)).collect();
        pasar(&mut m, 0.5, Ordenes::default());
        for ((sitio, rumbo), d) in antes.into_iter().zip(&m.disparos) {
            assert!((largo(resta(d.sitio, sitio)) - 5.5).abs() < 0.05);
            assert!(escalar(rumbo, d.rumbo) > 0.9999);
        }
    }

    #[test]
    fn la_de_cohetes_lanza_hacia_cualquier_lado_si_se_la_tiene_de_frente() {
        // Viene a lo largo del borde, casi por encima de ella.
        let mut m = con_cohetes(5.0, |_| ());
        (m.config.frente_nave, m.config.frente_enemigos) = (100.0, 100.0);
        let e = m.enemigos[0].cuerpo.suelo();
        for (z, lanza) in [(-14.0, true), (14.0, false)] {
            m.cuerpo.poner([e[0] + 4.0, 3.0, e[2] + z]);
            // Mira hacia +z.
            m.nave = Nave::new(0.0);
            m.nave.rumbo = std::f32::consts::PI;
            m.enemigos[0].olvidar();
            m.disparos.clear();
            pasar(
                &mut m,
                3.0,
                Ordenes {
                    frente: std::f32::consts::PI,
                    ..Default::default()
                },
            );
            assert_eq!(m.disparos.iter().any(|d| d.cohete), lanza, "{z}");
        }
    }

    #[test]
    fn un_cohete_gasta_el_escudo_y_sin_el_quita_vida() {
        let mut m = con_cohetes(12.0, |_| ());
        m.barrera = 2.0;
        let vida = m.vida;
        while m.barrera >= 1.0 {
            m.avanzar(DT, &Ordenes::default());
            assert_eq!(m.vida, vida);
        }
        pasar(&mut m, 2.0, Ordenes::default());
        assert!(m.vida < vida && m.barrera < 1.0);
    }

    #[test]
    fn un_disparo_cualquiera_derriba_un_cohete() {
        // Los que vienen de frente, y uno que se cruza.
        for (rumbo, lado, margen, cae) in [
            ([1.0, 0.0, 0.0], 0.0, 0.3, true),
            ([1.0, 0.0, 0.0], 0.25, 0.3, true),
            ([1.0, 0.0, 0.0], 0.45, 0.3, false),
            ([1.0, 0.0, 0.0], 0.0, 0.0, false),
            ([0.0, 0.0, 1.0], 0.0, 0.3, true),
        ] {
            for de_corbeta in [false, true] {
                let mut m = con_cohetes(20.0, |_| ());
                m.config.cohetes.margen = margen;
                m.enemigos.clear();
                m.corbetas.clear();
                let yo = [20.0, 3.0, 30.5];
                m.cuerpo.poner(yo);
                let vida = m.vida;
                let cruce = [14.0, 3.0, 30.5 + lado];
                // A los mismos segundos del cruce los dos.
                let mira = Mira {
                    ojo: yo,
                    rayo: [-1.0, 0.0, 0.0],
                    hasta: 30.0,
                };
                let mio = Disparo::que_entra(yo, &mira, 0);
                let tarda = 6.0 / mio.rapidez;
                let desde = suma(cruce, por(rumbo, -11.0 * tarda));
                let mut suyo = Disparo::enemigo(desde, cruce, FUEGO, 1);
                (suyo.cohete, suyo.rapidez) = (true, 11.0);
                suyo.tamano = if de_corbeta { 1.4 } else { 1.0 };
                m.disparos = vec![mio, suyo];
                let pasa = (1.3 * tarda / DT) as usize;
                for _ in 0..pasa {
                    m.mover_disparos(DT);
                }
                let quedan = m.disparos.iter().filter(|d| d.cohete).count();
                assert_eq!(quedan == 0, cae, "{rumbo:?} {lado} {margen}");
                if cae {
                    // El disparo se queda en él, y a quien dispara no le pasa nada.
                    assert!(m.disparos.is_empty() && m.vida == vida);
                }
            }
        }
    }

    #[test]
    fn un_cohete_no_se_derriba_a_traves_de_un_muro() {
        for (mapa, cae) in [("", true), ("2,1-5", false)] {
            let mut m = con_torres(mapa, 5, 0, [4.5, 2.5]);
            let [yo, el] = [[2.6, 0.5, 2.5], [1.4, 0.5, 2.5]];
            assert_eq!(se_ven(&m.tablero, yo, el), cae, "{mapa}");
            let mira = Mira {
                ojo: yo,
                rayo: [-1.0, 0.0, 0.0],
                hasta: 30.0,
            };
            let mut suyo = Disparo::enemigo(el, yo, FUEGO, 1);
            suyo.cohete = true;
            let mut disparos = vec![Disparo::que_entra(yo, &mira, 0), suyo];
            m.derribar_cohetes(&mut disparos, 0.02);
            assert_eq!(disparos.is_empty(), cae, "{mapa}");
        }
    }

    #[test]
    fn los_cohetes_salen_hacia_donde_va_a_estar_quien_vuela_recto_o_girando() {
        for gira in [0.0, 0.5, -0.8, 1.2] {
            // Lo que se separan de él los cohetes, con la corrección y sin ella.
            let pasan = [100.0, 0.0].map(|correccion| {
                let mut m = con_cohetes(15.0, |c| c.cohetes.correccion = correccion);
                m.config.sin_dano = true;
                m.enemigos[0].vision(60.0);
                let (mut rumbo, mut sitio) = (0.0f32, [15.0, 3.0, 40.0]);
                let mut cerca: Vec<f32> = Vec::new();
                for i in 0..200 {
                    rumbo += gira * DT;
                    m.nave.velocidad = por(crate::nave::direccion(rumbo, 0.0), 6.0);
                    sitio = suma(sitio, por(m.nave.velocidad, DT));
                    m.cuerpo.poner(sitio);
                    m.escudo = 0.0;
                    m.mover_enemigos(DT);
                    // El primero que sale una vez que ya sabe cómo gira.
                    if i > 60 && !m.disparos.is_empty() {
                        break;
                    }
                    m.disparos.clear();
                }
                assert!(!m.disparos.is_empty(), "tenía que lanzar");
                let mut d = m.disparos.swap_remove(0);
                for _ in 0..300 {
                    rumbo += gira * DT;
                    sitio = suma(sitio, por(crate::nave::direccion(rumbo, 0.0), 6.0 * DT));
                    d.avanzar(d.rapidez * DT);
                    cerca.push(largo(resta(d.sitio, sitio)));
                }
                cerca.into_iter().fold(f32::MAX, f32::min)
            });
            // Un cohete sale de su tubo y no del centro de la cabeza: hasta 0.65 al lado.
            // Quien gira mucho a veces vuelve sobre un cohete que iba mal: eso no cuenta.
            let mal = gira.abs() > 0.6 || pasan[1] > 1.5;
            assert!(pasan[0] < 0.95 && mal, "{gira}: {pasan:?}");
        }
    }

    #[test]
    fn a_una_de_cohetes_se_le_rompe_la_caja_entera_y_deja_de_lanzar() {
        let mut m = con_cohetes(20.0, |_| ());
        let c = &m.enemigos[0].cuerpo;
        let caja = c.desde_el_eje(c.torre.as_ref().unwrap().centro_de_la_caja());
        assert!(c.toca_canon(caja, 0.0));
        m.herir_canon(0, 9, caja);
        assert!(m.enemigos[0].canon == 1 && !m.enemigos[0].desarmada());
        pasar(&mut m, 2.0, Ordenes::default());
        assert!(m.disparos.iter().any(|d| d.cohete));
        m.herir_canon(0, 5, caja);
        assert!(m.enemigos[0].desarmada());
        assert!(m.enemigos[0].cuerpo.toca_canon(caja, 0.0));
        m.disparos.clear();
        pasar(&mut m, 5.0, Ordenes::default());
        assert!(m.disparos.is_empty());
        // Y cae con la mitad de golpes que una de las otras.
        let mut golpes = 0;
        while !m.enemigos.is_empty() {
            let sitio = m.enemigos[0].cuerpo.centro();
            m.herir_enemigo(0, [0.0, 0.0, 1.0], sitio, 1);
            golpes += 1;
        }
        assert_eq!(golpes, 21);
    }

    #[test]
    fn una_torre_tumbada_recibe_y_dispara_como_las_de_pie() {
        let mut m = alrededor_de(Capital::Daga, [60, 240]);
        m.enemigos
            .retain(|e| e.tipo == Tipo::Ortoedro && e.cuerpo.arriba()[1] < 0.5);
        m.enemigos.truncate(1);
        let (arriba, boca) = {
            let c = &m.enemigos[0].cuerpo;
            (c.arriba(), c.boca())
        };
        let c = &m.enemigos[0].cuerpo;
        assert!(c.toca(c.centro(), 0.0, 0.0) && c.toca(c.cabeza(), 0.0, 0.0));
        let punta = suma(c.centro(), por(arriba, 0.45 * ALTO));
        assert!(c.toca(punta, 0.0, 0.0) && !c.toca(suma(punta, por(arriba, 4.0)), 0.0, 0.0));
        assert!(largo(resta(c.mas_cerca(punta), punta)) < 1e-3);
        assert!(
            c.bocas().unwrap().iter().all(|b| c.toca_canon(*b, 0.1)) && !c.toca_canon(boca, 0.1)
        );
        // Apunta a quien tiene enfrente, y sus disparos salen hacia él.
        let yo = suma(c.cabeza(), por(arriba, 12.0));
        llevar(&mut m, yo);
        (m.escudo, m.config.frente_nave, m.nave.velocidad) = (0.0, 360.0, [0.0; 3]);
        let jugador = Jugador {
            sitio: [yo[0], yo[2]],
            centro: yo,
            velocidad: [0.0; 3],
            viraje: [0.0; 3],
            frente: [0.0, 0.0, 1.0],
            frentes: [360.0, 360.0],
        };
        let dispara = (0..300).any(|_| {
            repartir_turnos(&mut m.enemigos, [1, 1], Some(jugador));
            let e = &mut m.enemigos[0];
            e.avanzar(DT, &m.tablero, Some(jugador), &[], &mut m.azar)
        });
        let c = &m.enemigos[0].cuerpo;
        let sale = unitario(resta(c.boca(), c.cabeza()));
        assert!(dispara && escalar(sale, unitario(resta(yo, c.cabeza()))) > 0.99);
    }

    #[test]
    fn los_enemigos_se_reparten_por_toda_la_nave() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [60, 240]);
            // De cada clase, la mitad por fuera de la cubierta.
            for (tipo, cuantos) in [
                (Tipo::Aerodeslizador, 6),
                (Tipo::Caza, 3),
                (Tipo::Mecha, 6),
                (Tipo::Ligero, 3),
                (Tipo::Bipedo, 2),
                (Tipo::Acorazado, 1),
            ] {
                let suyos = m.enemigos.iter().filter(|e| e.tipo == tipo);
                let fuera = suyos.filter(|e| e.fuera.is_some() || e.cuerpo.marco.is_some());
                assert_eq!(fuera.count(), cuantos, "{capital:?} {tipo:?}");
            }
            // Los mechas andan pegados al casco, los hay debajo y no se paran.
            let f = m.tablero.fuera.clone().unwrap();
            m.enemigos
                .retain(|e| e.cuerpo.marco.is_some() && !e.tipo.vigila());
            let debajo = m.enemigos.iter().filter(|e| e.cuerpo.arriba()[1] < 0.0);
            assert!(debajo.count() > 0, "{capital:?}");
            // Desde el principio, su cañón está donde él.
            for e in &m.enemigos {
                assert!(largo(resta(e.boca(), e.cuerpo.centro())) < 2.5);
            }
            let mut anda = vec![0.0; m.enemigos.len()];
            for _ in 0..1200 {
                let antes: Vec<V3> = m.enemigos.iter().map(|e| e.cuerpo.suelo()).collect();
                m.mover_enemigos(DT);
                for (i, e) in m.enemigos.iter().enumerate() {
                    let pies = e.cuerpo.suelo();
                    let paso = largo(resta(pies, antes[i]));
                    // Al doblar una arista del casco, alguno da de vez en cuando un paso algo más largo.
                    assert!(paso < 0.3, "{capital:?} {paso}");
                    anda[i] += paso;
                    assert!(f.chapa.roza(pies, 0.3).is_some(), "{capital:?} {pies:?}");
                    assert!(!f.chapa.dentro(e.cuerpo.centro()), "{capital:?} {pies:?}");
                }
            }
            let quietos = anda.iter().filter(|a| **a < 5.0).count();
            assert!(quietos <= 1, "{capital:?} {anda:?}");
        }
    }

    #[test]
    fn los_aerodeslizadores_de_fuera_van_a_por_el_jugador_y_huyen_si_les_disparan() {
        let mut m = alrededor_de(Capital::Daga, [60, 240]);
        m.enemigos
            .retain(|e| e.aerodeslizador.is_some() && e.fuera.is_some());
        m.enemigos.truncate(1);
        let suyo = m.enemigos[0].cuerpo.centro();
        // A su vista, donde quepa.
        let yo = (0..500)
            .map(|_| suma(suyo, por(unitario(m.azar.flecha()), 9.5)))
            .find(|p| !m.tablero.choca_bola(*p, 1.0) && se_ven(&m.tablero, *p, suyo))
            .unwrap();
        llevar(&mut m, yo);
        m.escudo = 0.0;
        let lejos = |m: &Mundo| largo(resta(m.enemigos[0].cuerpo.centro(), yo));
        for _ in 0..600 {
            m.mover_enemigos(DT);
        }
        assert!(lejos(&m) < 9.0, "{}", lejos(&m));
        m.enemigos[0].recibir(yo, 20.0);
        // En algún momento deja de estar a la vista.
        let huye = (0..900).any(|_| {
            m.mover_enemigos(DT);
            let c = m.enemigos[0].cuerpo.centro();
            lejos(&m) > 14.0 || !se_ven(&m.tablero, c, yo)
        });
        assert!(huye, "{}", lejos(&m));
    }

    #[test]
    fn los_cazas_de_fuera_rodean_la_nave_para_llegar_y_no_se_meten_en_ella() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [20, 80]);
            m.enemigos.retain(|e| e.fuera.is_some());
            let f = m.tablero.fuera.clone().unwrap();
            // Quieta debajo de la nave, donde se la busca.
            let yo = [10.0, f.chapa.min[1] - 8.0, 40.0];
            llevar(&mut m, yo);
            let presa = Some(yo);
            let mut cerca = vec![f32::MAX; m.enemigos.len()];
            let mut azar = Azar::new();
            for (i, e) in m.enemigos.iter_mut().enumerate() {
                // Empiezan por encima de la cubierta.
                e.cuerpo
                    .poner([4.0 + 5.0 * i as f32, 12.0, 20.0 + 18.0 * i as f32]);
                let mut caza = Caza::new(ModeloDeCaza::Dagger, 0.0, 6.0);
                let mut sitio = e.cuerpo.centro();
                for _ in 0..3000 {
                    let otros = &[];
                    sitio = caza.volar(
                        DT, sitio, presa, None, None, 6.0, &m.tablero, otros, &mut azar,
                    );
                    assert!(!m.tablero.choca(sitio), "{capital:?} {sitio:?}");
                    cerca[i] = cerca[i].min(largo(resta(sitio, yo)));
                }
            }
            assert!(cerca.iter().all(|c| *c < 6.0), "{capital:?} {cerca:?}");
        }
    }

    #[test]
    fn los_disparos_y_las_bombas_dan_en_el_casco() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [60, 240]);
            m.enemigos.clear();
            let f = m.tablero.fuera.clone().unwrap();
            // Desde debajo, apuntando hacia arriba, la mira da en la panza.
            let desde = [30.0, f.chapa.min[1] - 6.0, 118.0];
            let da = m.en_linea(desde, [0.0, 1.0, 0.0], [0.0, 80.0]).unwrap();
            let en = suma(desde, [0.0, da + 0.1, 0.0]);
            assert!(m.tablero.choca(en), "{capital:?} {da} {en:?}");
            assert!(!se_ven(&m.tablero, desde, [30.0, 5.0, 118.0]));
            // Una bomba soltada por fuera cae siempre en el casco, también desde debajo.
            for en in [
                [-3.0, 14.0, 180.0],
                [f.chapa.max[0] + 6.0, -4.0, 180.0],
                desde,
            ] {
                llevar(&mut m, en);
                m.nave.base.poner(m.tablero.arriba(en));
                let (cae, _) = m.donde_caeria();
                let toca = m.tablero.sale(cae, 1.0).is_some();
                assert!(toca, "{capital:?} {en:?} {cae:?}");
            }
        }
    }

    #[test]
    fn siguiendo_recto_se_da_la_vuelta_a_la_nave_con_el_casco_siempre_abajo() {
        for capital in CAPITALES {
            for frente in [1.571, -1.571] {
                let mut m = alrededor_de(capital, [60, 240]);
                m.enemigos.clear();
                llevar(&mut m, [30.0, 14.0, 120.0]);
                let ordenes = Ordenes {
                    frente,
                    ..Default::default()
                };
                m.nave.rumbo = frente;
                let f = m.tablero.fuera.clone().unwrap();
                let (mut debajo, mut mal, mut fuera) = (false, 0, 0);
                for _ in 0..(150.0 / DT) as usize {
                    let antes = m.nave.base.arriba();
                    m.volar(DT, &ordenes);
                    let (yo, sube) = (m.centro(), m.nave.base.arriba());
                    // Nunca gira de golpe.
                    let gira = escalar(antes, sube).min(1.0).acos();
                    assert!(
                        gira < 1.2 * m.tablero.giro_gravedad() * DT,
                        "{capital:?} {gira}"
                    );
                    if m.tablero.a_bordo(yo) {
                        continue;
                    }
                    fuera += 1;
                    // Mirando hacia abajo casi siempre se ve el casco. De lejos, al doblar una punta, no.
                    mal += f.chapa.alcanza(yo, por(sube, -1.0), 60.0).is_none() as usize;
                    debajo |= sube[1] < -0.8;
                }
                assert!(debajo, "{capital:?} {frente} {:?}", m.centro());
                assert!(
                    mal * 5 < 2 * fuera,
                    "{capital:?} {frente}: {mal} de {fuera}"
                );
            }
        }
    }

    #[test]
    fn los_que_vuelan_fuera_tienen_el_casco_abajo_y_los_de_la_cubierta_como_siempre() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [60, 240]);
            llevar(&mut m, [30.0, 14.0, 6.0]);
            let (mut bien, mut total) = (0, 0);
            for i in 0..600 {
                // Primero, tal como aparecen.
                if i > 0 {
                    m.mover_enemigos(DT);
                }
                for e in m
                    .enemigos
                    .iter()
                    .filter(|e| e.caza.is_some() || e.aerodeslizador.is_some())
                {
                    let (centro, sube) = (e.cuerpo.centro(), e.cuerpo.arriba());
                    let toca = m.tablero.arriba(centro);
                    if toca == [0.0; 3] {
                        // En medio de un aro no hay abajo.
                        continue;
                    }
                    if e.aerodeslizador.is_some() && e.fuera.is_none() {
                        assert_eq!(sube, ARRIBA);
                    } else if i == 0 || e.aerodeslizador.is_some() {
                        total += 1;
                        bien += (escalar(sube, toca) > 0.8) as usize;
                        assert!(
                            i > 0 || escalar(sube, toca) > 0.99,
                            "{capital:?} {:?}",
                            e.tipo
                        );
                    }
                }
            }
            // Al pasar por un filo tardan un poco en darse la vuelta.
            assert!(bien * 100 > 85 * total, "{capital:?} {bien} de {total}");
        }
    }

    #[test]
    fn sin_la_gravedad_del_casco_abajo_es_siempre_lo_mismo() {
        let mut config = Config {
            gravedad_casco: false,
            ..Config::default()
        };
        config.clases[Tipo::Caza as usize].cuantos = 4;
        let mut m = Mundo::new(&config, Tablero::new(&config, Some("")).unwrap());
        for en in [[30.0, -40.0, 120.0], [90.0, -5.0, 40.0]] {
            llevar(&mut m, en);
            m.volar(DT, &Ordenes::default());
            assert_eq!(
                (m.tablero.arriba(en), m.nave.base.arriba()),
                (ARRIBA, ARRIBA)
            );
        }
    }

    #[test]
    fn enderezarse_no_cambia_lo_que_se_ve() {
        let mut nave = Nave::new(6.0);
        nave.base.poner(unitario([0.4, -0.8, 0.3]));
        (nave.rumbo, nave.alza) = (0.9, 0.5);
        let ejes = |n: &Nave| [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0]].map(|v| n.giro().girar(v));
        let antes = ejes(&nave);
        nave.enderezar();
        nave.posar([nave.rumbo, nave.alza, 0.0], 6.0, 0.0);
        for (a, b) in antes.into_iter().zip(ejes(&nave)) {
            assert!(largo(resta(a, b)) < 1e-3, "{a:?} {b:?}");
        }
        // Y al rato está derecha.
        nave.posar([nave.rumbo, nave.alza, 0.0], 6.0, 5.0);
        assert!(nave.giro().girar([1.0, 0.0, 0.0])[1].abs() < 1e-3);
    }

    #[test]
    fn un_nivel_entero_con_todos_volando_fuera_no_mete_a_nadie_en_el_casco() {
        for capital in CAPITALES {
            let mut m = alrededor_de(capital, [20, 80]);
            let mut azar = Azar::new();
            let mut ordenes = Ordenes {
                disparar: true,
                ..Default::default()
            };
            for i in 0..2400 {
                if i % 70 == 0 {
                    let f = m.tablero.fuera.as_ref().unwrap();
                    let meta = f.limites().map(|[a, b]| a + (b - a) * azar.parte());
                    let [rumbo, alza] = crate::caza::angulos(resta(meta, m.centro()));
                    (ordenes.frente, ordenes.alza) = (rumbo, alza);
                }
                m.avanzar(DT, &ordenes);
                for e in &m.enemigos {
                    let c = e.cuerpo.centro();
                    assert!(!m.tablero.choca(c), "{capital:?} {:?} {c:?}", e.tipo);
                    let suyo = e.fuera.is_some() || e.cuerpo.marco.is_some();
                    let anda = !suyo && !e.tipo.vigila() && e.caza.is_none();
                    assert!(!anda || m.tablero.a_bordo(c), "{:?} {c:?}", e.tipo);
                }
            }
        }
    }

    /// Los de la cubierta de cada tipo.
    fn de_cubierta(m: &Mundo) -> [usize; TIPOS.len()] {
        TIPOS.map(|t| {
            let suyos = m.enemigos.iter().filter(|e| e.en_la_cubierta());
            suyos.filter(|e| e.tipo == t).count()
        })
    }

    /// Quita de la cubierta los que sobran para que queden unos cuantos.
    fn dejar(m: &mut Mundo, quedan: usize) {
        while de_cubierta(m).iter().sum::<usize>() > quedan {
            let i = m.enemigos.iter().position(|e| e.en_la_cubierta());
            m.enemigos.remove(i.unwrap());
        }
    }

    /// Deja pasar un tiempo con la nave escondida. Devuelve cuándo ha aparecido cada enemigo.
    fn esperar_en_el_puesto(m: &mut Mundo, segundos: f32) -> Vec<(f32, Tipo)> {
        let mut salen = Vec::new();
        for i in 0..(segundos / DT) as usize {
            let habia = m.enemigos.len();
            m.reponer_enemigos(DT);
            if m.enemigos.len() > habia {
                salen.push((i as f32 * DT, m.enemigos.last().unwrap().tipo));
            }
            m.mover_enemigos(DT);
        }
        salen
    }

    fn con_hangares() -> Mundo {
        let mut m = alrededor_de(Capital::Daga, [60, 240]);
        m.escudo = f32::INFINITY;
        assert_eq!(m.hangares.len(), 2);
        m
    }

    #[test]
    fn los_hangares_reponen_a_los_eliminados_de_ocho_en_ocho_segundos() {
        let mut m = con_hangares();
        let (enteros, total) = (de_cubierta(&m), m.plazas.iter().sum::<usize>());
        assert!(enteros == m.plazas && total >= 10, "{enteros:?}");
        // Mientras quede el 70 % no sale nadie.
        let justos = (total as f32 * 0.7).ceil() as usize;
        dejar(&mut m, justos);
        assert!(esperar_en_el_puesto(&mut m, 20.0).is_empty());
        dejar(&mut m, justos - 1);
        let faltan = total + 1 - justos;
        let salen = esperar_en_el_puesto(&mut m, 8.0 * faltan as f32 + 30.0);
        // Sigue hasta que vuelven a estar todos, y ni uno más.
        assert_eq!(salen.len(), faltan);
        assert_eq!(de_cubierta(&m), enteros);
        assert!(m.repone.is_none());
        // Alguno puede tardar un poco más, si hay otro delante de la puerta.
        assert!((7.9..10.5).contains(&salen[0].0), "{salen:?}");
        for par in salen.windows(2) {
            let pasa = par[1].0 - par[0].0;
            assert!((7.9..10.5).contains(&pasa), "{salen:?}");
        }
    }

    #[test]
    fn quien_sale_de_un_hangar_cruza_su_puerta_y_se_va_a_lo_suyo() {
        for (tipo, cual) in [
            (Tipo::Caza, 0),
            (Tipo::Aerodeslizador, 0),
            (Tipo::Mecha, 1),
            (Tipo::Ligero, 1),
            (Tipo::Bipedo, 1),
            (Tipo::Acorazado, 1),
        ] {
            let mut m = con_hangares();
            m.enemigos.clear();
            m.sacar(tipo, cual);
            let hangar = m.hangares[cual].hangar;
            let [dentro, fuera] = hangar.salida();
            let e = &m.enemigos[0];
            assert!(e.sale.is_some() && e.guardia.is_some());
            assert!(largo(resta(e.cuerpo.suelo(), dentro)) < 0.01, "{tipo:?}");
            // Mira hacia fuera, y no puede salir otro a la vez.
            assert!(!m.puerta_libre(cual));
            let mut antes = e.cuerpo.sitio[1];
            while m.enemigos[0].sale.is_some() {
                m.mover_enemigos(DT);
                let z = m.enemigos[0].cuerpo.sitio[1];
                assert!(z <= antes && antes - z < 0.3, "{tipo:?}");
                antes = z;
            }
            assert!(largo(resta(m.enemigos[0].cuerpo.suelo(), fuera)) < 0.3);
            // Después anda por ahí, sin volver a meterse en él.
            let mut se_fue = false;
            for _ in 0..1800 {
                m.mover_enemigos(DT);
                assert!(!m.tablero.choca(m.enemigos[0].cuerpo.centro()), "{tipo:?}");
                // Al patrullar puede volver a pasar por delante.
                se_fue |= m.puerta_libre(cual);
            }
            assert!(se_fue, "{tipo:?}");
        }
    }

    #[test]
    fn a_un_hangar_primero_se_le_gasta_el_escudo_y_sin_el_ya_no_repone() {
        for cual in 0..2 {
            let mut m = con_hangares();
            let hangar = m.hangares[cual].hangar;
            let [x, z] = hangar.sitio;
            let punto = [x, 0.8 * hangar.alto(), z];
            let tira = |m: &mut Mundo, fuerza: usize, rompe: usize| {
                let mut d = Disparo::enemigo(punto, suma(punto, [0.0, 0.0, 1.0]), 0, 0);
                (d.dano, d.fuerza, d.rompe) = (None, fuerza, rompe);
                assert!(m.impacta(&d, 0.05));
                let h = m.hangares[cual];
                (h.escudo, h.vida)
            };
            // Con el escudo en pie, los disparos normales y las bombas no le hacen nada.
            assert_eq!(tira(&mut m, 50, 0), (100, 100));
            m.estallar(suma(punto, [0.0, 1.0, 0.0]), None);
            assert_eq!(tira(&mut m, 0, 60), (40, 100));
            assert_eq!(tira(&mut m, 0, 60), (0, 100));
            // Sin él, los que van contra escudos tampoco.
            assert_eq!(tira(&mut m, 0, 60), (0, 100));
            assert_eq!(tira(&mut m, 60, 0), (0, 40));
            assert!(m.tablero.choca(punto));
            assert_eq!(tira(&mut m, 60, 0), (0, 0));
            // Quedan los escombros, y por encima se pasa.
            assert!(!m.tablero.choca(punto) && m.tablero.choca([x, 0.5, z]));
            assert!(!m.cascotes.is_empty() && m.tablero.hangar_en([x, 0.5, z]) == Some(cual));
            // Los suyos ya no vuelven; los del otro, sí.
            dejar(&mut m, 0);
            let salen = esperar_en_el_puesto(&mut m, 60.0);
            assert!(salen.len() >= 5, "{salen:?}");
            assert!(salen.iter().all(|(_, t)| !hangar.saca(*t)));
        }
    }

    #[test]
    fn los_hangares_se_pueden_ajustar() {
        let mut m = con_hangares();
        m.config.reponer_desde = 0.0;
        dejar(&mut m, 0);
        assert!(esperar_en_el_puesto(&mut m, 30.0).is_empty());
        (m.config.reponer_desde, m.config.reponer_cada) = (100.0, 3.0);
        let salen = esperar_en_el_puesto(&mut m, 30.0);
        assert!((7..=10).contains(&salen.len()), "{salen:?}");
    }

    #[test]
    fn un_mecha_que_anda_por_encima_de_un_hangar_cae_con_el() {
        let mut m = con_hangares();
        m.enemigos.clear();
        let hangar = m.hangares[1].hangar;
        let mut mecha = Enemigo::new(Tipo::Mecha, hangar.sitio, &m.config);
        mecha.cuerpo.pies = hangar.alto();
        m.enemigos.push(mecha);
        m.hangares[1].escudo = 0;
        m.herir_hangar(1, 100, hangar.bulto()[0]);
        assert!(m.enemigos.is_empty());
    }

    /// Los puntos estratégicos de la cubierta, que son los que cuentan para las corbetas.
    fn de_la_cubierta(m: &Mundo) -> Vec<usize> {
        let suyos = (m.objetivos.iter().enumerate())
            .filter(|(_, o)| o.clase == Meta::Punto && o.fuera.is_none());
        suyos.map(|(i, _)| i).collect()
    }

    fn con_corbetas(capital: Capital) -> Mundo {
        let mut m = alrededor_de(capital, [60, 240]);
        assert_eq!(m.corbetas.len(), 2);
        m.enemigos.clear();
        m.hangares.clear();
        m.escudo = 0.0;
        m
    }

    /// Lo mismo en los ocho modelos.
    fn en_todas(m: &mut Mundo, cambia: impl Fn(&mut Propios)) {
        m.config.corbetas.cada.iter_mut().for_each(cambia);
    }

    #[test]
    fn cada_corbeta_pelea_con_lo_suyo() {
        use crate::corbetas::modelos::Modelo::{Anvil, Nautilus};
        let mut m = con_corbetas(Capital::Daga);
        let a = &mut m.config.corbetas;
        (a.activar, a.modelos) = (0.0, [Some(Anvil), Some(Nautilus)]);
        let uno = &mut a.cada[Anvil as usize];
        (uno.vida, uno.escudo, uno.tamano) = (300, 7, 12.0);
        (uno.canones, uno.lanzaderas, uno.torretas, uno.cupulas) = (2, 0, 2, 0);
        uno.color_disparos = 0x112233;
        let otro = &mut a.cada[Nautilus as usize];
        (otro.canones, otro.lanzaderas, otro.torretas, otro.cupulas) = (0, 1, 0, 1);
        let ajustes = *a;
        m.corbetas = corbetas::escoltas(&ajustes, &m.tablero, &mut m.azar);
        let ve = |c: &Corbeta| (c.vida, c.escudo);
        assert_eq!(
            [ve(&m.corbetas[0]), ve(&m.corbetas[1])],
            [(300, 7), (100, 50)]
        );
        assert!(m.corbetas[0].escala() < m.corbetas[1].escala());
        // Los del morro y las torretas, por pares iguales.
        for (c, suyas) in m.corbetas.iter().zip([[2, 0, 2], [0, 1, 1]]) {
            let suyo = ajustes.de(c.modelo);
            let lleva = [
                c.bocas(suyo).len(),
                c.lanzaderas(suyo).count(),
                c.torretas(suyo).count(),
            ];
            assert_eq!(lleva, suyas);
        }
        let [a, b] = m.corbetas[0].bocas(ajustes.de(Anvil))[..] else {
            panic!()
        };
        let medio = por(suma(a, b), 0.5);
        let eje = resta(medio, m.corbetas[0].centro);
        let derecha = resta(m.corbetas[0].en([1.0, 0.0, 0.0]), m.corbetas[0].centro);
        assert!(escalar(eje, derecha).abs() < 1e-3);
        // Y es lo que disparan: los suyos salen de a dos, con la mitad del daño de los cuatro.
        let mut salen = [0; 4];
        for _ in 0..60 * 60 {
            m.cuerpo.poner([30.0, 10.0, 120.0]);
            m.disparos.clear();
            m.mover_corbetas(1.0 / 60.0);
            let del_morro = m.disparos.iter().filter(|d| !d.cohete && d.de == 4).count();
            assert!(del_morro == 0 || del_morro == 2);
            salen[0] += del_morro;
            for (i, de) in [(1, 2), (2, 3)] {
                salen[i] += m
                    .disparos
                    .iter()
                    .filter(|d| !d.cohete && d.de == de)
                    .count();
            }
            salen[3] += m.disparos.iter().filter(|d| d.cohete).count();
        }
        assert!(salen.iter().all(|n| *n > 0), "{salen:?}");
        // Sin nada, no dispara.
        en_todas(&mut m, |c| {
            (c.canones, c.lanzaderas, c.torretas, c.cupulas) = (0, 0, 0, 0);
        });
        for _ in 0..60 * 20 {
            m.cuerpo.poner([30.0, 10.0, 120.0]);
            m.disparos.clear();
            m.mover_corbetas(1.0 / 60.0);
            assert!(m.disparos.is_empty());
        }
    }

    /// Quieto en un sitio mientras pasa el tiempo.
    fn esperar_quieto(m: &mut Mundo, sitio: V3, segundos: f32) {
        for _ in 0..(segundos * 60.0) as usize {
            m.cuerpo.poner(sitio);
            m.avanzar(1.0 / 60.0, &Ordenes::default());
        }
    }

    #[test]
    fn las_corbetas_escoltan_las_cinco_naves_sin_tocarlas_y_se_activan_con_tres_puntos_de_cuatro() {
        for capital in CAPITALES {
            let mut m = con_corbetas(capital);
            let quietas: Vec<_> = m.corbetas.iter().map(|c| c.centro).collect();
            assert!(quietas[0][0] < 0.0 && quietas[1][0] > 60.0, "{quietas:?}");
            for c in &m.corbetas {
                assert!(m.tablero.dentro(c.centro, 2.0), "{capital:?} {quietas:?}");
                for z in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    assert!(
                        !m.tablero.choca_bola(c.en([0.0, 0.0, z]), 1.4),
                        "{capital:?}"
                    );
                }
            }
            let sitio = [30.0, 8.0, 120.0];
            let puntos = de_la_cubierta(&m);
            assert_eq!(puntos.len(), 4);
            for i in &puntos[..2] {
                m.objetivos[*i].vida = 0;
            }
            esperar_quieto(&mut m, sitio, 1.0);
            // Con la mitad siguen en su sitio, y sin disparar.
            let ahora: Vec<_> = m.corbetas.iter().map(|c| c.centro).collect();
            assert!(ahora == quietas && m.disparos.is_empty() && m.corbetas_activas.is_none());
            m.objetivos[puntos[2]].vida = 0;
            let alto = corbetas::altura(&m.config.corbetas, &m.tablero);
            let mut disparan = [false; 2];
            for _ in 0..40 {
                esperar_quieto(&mut m, sitio, 0.5);
                disparan[0] |= m.disparos.iter().any(|d| d.cohete);
                disparan[1] |= m.disparos.iter().any(|d| !d.cohete && d.de == 4);
                for c in &m.corbetas {
                    for z in [-1.0, 0.0, 1.0] {
                        assert!(
                            !m.tablero.choca_bola(c.en([0.0, 0.0, z]), 1.0),
                            "{capital:?}"
                        );
                    }
                }
            }
            assert_eq!(disparan, [true; 2], "{capital:?}");
            let f = m.tablero.fuera.as_ref().unwrap();
            let techo = f.limites()[1][1];
            for c in &m.corbetas {
                let [x, y, z] = c.centro;
                // Por encima del jugador, cerca, y sin pasar del 90 %.
                assert!(y <= alto + 0.1 && (alto - 0.9 * techo).abs() < 0.1);
                let encima = y - sitio[1];
                assert!((5.0..25.0).contains(&encima), "{capital:?} {encima}");
                // Por encima de la nave capital.
                assert!(x > f.chapa.min[0] - 1.0 && x < f.chapa.max[0] + 1.0);
                assert!(z > f.chapa.min[2] - 1.0 && z < f.chapa.max[2] + 1.0);
            }
            let [a, b] = [0, 1].map(|i| m.corbetas[i].centro);
            assert!(largo(resta(a, b)) > 8.0, "{capital:?} {a:?} {b:?}");
            // Lo persiguen de punta a punta de la nave sin tocar nada, y si sube, hasta su altura.
            for paso in 0..60 {
                let z = 120.0 + 100.0 * (paso as f32 * std::f32::consts::TAU / 60.0).sin();
                let x = 30.0 + 20.0 * (paso as f32 * std::f32::consts::TAU / 20.0).sin();
                for _ in 0..30 {
                    m.cuerpo.poner([x, 9.0, z]);
                    m.mover_corbetas(1.0 / 30.0);
                    for c in &m.corbetas {
                        for z in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                            let punto = c.en([0.0, 0.0, z]);
                            assert!(!m.tablero.choca_bola(punto, 1.0), "{capital:?} {punto:?}");
                        }
                    }
                }
            }
            for _ in 0..60 * 20 {
                m.cuerpo.poner([30.0, techo - 3.0, 120.0]);
                m.mover_corbetas(1.0 / 60.0);
            }
            assert!(m.corbetas.iter().all(|c| (c.centro[1] - alto).abs() < 1.0));
        }
    }

    #[test]
    fn a_una_corbeta_hay_que_quitarle_el_escudo_y_el_blindaje_para_la_mitad() {
        let mut m = con_corbetas(Capital::Daga);
        let ajustes = *m.config.corbetas.de(m.corbetas[0].modelo);
        let punto = m.corbetas[0].centro;
        m.herir_corbeta(0, 10, punto);
        assert_eq!(m.corbetas[0].vida, ajustes.vida);
        // Atacarla la despierta, a ella sola.
        assert!(m.corbetas[0].activa && !m.corbetas[1].activa);
        assert!(m.para_el_de_la_corbeta(0, ajustes.escudo, punto));
        assert!(!m.para_el_de_la_corbeta(0, 5, punto));
        m.herir_corbeta(0, 10, punto);
        assert_eq!(m.corbetas[0].vida, ajustes.vida - 5);
        for _ in 0..2 * ajustes.vida - 11 {
            m.herir_corbeta(0, 1, punto);
        }
        assert_eq!((m.corbetas.len(), m.corbetas[0].vida), (2, 1));
        m.herir_corbeta(0, 1, punto);
        assert_eq!(m.corbetas.len(), 1);
        assert!(m.cascotes.len() >= ajustes.trozos && !m.destellos.is_empty());
        // Sin ellas se gana igual.
        m.objetivos.iter_mut().for_each(|o| o.vida = 0);
        assert!(m.ganada());
    }

    #[test]
    fn a_una_corbeta_le_dan_los_disparos_las_bombas_y_la_mira() {
        let mut m = con_corbetas(Capital::Lanza);
        m.corbetas[1].escudo = 0;
        let centro = m.corbetas[1].centro;
        let desde = suma(centro, [0.0, 0.0, 20.0]);
        let lejos = m.en_linea(desde, [0.0, 0.0, -1.0], [0.0, 60.0]).unwrap();
        let medio = 1.2 * m.corbetas[1].escala();
        assert!(lejos > 20.0 - medio && lejos < 21.0, "{lejos}");
        disparar_a(&mut m, desde, centro, 4);
        let vida = m.config.corbetas.de(m.corbetas[1].modelo).vida;
        assert_eq!(m.corbetas[1].vida, vida - 4);
        // Y chocar con ella quita vida.
        m.config.sin_dano = false;
        m.barrera = 0.0;
        let antes = m.vida;
        m.cuerpo.poner(centro);
        m.mover_corbetas(1.0 / 60.0);
        assert!(m.vida < antes);
        m.corbetas[1].activa = false;
        let (sitio, habia) = (suma(centro, [0.0, 1.6, 0.0]), m.corbetas[1].vida);
        m.estallar(sitio, None);
        assert!(m.corbetas[1].vida < habia);
    }

    #[test]
    fn los_disparos_de_una_corbeta_dan_al_que_sigue_recto() {
        let mut m = con_corbetas(Capital::Tridente);
        m.config.sin_dano = false;
        (m.config.corbetas.activar, m.barrera) = (0.0, 0.0);
        m.config.nave = m.modelo();
        let sitio = [30.0, 10.0, 120.0];
        let mut minima = m.vida;
        for _ in 0..60 * 40 {
            m.cuerpo.poner(sitio);
            m.barrera = 0.0;
            m.nave.velocidad = [0.0; 3];
            m.mover_corbetas(1.0 / 60.0);
            m.mover_disparos(1.0 / 60.0);
            minima = minima.min(m.vida);
            if !m.vivo() {
                break;
            }
        }
        assert!(minima == 0, "{minima}");
    }

    #[test]
    fn el_dano_se_ve_donde_dan_y_no_quita_ninguna_pieza() {
        let ve = |m: &Mundo| {
            let e = &m.enemigos[0];
            let cuadro = Cuadro::de_enemigo(e).unwrap();
            e.heridas.puestas(&cuadro).1
        };
        // A un mecha y a una torre: el primero, cerca del impacto. Con más, en más sitios.
        let config = sin_municiones();
        for tipo in [Tipo::Mecha, Tipo::Ligero, Tipo::Bipedo, Tipo::Acorazado] {
            let mut m = mundo("");
            m.enemigos.push(Enemigo::new(tipo, [5.5, 5.5], &config));
            m.poner_heridas(DT);
            assert!(!m.enemigos[0].heridas.hay());
            let centro = m.enemigos[0].cuerpo.centro();
            let punto = suma(centro, [0.0, 0.3, 0.6]);
            m.herir_enemigo(0, [0.0, 0.0, 1.0], punto, 1);
            m.poner_heridas(DT);
            let una = ve(&m);
            assert!(!una.is_empty(), "{tipo:?}");
            let lejos = largo(resta(una[0].sitio, punto));
            assert!(lejos < 0.7, "{tipo:?} {lejos}");
            while m.enemigos[0].danado() < 0.7 {
                m.herir_enemigo(0, [0.0, 0.0, 1.0], punto, 1);
            }
            m.poner_heridas(DT);
            assert!(ve(&m).len() > una.len().max(4), "{tipo:?}");
        }
        // Una torre sin cañones, pero con la base sana, también lo enseña.
        let mut m = con_cohetes(15.0, |_| {});
        let caja = m.enemigos[0].cuerpo.cabeza();
        m.herir_canon(0, 500, caja);
        m.poner_heridas(DT);
        assert!(m.enemigos[0].danado() == 0.0 && ve(&m).len() == 2);
        // El jugador lleva los suyos, y al volver no le queda ninguno.
        m.vida -= 2;
        m.poner_heridas(DT);
        assert!(m.heridas.hay());
        m.volver();
        assert!(!m.heridas.hay());
    }

    #[test]
    fn las_corbetas_se_esquivan_y_nunca_se_echan_una_encima_de_otra() {
        for (i, capital) in CAPITALES.into_iter().enumerate() {
            let mut m = con_corbetas(capital);
            m.config.corbetas.activar = 0.0;
            let tamano = [16.0, 20.0, 16.0, 12.0, 16.0][i];
            en_todas(&mut m, |c| c.tamano = tamano);
            m.corbetas = corbetas::escoltas(&m.config.corbetas, &m.tablero, &mut m.azar);
            let (mut donde, mut va) = ([30.0, 10.0, 120.0], [0.0; 3]);
            let (mut de_perfil, mut se_cruzan) = (0, 0);
            let mut orden = 0.0;
            for paso in 0..30 * 90 {
                // Cada dos segundos, a otro lado: es lo que las hace cruzarse.
                if paso % 60 == 0 {
                    let rumbo = m.azar.parte() * std::f32::consts::TAU;
                    m.nave.rumbo = rumbo;
                    va = por(crate::nave::direccion(rumbo, 0.0), 10.0 / 30.0);
                }
                donde = suma(donde, va);
                donde = [donde[0].clamp(3.0, 57.0), 10.0, donde[2].clamp(5.0, 235.0)];
                m.cuerpo.poner(donde);
                let antes: Vec<_> = m.corbetas.iter().map(|c| c.centro).collect();
                m.mover_corbetas(1.0 / 30.0);
                let [a, b] = &m.corbetas[..] else { panic!() };
                // Tampoco para esquivarse pasan de su altura.
                let alto = corbetas::altura(&m.config.corbetas, &m.tablero);
                assert!(
                    a.centro[1].max(b.centro[1]) < alto + 0.7,
                    "{capital:?} {paso}"
                );
                assert!(corbetas::holgura(a, b) > -0.02, "{capital:?} {paso}");
                if paso % 20 == 0 {
                    assert!(!corbetas::se_tocan(a, b), "{capital:?} {paso}");
                }
                for (c, antes) in m.corbetas.iter().zip(&antes) {
                    // Sin dar saltos.
                    let corre = 30.0 * largo(resta(c.centro, *antes));
                    assert!(
                        corre < 2.2 * m.config.corbetas.de(c.modelo).velocidad,
                        "{corre}"
                    );
                    for z in [-1.0, 0.0, 1.0] {
                        let punto = c.en([0.0, 0.0, z]);
                        assert!(
                            !m.tablero.choca_bola(punto, 1.0),
                            "{capital:?} {paso} {punto:?}"
                        );
                    }
                }
                de_perfil += m.corbetas.iter().filter(|c| c.de_perfil()).count();
                // De qué lado queda una de la otra, vistas desde el jugador.
                let [p, q] = [a, b].map(|c| resta(c.centro, donde));
                let ahora = (p[0] * q[2] - p[2] * q[0]).signum();
                se_cruzan += (ahora != orden) as usize;
                orden = ahora;
            }
            assert!(de_perfil > 30 * 15, "{capital:?} {de_perfil}");
            assert!(se_cruzan > 2, "{capital:?} {se_cruzan}");
        }
    }

    #[test]
    fn de_perfil_las_corbetas_disparan_con_las_torretas_del_costado() {
        let mut m = con_corbetas(Capital::Daga);
        m.config.corbetas.activar = 0.0;
        en_todas(&mut m, |c| c.cohetes = 0);
        let sitio = [30.0, 10.0, 120.0];
        let (mut laterales, mut cupulas) = (0, 0);
        // Las veces que está de perfil, y las que de verdad tiene al jugador a un costado.
        let (mut pasan, mut al_costado) = (0, 0);
        for paso in 0..60 * 60 {
            m.cuerpo.poner(sitio);
            m.disparos.clear();
            m.mover_corbetas(1.0 / 60.0);
            laterales += m.disparos.iter().filter(|d| d.de == 2).count();
            cupulas += m.disparos.iter().filter(|d| d.de == 3).count();
            if paso > 60 * 15 {
                for c in m.corbetas.iter().filter(|c| c.de_perfil()) {
                    let [x, _, z] = resta(sitio, c.centro);
                    pasan += 1;
                    al_costado +=
                        (escalar(c.frente(), unitario([x, 0.0, z])).abs() < 0.35) as usize;
                }
            }
        }
        assert!(laterales > 40 && cupulas > 40, "{laterales} {cupulas}");
        // Nada más ponerse aún está girando.
        assert!(
            pasan > 1000 && al_costado * 10 > pasan * 7,
            "{al_costado} de {pasan}"
        );
        // Sin ellas, o sin ponerse de perfil, ni uno.
        for sin_torretas in [true, false] {
            let lleva = if sin_torretas { (0, 0) } else { (4, 2) };
            en_todas(&mut m, |c| (c.torretas, c.cupulas) = lleva);
            m.config.corbetas.de_perfil = if sin_torretas { 9.0 } else { 0.0 };
            let mut tiros = 0;
            for paso in 0..60 * 30 {
                m.cuerpo.poner(sitio);
                m.disparos.clear();
                m.mover_corbetas(1.0 / 60.0);
                let cuantos = |n| m.disparos.iter().filter(|d| d.de == n).count();
                if paso > 60 * 5 {
                    tiros += cuantos(2) + if sin_torretas { cuantos(3) } else { 0 };
                }
            }
            assert_eq!(tiros, 0);
        }
    }

    #[test]
    fn las_torretas_de_una_corbeta_dan_al_jugador() {
        let mut m = con_corbetas(Capital::Tridente);
        m.config.sin_dano = false;
        let a = &mut m.config.corbetas;
        (a.activar, a.de_frente) = (0.0, 0.0);
        en_todas(&mut m, |c| (c.dano, c.cohetes) = (0, 0));
        let sitio = [30.0, 10.0, 120.0];
        let mut minima = m.vida;
        for _ in 0..60 * 60 {
            m.cuerpo.poner(sitio);
            m.barrera = 0.0;
            m.nave.velocidad = [0.0; 3];
            m.mover_corbetas(1.0 / 60.0);
            m.mover_disparos(1.0 / 60.0);
            minima = minima.min(m.vida);
            if !m.vivo() {
                break;
            }
        }
        assert!(minima == 0, "{minima}");
    }

    /// Con un mecha en la cubierta de una nave capital, o en un tablero sin nada.
    fn a_pie(modelo: Modelo, mapa: Option<&str>) -> Mundo {
        let mut config = match mapa {
            Some(_) => Config {
                columnas: 11,
                filas: 11,
                ..Config::default()
            }
            .sin_enemigos(),
            None => Config {
                columnas: 20,
                filas: 80,
                ..Config::default()
            },
        };
        config = config.sin_escudos().sin_proteccion();
        config.nave = modelo;
        let mut tablero = Tablero::new(&config, mapa).unwrap();
        if mapa.is_none() {
            tablero.rodear(&config);
        }
        let mut m = Mundo::new(&config, tablero);
        m.enemigos.clear();
        pasar(&mut m, 2.0, Ordenes::default());
        m
    }

    fn pisa(m: &Mundo) -> bool {
        m.andante.as_ref().unwrap().pisa
    }

    #[test]
    fn el_mecha_cae_de_pie_anda_y_se_desliza_mas_deprisa() {
        for modelo in crate::nave::MECHAS {
            let mut m = a_pie(modelo, Some(""));
            assert!(pisa(&m) && m.pies()[1].abs() < 0.02, "{:?}", m.pies());
            let anda = Ordenes {
                mover: [0.0, 1.0],
                ..Default::default()
            };
            let ficha = *m.config.ficha();
            m.cuerpo.poner([5.5, m.centro()[1], 9.5]);
            pasar(&mut m, 0.5, anda);
            assert!(pisa(&m) && (largo(m.nave.velocidad) - ficha.velocidad).abs() < 0.1);
            let desliza = Ordenes {
                turbo: true,
                ..anda
            };
            m.cuerpo.poner([5.5, m.centro()[1], 9.5]);
            pasar(&mut m, 0.8, desliza);
            let corre = ficha.velocidad * ficha.velocidad_turbo / 100.0;
            assert!(
                pisa(&m) && largo(m.nave.velocidad) > 0.9 * corre,
                "{}",
                largo(m.nave.velocidad)
            );
            assert!(m.turbo.parte(&m.config) < 1.0);
        }
    }

    #[test]
    fn parado_despega_en_vertical_hasta_su_altura_y_cae_sin_hacerse_dano() {
        for modelo in crate::nave::MECHAS {
            let mut m = a_pie(modelo, Some(""));
            let (sale, vida) = (m.centro(), m.cuerpo.solido.quedan());
            let mut alto = 0.0_f32;
            for _ in 0..(3.5 / DT) as usize {
                m.avanzar(
                    DT,
                    &Ordenes {
                        turbo: true,
                        ..Default::default()
                    },
                );
                alto = alto.max(m.pies()[1]);
                let [x, _, z] = resta(m.centro(), sale);
                assert!(x.hypot(z) < 0.05, "en vertical");
            }
            let salto = m.config.ficha().salto.min(m.tablero.techo - 1.6);
            assert!(
                alto > 0.8 * salto.min(12.0) && alto < salto + 0.3,
                "{modelo:?} {alto}"
            );
            pasar(&mut m, 4.0, Ordenes::default());
            assert!(pisa(&m) && m.pies()[1].abs() < 0.02);
            assert_eq!(m.cuerpo.solido.quedan(), vida);
        }
    }

    #[test]
    fn el_mecha_se_sube_a_un_edificio_con_los_repulsores() {
        for modelo in crate::nave::MECHAS {
            let mut m = a_pie(modelo, None);
            // El edificio bajo más cercano a la salida al que se llega de frente.
            let [x, _, z] = m.centro();
            let tablero = m.tablero.clone();
            let alto = |x: f32, z: f32| tablero.bajo_los_pies([x, 30.0, z], 0.3, 0.0);
            let sitios =
                (0..20).flat_map(|i| (0..80).map(move |j| [i as f32 + 0.5, j as f32 + 0.5]));
            let mut bajos: Vec<_> =
                (sitios.filter(|[i, j]| (5.0..8.0).contains(&alto(*i, *j)))).collect();
            bajos.sort_by(|a, b| {
                let lejos = |p: &[f32; 2]| (p[0] - x).hypot(p[1] - z);
                lejos(a).total_cmp(&lejos(b))
            });
            // Delante de él, sin nada más alto por el camino, y con tejado para pararse.
            let (arriba, libre) = (bajos.iter())
                .find_map(|[x, z]| {
                    let arriba = alto(*x, *z);
                    (0..4).find_map(|i| {
                        let a = i as f32 * std::f32::consts::FRAC_PI_2;
                        let [dx, dz] = hacia(a);
                        let a_lo_ancho = |d: f32| {
                            [-0.4, 0.0, 0.4].map(|n| alto(x + dx * d + dz * n, z + dz * d + dx * n))
                        };
                        let lejos = (2..8).map(|d| d as f32).find(|d| {
                            [-0.5, 0.0, 0.5]
                                .iter()
                                .all(|n| a_lo_ancho(n - d) == [0.0; 3])
                        })?;
                        let camino = (0..)
                            .map(|n| 0.25 * n as f32 - lejos)
                            .take_while(|d| *d < 1.0)
                            .flat_map(a_lo_ancho);
                        let sin_estorbos = camino.clone().all(|n| n == 0.0 || n == arriba);
                        let sitio = [x - dx * lejos, 0.85, z - dz * lejos];
                        let cabe = sin_estorbos && a_lo_ancho(0.8) == [arriba; 3];
                        (cabe && tablero.a_bordo(sitio)).then_some((arriba, (a, sitio)))
                    })
                })
                .expect("hay un edificio bajo con sitio delante");
            m.cuerpo.poner(libre.1);
            pasar(&mut m, 0.5, Ordenes::default());
            let va = Ordenes {
                frente: libre.0,
                turbo: true,
                mover: [0.0, 1.0],
                ..Default::default()
            };
            let mut subido = false;
            for _ in 0..(4.0 / DT) as usize {
                let [x, _, z] = m.centro();
                // Cuando ya tiene el tejado debajo, suelta.
                let encima = m.pies()[1] > arriba && alto(x, z) == arriba;
                let va = if encima { Ordenes::default() } else { va };
                m.avanzar(DT, &va);
                subido |= pisa(&m) && (m.pies()[1] - arriba).abs() < 0.1;
            }
            assert!(subido, "{modelo:?} {arriba} {:?}", m.pies());
        }
    }

    #[test]
    fn un_mecha_anda_por_las_cinco_naves_sin_meterse_en_nada_ni_perderse() {
        std::thread::scope(|hilos| {
            for capital in CAPITALES {
                hilos.spawn(move || {
                    let mut m = alrededor_de(capital, [20, 80]);
                    let mut config = m.config.clone();
                    config.nave = Modelo::Warden;
                    m = Mundo::new(&config, m.tablero.clone());
                    m.enemigos.clear();
                    m.config.sin_dano = true;
                    let mut azar = Azar::new();
                    let mut ordenes = Ordenes::default();
                    let (mut en_el_aire, mut lejos, mut boca_abajo) = (0.0, [0.0_f32; 3], 0);
                    let mut antes = m.centro();
                    for i in 0..9000 {
                        if i % 90 == 0 {
                            ordenes.frente = azar.parte() * std::f32::consts::TAU;
                            ordenes.mover = [
                                azar.parte().round() * (azar.parte() - 0.5).signum() * 0.5,
                                (azar.parte() * 1.3).round().min(1.0),
                            ];
                            ordenes.turbo = azar.parte() < 0.45;
                        }
                        m.avanzar(DT, &ordenes);
                        let (c, arriba) = (m.centro(), m.nave.base.arriba());
                        assert!(c.iter().all(|n| n.is_finite()));
                        for alto in [-0.1, 0.45] {
                            let p = suma(c, por(arriba, alto));
                            assert!(
                                !m.tablero.choca(p),
                                "{capital:?} {i} {alto}: dentro en {p:?} {arriba:?} de {antes:?}"
                            );
                        }
                        let paso = largo(resta(c, antes));
                        assert!(paso < 0.55, "{capital:?} {i}: da un salto de {paso}");
                        antes = c;
                        en_el_aire = if pisa(&m) || m.andante.as_ref().unwrap().vuela {
                            0.0
                        } else {
                            en_el_aire + DT
                        };
                        assert!(
                            en_el_aire < 6.0,
                            "{capital:?} {i}: no vuelve, {c:?} {arriba:?}"
                        );
                        boca_abajo += (arriba[1] < -0.5) as usize;
                        for (l, n) in lejos.iter_mut().zip(resta(c, [10.0, 0.0, 40.0])) {
                            *l = l.max(n.abs());
                        }
                    }
                    println!("{capital:?}: {lejos:.0?}, boca abajo {boca_abajo}");
                });
            }
        });
    }

    #[test]
    fn el_mecha_dispara_por_sus_armas_y_lanza_las_bombas_hacia_delante() {
        for modelo in crate::nave::MECHAS {
            let mut m = a_pie(modelo, Some(""));
            let mira = apunta(&m, [m.centro()[0], 1.6, -40.0]);
            for arma in ARMAS {
                let salen = m.andanada(arma, &mira);
                let quiero = if arma == Arma::Tridente {
                    3
                } else {
                    modelo.bocas_de(arma)
                };
                assert_eq!(salen.len(), quiero, "{modelo:?} {arma:?}");
                assert!(salen.iter().all(|(s, _)| largo(*s) < 2.2), "{salen:?}");
            }
            let bomba = m.bomba(false);
            assert!(bomba.velocidad[2] < -5.0 && bomba.velocidad[1] > 0.0);
            m.arsenal.actual = Arma::Normal;
            m.soltar(Arma::Normal, &mira, false);
            assert_eq!(m.disparos.len(), modelo.bocas_de(Arma::Normal));
        }
    }

    // La Super Corbeta.

    /// Un nivel de verdad, jugado desde la Super Corbeta.
    fn de_artillero(nivel: usize, cambia: impl Fn(&mut Config)) -> Mundo {
        let mapa = std::fs::read_to_string(format!("levels/default/mapa{nivel}.txt")).unwrap();
        let niveles = Config::leer("plantilla = m", &[], |_| Ok(mapa.clone())).unwrap();
        let (mut config, mapa) = niveles.into_iter().next().unwrap();
        config.super_corbeta.usar = true;
        cambia(&mut config);
        let config = supercorbeta::preparar(&config).unwrap();
        let tablero = Tablero::new(&config, mapa.as_deref()).unwrap();
        Mundo::new(&config, tablero)
    }

    fn la_super(m: &Mundo) -> &SuperCorbeta {
        m.super_corbeta.as_ref().unwrap()
    }

    fn la_super_mut(m: &mut Mundo) -> &mut SuperCorbeta {
        m.super_corbeta.as_mut().unwrap()
    }

    /// Hacia dónde tiene que mirar la torreta que se lleva para ver un punto, si puede.
    fn mirar_a(m: &mut Mundo, punto: V3) -> Option<[f32; 2]> {
        let s = la_super_mut(m);
        let antes = s.torretas[s.actual];
        for _ in 0..3 {
            let [x, y, z] = resta(punto, s.ojo());
            s.apuntar([x.atan2(-z), y.atan2(x.hypot(z))]);
        }
        let [frente, alza] = s.punteria();
        let ojo = s.ojo();
        let actual = s.actual;
        s.torretas[actual] = antes;
        let hasta = resta(punto, ojo);
        let visto = escalar(unitario(hasta), direccion(frente, alza)) > 0.99999;
        let llega = m.en_linea(ojo, unitario(hasta), [1.0, 450.0]);
        let sin_nada = llega.is_none_or(|d| d > largo(hasta) - 2.5);
        (visto && sin_nada).then_some([frente, alza])
    }

    fn ordenes_de_artillero(m: &Mundo, [frente, alza]: [f32; 2], punto: V3) -> Ordenes {
        let ojo = la_super(m).ojo();
        let hasta = resta(punto, ojo);
        Ordenes {
            frente,
            alza,
            disparar: true,
            mira: Mira {
                ojo,
                rayo: unitario(hasta),
                hasta: largo(hasta),
            },
            ..Default::default()
        }
    }

    /// Un artillero que va a por los objetivos y cambia de torreta si no ve ninguno. Devuelve si gana y lo que tarda.
    fn jugar_de_artillero(m: &mut Mundo, segundos: f32) -> (Option<Final>, f32) {
        let (mut t, mut sin_ver) = (0.0, 0.0);
        while t < segundos && m.fin().is_none() {
            let clase = match m.puente_protegido() {
                true => Meta::Punto,
                false => Meta::Luz,
            };
            let s = la_super(m);
            let mut metas: Vec<V3> = (m.objetivos.iter())
                .filter(|o| o.clase == clase && o.vivo())
                .map(|o| o.centro)
                .collect();
            let ojo = s.ojo();
            metas.sort_by(|a, b| largo(resta(*a, ojo)).total_cmp(&largo(resta(*b, ojo))));
            let listo = s.carga() >= 1.0 && m.vivo();
            let mut ordenes = Ordenes::default();
            [ordenes.frente, ordenes.alza] = s.punteria();
            if listo {
                match metas.iter().find_map(|p| Some((mirar_a(m, *p)?, *p))) {
                    Some((hacia, punto)) => {
                        ordenes = ordenes_de_artillero(m, hacia, punto);
                        sin_ver = 0.0;
                    }
                    None => {
                        sin_ver += DT;
                        if sin_ver > 0.5 {
                            (ordenes.otra_arma, sin_ver) = (true, 0.0);
                        }
                    }
                }
            }
            m.avanzar(DT, &ordenes);
            t += DT;
        }
        (m.fin(), t)
    }

    #[test]
    fn la_super_corbeta_rodea_las_cinco_naves_sin_tocarlas() {
        for capital in CAPITALES {
            for medidas in [[20, 80], [60, 240]] {
                let mut config = Config {
                    columnas: medidas[0],
                    filas: medidas[1],
                    sin_dano: true,
                    ..Config::default()
                };
                config.poner_capital(capital);
                config.super_corbeta.usar = true;
                config.super_corbeta.velocidad = 20.0;
                let config = supercorbeta::preparar(&config).unwrap();
                let mut tablero = Tablero::new(&config, Some("")).unwrap();
                tablero.rodear(&config);
                let medio = [medidas[0] as f32 / 2.0, medidas[1] as f32 / 2.0];
                let mut s = SuperCorbeta::new(config.super_corbeta, &tablero).unwrap();
                let (mut vuelta, mut antes) = (0.0, None::<f32>);
                let mut alturas = [f32::INFINITY, f32::NEG_INFINITY];
                for _ in 0..4000 {
                    let salta = s.centro;
                    s.avanzar(0.05);
                    let anda = largo(resta(s.centro, salta));
                    assert!(anda < 1.4, "{capital:?} da un salto de {anda}");
                    let [x, y, z] = s.centro;
                    alturas = [alturas[0].min(y), alturas[1].max(y)];
                    let angulo = (x - medio[0]).atan2(medio[1] - z);
                    if let Some(a) = antes {
                        vuelta += (angulo - a + PI).rem_euclid(TAU) - PI;
                    }
                    antes = Some(angulo);
                    for (bola, radio) in s.bolas() {
                        for i in 0..8 {
                            let (sen, cos) = (i as f32 * TAU / 8.0).sin_cos();
                            let borde = suma(bola, [0.6 * radio * sen, 0.0, 0.6 * radio * cos]);
                            assert!(!tablero.choca(borde), "{capital:?} {medidas:?} {borde:?}");
                        }
                    }
                }
                assert!(vuelta.abs() > TAU, "{capital:?} {medidas:?} {vuelta}");
                assert!(alturas[0] < 0.0 && alturas[1] > 30.0, "{alturas:?}");
            }
        }
    }

    #[test]
    fn disparan_de_dos_en_dos_cada_segundo_y_tres_decimas() {
        let mut m = de_artillero(1, |c| c.sin_dano = true);
        m.enemigos.clear();
        m.corbetas.clear();
        let (mut cuando, mut alturas) = (Vec::new(), Vec::new());
        for i in 0..600 {
            m.disparos.clear();
            let s = la_super(&m);
            let apunta = s.punteria();
            let punto = suma(s.ojo(), por(direccion(apunta[0], apunta[1]), 300.0));
            let ordenes = ordenes_de_artillero(&m, apunta, punto);
            m.avanzar(DT, &ordenes);
            if !m.disparos.is_empty() {
                assert_eq!(m.disparos.len(), 2);
                let entre = resta(m.disparos[0].sitio, m.disparos[1].sitio);
                assert!(largo(entre) > 0.5, "salen de dos cañones distintos");
                cuando.push(i as f32 * DT);
                alturas.push(m.disparos[0].sitio[1] - la_super(&m).ojo()[1]);
            }
        }
        assert!(cuando.len() >= 7, "{cuando:?}");
        for dos in cuando.windows(2) {
            assert!((dos[1] - dos[0] - 1.3).abs() < 0.03, "{cuando:?}");
        }
        for dos in alturas.windows(2) {
            assert!(
                (dos[0] - dos[1]).abs() > 0.3,
                "van por parejas: {alturas:?}"
            );
        }
    }

    /// Un disparo que le da a una de sus partes.
    fn dar_a_la_super(m: &mut Mundo, parte: Parte, dano: usize, rompe: usize) {
        let punto = la_super(m).centro;
        let mira = Mira {
            ojo: punto,
            rayo: [0.0, -1.0, 0.0],
            hasta: 3.0,
        };
        let d = Disparo {
            rompe,
            ..Disparo::que_entra(punto, &mira, 0)
        };
        let d = Disparo {
            dano: Some(dano),
            ..d
        };
        m.golpear(parte, &d, punto);
    }

    #[test]
    fn cada_torreta_aguanta_por_su_cuenta_y_la_nave_por_la_suya() {
        let mut m = de_artillero(1, |_| {});
        m.escudo = 0.0;
        assert_eq!((m.vida, m.barrera), (400, 300.0));
        let t = la_super(&m).torretas[1];
        assert_eq!((t.vida, t.escudo), (200.0, 150.0));
        // Con escudo, lo que hace daño no le hace nada, y el rompescudos lo gasta.
        dar_a_la_super(&mut m, Parte::Torreta(1), 50, 0);
        assert_eq!(la_super(&m).torretas[1].vida, 200.0);
        dar_a_la_super(&mut m, Parte::Torreta(1), 0, 150);
        assert_eq!(la_super(&m).torretas[1].escudo, 0.0);
        dar_a_la_super(&mut m, Parte::Torreta(1), 50, 0);
        assert_eq!(la_super(&m).torretas[1].vida, 150.0);
        // Ni la nave ni las otras lo notan.
        assert_eq!((m.vida, m.barrera), (400, 300.0));
        assert_eq!(la_super(&m).torretas[0].vida, 200.0);
        dar_a_la_super(&mut m, Parte::Casco, 0, 100);
        assert_eq!(m.barrera, 200.0);
        assert_eq!(la_super(&m).torretas[0].escudo, 150.0);
        // Solo se recupera el de la nave.
        m.enemigos.clear();
        m.corbetas.clear();
        pasar(&mut m, 30.0, Ordenes::default());
        assert!(m.barrera > 205.0, "{}", m.barrera);
        assert_eq!(la_super(&m).torretas[1].escudo, 0.0);
    }

    #[test]
    fn si_cae_tu_torreta_pasas_a_otra_y_sin_ninguna_se_pierde() {
        let mut m = de_artillero(1, |_| {});
        m.escudo = 0.0;
        for quedan in (0..supercorbeta::TORRETAS).rev() {
            let suya = la_super(&m).actual;
            assert!(m.vivo() && la_super(&m).torretas[suya].viva());
            dar_a_la_super(&mut m, Parte::Torreta(suya), 0, 200);
            dar_a_la_super(&mut m, Parte::Torreta(suya), 250, 0);
            assert_eq!(la_super(&m).quedan(), quedan);
            assert!(quedan == 0 || la_super(&m).actual != suya);
        }
        assert!(!m.vivo() && la_super(&m).desde_fuera);
        pasar(&mut m, 4.0, Ordenes::default());
        assert!(m.fin() == Some(Final::Derrota));
    }

    #[test]
    fn si_cae_la_nave_se_pierde() {
        let mut m = de_artillero(1, |_| {});
        m.escudo = 0.0;
        dar_a_la_super(&mut m, Parte::Casco, 0, 300);
        dar_a_la_super(&mut m, Parte::Casco, 400, 0);
        assert!(!m.vivo());
        assert_eq!(la_super(&m).quedan(), supercorbeta::TORRETAS);
    }

    #[test]
    fn las_teclas_pasan_a_la_siguiente_torreta_y_a_la_anterior_sin_las_destruidas() {
        let mut m = de_artillero(1, |c| c.sin_dano = true);
        m.enemigos.clear();
        la_super_mut(&mut m).torretas[2].vida = 0.0;
        let siguiente = Ordenes {
            otra_arma: true,
            ..Default::default()
        };
        let anterior = Ordenes {
            otra_auxiliar: true,
            ..Default::default()
        };
        let mut pasa = |ordenes: &Ordenes| {
            m.avanzar(DT, ordenes);
            la_super(&m).actual
        };
        assert_eq!([(); 6].map(|_| pasa(&siguiente)), [1, 3, 4, 5, 0, 1]);
        assert_eq!([(); 4].map(|_| pasa(&anterior)), [0, 5, 4, 3]);
    }

    #[test]
    fn las_torretas_no_pasan_de_sus_topes() {
        let mut m = de_artillero(1, |c| c.sin_dano = true);
        for cual in 0..supercorbeta::TORRETAS {
            let s = la_super_mut(&mut m);
            s.actual = cual;
            for i in 0..64 {
                let pide = [i as f32 * 0.4, (i as f32 * 1.7).sin() * 1.5];
                let queda = s.apuntar(pide);
                let otra = s.apuntar(queda);
                for j in 0..2 {
                    assert!(
                        (queda[j] - otra[j]).abs() < 0.01,
                        "{cual} {queda:?} {otra:?}"
                    );
                }
                // Lo que se ve es hacia donde apuntan los cañones.
                let [a, b] = [queda, s.punteria()].map(|[f, a]| direccion(f, a));
                assert!(largo(resta(a, b)) < 0.01, "{cual} {pide:?} {queda:?}");
            }
        }
    }

    #[test]
    fn el_artillero_destruye_la_nave_capital_de_la_primera_partida() {
        let mut m = de_artillero(1, |c| c.sin_dano = true);
        let (fin, t) = jugar_de_artillero(&mut m, 900.0);
        assert!(
            fin == Some(Final::Victoria),
            "{t} {:?}",
            m.quedan(Meta::Punto)
        );
    }
}
