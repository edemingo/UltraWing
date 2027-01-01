//! Los enemigos: qué tipos hay, qué ven y qué deciden hacer.

use crate::aerodeslizador::{self, Aerodeslizador, Plan, PorFuera};
use crate::armas::{Arma, Auxiliar};
use crate::atencion::{Atencion, DUDA};
use crate::caza::{self, Caza};
use crate::config::Config;
use crate::cuerpo::{Cuerpo, ESCALON, HOLGURA, Obstaculos};
use crate::danos::Heridas;
use crate::fichas::{Auxiliares, repartido};
use crate::freno::Freno;
use crate::gravedad::ARRIBA;
use crate::mates::*;
use crate::mecha::{self, Mecha};
use crate::mundo::{IMPACTO, VELOCIDAD_DISPARO};
use crate::solido::{Forma, Solido};
use crate::sonido::Sonido;
use crate::tablero::{CUERPO, PEGADO, Tablero};
use crate::torre::cohetes::Lanzadera;
use crate::torre::{self, Medidas, Torre};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Aerodeslizador,
    Mecha,
    Caza,
    Ortoedro,
    Lanzacohetes,
    /// El mecha ligero: corre más, ve más lejos y hace menos daño.
    Ligero,
    /// Los dos tanques bípedos, que alternan el cañón con una ráfaga: uno anda sobre patas de pájaro, y el otro, más lento, va
    /// entre dos escudos.
    Bipedo,
    Acorazado,
}

pub const TIPOS: [Tipo; 8] = [
    Tipo::Aerodeslizador,
    Tipo::Mecha,
    Tipo::Caza,
    Tipo::Ortoedro,
    Tipo::Lanzacohetes,
    Tipo::Ligero,
    Tipo::Bipedo,
    Tipo::Acorazado,
];

impl Tipo {
    /// Nombre en la configuración.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Aerodeslizador => "helicopteros",
            Self::Mecha => "tanques",
            Self::Caza => "cazas",
            Self::Ortoedro => "ortoedros",
            Self::Lanzacohetes => "lanzacohetes",
            Self::Ligero => "ligeros",
            Self::Bipedo => "bipedos",
            Self::Acorazado => "acorazados",
        }
    }

    fn solido(self, config: &Config, modelo: caza::Modelo) -> Solido {
        let de_pie = |m: &Medidas, pisos| Forma::ortoedro([m.radio, m.alto / 2.0, m.radio], pisos);
        let (forma, radio) = match self {
            Self::Aerodeslizador => (
                aerodeslizador::forma(config.modelo_aerodeslizadores),
                aerodeslizador::TAMANO,
            ),
            Self::Mecha | Self::Ligero | Self::Bipedo | Self::Acorazado => {
                (mecha::forma(self.talle().hechura), 1.0)
            }
            Self::Caza => (caza::forma(modelo), caza::TAMANO),
            Self::Ortoedro => (de_pie(&Medidas::CANONES, 3), 1.0),
            Self::Lanzacohetes => (de_pie(&Medidas::COHETES, 2), 1.0),
        };
        Solido::new(forma, radio)
    }

    /// Lo que mide de punta a punta, en huecos.
    pub fn largo(self) -> f32 {
        match self {
            Self::Aerodeslizador => 2.0 * aerodeslizador::TAMANO,
            Self::Mecha | Self::Ligero | Self::Bipedo => mecha::ANCHO,
            Self::Acorazado => 1.4,
            Self::Caza => 2.0 * caza::TAMANO,
            Self::Ortoedro | Self::Lanzacohetes => 2.0,
        }
    }

    /// Los disparos normales que hacen falta para eliminar a uno: el último, ya sin caras. De los cazas, a uno de un
    /// modelo.
    pub fn aguanta(self, modelo: caza::Modelo, config: &Config) -> usize {
        if self == Self::Caza {
            let mut casco = Casco::new(modelo, config);
            for tiros in 1.. {
                for dano in repartido(config.ficha().dano) {
                    if casco.vida == 0 {
                        return tiros;
                    }
                    casco.encajar(dano);
                }
            }
        }
        let mut queda = self.solido(config, modelo).total() * config.clases[self as usize].dureza;
        for tiros in 1.. {
            for dano in repartido(config.ficha().dano) {
                if queda == 0 {
                    return tiros;
                }
                // A una torre le da igual lo fuerte que sea cada golpe.
                queda = queda.saturating_sub(if self.vigila() { 1 } else { dano });
            }
        }
        unreachable!("siempre se acaba")
    }

    /// Lo agudo que suena: los mayores, más graves.
    pub fn tono(self) -> f32 {
        match self {
            Self::Aerodeslizador => 1.3,
            Self::Mecha => 1.0,
            Self::Ligero => 1.4,
            Self::Bipedo => 0.9,
            Self::Acorazado => 0.7,
            Self::Caza => 0.78,
            Self::Ortoedro => 0.55,
            Self::Lanzacohetes => 0.7,
        }
    }

    /// Lo que se oye cuando dispara con su arma principal.
    pub fn tiro(self) -> Sonido {
        match self {
            Self::Aerodeslizador => Sonido::TiroAerodeslizador,
            Self::Mecha | Self::Ligero | Self::Bipedo | Self::Acorazado => Sonido::TiroMecha,
            Self::Caza => Sonido::TiroCaza,
            Self::Ortoedro => Sonido::TiroTorre,
            Self::Lanzacohetes => Sonido::TiroCohete,
        }
    }

    /// Lo que se oye cuando pasa cerca. A un mecha se le oyen los pasos.
    pub fn zumbido(self) -> Option<Sonido> {
        match self {
            Self::Aerodeslizador => Some(Sonido::Levita),
            Self::Mecha | Self::Ligero | Self::Bipedo | Self::Acorazado | Self::Lanzacohetes => {
                None
            }
            Self::Ortoedro => Some(Sonido::LevitaOrtoedro),
            Self::Caza => Some(Sonido::PasaCaza),
        }
    }

    /// Los que andan, trepan y saltan.
    pub fn es_mecha(self) -> bool {
        let mechas = [Self::Mecha, Self::Ligero, Self::Bipedo, Self::Acorazado];
        mechas.contains(&self)
    }

    /// Los que llevan dos armas que hacen daño, y disparan una vez con una y una ráfaga con la otra.
    pub fn con_rafaga(self) -> bool {
        matches!(self, Self::Bipedo | Self::Acorazado)
    }

    /// Los que hacen de verdad solo una parte del daño de sus armas, la que se diga.
    pub fn con_fuerza(self) -> bool {
        self == Self::Ligero || self.con_rafaga()
    }

    /// Las medidas de un mecha.
    fn talle(self) -> &'static mecha::Talle {
        match self {
            Self::Ligero => &mecha::LIGERO,
            Self::Bipedo => &mecha::BIPEDO,
            Self::Acorazado => &mecha::ACORAZADO,
            _ => &mecha::PESADO,
        }
    }

    /// Los que con sus disparos hacen ir más despacio.
    pub fn frena(self) -> bool {
        self == Self::Aerodeslizador
    }

    /// Los que huyen a esconderse cuando les disparan, aunque vean al jugador.
    pub fn huye(self) -> bool {
        self == Self::Aerodeslizador
    }

    /// Las torres, que vigilan desde fuera del tablero.
    pub fn vigila(self) -> bool {
        matches!(self, Self::Ortoedro | Self::Lanzacohetes)
    }

    /// Si es de las de cohetes, que no llevan otras armas, y un parámetro de los demás habla de ellas.
    pub fn solo_cohetes(self, que: &str) -> bool {
        let otras = [
            "arma-",
            "auxiliares-",
            "dano-rapida-",
            "dano-tridente-",
            "dano-canon-",
        ];
        self == Self::Lanzacohetes && otras.contains(&que)
    }
}

/// Lo que aguanta un caza, igual que la nave del jugador: su vida, lo que para su blindaje y lo que ha parado a medias.
struct Casco {
    vida: usize,
    entera: usize,
    blindaje: f32,
    mella: f32,
}

impl Casco {
    fn new(modelo: caza::Modelo, config: &Config) -> Self {
        let suyo = &config.cazas[modelo as usize];
        Self {
            vida: suyo.vida,
            entera: suyo.vida,
            blindaje: suyo.blindaje,
            mella: 0.0,
        }
    }

    /// Un golpe: le quita lo que no para el blindaje, sin perder las fracciones.
    fn encajar(&mut self, dano: usize) {
        self.mella += dano as f32 * (1.0 - self.blindaje / 100.0);
        // Un poco más, por lo que se pierde al sumar décimas.
        let quita = (self.mella + 1e-3).floor();
        self.mella = (self.mella - quita).max(0.0);
        self.vida = self.vida.saturating_sub(quita as usize);
    }

    /// Las placas que le tocan de unas cuantas: solo se queda sin ninguna cuando no le queda vida.
    fn placas(&self, total: usize) -> usize {
        (total * self.vida).div_ceil(self.entera)
    }
}

/// Segundos antes de disparar en los que un mecha enseña la munición.
const AVISO: f32 = 0.8;
/// Distancia a la que deja de acercarse.
const CERCA: f32 = 2.5;
/// Segundos que tarda en reaccionar al ver al jugador.
const REACCION: f32 = 0.6;
/// Segundos huyendo a partir de los que otro disparo es que lo hostigan: uno solo pasa cerca varios
/// instantes seguidos.
const ACOSO: f32 = 0.3;
/// Sitios que prueba de una vez al elegir adónde va en su ronda.
const INTENTOS: usize = 4;
/// Lo lejos que puede estar un punto de la ruta para atajar hasta él en línea recta.
const ATAJO: f32 = 10.0;
/// Los huecos que hace de una vez un mecha que va hacia su zona desde lejos.
const ETAPA: f32 = 16.0;
/// Segundos entre dos cálculos del camino en una persecución.
const RECALCULAR: f32 = 0.5;
/// Lo mismo, si un mecha no encuentra por dónde salir.
const ESPERAR: f32 = 0.2;
/// En alerta, por cuánto se multiplica la distancia a la que ve, y huecos que recorre como mucho
/// para ponerse a cubierto.
const ATENTO: f32 = 2.5;
const REFUGIO: f32 = 12.0;
/// Lo que tiene que sobrar a cada lado en un escondite.
const MARGEN: f32 = 0.1;
/// Segundos después de recibir un disparo en los que tiene preferencia para responder.
const RESPUESTA: f32 = 5.0;

/// Lo que los enemigos saben del jugador; no hay si está eliminado o con el escudo.
#[derive(Clone, Copy)]
pub struct Jugador {
    pub sitio: [f32; 2],
    pub centro: V3,
    pub velocidad: V3,
    /// Lo que gira esa velocidad: el eje, y los radianes por segundo.
    pub viraje: V3,
    /// Hacia dónde mira, y los grados que abarcan su frente y el de los enemigos: solo le disparan
    /// cara a cara, cada uno dentro del frente del otro.
    pub frente: V3,
    pub frentes: [f32; 2],
}

impl Jugador {
    /// Dónde estará cuando llegue un disparo desde un sitio, si sigue como va.
    pub fn donde_estara(&self, desde: V3) -> V3 {
        let mut blanco = self.centro;
        for _ in 0..3 {
            let tarda = largo(resta(blanco, desde)) / VELOCIDAD_DISPARO;
            blanco = suma(self.centro, por(self.velocidad, tarda));
        }
        blanco
    }

    /// Lo que se habrá movido dentro de un tiempo si sigue girando como gira. De media vuelta en adelante, recto.
    fn recorrera(&self, segundos: f32) -> V3 {
        let (v, gira) = (self.velocidad, largo(self.viraje));
        if gira < 1e-3 {
            return por(v, segundos);
        }
        let eje = por(self.viraje, 1.0 / gira);
        let tiempo = segundos.min(MEDIA_VUELTA / gira);
        let (s, c) = (gira * tiempo).sin_cos();
        let a_lo_largo = por(eje, escalar(v, eje));
        let (gira_esto, lado) = (resta(v, a_lo_largo), vectorial(eje, v));
        let curva = suma(por(gira_esto, s / gira), por(lado, (1.0 - c) / gira));
        let queda = suma(a_lo_largo, suma(por(gira_esto, c), por(lado, s)));
        let curva = suma(curva, por(a_lo_largo, tiempo));
        suma(curva, por(queda, segundos - tiempo))
    }

    /// Dónde estará cuando llegue algo que sale de un sitio a una velocidad, contando también con su giro.
    /// `correccion` es la parte de lo que se va a mover con la que se cuenta.
    pub fn donde_girara(&self, desde: V3, rapidez: f32, correccion: f32) -> V3 {
        let mut blanco = self.centro;
        for _ in 0..6 {
            let tarda = largo(resta(blanco, desde)) / rapidez;
            blanco = suma(self.centro, por(self.recorrera(tarda), correccion));
        }
        blanco
    }
}

/// Lo más que se cuenta con que alguien siga girando, en radianes.
const MEDIA_VUELTA: f32 = 2.6;

/// Lo que dispara un enemigo: de una sola arma cada vez.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tiro {
    /// Un arma principal, y el daño de cada proyectil.
    Dano(Arma, usize),
    /// Los puntos que le quita a un escudo.
    Rompe(usize),
    Frena,
}

/// La ráfaga de un tanque: su arma, los disparos que tiene y los segundos entre dos de ellos; y los que le quedan de esta, si
/// le toca.
#[derive(Clone, Copy, Debug)]
struct Rafaga {
    arma: Arma,
    disparos: usize,
    ritmo: f32,
    quedan: usize,
}

pub struct Enemigo {
    pub tipo: Tipo,
    pub cuerpo: Cuerpo,
    /// Si es un caza o un aerodeslizador, quien lo lleva.
    pub caza: Option<Caza>,
    pub aerodeslizador: Option<Aerodeslizador>,
    pub color: u32,
    /// Las que lleva, el daño de cada proyectil de las principales y lo que quita a un escudo la otra.
    principal: Option<Arma>,
    auxiliares: Auxiliares,
    danos: [usize; 4],
    rompe: usize,
    /// Si alterna con una ráfaga, la suya.
    rafaga: Option<Rafaga>,
    /// La parte de ese daño que hace de verdad, a la vida y al escudo.
    pub fuerza: f32,
    /// Los puntos que le quedan de escudo y los que tenía, y los segundos desde el último impacto en él.
    pub escudo: usize,
    pub escudo_entero: usize,
    /// Los que recupera por segundo, y la parte del siguiente que ya tiene.
    regeneracion: f32,
    recupera: f32,
    /// Si es un caza, lo que le queda de vida.
    casco: Option<Casco>,
    pub tocado: f32,
    /// Los daños que se le ven.
    pub heridas: Heridas,
    rapidez: f32,
    /// La que lleva al perseguir volando o al huir.
    carrera: f32,
    vision: f32,
    /// Hasta dónde dispara, y si el jugador está ahí.
    alcance: f32,
    a_tiro: bool,
    /// Segundos que aún puede disparar a quien lo deja atrás, y los que le quedan.
    atras: f32,
    rezago: f32,
    /// Segundos entre disparos.
    cadencia: f32,
    /// Centro de la zona que patrulla y su radio, si se limita a una. Quien la tiene no se para.
    pub(crate) zona: Option<([f32; 2], f32)>,
    ruta: Vec<[f32; 2]>,
    pub ve: bool,
    pub atencion: Atencion,
    /// Si lo ha descubierto en este instante.
    pub sorprendido: bool,
    /// Si el jugador y él se tienen de frente.
    de_frente: bool,
    /// Si es de los que pueden disparar ahora.
    turno: bool,
    /// Dónde vio al jugador por última vez, y segundos que lo seguirá buscando.
    visto: Option<[f32; 2]>,
    olvido: f32,
    /// De dónde le han disparado, si está en alerta.
    pub peligro: Option<V3>,
    /// Segundos que le quedan de preferencia para responder a un disparo.
    agredido: f32,
    /// Si le han vuelto a disparar mientras huía: puede responder una vez.
    hostigado: bool,
    /// Segundos para el siguiente disparo.
    espera: f32,
    /// Si en este instante se ha desplazado.
    pub se_mueve: bool,
    recalcular: f32,
    descanso: f32,
    atascado: f32,
    /// Lo que aguanta cada cara, y lo que lleva encajado la de ahora.
    pub dureza: usize,
    golpes: usize,
    /// Lo que defiende: el centro de la zona por la que ronda, y su radio.
    pub guardia: Option<([f32; 2], f32)>,
    /// Lo que defiende, si es un objetivo de los de fuera: su centro.
    pub fuera: Option<V3>,
    /// El daño que aún aguanta su cañón, si es una torre.
    pub canon: usize,
    /// Si el jugador lo ha ralentizado.
    pub freno: Freno,
    /// Si es un mecha, lo que trepa y lo que salta.
    acrobacias: Option<Acrobacias>,
    /// Si está saliendo de un hangar.
    pub sale: Option<Salida>,
}

/// Un enemigo que sale de un hangar: de cuál, de dónde a dónde va, los segundos que lleva y los que tarda.
#[derive(Clone, Copy, Debug)]
pub struct Salida {
    pub hangar: usize,
    desde: V3,
    hasta: V3,
    lleva: f32,
    dura: f32,
}

mod maniobras;
mod por_el_casco;

use maniobras::Acrobacias;
pub use por_el_casco::buscar_trozo;

/// Si dos puntos se ven, sin muros de por medio.
pub fn se_ven(tablero: &Tablero, a: V3, b: V3) -> bool {
    let hasta = resta(b, a);
    (tablero.alcanza(a, unitario(hasta), largo(hasta))).is_none()
}

/// Un sitio al azar de una zona, sin salir del tablero.
pub fn rondar((centro, radio): ([f32; 2], f32), medidas: [f32; 2], azar: &mut Azar) -> [f32; 2] {
    let (s, c) = (azar.parte() * std::f32::consts::TAU).sin_cos();
    let lejos = radio * azar.parte().sqrt();
    let sitio = [centro[0] + lejos * c, centro[1] + lejos * s];
    [0, 1].map(|i| sitio[i].clamp(0.5, medidas[i] - 0.5))
}

fn separacion(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Si al ir en línea recta de un sitio a otro se pasa demasiado cerca de algo. De lo que se aleja, da
/// igual lo cerca que esté.
fn pasa_por([x, z]: [f32; 2], hasta: [f32; 2], estorban: &[([f32; 2], f32)]) -> bool {
    let (dx, dz) = (hasta[0] - x, hasta[1] - z);
    estorban.iter().any(|([px, pz], margen)| {
        let parte = ((px - x) * dx + (pz - z) * dz) / (dx * dx + dz * dz).max(1e-6);
        let parte = parte.min(1.0);
        parte > 0.0 && separacion([x + dx * parte, z + dz * parte], [*px, *pz]) < *margen
    })
}

/// Reparte los turnos de disparo entre los que ven al jugador y están cara a cara con él. Quien tiene uno lo conserva
/// mientras siga así; los que quedan libres son para los más cercanos. Los que acaban de recibir un
/// disparo van antes, aunque tengan que quitárselo a otro.
/// Los aerodeslizadores tienen los suyos aparte, que son los segundos de `atacantes`. Las torres no los
/// necesitan.
pub fn repartir_turnos(enemigos: &mut [Enemigo], atacantes: [usize; 2], jugador: Option<Jugador>) {
    for e in enemigos.iter_mut().filter(|e| e.tipo.vigila()) {
        e.turno = e.puede_atacar();
    }
    for (frenan, atacantes) in [false, true].into_iter().zip(atacantes) {
        let mut suyos: Vec<_> = (enemigos.iter_mut())
            .filter(|e| e.tipo.frena() == frenan && !e.tipo.vigila())
            .collect();
        repartir(&mut suyos, atacantes, jugador);
    }
}

fn repartir(enemigos: &mut [&mut Enemigo], atacantes: usize, jugador: Option<Jugador>) {
    let mut libres = atacantes;
    for e in enemigos.iter_mut() {
        e.turno &= e.puede_atacar() && libres > 0;
        libres -= e.turno as usize;
    }
    let Some(jugador) = jugador else { return };
    let responde = |e: &Enemigo| e.agredido > 0.0;
    let piden = (enemigos.iter())
        .filter(|e| e.puede_atacar() && !e.turno && responde(e))
        .count();
    let ceden = (enemigos.iter_mut()).filter(|e| e.turno && !responde(e));
    for e in ceden.take(piden.saturating_sub(libres)) {
        e.turno = false;
        libres += 1;
    }
    let mut esperan: Vec<_> = (enemigos.iter_mut())
        .filter(|e| e.puede_atacar() && !e.turno)
        .collect();
    let lejos = |e: &Enemigo| largo(resta(e.cuerpo.centro(), jugador.centro));
    esperan.sort_by(|a, b| {
        let antes = responde(b).cmp(&responde(a));
        antes.then(lejos(a).total_cmp(&lejos(b)))
    });
    for e in esperan.into_iter().take(libres) {
        e.turno = true;
        e.espera = e.espera.max(REACCION);
    }
}

impl Enemigo {
    /// Si es un caza, un Dagger.
    pub fn new(tipo: Tipo, sitio: [f32; 2], config: &Config) -> Self {
        Self::de(tipo, caza::Modelo::Dagger, sitio, config)
    }

    /// El modelo solo cuenta en los cazas.
    pub fn de(tipo: Tipo, modelo: caza::Modelo, sitio: [f32; 2], config: &Config) -> Self {
        let clase = config.clase(tipo, modelo);
        let suyo = (tipo == Tipo::Caza).then(|| &config.cazas[modelo as usize]);
        Self {
            tipo,
            cuerpo: match tipo {
                Tipo::Mecha | Tipo::Ligero | Tipo::Bipedo | Tipo::Acorazado => {
                    Cuerpo::mecha(tipo.solido(config, modelo), tipo.talle(), sitio)
                }
                // En el suelo no cabe: al empezar a volar busca una altura.
                Tipo::Caza => Cuerpo::nave(tipo.solido(config, modelo), [sitio[0], 0.0, sitio[1]]),
                Tipo::Aerodeslizador | Tipo::Ortoedro | Tipo::Lanzacohetes => Cuerpo::nave(
                    tipo.solido(config, modelo),
                    [sitio[0], aerodeslizador::BAJO, sitio[1]],
                ),
            },
            aerodeslizador: (tipo == Tipo::Aerodeslizador).then(|| {
                let fase = sitio[0] * 1.7 + sitio[1] * 2.3;
                Aerodeslizador::new(config.modelo_aerodeslizadores, fase)
            }),
            caza: (tipo == Tipo::Caza).then(|| {
                let rumbo = sitio[0] * 1.7 + sitio[1] * 2.3;
                Caza::new(modelo, rumbo, config.velocidad_enemigos)
            }),
            color: clase.color,
            principal: clase.principal,
            auxiliares: clase.auxiliares,
            danos: clase.danos,
            rafaga: (clase.segunda.filter(|_| tipo.con_rafaga())).map(|arma| Rafaga {
                arma,
                disparos: clase.rafaga,
                ritmo: clase.ritmo,
                quedan: 0,
            }),
            rompe: clase.rompe,
            fuerza: clase.fuerza / 100.0,
            escudo: clase.escudo,
            escudo_entero: clase.escudo,
            regeneracion: suyo.map_or(0.0, |s| s.regeneracion),
            recupera: 0.0,
            casco: suyo.map(|_| Casco::new(modelo, config)),
            tocado: f32::INFINITY,
            heridas: Heridas::default(),
            rapidez: config.velocidad_enemigos * (1.0 - clase.lentitud / 100.0),
            carrera: {
                let lentitud = suyo.map_or(config.lentitud_huida, |s| s.persecucion);
                config.velocidad_enemigos * (1.0 - lentitud / 100.0)
            },
            vision: clase.vision,
            alcance: f32::INFINITY,
            a_tiro: false,
            atras: 0.0,
            rezago: 0.0,
            cadencia: clase.espera,
            zona: (tipo.es_mecha()).then(|| (sitio, config.de_mecha(tipo).zona)),
            ruta: Vec::new(),
            ve: false,
            atencion: Atencion::NINGUNA,
            sorprendido: false,
            de_frente: false,
            turno: false,
            visto: None,
            olvido: 0.0,
            peligro: None,
            agredido: 0.0,
            hostigado: false,
            espera: 0.0,
            se_mueve: false,
            recalcular: 0.0,
            // Cada uno empieza su ronda en un momento, para no calcularlas todas a la vez.
            descanso: (sitio[0] * 0.37 + sitio[1] * 0.61).fract(),
            atascado: 0.0,
            dureza: clase.dureza,
            golpes: 0,
            guardia: None,
            fuera: None,
            canon: 0,
            freno: Freno::default(),
            acrobacias: (tipo.es_mecha()).then(|| Acrobacias::new(tipo, config, sitio)),
            sale: None,
        }
    }

    /// Uno que sale por la puerta de un hangar. Si anda, va después a patrullar alrededor de un sitio.
    pub fn de_un_hangar(
        (tipo, modelo): (Tipo, caza::Modelo),
        hangar: usize,
        [desde, hasta]: [V3; 2],
        casa: Option<[f32; 2]>,
        config: &Config,
    ) -> Self {
        let mut suyo = Self::de(tipo, modelo, [desde[0], desde[2]], config);
        // Las puertas miran a proa.
        if let Some(caza) = &mut suyo.caza {
            *caza = Caza::new(modelo, 0.0, config.velocidad_enemigos);
        }
        if let Some(h) = &mut suyo.aerodeslizador {
            *h = Aerodeslizador::new(config.modelo_aerodeslizadores, 0.0);
        }
        if tipo.es_mecha() {
            let mecha = Mecha::new(tipo.talle(), 0.0);
            suyo.cuerpo.solido.orientar(mecha.giro());
            suyo.cuerpo.mecha = Some(mecha);
            suyo.zona = casa.map(|casa| (casa, config.de_mecha(tipo).zona));
        }
        let dura = largo(resta(hasta, desde)) / suyo.rapidez.max(0.5);
        suyo.sale = Some(Salida {
            hangar,
            desde,
            hasta,
            lleva: 0.0,
            dura,
        });
        suyo.salir(0.0);
        suyo
    }

    /// Un instante más por la puerta. Hasta que está fuera no hace otra cosa.
    fn salir(&mut self, segundos: f32) {
        let Some(sale) = &mut self.sale else {
            return;
        };
        sale.lleva += segundos;
        let parte = (sale.lleva / sale.dura).min(1.0);
        let mut sitio = suma(sale.desde, por(resta(sale.hasta, sale.desde), parte));
        if !self.tipo.es_mecha() {
            // Recto hasta que ha pasado la puerta, y después sube.
            let sube = ((parte - 0.55) / 0.45).max(0.0);
            sitio[1] = sale.desde[1] + (sale.hasta[1] - sale.desde[1]) * sube * sube;
        }
        if parte == 1.0 {
            self.sale = None;
        }
        self.se_mueve = true;
        self.cuerpo.poner(sitio);
        self.asentar(ARRIBA);
        if let Some(mecha) = &mut self.cuerpo.mecha {
            mecha.animar(segundos, [sitio[0], sitio[2]], sitio[1]);
        }
    }

    /// Un ortoedro: el puesto que ocupa y cuántos hay.
    pub fn torre(puesto: [usize; 2], config: &Config, tablero: &Tablero) -> Self {
        let (torre, sitio) = Torre::new(puesto, tablero);
        let apoyo = torre::apoyo(tablero, sitio, torre.medidas().radio);
        Self::con_torre(torre, sitio, None, config).a_la_altura(apoyo)
    }

    /// Una de cohetes de la cubierta, y una de las del casco.
    pub fn lanzacohetes(puesto: [usize; 2], config: &Config, tablero: &Tablero) -> Self {
        let (torre, sitio) = Torre::de_cohetes(puesto, config.torres_de_cubierta(), tablero);
        let apoyo = torre::apoyo(tablero, sitio, Medidas::COHETES.radio);
        Self::con_cohetes(torre, sitio, None, config).a_la_altura(apoyo)
    }

    pub fn lanzacohetes_del_casco(cual: usize, marco: Marco, config: &Config) -> Self {
        Self::con_cohetes(Torre::mirando(cual % 2 == 1), [0.0; 2], Some(marco), config)
    }

    /// De pie en algo que sobresale de la cubierta.
    fn a_la_altura(mut self, apoyo: f32) -> Self {
        self.cuerpo.pies = apoyo;
        self
    }

    fn con_cohetes(
        mut torre: Torre,
        sitio: [f32; 2],
        marco: Option<Marco>,
        config: &Config,
    ) -> Self {
        let tipo = Tipo::Lanzacohetes;
        let lanzadera = Lanzadera::new(config);
        let canon = lanzadera.vida;
        torre.lanzadera = Some(lanzadera);
        Self {
            cuerpo: Cuerpo::vigilante(
                tipo.solido(config, caza::Modelo::Dagger),
                torre,
                sitio,
                marco,
            ),
            canon,
            alcance: config.cohetes.alcance,
            atras: config.cohetes.atras,
            ..Self::new(tipo, sitio, config)
        }
    }

    /// Una de las del casco, perpendicular a él.
    pub fn torre_del_casco(cual: usize, marco: Marco, config: &Config) -> Self {
        Self::con_torre(Torre::mirando(cual % 2 == 1), [0.0; 2], Some(marco), config)
    }

    fn con_torre(torre: Torre, sitio: [f32; 2], marco: Option<Marco>, config: &Config) -> Self {
        let tipo = Tipo::Ortoedro;
        Self {
            cuerpo: Cuerpo::vigilante(
                tipo.solido(config, caza::Modelo::Dagger),
                torre,
                sitio,
                marco,
            ),
            canon: config.vida_canones,
            alcance: config.alcance_ortoedros,
            atras: config.atras_ortoedros,
            ..Self::new(tipo, sitio, config)
        }
    }

    /// Con qué dispara, según tenga el jugador el escudo en pie y según vaya ya frenado. Con el escudo, el
    /// rompescudos; sin él, primero lo frena y después cambia al arma que hace daño.
    pub fn elegir(&mut self, con_escudo: bool, frenado: bool) -> Option<Tiro> {
        let tiro = self.le_conviene(con_escudo, frenado);
        if self.tipo.con_rafaga() {
            self.alternar(tiro);
        } else if let Some(Tiro::Dano(arma, _)) = tiro
            && self.caza.is_none()
        {
            // El ritmo es el suyo, menos el de las dos que van por su cuenta. El de un caza es el que dice su ficha.
            self.espera *= match arma {
                Arma::Rapida => 1.0 / 3.0,
                Arma::Canon => 2.0,
                _ => 1.0,
            };
        }
        tiro
    }

    /// Después de un disparo del cañón va la ráfaga, y después de ella, otra vez el cañón. La que se corta, porque tiene que
    /// gastarte el escudo o frenarte, se pierde.
    fn alternar(&mut self, tiro: Option<Tiro>) {
        let sin_canon = self.principal.is_none();
        let Some(rafaga) = &mut self.rafaga else {
            return;
        };
        match tiro {
            Some(Tiro::Dano(..)) if rafaga.quedan > 0 || sin_canon => {
                if rafaga.quedan == 0 {
                    rafaga.quedan = rafaga.disparos;
                }
                rafaga.quedan -= 1;
                if rafaga.quedan > 0 {
                    self.espera = rafaga.ritmo;
                }
            }
            Some(Tiro::Dano(..)) => rafaga.quedan = rafaga.disparos,
            _ => rafaga.quedan = 0,
        }
    }

    /// Si lo que va a disparar es de la ráfaga: sale por su propia boca.
    pub fn de_la_rafaga(&self) -> bool {
        (self.rafaga).is_some_and(|r| r.quedan > 0 || self.principal.is_none())
    }

    /// Lo que va a disparar ahora mismo un mecha: se enciende en la boca un poco antes.
    pub fn va_a_disparar(&self, con_escudo: bool, frenado: bool) -> Option<Tiro> {
        let ya = self.turno && self.puede_atacar() && self.espera < AVISO;
        self.le_conviene(con_escudo, frenado).filter(|_| ya)
    }

    /// Con qué dispararía ahora.
    pub fn le_conviene(&self, con_escudo: bool, frenado: bool) -> Option<Tiro> {
        let lleva = |cual| self.auxiliares.contains(&Some(cual));
        if con_escudo && lleva(Auxiliar::Rompescudos) {
            return Some(Tiro::Rompe(self.rompe));
        }
        if lleva(Auxiliar::Ralentizador) && !frenado && !con_escudo {
            return Some(Tiro::Frena);
        }
        let rafaga = self.rafaga.filter(|_| self.de_la_rafaga());
        let arma = rafaga.map(|r| r.arma).or(self.principal)?;
        Some(Tiro::Dano(arma, self.danos[arma as usize]))
    }

    /// Un impacto en el escudo. Devuelve si estaba en pie, y entonces no le hace nada más.
    pub fn gastar_escudo(&mut self, puntos: usize) -> bool {
        if self.escudo == 0 {
            return false;
        }
        self.escudo = self.escudo.saturating_sub(puntos);
        self.tocado = 0.0;
        true
    }

    /// Lo cargado que está, de 0 a 1: es lo que brilla. Si espera su turno, poco.
    pub fn brillo(&self) -> f32 {
        if self.ve && !self.turno {
            return 0.3;
        }
        1.0 - 0.75 * (self.espera / self.cadencia).clamp(0.0, 1.0)
    }

    /// Le dan con un disparo que ha salido de un sitio. Si no ve quién ha sido, o si es de los que
    /// huyen, se queda un tiempo en alerta.
    pub fn recibir(&mut self, origen: V3, alerta: f32) {
        if self.agredido == 0.0 {
            // Responde enseguida, pero solo al primero: si no, dispararía más cuanto más le dan.
            self.espera = self.espera.min(REACCION);
        }
        self.agredido = RESPUESTA;
        self.hostigado |= self.huyendo() && self.atencion.alarmado() > ACOSO;
        if self.ve && !self.tipo.huye() || alerta == 0.0 {
            return;
        }
        let nuevo = !self.atencion.en_alerta()
            || (self.peligro).is_none_or(|p| largo(resta(p, origen)) > 1.5);
        if nuevo {
            self.ruta.clear();
            self.recalcular = 0.0;
        }
        self.atencion.alertar(alerta);
        (self.peligro, self.visto) = (Some(origen), None);
    }

    /// Si es una torre a la que le han roto los cañones: ya no hace nada.
    pub fn desarmada(&self) -> bool {
        self.tipo.vigila() && self.canon == 0
    }

    /// Le dan en los cañones, o en la caja de los cohetes. Devuelve si se le han roto.
    pub fn danar_canon(&mut self, dano: usize) -> bool {
        self.canon = self.canon.saturating_sub(dano);
        if self.canon == 0 {
            // Lo roto se queda en su sitio, y es lo que humea.
            let encima = por(self.cuerpo.arriba(), 1.2);
            self.heridas.en(suma(self.cuerpo.cabeza(), encima));
        }
        if let Some(l) = (self.cuerpo.torre.as_mut()).and_then(|t| t.lanzadera.as_mut()) {
            l.vida = self.canon;
        }
        let roto = self.canon == 0;
        if roto {
            self.olvidar();
            (self.ve, self.turno, self.de_frente) = (false, false, false);
        }
        roto
    }

    /// Lo que quita un cohete, y los puntos que gasta si da en un escudo.
    pub fn dano_de_cohete(&self) -> usize {
        self.danos[Arma::Normal as usize]
    }

    pub fn rompe(&self) -> usize {
        self.rompe
    }

    /// Hacia dónde tiene que lanzar ahora un cohete para darle: lo que recorre desde la boca de la caja.
    pub fn tiro_de_cohete(&self, jugador: Jugador) -> Option<V3> {
        let (_, lanzadera) = self.cuerpo.lanzadera()?;
        let boca = self.cuerpo.boca();
        let blanco = jugador.donde_girara(boca, lanzadera.velocidad, lanzadera.correccion);
        Some(resta(blanco, boca))
    }

    /// Han atacado lo que defiende desde un sitio: va a ver, si no tiene nada mejor que hacer.
    pub fn acudir(&mut self, desde: V3) {
        if self.ve || self.atencion.en_alerta() || self.tipo.vigila() {
            return;
        }
        if self.visto.is_none() {
            self.ruta.clear();
        }
        self.visto = Some([desde[0], desde[2]]);
        self.olvido = 2.0 * DUDA;
    }

    /// Si algo que está en un punto, o a menos de un margen de él, le da.
    pub fn toca(&self, punto: V3, margen: f32) -> bool {
        let radio = if self.caza.is_some() {
            caza::BLANCO
        } else if self.aerodeslizador.is_some() {
            aerodeslizador::BLANCO
        } else {
            IMPACTO
        };
        self.cuerpo.toca(punto, radio, margen)
    }

    /// De dónde salen sus disparos.
    pub fn boca(&self) -> V3 {
        match &self.aerodeslizador {
            Some(h) => suma(self.cuerpo.centro(), h.boca()),
            None => self.cuerpo.boca(),
        }
    }

    /// Dónde se ve que va más despacio: el centro de lo que se mueve en él, y su radio.
    pub fn bulto(&self) -> (V3, f32) {
        let radio = match self.tipo {
            Tipo::Aerodeslizador => aerodeslizador::BLANCO,
            Tipo::Caza => caza::BLANCO,
            Tipo::Mecha | Tipo::Ligero | Tipo::Bipedo => 0.95,
            Tipo::Acorazado => 1.05,
            Tipo::Ortoedro => 1.3,
            Tipo::Lanzacohetes => 2.2,
        };
        (self.cuerpo.cabeza(), radio)
    }

    /// Lo que hay desde su centro hasta sus barras.
    pub fn alto_de_las_barras(&self) -> f32 {
        1.4 * self.bulto().1 + 0.1
    }

    /// Lo que hay desde su centro hasta su señal: queda por encima de las barras y de lo que se ve de él.
    pub fn alto_de_la_senal(&self) -> f32 {
        // La de las torres, por encima, que está lejos.
        let suyo: f32 = if self.tipo.vigila() { 1.0 } else { 0.55 };
        suyo.max(self.alto_de_las_barras() + 0.24)
    }

    /// Si está huyendo del jugador o escondido de él.
    fn huyendo(&self) -> bool {
        self.tipo.huye() && self.atencion.en_alerta()
    }

    /// Si es de los que andan o vuelan por la cubierta, y no por los costados ni una torre.
    pub fn en_la_cubierta(&self) -> bool {
        !self.tipo.vigila() && self.fuera.is_none() && self.cuerpo.marco.is_none()
    }

    /// Si quiere disparar al jugador: el que huye, solo cuando lo hostigan.
    fn ataca(&self) -> bool {
        self.ve && (!self.huyendo() || self.hostigado)
    }

    /// Si además está cara a cara con él, y a su alcance.
    fn puede_atacar(&self) -> bool {
        self.ataca() && self.a_tiro && self.de_frente && !self.trepa()
    }

    /// Si es un mecha que se agarra a una pared con las manos.
    pub fn trepa(&self) -> bool {
        self.cuerpo.mecha.as_ref().is_some_and(|m| m.trepa())
    }

    /// Si el jugador y él se tienen de frente. Quien va por el suelo, y quien flota de pie, miran a los
    /// lados: da igual lo alto que esté el jugador.
    pub fn cara_a_cara(&self, jugador: Jugador) -> bool {
        let hacia = resta(jugador.centro, self.cuerpo.centro());
        let [suyo, mio] = jugador.frentes;
        let me_mira = dentro_del_cono(jugador.frente, por(hacia, -1.0), suyo);
        if let (Some(marco), true) = (self.cuerpo.marco, self.tipo.vigila()) {
            // Una Torre del casco mira a todos los lados, menos por debajo de donde se apoya.
            return me_mira && marco.desde(jugador.centro)[1] > 0.0;
        }
        if self.tipo == Tipo::Lanzacohetes {
            // Las de cohetes de la cubierta, igual: giran enteras.
            return me_mira;
        }
        let hacia = (self.cuerpo.marco).map_or(hacia, |m| m.traer(hacia));
        let llano = |[x, _, z]: V3| [x, 0.0, z];
        let (mecha, torre) = (&self.cuerpo.mecha, &self.cuerpo.torre);
        me_mira
            && match (&self.caza, &self.aerodeslizador, mecha, torre) {
                (Some(caza), ..) => dentro_del_cono(caza.frente(), hacia, mio),
                (_, Some(h), ..) => {
                    let hacia = h.base.hacia(llano(h.base.traer(hacia)));
                    dentro_del_cono(h.frente(), hacia, mio)
                }
                (_, _, Some(mecha), _) => dentro_del_cono(mecha.frente(), llano(hacia), mio),
                (.., Some(torre)) => dentro_del_cono(llano(torre.al_frente()), llano(hacia), mio),
                _ => true,
            }
    }

    /// Lo rápido que va ahora.
    pub fn rapidez(&self) -> f32 {
        if self.caza.is_some() && self.ve || self.huyendo() {
            self.carrera
        } else {
            self.rapidez
        }
    }

    fn al_doblar(&self, hacia: [f32; 2]) -> f32 {
        (self.cuerpo.mecha.as_ref()).map_or(1.0, |m| m.al_doblar(hacia))
    }

    #[cfg(test)]
    pub fn esperar(&mut self, segundos: f32) {
        self.espera = segundos;
    }

    #[cfg(test)]
    pub fn vision(&mut self, vision: f32) {
        self.vision = vision;
    }

    /// Olvida al jugador del todo.
    pub fn olvidar(&mut self) {
        self.soltar();
        self.atencion = Atencion::NINGUNA;
        (self.peligro, self.agredido, self.hostigado) = (None, 0.0, false);
    }

    /// Uno que vuela aparece ya con lo alto donde toca.
    pub fn asentar(&mut self, arriba: V3) {
        if let Some(caza) = &mut self.caza {
            caza.base().poner(arriba);
            self.cuerpo.volando(caza.giro(), caza.base().arriba());
        }
        if let Some(h) = &mut self.aerodeslizador {
            h.base.poner(arriba);
            self.cuerpo.volando(h.giro(), h.base.arriba());
        }
    }

    fn soltar(&mut self) {
        (self.ve, self.visto) = (false, None);
        self.ruta.clear();
    }

    /// Devuelve si dispara.
    pub fn avanzar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> bool {
        self.espera = (self.espera - segundos).max(0.0);
        self.tocado += segundos;
        self.regenerar(segundos);
        self.agredido = (self.agredido - segundos).max(0.0);
        if self.desarmada() {
            return false;
        }
        if self.sale.is_some() {
            self.salir(segundos);
            return false;
        }
        self.mirar(segundos, tablero, jugador);
        // El que huye no ataca, aunque lo vea: sigue en alerta.
        let ataca = self.ve && !self.huyendo();
        self.sorprendido = self.atencion.avanzar(segundos, ataca);
        self.hostigado &= self.huyendo();
        if self.tipo.vigila() {
            let dispara =
                self.vigilar(segundos, jugador) && self.puede_atacar() && self.espera == 0.0;
            let torre = self.cuerpo.torre.as_mut();
            if let Some(lanzadera) = torre.and_then(|t| t.lanzadera.as_mut()) {
                return lanzadera.avanzar(segundos, dispara);
            }
            if dispara {
                self.espera = self.cadencia;
            }
            return dispara;
        }
        if self.caza.is_some() {
            let dispara = self.volar(segundos, tablero, jugador, otros, azar)
                && self.turno
                && self.puede_atacar()
                && self.espera == 0.0;
            if dispara {
                self.espera = self.cadencia;
            }
            return dispara;
        }
        if self.aerodeslizador.is_some() {
            self.volar_despacio(segundos, tablero, jugador, otros, azar);
        } else if self.cuerpo.marco.is_some() {
            self.andar_por_el_casco(segundos, tablero, jugador, otros, azar);
        } else if !self.acrobacias(segundos, tablero, jugador, otros, azar) {
            let suelo = tablero.tope(self.cuerpo.sitio, CUERPO);
            self.cuerpo.caer(segundos, self.cuerpo.debajo(suelo, otros));
            self.moverse(segundos, tablero, jugador, otros, azar);
        }
        let apunta = self.apuntar(segundos, jugador);
        let dispara = self.turno && self.puede_atacar() && self.espera == 0.0 && apunta;
        if dispara {
            self.espera = self.cadencia;
            self.hostigado = false;
        }
        dispara
    }

    /// Su escudo va volviendo solo, aunque se lo hayan gastado del todo.
    fn regenerar(&mut self, segundos: f32) {
        if self.regeneracion == 0.0 || self.escudo >= self.escudo_entero {
            self.recupera = 0.0;
            return;
        }
        self.recupera += self.regeneracion * segundos;
        let puntos = self.recupera.floor();
        self.recupera -= puntos;
        self.escudo = (self.escudo + puntos as usize).min(self.escudo_entero);
    }

    /// Un mecha gira el torso hacia donde estará el jugador, o al frente si no lo ve. Devuelve si ya
    /// le apunta; los demás no lo necesitan.
    fn apuntar(&mut self, segundos: f32, jugador: Option<Jugador>) -> bool {
        if let Some(h) = &self.aerodeslizador {
            let desde = self.cuerpo.centro();
            return jugador.is_some_and(|j| h.apunta(desde, j.donde_estara(desde)));
        }
        let boca = self.cuerpo.boca();
        let blanco = (jugador.filter(|_| self.ve)).map(|j| j.donde_estara(boca));
        let blanco = blanco.map(|b| self.cuerpo.marco.map_or(b, |m| m.desde(b)));
        let (sitio, pies) = (self.cuerpo.sitio, self.cuerpo.pies);
        let Some(mecha) = &mut self.cuerpo.mecha else {
            return true;
        };
        let apunta = mecha.apuntar(blanco, segundos);
        self.cuerpo.solido.orientar(mecha.giro());
        mecha.animar(segundos, sitio, pies);
        apunta
    }

    /// Recibe un impacto de los que quitan unas cuantas caras. Devuelve las que pierde de verdad, o nada
    /// si la que tiene debajo aguanta.
    pub fn encajar(&mut self, caras: usize) -> Option<usize> {
        if self.cuerpo.solido.quedan() == 0 {
            return Some(1);
        }
        self.tocado = 0.0;
        if let Some(casco) = &mut self.casco {
            casco.encajar(caras);
            let solido = &self.cuerpo.solido;
            let quita = (solido.quedan()).saturating_sub(casco.placas(solido.total()));
            return (quita > 0).then_some(quita);
        }
        // A una torre le da igual lo fuerte que sea el impacto.
        self.golpes += if self.tipo.vigila() { 1 } else { caras };
        let quita = self.golpes / self.dureza;
        self.golpes %= self.dureza;
        (quita > 0).then_some(quita)
    }

    /// El daño que lleva, de 0 a 1: cuenta también los impactos que no han llegado a quitarle una cara.
    pub fn danado(&self) -> f32 {
        if let Some(casco) = &self.casco {
            return 1.0 - casco.vida as f32 / casco.entera as f32;
        }
        let (solido, dureza) = (&self.cuerpo.solido, self.dureza);
        let lleva = (solido.total() - solido.quedan()) * dureza + self.golpes;
        (lleva as f32 / (solido.total() * dureza) as f32).min(1.0)
    }

    /// Un aerodeslizador va por los mismos caminos que quien va por el suelo, pero por el aire. Mira a quien
    /// ataca, y si no, hacia donde va.
    fn volar_despacio(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) {
        let desde = self.cuerpo.centro();
        if let Some(punto) = self.fuera {
            let blanco = jugador.filter(|_| self.ataca());
            let peligro = self.peligro.filter(|_| self.atencion.en_alerta());
            let plan = PorFuera {
                punto,
                mira: blanco.map(|j| j.donde_estara(desde)),
                esconderse: peligro.filter(|_| blanco.is_none()),
                rapidez: self.rapidez(),
            };
            if let Some(h) = &mut self.aerodeslizador {
                let queda = h.volar_por_fuera(segundos, desde, &plan, tablero, otros, azar);
                self.cuerpo.poner(queda);
                self.cuerpo.volando(h.giro(), h.base.arriba());
                self.se_mueve = true;
            }
            return;
        }
        let destino = self.decidir(segundos, tablero, jugador, otros, azar);
        let plan = Plan {
            destino,
            de_paso: self.ruta.len() > 1,
            rapidez: self.rapidez(),
            mira: (jugador.filter(|_| self.ataca())).map(|j| j.donde_estara(desde)),
            esconderse: self.atencion.en_alerta(),
        };
        let antes = self.cuerpo.sitio;
        let Some(h) = &mut self.aerodeslizador else {
            return;
        };
        let queda = h.volar(segundos, desde, &plan, tablero, otros, azar);
        self.cuerpo.poner(queda);
        self.cuerpo.volando(h.giro(), h.base.arriba());
        // Desde lo alto tarda en bajar hasta la boca de un túnel: no está atascado.
        let iba = destino.is_some() && !h.se_agacha();
        self.contar_atasco(segundos, antes, iba);
    }

    /// Lo que hace un caza: persigue a quien ve, busca a quien le ha disparado o a quien ha perdido de
    /// vista, y si no, patrulla. Devuelve si lo tiene delante.
    fn volar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> bool {
        let (desde, rapidez) = (self.cuerpo.centro(), self.rapidez());
        let presa = if self.ve {
            jugador.map(|j| j.centro)
        } else if self.atencion.en_alerta() {
            self.peligro
        } else {
            let a_su_altura = |[x, z]: [f32; 2]| [x, desde[1], z];
            // Si se puede ir por debajo de la nave, importa a qué altura estaba.
            let ultimo = self.peligro.filter(|_| tablero.fuera.is_some());
            self.visto.map(|v| ultimo.unwrap_or(a_su_altura(v)))
        };
        let Some(caza) = &mut self.caza else {
            return false;
        };
        let queda = caza.volar(
            segundos,
            desde,
            presa,
            self.guardia,
            self.fuera,
            rapidez,
            tablero,
            otros,
            azar,
        );
        self.cuerpo.poner(queda);
        self.cuerpo.volando(caza.giro(), caza.base().arriba());
        self.se_mueve = true;
        let blanco = jugador.filter(|_| self.ve);
        blanco.is_some_and(|j| caza.apunta(queda, j.donde_estara(queda)))
    }

    /// Lo que hace una torre: si ve al jugador le apunta los cañones. Devuelve si
    /// dispara.
    fn vigilar(&mut self, segundos: f32, jugador: Option<Jugador>) -> bool {
        let sabe = self.ve || self.atencion.en_alerta();
        let mut blanco = self.peligro.filter(|_| sabe && jugador.is_some());
        if let (Some(jugador), true) = (jugador, self.ve)
            && let Some(tiro) = self.tiro_de_cohete(jugador)
        {
            // Los cohetes, adonde va a estar. Con la boca de la cabeza que lanza, y no con el centro de la torre.
            let largo = largo(tiro).max(1.0);
            blanco = Some(suma(self.cuerpo.cabeza(), por(unitario(tiro), largo)));
        }
        let blanco = blanco.map(|b| self.cuerpo.marco.map_or(b, |m| m.desde(b)));
        let desde = self.cuerpo.cabeza_suya();
        let Some(torre) = &mut self.cuerpo.torre else {
            return false;
        };
        self.se_mueve = true;
        torre.apuntar(desde, blanco, segundos) && self.ve
    }

    fn moverse(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) {
        let destino = self.decidir(segundos, tablero, jugador, otros, azar);
        let antes = self.cuerpo.sitio;
        // Si tiene a alguien demasiado cerca, primero se aparta.
        let centro = self.cuerpo.centro();
        let echan = otros.iter().filter_map(|o| o.echa(centro));
        let [x, _, z] = echan.fold([0.0; 3], suma);
        let fuerza = x.hypot(z);
        if fuerza > 1e-3 {
            let fuera = [antes[0] + x / fuerza, antes[1] + z / fuerza];
            self.ir(fuera, segundos, tablero, otros);
        }
        if let (true, Some(destino)) = (antes == self.cuerpo.sitio, destino) {
            self.ir(destino, segundos, tablero, otros);
        }
        self.contar_atasco(segundos, antes, destino.is_some());
    }

    /// Si algo no lo deja avanzar un rato, busca otro camino.
    fn contar_atasco(&mut self, segundos: f32, antes: [f32; 2], iba: bool) {
        self.se_mueve = separacion(antes, self.cuerpo.sitio) > 0.3 * self.rapidez() * segundos;
        self.atascado = if !iba || self.se_mueve {
            0.0
        } else {
            self.atascado + segundos
        };
        let paciencia = if self.zona.is_some() { 0.2 } else { 1.0 };
        if self.atascado > paciencia {
            self.atascado = 0.0;
            self.ruta.clear();
        }
    }

    fn mirar(&mut self, segundos: f32, tablero: &Tablero, jugador: Option<Jugador>) {
        let veia = self.ve;
        let ojo = self.cuerpo.cabeza();
        let alerta = self.atencion.en_alerta();
        let atento = if alerta { ATENTO } else { 1.0 };
        self.a_tiro = false;
        self.ve = jugador.is_some_and(|j| {
            // En la cubierta da igual lo alto que vaya; por fuera hay sitio en todas direcciones.
            let lejos = match self.cuerpo.marco.is_some() || self.fuera.is_some() {
                true => largo(resta(j.centro, ojo)),
                false => separacion(j.sitio, self.cuerpo.sitio),
            };
            self.a_tiro = lejos <= self.alcance * atento;
            lejos <= self.vision * atento && se_ven(tablero, ojo, j.centro)
        });
        let estaba = self.de_frente;
        let cara = jugador.is_some_and(|j| self.cara_a_cara(j));
        self.rezago = match cara && self.ve {
            true => self.atras,
            false => (self.rezago - segundos).max(0.0),
        };
        self.de_frente = self.ve && (cara || self.rezago > 0.0);
        if self.de_frente && !estaba {
            self.espera = self.espera.max(REACCION);
        }
        if self.ve {
            self.visto = jugador.map(|j| j.sitio);
            self.olvido = DUDA;
            self.peligro = jugador.map(|j| j.centro);
            if !veia {
                self.espera = self.espera.max(REACCION);
                self.ruta.clear();
            }
        } else if alerta {
            // No va a buscarlo: se cubre de donde lo vio.
            if self.visto.take().is_some() {
                self.ruta.clear();
                self.recalcular = 0.0;
            }
        } else if self.visto.is_some() {
            // Va adonde lo vio, y si no lo encuentra lo olvida.
            self.olvido -= segundos;
            if self.olvido <= 0.0 {
                self.soltar();
            }
        }
    }

    /// Adónde ir ahora, si es que tiene que moverse.
    fn decidir(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        self.recalcular -= segundos;
        if let Some(zona) = self.zona {
            return self.patrullar(zona, tablero, jugador, otros, azar);
        }
        let se_cubre = self.huyendo() || self.atencion.en_alerta() && !self.ve;
        if let (true, Some(peligro)) = (se_cubre, self.peligro) {
            return self.cubrirse(tablero, peligro);
        }
        let blanco = if self.ve {
            jugador.map(|j| j.sitio)
        } else {
            self.visto
        };
        // Al que está por fuera de la cubierta se le acerca lo que puede.
        let blanco = blanco.map(|b| match tablero.fuera {
            Some(_) => tablero.meter(b),
            None => b,
        });
        if let Some(blanco) = blanco {
            if self.ve && separacion(blanco, sitio) <= self.cerca(blanco, otros) {
                return None;
            }
            if tablero.recto(sitio, blanco) {
                self.ruta.clear();
                return (separacion(blanco, sitio) > 0.1).then_some(blanco);
            }
            if self.recalcular <= 0.0 || self.ruta.is_empty() {
                self.recalcular = RECALCULAR;
                self.ruta = tablero.camino(sitio, blanco, |_| true);
            }
            return self.siguiente(tablero, &[]);
        }
        // Ronda: de un sitio al azar a otro, con una pausa en cada uno.
        if self.ruta.is_empty() {
            self.descanso -= segundos;
            if self.descanso <= 0.0 {
                self.descanso = 0.4 + azar.parte();
                self.ruta = self.ronda(tablero, azar);
                if self.ruta.is_empty() {
                    self.descanso = 0.1;
                }
            }
        }
        self.siguiente(tablero, &[])
    }

    /// Lo que se acerca a su blanco en horizontal.
    fn cerca(&self, blanco: [f32; 2], otros: &Obstaculos) -> f32 {
        let suyo = otros.iter().find(|o| o.sitio == blanco);
        suyo.map_or(0.0, |o| o.margen + 0.3).max(CERCA)
    }

    /// Recorre su zona sin pararse nunca. Si ve al jugador se acerca, sin salir de ella, y al llegar
    /// sigue dando vueltas.
    fn patrullar(
        &mut self,
        (casa, radio): ([f32; 2], f32),
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        // Los que le pueden cortar el paso, para rodearlos: a cuáles, y a qué distancia.
        let alto = self.cuerpo.centro()[1];
        let estorban: Vec<_> = (otros.iter())
            .map(|o| {
                let toca = (o.pies - self.cuerpo.pies).abs() < 0.6;
                let junto = if toca { HOLGURA } else { 0.0 };
                (o.sitio, o.margen_a(alto).max(junto) + 0.05)
            })
            .filter(|(otro, margen)| {
                *margen > 0.05 && separacion(*otro, sitio) < 2.0 * radio + margen
            })
            .collect();
        if let (true, true, Some(j)) = (self.ve, self.ruta.is_empty(), jugador) {
            let lejos = separacion(j.sitio, casa).max(0.01);
            let parte = (radio / lejos).min(1.0);
            let borde = [0, 1].map(|i| casa[i] + (j.sitio[i] - casa[i]) * parte);
            // Va hacia el jugador: a él no lo rodea, se para antes.
            let mut los_demas = estorban.clone();
            los_demas.retain(|(otro, _)| *otro != j.sitio);
            if separacion(j.sitio, sitio) > self.cerca(j.sitio, otros)
                && separacion(borde, sitio) > 0.2
                && tablero.recto(sitio, borde)
                && !pasa_por(sitio, borde, &los_demas)
            {
                return Some(borde);
            }
        }
        if let Some(destino) = self.siguiente(tablero, &estorban) {
            return Some(destino);
        }
        // De quien ya tiene pegado se puede alejar.
        let libre = |p| {
            (estorban.iter())
                .all(|(otro, margen)| separacion(p, *otro) > margen.min(separacion(sitio, *otro)))
        };
        // Ni empieza rozando de lado al que tiene pegado.
        let pegados: Vec<_> = estorban.iter().map(|(otro, m)| (*otro, m - 0.05)).collect();
        let sale = |p| separacion(p, sitio) > 0.4 || !pasa_por(sitio, p, &pegados);
        // Si lo han echado de su zona, vuelve.
        let hasta = radio.max(separacion(sitio, casa));
        let dentro = |p| separacion(p, casa) <= hasta && libre(p) && sale(p);
        // Buscar es lento: si no hay por dónde ir, lo intenta otra vez al rato.
        if self.recalcular <= 0.0 {
            let lejos = separacion(sitio, casa);
            if lejos > radio + ETAPA {
                // Quien viene de un hangar va por etapas: buscar el camino entero de una vez es muy lento.
                let etapa = |p| {
                    let aqui = separacion(p, sitio);
                    aqui < ETAPA && aqui + separacion(p, casa) < lejos + 0.4 * ETAPA && dentro(p)
                };
                self.ruta = tablero.paseo(sitio, azar, etapa);
            }
            if self.ruta.is_empty() {
                self.ruta = tablero.paseo(sitio, azar, dentro);
            }
            self.recalcular = if self.ruta.is_empty() { ESPERAR } else { 0.0 };
        }
        self.siguiente(tablero, &estorban)
    }

    /// Va a donde no lo vean desde el peligro, y se queda ahí.
    fn cubrirse(&mut self, tablero: &Tablero, peligro: V3) -> Option<[f32; 2]> {
        // Los que vuelan bajan a esconderse.
        let alto = if self.aerodeslizador.is_some() {
            aerodeslizador::BAJO
        } else {
            self.cuerpo.altura()
        };
        // El cuerpo entero: el centro y los dos lados.
        let oculto = |[x, z]: [f32; 2], y: f32, medio: f32| {
            let (dx, dz) = (x - peligro[0], z - peligro[2]);
            let lejos = dx.hypot(dz).max(1e-3);
            [0.0, medio, -medio].into_iter().all(|lado| {
                let punto = [x - dz / lejos * lado, y, z + dx / lejos * lado];
                !se_ven(tablero, punto, peligro)
            })
        };
        let sitio = self.cuerpo.sitio;
        if oculto(sitio, self.cuerpo.centro()[1], CUERPO) {
            self.ruta.clear();
            return None;
        }
        // Si lo ve, el peligro se mueve, y puede que ya no valga el sitio al que iba.
        if (self.ruta.is_empty() || self.ve) && self.recalcular <= 0.0 {
            self.recalcular = RECALCULAR;
            let de = [peligro[0], peligro[2]];
            // Con margen a los lados y por arriba: los que flotan suben y bajan.
            let vale = |p| {
                let pies = tablero.tope(p, CUERPO) + alto;
                oculto(p, pies, CUERPO)
                    && oculto(p, pies, CUERPO + MARGEN)
                    && oculto(p, pies + MARGEN, CUERPO)
            };
            self.ruta = tablero.refugio(sitio, de, REFUGIO, vale);
        }
        let estorba = self
            .huyendo()
            .then_some(([peligro[0], peligro[2]], PEGADO * 0.8));
        self.siguiente(tablero, estorba.as_slice())
    }

    fn ronda(&self, tablero: &Tablero, azar: &mut Azar) -> Vec<[f32; 2]> {
        // Si no encuentra adónde ir, lo intenta otra vez al rato: buscar camino es lento.
        for _ in 0..INTENTOS {
            let [ancho, largo] = [tablero.columnas, tablero.filas].map(|t| t as f32);
            if let Some(guardia) = self.guardia {
                let destino = rondar(guardia, [ancho, largo], azar);
                if tablero.cabe_en(destino) {
                    return tablero.camino(self.cuerpo.sitio, destino, |_| true);
                }
                continue;
            }
            // No va más lejos de lo que mide de ancho el tablero: así no se juntan todos en medio.
            let z = self.cuerpo.sitio[1];
            let (desde, hasta) = ((z - ancho).max(0.0), (z + ancho).min(largo));
            let destino = [azar.parte() * ancho, desde + azar.parte() * (hasta - desde)];
            if tablero.cabe_en(destino) {
                let ruta = tablero.camino(self.cuerpo.sitio, destino, |_| true);
                if !ruta.is_empty() {
                    return ruta;
                }
            }
        }
        Vec::new()
    }

    /// El punto más avanzado de la ruta al que se puede ir en línea recta, sin pasar cerca de lo que
    /// estorba.
    fn siguiente(&mut self, tablero: &Tablero, estorban: &[([f32; 2], f32)]) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        let vista = self.ruta.len().min(12);
        // Los que están lejos ya se verán al acercarse: recorrer una calle larga a cada instante es lento.
        let directo = (0..vista).rev().find(|i| {
            separacion(sitio, self.ruta[*i]) < ATAJO
                && !pasa_por(sitio, self.ruta[*i], estorban)
                && tablero.recto(sitio, self.ruta[*i])
        });
        self.ruta.drain(..directo.unwrap_or(0));
        // Al último hay que llegar de verdad: un escondite puede no tapar desde un poco antes.
        let llega = if self.ruta.len() == 1 { 0.02 } else { 0.1 };
        if separacion(*self.ruta.first()?, sitio) < llega {
            self.ruta.remove(0);
        }
        self.ruta.first().copied()
    }

    fn ir(&mut self, destino: [f32; 2], segundos: f32, tablero: &Tablero, otros: &Obstaculos) {
        let falta = separacion(destino, self.cuerpo.sitio).max(1e-4);
        let rumbo = [0, 1].map(|i| (destino[i] - self.cuerpo.sitio[i]) / falta);
        let distancia = (self.al_doblar(rumbo) * self.rapidez() * segundos).min(falta);
        // Salta lo que se puede saltar. Las cuestas suben menos que un escalón.
        let delante = [0, 1].map(|i| self.cuerpo.sitio[i] + rumbo[i] * 0.05);
        let sube = tablero.tope(delante, CUERPO) - self.cuerpo.pies;
        if sube > ESCALON && sube <= tablero.altura_obstaculo + 1e-4 {
            self.cuerpo.saltar();
        }
        // De una azotea no se cae andando.
        let pies = self.cuerpo.pies;
        let tope = |sitio| {
            let alto = tablero.tope(sitio, CUERPO);
            if pies > 1.5 && alto < pies - 0.5 {
                return f32::INFINITY;
            }
            alto
        };
        // Lo poco que se desvía de un eje lo corrige de una vez: en un pasillo justo, rozaría la
        // esquina sin llegar a pasar.
        let paso = [0, 1].map(|i| {
            let desvio = destino[i] - self.cuerpo.sitio[i];
            if desvio.abs() < 0.01 {
                desvio
            } else {
                rumbo[i] * distancia
            }
        });
        self.cuerpo.mover(paso, segundos, tope, otros);
    }
}
