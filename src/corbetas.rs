//! Las corbetas: dos naves de escolta, una a cada lado de la nave capital. No se mueven de allí hasta que caen bastantes
//! puntos estratégicos de la cubierta; entonces suben por encima de la nave y van a por el jugador, con cuatro cañones
//! en el morro y dos lanzaderas de cohetes. Por turnos se ponen de perfil y le disparan con las torretas de sus costados.
//! Nunca se echan una encima de la otra: si se van a cruzar, se esquivan.

mod astillero;
pub mod modelos;
pub mod nuestra;
pub mod torretas;

use crate::caza::piezas::Pieza;
use crate::config::Config;
use crate::danos::Heridas;
use crate::enemigos::{Jugador, se_ven};
use crate::freno::Freno;
use crate::mates::*;
use crate::nave::{TAMANO, direccion};
use crate::tablero::Tablero;
use modelos::{CANONES, CUPULAS, LANZADERAS, LATERALES, MODELOS, Modelo, TORRETAS};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use torretas::{Mueve, Soporte};

/// Los cohetes que caben en cada lanzadera.
pub const TUBOS: usize = 6;
/// Lo que está su panza por encima de la cubierta al escoltar, y lo más cerca que pasa de lo que tiene debajo al atacar.
const SOBRE_LA_CUBIERTA: f32 = 3.0;
const SALVA: f32 = 2.0;
/// Cada cuántos segundos mira lo que tiene debajo.
const MIRAR_ABAJO: f32 = 0.1;
/// Los radianes por segundo que giran, lo más que levantan y bajan el morro, y lo que se ladean al virar.
const VIRAR: f32 = 0.9;
const MORRO: [f32; 2] = [-1.0, 0.6];
const LADEO: f32 = 0.3;
/// Lo que se separan del frente del jugador, cada una hacia su lado.
const ABIERTAS: f32 = 0.6;
/// De perfil, de dónde a dónde pasan por delante de él, y la parte de su velocidad a la que lo hacen.
const BARRIDO: [f32; 2] = [0.15, 0.95];
const DE_PASADA: f32 = 0.5;
/// Lo que se acercan, en veces su escala: el medio largo de su eje y lo que nunca hay menos de eje a eje, y desde dónde
/// se esquivan, con los segundos que miran por delante y lo que corren de más.
const EJE: f32 = 0.7;
const APARTE: f32 = 1.35;
const ESQUIVA: f32 = 2.7;
const VER_VENIR: f32 = 4.0;
const APURO: f32 = 1.3;
/// Lo que puede faltarle a una torreta para apuntar cuando dispara.
const AFINA: f32 = 0.07;
/// Lo que puede desviarse el morro de adonde dispara.
const PUNTERIA: f32 = 24.0;
/// Los segundos en los que coge y pierde velocidad.
const INERCIA: f32 = 1.4;
/// Y en los que se para si tiene delante algo más alto.
const FRENAZO: f32 = 0.3;

/// Lo que se puede cambiar de ellas: lo de todas y lo de cada una.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ajustes {
    pub hay: bool,
    /// El tanto por ciento de los puntos de la cubierta que hay que destruir para que se activen, y si lo hace también
    /// un ataque.
    pub activar: f32,
    pub despiertan: bool,
    /// La de cada lado; sin ninguna, al azar.
    pub modelos: [Option<Modelo>; 2],
    /// La altura a la que cazan, en tanto por ciento de la mayor a la que se puede volar.
    pub altura: f32,
    /// Los huecos que hay de ellas al borde de la nave capital cuando escoltan y, cuando atacan, a los que se ponen por
    /// delante del jugador y por encima de él, sin pasar de su altura.
    pub separacion: f32,
    pub distancia: f32,
    pub encima: f32,
    /// Si solo atacan de frente a frente, como los demás.
    pub cara_a_cara: bool,
    /// Los segundos que atacan de frente y los que lo hacen de perfil, cada vez. Con 0, nunca de perfil.
    pub de_frente: f32,
    pub de_perfil: f32,
    /// En el orden de `MODELOS`.
    pub cada: [Propios; 8],
}

impl Ajustes {
    pub fn de(&self, modelo: Modelo) -> &Propios {
        &self.cada[modelo as usize]
    }
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            hay: true,
            activar: 60.0,
            despiertan: true,
            modelos: [None; 2],
            altura: 90.0,
            separacion: 2.0,
            distancia: 32.0,
            encima: 10.0,
            cara_a_cara: false,
            de_frente: 8.0,
            de_perfil: 9.0,
            cada: [Propios::default(); 8],
        }
    }
}

/// Lo que es de cada modelo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Propios {
    /// Las veces que es mayor que las naves del jugador.
    pub tamano: f32,
    pub velocidad: f32,
    pub vida: usize,
    pub blindaje: f32,
    pub escudo: usize,
    pub explosion: f32,
    pub trozos: usize,
    /// Desde dónde dispara, y lo que se adelanta a lo que va a hacer el jugador, en tanto por ciento.
    pub alcance: f32,
    pub correccion: f32,
    /// Los cañones del morro; el daño de los cuatro juntos, del que cada uno hace su parte, y lo que quitan a un escudo;
    /// las veces que disparan por segundo y lo que corren sus disparos.
    pub canones: usize,
    pub dano: usize,
    pub rompe: usize,
    pub cadencia: f32,
    pub rapidez: f32,
    /// Las lanzaderas; los cohetes de cada salva, el daño de cada uno y lo que quita a un escudo, los segundos entre dos
    /// y los que tarda una lanzadera en recargarse, y lo que corren.
    pub lanzaderas: usize,
    pub cohetes: usize,
    pub dano_cohetes: usize,
    pub rompe_cohetes: usize,
    pub ritmo: f32,
    pub recarga: f32,
    pub rapidez_cohetes: f32,
    /// Las torretas de los costados y las cúpulas; el daño de una andanada de cada una, lo que quita a un escudo y las
    /// que disparan por segundo, y los grados por segundo que giran.
    pub torretas: usize,
    pub cupulas: usize,
    pub dano_torretas: usize,
    pub rompe_torretas: usize,
    pub cadencia_torretas: f32,
    pub giro_torretas: f32,
    /// El del casco, el de las franjas, el de los disparos y el de los motores.
    pub color: u32,
    pub color_adorno: u32,
    pub color_disparos: u32,
    pub color_motores: u32,
}

impl Default for Propios {
    fn default() -> Self {
        Self {
            tamano: 16.0,
            velocidad: 9.0,
            vida: 100,
            blindaje: 50.0,
            escudo: 50,
            explosion: 14.0,
            trozos: 50,
            alcance: 90.0,
            correccion: 80.0,
            canones: CANONES,
            dano: 3,
            rompe: 3,
            cadencia: 0.6,
            rapidez: 24.0,
            lanzaderas: LANZADERAS,
            cohetes: 4,
            dano_cohetes: 1,
            rompe_cohetes: 1,
            ritmo: 0.25,
            recarga: 5.0,
            rapidez_cohetes: 15.0,
            torretas: LATERALES,
            cupulas: CUPULAS,
            dano_torretas: 1,
            rompe_torretas: 1,
            cadencia_torretas: 0.5,
            giro_torretas: 90.0,
            color: 0xF4F6F8,
            color_adorno: 0xF0A030,
            color_disparos: 0xFF8A1E,
            color_motores: 0xFF9A3C,
        }
    }
}

impl Propios {
    /// Si lleva una de las torretas, en el orden de `Modelo::soportes`. Con pocas, primero las de delante, una a cada
    /// lado, y la cúpula de arriba.
    fn lleva_torreta(&self, cual: usize) -> bool {
        match cual {
            0..LATERALES => [0, 2, 1, 3][cual] < self.torretas,
            _ => cual - LATERALES < self.cupulas,
        }
    }
}

/// Lo que ocupa un modelo, para saber qué lo toca: visto desde arriba, por celdas, de dónde a dónde llega en cada una.
pub struct Bulto {
    celdas: Vec<Option<[f32; 2]>>,
}

const CELDA: f32 = 0.05;
const ANCHO: usize = 32;
const LARGO: usize = 48;

impl Bulto {
    fn de(modelo: Modelo) -> Self {
        Self::new(modelo.piezas(), modelo.soportes())
    }

    /// Con las torretas que se le digan.
    pub fn new(piezas: &[Pieza], soportes: &[Soporte]) -> Self {
        let mut celdas: Vec<Option<[f32; 2]>> = vec![None; ANCHO * LARGO];
        // Lo fino apenas sobresale, y no se cuenta.
        fn gruesos(piezas: &[Pieza]) -> impl Iterator<Item = [V3; 3]> {
            let gruesas = piezas.iter().filter(|p| !p.fina);
            gruesas.flat_map(|p| &p.triangulos).map(|t| t.0)
        }
        // De las torretas, lo que no son los tubos.
        let suyas = soportes.iter().flat_map(|s| {
            (s.clase.partes().iter()).flat_map(move |(parte, mueve)| {
                let giro = s.giro(*mueve, [0.0; 2]);
                let cerca = |t: &[V3; 3]| t.iter().all(|p| largo(*p) < 0.13);
                let suyos = gruesos(&torretas::partes()[*parte]).filter(cerca);
                suyos.map(move |t| t.map(|p| suma(s.sitio, giro.girar(p))))
            })
        });
        for [a, b, c] in gruesos(piezas).chain(suyas) {
            let (a, b, c) = (&a, &b, &c);
            let (ab, ac) = (resta(*b, *a), resta(*c, *a));
            let n = (largo(ab).max(largo(ac)).max(largo(resta(*c, *b))) / (CELDA * 0.4)).ceil();
            let n = n as usize + 1;
            for i in 0..=n {
                for j in 0..=n - i {
                    let [u, v] = [i, j].map(|k| k as f32 / n as f32);
                    let p = suma(*a, suma(por(ab, u), por(ac, v)));
                    let Some(celda) = Self::celda(p) else {
                        continue;
                    };
                    let [min, max] = celdas[celda].get_or_insert([p[1]; 2]);
                    (*min, *max) = (min.min(p[1]), max.max(p[1]));
                }
            }
        }
        Self { celdas }
    }

    fn celda([x, _, z]: V3) -> Option<usize> {
        let (i, j) = (
            x / CELDA + ANCHO as f32 / 2.0,
            z / CELDA + LARGO as f32 / 2.0,
        );
        let dentro = (0.0..ANCHO as f32).contains(&i) && (0.0..LARGO as f32).contains(&j);
        dentro.then(|| i as usize + ANCHO * j as usize)
    }

    /// Lo que mide de medio a lo ancho.
    pub fn medio(&self) -> f32 {
        let llenas = (0..ANCHO * LARGO).filter(|n| self.celdas[*n].is_some());
        let lejos = llenas.map(|n| (n % ANCHO) as f32 + 1.0 - ANCHO as f32 / 2.0);
        lejos.fold(0.0, f32::max) * CELDA
    }

    /// El punto más cercano a otro, de los que hay a menos de cierta distancia.
    pub fn mas_cerca(&self, p: V3, radio: f32) -> Option<V3> {
        let rango = |n: f32, total: usize| {
            let en = |n: f32| (n / CELDA + total as f32 / 2.0).clamp(0.0, total as f32) as usize;
            en(n - radio)..(en(n + radio) + 1).min(total)
        };
        let mut mejor: Option<(f32, V3)> = None;
        for j in rango(p[2], LARGO) {
            for i in rango(p[0], ANCHO) {
                let Some([abajo, arriba]) = self.celdas[i + ANCHO * j] else {
                    continue;
                };
                let en = |i: usize, total: usize, n: f32| {
                    let desde = (i as f32 - total as f32 / 2.0) * CELDA;
                    n.clamp(desde, desde + CELDA)
                };
                let q = [
                    en(i, ANCHO, p[0]),
                    p[1].clamp(abajo, arriba),
                    en(j, LARGO, p[2]),
                ];
                let lejos = largo(resta(q, p));
                if lejos <= radio && mejor.is_none_or(|m| lejos < m.0) {
                    mejor = Some((lejos, q));
                }
            }
        }
        mejor.map(|m| m.1)
    }
}

fn bulto(modelo: Modelo) -> &'static Bulto {
    static BULTOS: [OnceLock<Bulto>; 8] = [const { OnceLock::new() }; 8];
    BULTOS[modelo as usize].get_or_init(|| Bulto::de(modelo))
}

/// Una de las dos.
pub struct Corbeta {
    pub modelo: Modelo,
    pub centro: V3,
    /// El suyo: -1 a la izquierda de la nave capital y 1 a la derecha.
    lado: f32,
    escala: f32,
    rumbo: f32,
    alza: f32,
    alabeo: f32,
    velocidad: V3,
    /// Lo que lleva dado la vuelta cuando no ve al jugador.
    ronda: f32,
    pub vida: usize,
    mella: f32,
    pub escudo: usize,
    /// Segundos desde el último impacto.
    pub tocado: f32,
    /// Los daños que se le ven.
    pub heridas: Heridas,
    pub activa: bool,
    pub freno: Freno,
    espera: f32,
    /// De cada lanzadera, los cohetes que le quedan y los segundos que le faltan para recargarse.
    cargas: [(usize, f32); 2],
    turno: usize,
    siguiente: f32,
    /// La menor altura a la que puede estar, y los segundos que faltan para volver a mirarla.
    salva: (f32, f32),
    /// Si está de perfil, y los segundos que le quedan así o de frente.
    perfil: Option<Pasada>,
    quedan: f32,
    /// De cada torreta, los ángulos a los que apunta y los segundos que le faltan para volver a disparar.
    torretas: [([f32; 2], f32); TORRETAS],
}

/// Una pasada de perfil por delante del jugador.
#[derive(Clone, Copy)]
struct Pasada {
    /// Lo que se aparta de su frente, hacia el lado de la corbeta, y hacia dónde va: 1 alejándose y -1 acercándose.
    va_por: f32,
    sentido: f32,
}

/// Lo que una sabe de la otra para no echársele encima.
#[derive(Clone, Copy)]
pub struct Vecina {
    escala: f32,
    centro: V3,
    velocidad: V3,
}

/// Lo que dispara en un instante.
#[derive(Default)]
pub struct Tiros {
    pub canones: bool,
    /// La boca de la que sale un cohete.
    pub cohete: Option<V3>,
    pub torretas: [bool; TORRETAS],
}

fn hacia(desde: f32, hasta: f32, tope: f32) -> f32 {
    desde + (hasta - desde).clamp(-tope, tope)
}

/// Lo que hay que girar para ir de un rumbo a otro, por el lado más corto.
fn vuelta(desde: f32, hasta: f32) -> f32 {
    (hasta - desde + PI).rem_euclid(TAU) - PI
}

/// Las dos de una nave capital, si se puede volar por fuera de ella.
pub fn escoltas(ajustes: &Ajustes, tablero: &Tablero, azar: &mut Azar) -> Vec<Corbeta> {
    let Some(fuera) = tablero.fuera.as_ref().filter(|_| ajustes.hay) else {
        return Vec::new();
    };
    let mut modelos = MODELOS;
    azar.barajar(&mut modelos);
    // Hacia la mitad de la cubierta: se ven desde ella.
    let z = tablero.filas as f32 * 0.5;
    let [[izquierda, derecha], _, _] = fuera.limites();
    (0..2)
        .map(|i| {
            let lado = [-1.0, 1.0][i];
            let modelo = ajustes.modelos[i].unwrap_or(modelos[i]);
            let suyo = ajustes.de(modelo);
            let escala = TAMANO * suyo.tamano;
            let y = SOBRE_LA_CUBIERTA + 0.35 * escala;
            let alturas = [y - 0.5 * escala, y + 0.5 * escala];
            let costados = (fuera.chapa).costados([z - 1.2 * escala, z + 1.2 * escala], alturas);
            let x = costados[i] + lado * (ajustes.separacion + bulto(modelo).medio() * escala);
            Corbeta {
                modelo,
                centro: [x.clamp(izquierda + escala, derecha - escala), y, z],
                lado,
                escala,
                rumbo: 0.0,
                alza: 0.0,
                alabeo: 0.0,
                velocidad: [0.0; 3],
                ronda: 0.0,
                vida: suyo.vida,
                mella: 0.0,
                escudo: suyo.escudo,
                tocado: f32::INFINITY,
                heridas: Heridas::default(),
                activa: false,
                freno: Freno::default(),
                espera: 1.0,
                cargas: [(suyo.cohetes, 0.0); 2],
                turno: 0,
                siguiente: 0.0,
                salva: (0.0, 0.0),
                // Una empieza de frente y la otra de perfil.
                perfil: None,
                quedan: [ajustes.de_frente, 0.0][i],
                torretas: std::array::from_fn(|t| ([0.0; 2], 0.3 * t as f32)),
            }
        })
        .collect()
}

/// La mayor altura a la que cazan.
pub fn altura(ajustes: &Ajustes, tablero: &Tablero) -> f32 {
    let techo = (tablero.fuera.as_ref()).map_or(tablero.techo, |f| f.limites()[1][1]);
    techo * ajustes.altura / 100.0
}

/// Los dos puntos más cercanos de dos segmentos, cada uno por su centro y su mitad.
fn puntos_cercanos(a: [V3; 2], b: [V3; 2]) -> [V3; 2] {
    let en = |s: [V3; 2], k: f32| suma(s[0], por(s[1], k));
    let junto =
        |s: [V3; 2], p: V3| (escalar(resta(p, s[0]), s[1]) / escalar(s[1], s[1])).clamp(-1.0, 1.0);
    // De uno a otro se acerca enseguida, salvo si van casi a la par: entonces, desde los dos extremos.
    let desde = |k: f32| {
        let mut k = k;
        for _ in 0..12 {
            k = junto(a, en(b, junto(b, en(a, k))));
        }
        [en(a, k), en(b, junto(b, en(a, k)))]
    };
    let [p, q] = [-1.0, 1.0].map(desde);
    let lejos = |p: &[V3; 2]| largo(resta(p[1], p[0]));
    if lejos(&p) < lejos(&q) { p } else { q }
}

/// Lo que hay de eje a eje de dos corbetas, menos lo que tiene que haber: por debajo de 0 se tocarían.
pub fn holgura(a: &Corbeta, b: &Corbeta) -> f32 {
    let [p, q] = puntos_cercanos(a.eje(), b.eje());
    largo(resta(q, p)) - APARTE * (a.escala + b.escala) / 2.0
}

/// Si los cascos de dos, tal como son, se meten uno en otro.
#[cfg(test)]
pub fn se_tocan(a: &Corbeta, b: &Corbeta) -> bool {
    bulto(a.modelo).celdas.iter().enumerate().any(|(n, celda)| {
        celda.is_some_and(|[abajo, arriba]| {
            let en = |n: usize, total: usize| (n as f32 + 0.5 - total as f32 / 2.0) * CELDA;
            [abajo, arriba]
                .iter()
                .any(|y| b.toca(a.en([en(n % ANCHO, ANCHO), *y, en(n / ANCHO, LARGO)]), 0.0))
        })
    })
}

/// Si, a pesar de esquivarse, dos se han acercado demasiado, las separa a lo ancho lo justo. La que escolta no se mueve.
pub fn separar(corbetas: &mut [Corbeta]) {
    let [a, b] = corbetas else { return };
    let partes = match (a.activa, b.activa) {
        // Una que aún va baja no se echa a un lado, que puede tener algo más alto que ella: se aparta la otra.
        (true, true) if a.baja() != b.baja() => [b.baja() as u8 as f32, a.baja() as u8 as f32],
        (true, true) => [0.5, 0.5],
        (true, false) => [1.0, 0.0],
        (false, true) => [0.0, 1.0],
        (false, false) => return,
    };
    for _ in 0..4 {
        if holgura(a, b) >= 0.0 {
            return;
        }
        let aparte = APARTE * (a.escala + b.escala) / 2.0 + 0.01;
        let [p, q] = puntos_cercanos(a.eje(), b.eje());
        let [x, y, z] = resta(q, p);
        // Hacia los lados: por debajo tienen la nave, y por arriba se acaba el cielo.
        let mut lado = [x, 0.0, z];
        if largo(lado) < 0.05 {
            let [x, _, z] = resta(b.centro, a.centro);
            lado = [x, 0.0, z];
        }
        let hacia = match largo(lado) {
            lejos if lejos < 0.05 => [1.0, 0.0, 0.0],
            lejos => por(lado, 1.0 / lejos),
        };
        let falta = (aparte * aparte - y * y).max(0.0).sqrt() - x.hypot(z);
        for (c, signo, parte) in [(&mut *a, -1.0, partes[0]), (&mut *b, 1.0, partes[1])] {
            c.centro = suma(c.centro, por(hacia, signo * parte * falta.max(0.01)));
            // Lo que iba hacia la otra se pierde.
            let contra = escalar(c.velocidad, hacia) * signo;
            if contra < 0.0 {
                c.velocidad = resta(c.velocidad, por(hacia, contra * signo));
            }
        }
    }
}

impl Corbeta {
    /// Su eje, de popa a proa: el centro y su mitad.
    fn eje(&self) -> [V3; 2] {
        [self.centro, por(self.frente(), EJE * self.escala)]
    }

    /// Si se ha puesto de perfil.
    #[cfg(test)]
    pub fn de_perfil(&self) -> bool {
        self.perfil.is_some()
    }

    pub fn vecina(&self) -> Vecina {
        Vecina {
            escala: self.escala,
            centro: self.centro,
            velocidad: self.velocidad,
        }
    }

    /// Las torretas, con los ángulos a los que apunta cada una.
    pub fn torretas(
        &self,
        suyo: &Propios,
    ) -> impl Iterator<Item = (usize, &'static Soporte, [f32; 2])> {
        let suyas = self.modelo.soportes().iter().enumerate();
        suyas
            .filter(|(i, _)| suyo.lleva_torreta(*i))
            .map(|(i, s)| (i, s, self.torretas[i].0))
    }

    /// Las que aún disparan: las demás se quedan quietas donde están.
    fn torretas_sanas(
        &self,
        suyo: &Propios,
    ) -> impl Iterator<Item = (usize, &'static Soporte, [f32; 2])> {
        self.torretas(suyo)
            .filter(|(_, s, _)| self.conserva(s.placa, suyo.vida))
    }

    /// Las bocas de una torreta.
    pub fn bocas_de_torreta(&self, cual: usize) -> impl Iterator<Item = V3> {
        let s = &self.modelo.soportes()[cual];
        let bocas = s.clase.bocas().iter();
        bocas.map(move |p| self.en(s.en(self.torretas[cual].0, *p)))
    }

    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 0.0, 1.0], self.alabeo)
            .luego(Giro::new([1.0, 0.0, 0.0], self.alza))
            .luego(Giro::new([0.0, 1.0, 0.0], -self.rumbo))
    }

    pub fn escala(&self) -> f32 {
        self.escala
    }

    pub fn frente(&self) -> V3 {
        direccion(self.rumbo, self.alza)
    }

    /// Dónde está un punto de sus piezas.
    pub fn en(&self, punto: V3) -> V3 {
        suma(self.centro, por(self.giro().girar(punto), self.escala))
    }

    /// El punto de su casco más cercano a uno, si está a menos de cierta distancia.
    pub fn mas_cerca(&self, punto: V3, radio: f32) -> Option<V3> {
        let hasta = resta(punto, self.centro);
        if largo(hasta) > radio + 1.6 * self.escala {
            return None;
        }
        let suyo = por(self.giro().al_reves().girar(hasta), 1.0 / self.escala);
        let q = bulto(self.modelo).mas_cerca(suyo, radio / self.escala)?;
        Some(self.en(q))
    }

    pub fn toca(&self, punto: V3, margen: f32) -> bool {
        self.mas_cerca(punto, margen).is_some()
    }

    /// Lo que mide de medio hacia cada lado, más o menos.
    pub fn medios(&self) -> V3 {
        por([0.33, 0.3, 1.0], self.escala)
    }

    /// Las bocas de los cañones que lleva. Si son pocos, primero dos iguales, uno a cada lado.
    pub fn bocas(&self, suyo: &Propios) -> Vec<V3> {
        let todas = self.modelo.canones();
        let suyas = [0, 2, 1, 3].into_iter().take(suyo.canones);
        suyas.map(|i| self.en(todas[i])).collect()
    }

    /// Dónde están las lanzaderas que lleva: la de la derecha y la de la izquierda.
    pub fn lanzaderas(&self, suyo: &Propios) -> impl Iterator<Item = V3> {
        let suyas = self.modelo.lanzaderas().into_iter().take(suyo.lanzaderas);
        suyas.map(|p| self.en(p))
    }

    /// Si sigue sana una de sus placas, con la torreta que lleve: se van perdiendo con la vida, y la suya deja de disparar.
    fn conserva(&self, placa: usize, entera: usize) -> bool {
        // La mitad aguanta hasta el final, y caen repartidas.
        let orden = (placa * 7 + 3) % crate::disenos::PLACAS;
        let perdidas = 0.5 * (1.0 - self.vida as f32 / entera.max(1) as f32);
        orden as f32 >= perdidas * crate::disenos::PLACAS as f32
    }

    /// Lo que empujan sus motores, de 0 a 1.
    pub fn empuje(&self, suyo: &Propios) -> f32 {
        (largo(self.velocidad) / suyo.velocidad.max(0.1)).min(1.0)
    }

    /// El blindaje para una parte del daño. Devuelve si sigue entera.
    pub fn encajar(&mut self, dano: usize, blindaje: f32) -> bool {
        self.tocado = 0.0;
        self.mella += dano as f32 * (1.0 - blindaje / 100.0);
        let quita = (self.mella + 1e-3).floor();
        self.mella = (self.mella - quita).max(0.0);
        self.vida = self.vida.saturating_sub(quita as usize);
        self.vida > 0
    }

    /// Vuela y decide si dispara. `reloj` es para el balanceo de cuando espera.
    pub fn avanzar(
        &mut self,
        segundos: f32,
        reloj: f32,
        config: &Config,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otra: Option<Vecina>,
    ) -> Tiros {
        let a = &config.corbetas;
        let suyo = a.de(self.modelo);
        self.tocado += segundos;
        if !self.activa {
            // Quieta a su lado: solo se mece un poco.
            self.alabeo = 0.025 * (reloj * 0.6 + self.lado).sin();
            return Tiros::default();
        }
        for (carga, falta) in self.cargas.iter_mut().filter(|c| c.1 > 0.0) {
            *falta -= segundos;
            if *falta <= 0.0 {
                *carga = suyo.cohetes;
            }
        }
        self.espera = (self.espera - segundos).max(0.0);
        self.siguiente = (self.siguiente - segundos).max(0.0);
        self.turnarse(segundos, a, jugador);
        self.volar(segundos, a, tablero, jugador, otra);
        let mut tiros = jugador.map_or_else(Tiros::default, |j| self.disparar(a, tablero, j));
        tiros.torretas = self.apuntar(segundos, a, tablero, jugador);
        tiros
    }

    /// Pasa de atacar de frente a hacerlo de perfil, y al revés. Solo cuenta el tiempo que está cerca del jugador.
    fn turnarse(&mut self, segundos: f32, a: &Ajustes, jugador: Option<Jugador>) {
        let Some(j) = jugador.filter(|_| a.de_perfil > 0.0) else {
            self.perfil = None;
            return;
        };
        let [x, _, z] = resta(self.centro, j.centro);
        if x.hypot(z) > 1.6 * a.distancia {
            return;
        }
        self.quedan -= segundos;
        if self.quedan > 0.0 {
            return;
        }
        if self.perfil.take().is_some() && a.de_frente > 0.0 {
            self.quedan = a.de_frente;
            return;
        }
        let suyo = vuelta(j.frente[0].atan2(-j.frente[2]), x.atan2(-z)) * self.lado;
        let medio = (BARRIDO[0] + BARRIDO[1]) / 2.0;
        self.quedan = a.de_perfil;
        self.perfil = Some(Pasada {
            va_por: suyo.clamp(BARRIDO[0], BARRIDO[1]),
            sentido: if suyo < medio { 1.0 } else { -1.0 },
        });
    }

    /// Lo que se aparta de por donde va para no cruzarse con la otra.
    fn esquivar(&self, quiere: V3, tope: f32, otra: Vecina) -> V3 {
        let hasta = resta(otra.centro, self.centro);
        let acerca = resta(otra.velocidad, quiere);
        // Lo más cerca que van a estar si siguen así.
        let v2 = escalar(acerca, acerca);
        let cuando = match v2 > 1e-3 {
            true => (-escalar(hasta, acerca) / v2).clamp(0.0, VER_VENIR),
            false => 0.0,
        };
        let pasa = suma(hasta, por(acerca, cuando));
        let margen = ESQUIVA * (self.escala + otra.escala) / 2.0;
        let apuro = |lejos: f32| (1.0 - lejos / margen).clamp(0.0, 1.0);
        let (luego, ahora) = (apuro(largo(pasa)), apuro(largo(hasta)));
        if luego.max(ahora) <= 0.0 {
            return quiere;
        }
        let llano = |[x, _, z]: V3| match x.hypot(z) {
            n if n < 0.01 => [self.lado, 0.0, 0.0],
            n => [x / n, 0.0, z / n],
        };
        let hacia = llano(hasta);
        // Cada una a su derecha, para rodearse, y más lejos cuanto más cerca están.
        let derecha = [-hacia[2], 0.0, hacia[0]];
        let aparta = suma(por(derecha, 1.4 * luego), por(hacia, -2.0 * ahora));
        let va = suma(quiere, por(aparta, tope));
        // Y una pasa por encima de la otra.
        let va = [
            va[0],
            va[1] + 0.6 * tope * self.lado.max(0.0) * luego,
            va[2],
        ];
        let corre = largo(va);
        por(va, (tope * APURO / corre.max(0.01)).min(1.0))
    }

    fn volar(
        &mut self,
        segundos: f32,
        a: &Ajustes,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otra: Option<Vecina>,
    ) {
        let techo = altura(a, tablero);
        let rapida = a.de(self.modelo).velocidad;
        if let Some(pasada) = &mut self.perfil {
            let paso = DE_PASADA * rapida / a.distancia * segundos;
            let va = pasada.va_por + pasada.sentido * paso;
            pasada.va_por = va.clamp(BARRIDO[0], BARRIDO[1]);
        }
        let mut meta = match jugador {
            // Delante de él, cada una hacia su lado: así las ve venir.
            Some(j) => {
                let [x, _, z] = j.frente;
                let aparte = self.perfil.map_or(ABIERTAS, |p| p.va_por);
                let rumbo = x.atan2(-z) + aparte * self.lado;
                self.ronda = rumbo;
                suma(j.centro, por(direccion(rumbo, 0.0), a.distancia))
            }
            // Sin nadie a quien buscar, da vueltas por encima de la nave.
            None => {
                self.ronda += 0.12 * segundos;
                let medio = [tablero.columnas, tablero.filas].map(|n| n as f32 / 2.0);
                let [x, _, z] = direccion(self.ronda, 0.0);
                [
                    medio[0] + x * a.distancia,
                    techo,
                    medio[1] + z * a.distancia,
                ]
            }
        };
        if let Some(f) = &tablero.fuera {
            // Siempre por encima de la nave.
            for i in [0, 2] {
                meta[i] = meta[i].clamp(f.chapa.min[i], f.chapa.max[i]);
            }
        }
        let mut falta = resta(meta, self.centro);
        // Por encima del jugador, pero sin rozar lo que tiene debajo ni lo que se va a encontrar.
        self.salva.1 -= segundos;
        if self.salva.1 <= 0.0 {
            // Hacia donde quiere ir y, si se aparta de la otra, también hacia donde va.
            let [x, _, z] = self.velocidad;
            let alto = self.salva(tablero, [falta[0], 0.0, falta[2]]);
            let alto = alto.max(self.salva(tablero, [x, 0.0, z]));
            self.salva = (alto, MIRAR_ABAJO);
        }
        let salva = self.salva.0;
        let encima = jugador.map_or(techo, |j| j.centro[1] + a.encima);
        falta[1] = encima.max(salva).min(techo) - self.centro[1];
        if self.baja() {
            (falta[0], falta[2]) = (0.0, 0.0);
        }
        // Frena al llegar.
        let lejos = largo(falta);
        let quiere = por(unitario(falta), rapida * (lejos / 5.0).min(1.0));
        let mut quiere = if lejos < 0.01 { [0.0; 3] } else { quiere };
        // Si está baja, primero sube: no se aparta hacia un edificio.
        if let Some(otra) = otra.filter(|_| !self.baja()) {
            quiere = self.esquivar(quiere, rapida, otra);
            // Ni más abajo de la cuenta.
            quiere[1] = quiere[1].max(((salva - self.centro[1]) * 2.0).min(0.0));
        }
        // Ni más arriba: frena antes de llegar, que tiene inercia, y si se ha pasado, baja.
        quiere[1] = quiere[1].min((techo - self.centro[1]) * 0.5 / INERCIA);
        let parte = (segundos / INERCIA).min(1.0);
        self.velocidad = suma(self.velocidad, por(resta(quiere, self.velocidad), parte));
        if self.baja() {
            // Tiene algo más alto delante: hacia los lados frena enseguida.
            let queda = 1.0 - (segundos / FRENAZO).min(1.0);
            (self.velocidad[0], self.velocidad[2]) =
                (self.velocidad[0] * queda, self.velocidad[2] * queda);
        }
        self.centro = suma(self.centro, por(self.velocidad, segundos));

        let mira = match jugador {
            Some(j) => resta(j.centro, self.centro),
            None if lejos > 1.0 => falta,
            None => return,
        };
        // De perfil, hacia donde pasa: el jugador le queda a un costado.
        let costado = self.perfil.map(|p| p.sentido * self.lado);
        let abajo = (-mira[1]).atan2(mira[0].hypot(mira[2]));
        let mira = match costado {
            Some(s) => [s * mira[2], 0.0, -s * mira[0]],
            None => mira,
        };
        let llano = mira[0].hypot(mira[2]);
        let vira = if llano > 0.5 {
            vuelta(self.rumbo, mira[0].atan2(-mira[2]))
        } else {
            0.0
        };
        let tope = VIRAR * segundos;
        self.rumbo += vira.clamp(-tope, tope);
        let alza = mira[1].atan2(llano).clamp(MORRO[0], MORRO[1]);
        self.alza = hacia(self.alza, if jugador.is_some() { alza } else { 0.0 }, tope);
        let ladeo = -(vira * 1.5).clamp(-1.0, 1.0) * LADEO;
        // El costado que enseña, algo vuelto hacia el jugador.
        let ladeo = ladeo - costado.map_or(0.0, |s| s * (0.5 * abajo).clamp(-LADEO, LADEO));
        self.alabeo = hacia(self.alabeo, ladeo, 0.5 * segundos);
    }

    /// Si aún no ha subido lo bastante para pasar por encima de lo que tiene debajo o delante.
    fn baja(&self) -> bool {
        self.centro[1] < self.salva.0 - 1.0
    }

    /// La menor altura a la que puede estar yendo hacia un lado.
    fn salva(&self, tablero: &Tablero, hacia: V3) -> f32 {
        let radio = 1.1 * self.escala;
        let rumbo = if largo(hacia) > 1.0 {
            unitario(hacia)
        } else {
            [0.0; 3]
        };
        let mut alto = 0.0f32;
        for paso in 0..3 {
            let [x, _, z] = suma(self.centro, por(rumbo, radio * paso as f32));
            // Dentro del tablero, lo más cerca que se puede preguntar.
            let suyo = [(x, tablero.columnas), (z, tablero.filas)].map(|(n, total)| {
                let borde = (radio + 0.01).min(total as f32 / 2.0);
                n.clamp(borde, total as f32 - borde)
            });
            let tope = tablero.tope(suyo, radio);
            if (suyo[0] - x).hypot(suyo[1] - z) < 2.0 * radio && tope.is_finite() {
                alto = alto.max(tope);
            }
            let Some(f) = &tablero.fuera else { continue };
            for (i, j) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                let sitio = [x + i * radio, f.chapa.max[1] + 1.0, z + j * radio];
                alto = alto.max(f.chapa.suelo(sitio));
            }
        }
        // Con el morro hacia abajo es cuando más baja.
        alto + SALVA + 0.95 * self.escala
    }

    /// Cada torreta sigue al jugador por su cuenta. Devuelve las que disparan.
    fn apuntar(
        &mut self,
        segundos: f32,
        a: &Ajustes,
        tablero: &Tablero,
        jugador: Option<Jugador>,
    ) -> [bool; TORRETAS] {
        let mut tiros = [false; TORRETAS];
        let suyo = a.de(self.modelo);
        let suyas: Vec<_> = self.torretas_sanas(suyo).collect();
        let (giro, al_reves) = (self.giro(), self.giro().al_reves());
        let tope = suyo.giro_torretas.to_radians() * segundos;
        for (i, soporte, [gira, alza]) in suyas {
            let espera = &mut self.torretas[i].1;
            *espera = (*espera - segundos).max(0.0);
            let lista = *espera == 0.0;
            let (giros, [baja, sube]) = soporte.clase.topes();
            let sitio = self.en(soporte.sitio);
            let hacia_el = jugador.map(|j| {
                let blanco = j.donde_girara(sitio, suyo.rapidez, suyo.correccion / 100.0);
                al_reves.girar(resta(blanco, sitio))
            });
            let [x, y] = hacia_el.map_or([0.0; 2], |h| soporte.angulos(h));
            let (quiere, sube) = (x.clamp(-giros, giros), y.clamp(baja, sube));
            // La cúpula da la vuelta por el lado más corto.
            let falta = match giros >= PI {
                true => vuelta(gira, quiere),
                false => quiere - gira,
            };
            let gira = vuelta(0.0, gira + falta.clamp(-tope, tope));
            let ahora = [gira, hacia(alza, sube, tope)];
            self.torretas[i].0 = ahora;
            let (Some(j), Some(h)) = (jugador, hacia_el) else {
                continue;
            };
            let canon = soporte.giro(Mueve::Apunta, ahora).girar([0.0, 0.0, -1.0]);
            let mira = resta(j.centro, sitio);
            let me_mira =
                !a.cara_a_cara || dentro_del_cono(j.frente, por(mira, -1.0), j.frentes[0]);
            if lista
                && me_mira
                && largo(mira) < suyo.alcance
                && largo(resta(canon, unitario(h))) < AFINA
                && se_ven(
                    tablero,
                    suma(sitio, por(giro.girar(canon), 0.3 * self.escala)),
                    j.centro,
                )
            {
                self.torretas[i].1 = 1.0 / suyo.cadencia_torretas;
                tiros[i] = true;
            }
        }
        tiros
    }

    fn disparar(&mut self, a: &Ajustes, tablero: &Tablero, j: Jugador) -> Tiros {
        let suyo = a.de(self.modelo);
        let mut tiros = Tiros::default();
        let mira = resta(j.centro, self.centro);
        let me_mira = !a.cara_a_cara || dentro_del_cono(j.frente, por(mira, -1.0), j.frentes[0]);
        let puede = me_mira
            && largo(mira) < suyo.alcance
            && dentro_del_cono(self.frente(), mira, PUNTERIA)
            && se_ven(tablero, self.centro, j.centro);
        if !puede {
            return tiros;
        }
        if self.espera == 0.0 && suyo.canones > 0 {
            self.espera = 1.0 / suyo.cadencia;
            tiros.canones = true;
        }
        if self.siguiente > 0.0 || suyo.cohetes == 0 || suyo.lanzaderas == 0 {
            return tiros;
        }
        if self.cargas[self.turno].1 > 0.0 {
            self.turno = (self.turno + 1) % suyo.lanzaderas;
        }
        let (carga, falta) = &mut self.cargas[self.turno];
        if *falta > 0.0 {
            return tiros;
        }
        // Cada uno por su tubo.
        let tubo = (*carga - 1) % TUBOS;
        *carga -= 1;
        self.siguiente = suyo.ritmo;
        if *carga == 0 {
            *falta = suyo.recarga;
        }
        let [x, y, z] = self.modelo.lanzaderas()[self.turno];
        let sale = [
            x - 0.04 + 0.04 * (tubo % 3) as f32,
            y - 0.019 + 0.038 * (tubo / 3) as f32,
            z - 0.05,
        ];
        tiros.cohete = Some(self.en(sale));
        tiros
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disenos::PLACAS;

    #[test]
    fn los_ocho_modelos_son_simetricos_y_tienen_veinte_placas() {
        for modelo in MODELOS {
            let piezas = modelo.piezas();
            for placa in 0..PLACAS {
                assert!(piezas.iter().any(|p| p.placa == placa), "{modelo:?}");
            }
            let bulto = bulto(modelo);
            // En el borde de una celda, el redondeo puede dejar fuera un lado.
            let distintas = (0..ANCHO / 2 * LARGO).filter(|n| {
                let (i, j) = (n % (ANCHO / 2), n / (ANCHO / 2));
                let [a, b] = [i, ANCHO - 1 - i].map(|i| bulto.celdas[i + ANCHO * j].is_some());
                a != b
            });
            assert!(distintas.count() < 12, "{modelo:?}");
            // Las bocas quedan justo delante de algo, y nada se sale de la cuenta.
            for boca in modelo.canones().into_iter().chain(modelo.lanzaderas()) {
                assert!(bulto.mas_cerca(boca, 0.12).is_some(), "{modelo:?} {boca:?}");
            }
            let todos = piezas.iter().flat_map(|p| &p.triangulos).flat_map(|t| t.0);
            for p in todos {
                assert!(p[0].abs() < 0.8 && p[1].abs() < 0.6 && p[2].abs() < 1.2);
            }
        }
    }

    #[test]
    fn cada_modelo_lleva_seis_torretas_centradas_y_que_apuntan_a_donde_dicen() {
        for modelo in MODELOS {
            let [a, b, c, d, arriba, abajo] = modelo.soportes();
            for (uno, otro) in [(a, c), (b, d)] {
                let [x, y, z] = uno.sitio;
                assert!(x > 0.3 && otro.sitio == [-x, y, z], "{modelo:?}");
            }
            assert!(a.sitio[2] + 0.35 < b.sitio[2], "{modelo:?}");
            assert!(arriba.sitio[0] == 0.0 && abajo.sitio[0] == 0.0);
            assert!(arriba.sitio[1] > 0.3 && abajo.sitio[1] < -0.2);
            for s in modelo.soportes() {
                // No flotan: su pie llega al casco.
                let fuera = s.puesta.girar(match s.clase {
                    torretas::Clase::Lateral | torretas::Clase::Cuadruple => [0.0, 0.0, -1.0],
                    torretas::Clase::Cupula | torretas::Clase::Tumbada => [0.0, 1.0, 0.0],
                });
                let pie = resta(s.sitio, por(fuera, 0.13));
                assert!(bulto(modelo).mas_cerca(pie, 0.05).is_some(), "{modelo:?}");
                for hacia in [[0.3, 0.2, -0.9], [-0.8, 0.5, 0.1], [0.6, -0.7, 0.3]] {
                    let mira = s.giro(Mueve::Apunta, s.angulos(hacia));
                    let canon = mira.girar([0.0, 0.0, -1.0]);
                    assert!(largo(resta(canon, unitario(hacia))) < 1e-3);
                }
            }
        }
    }

    #[test]
    fn mira_hacia_donde_va_su_frente() {
        let azar = &mut Azar::new();
        let config = Config::default();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for mut c in escoltas(&config.corbetas, &tablero, azar) {
            for (rumbo, alza) in [(0.0, 0.0), (1.2, -0.7), (-2.5, 0.4)] {
                (c.rumbo, c.alza) = (rumbo, alza);
                let frente = c.giro().girar([0.0, 0.0, -1.0]);
                assert!(largo(resta(frente, c.frente())) < 1e-3);
                assert!(c.toca(c.centro, 0.0) && !c.toca(suma(c.centro, [0.0, 4.0, 0.0]), 0.5));
            }
        }
    }
}
