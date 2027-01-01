//! Cómo se mueve un mecha del jugador: anda por donde haya suelo, también por el casco, que tira de él; se desliza
//! deprisa con los repulsores, y parado despega con ellos en vertical para un vuelo corto.

use super::{Nave, REBOTANDO, direccion};
use crate::mates::*;
use crate::mecha::pilotables::{ALTO, Animado, Animo, CENTRO};
use crate::mundo::Ordenes;
use crate::tablero::Tablero;
use std::f32::consts::FRAC_PI_2;

/// Lo gordo que es, y lo alto que es el escalón que sube sin saltar.
pub const GORDO: f32 = 0.34;
const ESCALON: f32 = 0.3;
/// Lo que baja de golpe para no despegarse al bajar una cuesta.
const PEGADO: f32 = 0.22;
/// Lo que sube por segundo con los repulsores, y lo que tira el casco de él.
const SUBIR: f32 = 6.5;
const TIRON: f32 = 15.0;
/// Lo deprisa que cae como mucho: los repulsores lo frenan solos.
const CAIDA: f32 = 7.5;
/// Lo que corre por el aire y hacia atrás, en veces lo que anda.
const POR_EL_AIRE: f32 = 1.2;
const DE_ESPALDAS: f32 = 0.75;
/// Rapidez con la que coge la velocidad en el suelo, deslizándose y por el aire.
const COGE: [f32; 3] = [11.0, 5.0, 4.0];
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.07;
/// La parte de lo que quería avanzar por debajo de la que es que tiene algo delante.
const TAPADO: f32 = 0.35;

/// Las piernas de un mecha: lo que hacen con él.
pub struct Andante {
    pub cuerpo: Animado,
    /// Lo que sube por segundo, y lo que anda.
    sube: f32,
    anda: V3,
    /// Si tiene los pies en algo.
    pub pisa: bool,
    /// Si se desliza con los repulsores, y si vuela con ellos.
    pub desliza: bool,
    pub vuela: bool,
    /// De dónde despegó.
    despegue: V3,
    /// Si se quedó sin sitio por delante en el instante anterior.
    tapado: bool,
    /// Los segundos que lleva sin bajar aunque cae: está encajado en un borde, y se apoya en él.
    encajado: f32,
    /// Lo que baja por segundo, sin los botes.
    baja: f32,
    /// Los segundos que lleva cayendo.
    cayendo: f32,
}

/// Lo que intenta bajar cuando está encajado, por segundo.
const ROZA: f32 = 1.0;
/// Lo que tarda en darse por apoyado en un borde.
const ENCAJA: f32 = 0.12;

/// Los segundos que cae antes de buscar en qué posarse, y lo lejos que lo busca.
const PERDIDO: f32 = 1.5;
const LEJOS: f32 = 5.0;

/// Lo que puede hacer en un instante.
pub struct Fuerzas {
    /// Lo que anda por segundo, y lo que corre con los repulsores, en veces eso.
    pub velocidad: f32,
    pub con_repulsores: f32,
    /// Los huecos que sube como mucho desde donde despega.
    pub salto: f32,
    /// Si los repulsores empujan.
    pub empuja: bool,
    /// Si el arma elegida va en los hombros.
    pub de_hombros: bool,
}

/// Lo que se mueve hacia algo en un tiempo.
fn tira(de: V3, a: V3, prisa: f32, segundos: f32) -> V3 {
    suma(a, por(resta(de, a), (-prisa * segundos).exp()))
}

impl Andante {
    pub fn new(cual: usize, rumbo: f32) -> Self {
        Self {
            cuerpo: Animado::new(cual, rumbo),
            sube: 0.0,
            anda: [0.0; 3],
            pisa: false,
            desliza: false,
            vuela: false,
            despegue: [0.0; 3],
            tapado: false,
            encajado: 0.0,
            baja: 0.0,
            cayendo: 0.0,
        }
    }

    /// Dónde aparece: por encima del punto de partida, y cae.
    pub fn salida(tablero: &Tablero) -> V3 {
        let ([x, z], alto) = (tablero.inicio(), (tablero.techo - ALTO).clamp(CENTRO, 7.0));
        [x, alto, z]
    }

    /// Las dos bolas con las que choca: la de abajo deja pasar los escalones.
    fn bolas(centro: V3, arriba: V3) -> [V3; 2] {
        let sobre_los_pies = [ESCALON + GORDO + 0.02, ALTO - GORDO];
        sobre_los_pies.map(|alto| suma(centro, por(arriba, alto - CENTRO)))
    }

    fn choca(tablero: &Tablero, centro: V3, arriba: V3) -> bool {
        (Self::bolas(centro, arriba).into_iter()).any(|b| tablero.topa(b, GORDO))
    }

    /// Si se ha metido en el casco.
    fn dentro(tablero: &Tablero, centro: V3, arriba: V3) -> bool {
        // Las puntas de las alas de una nave son delgadas: se mira de las rodillas a la cabeza.
        tablero.fuera.is_some()
            && [-0.14, 0.0, 0.15, 0.3, 0.38, 0.45, 0.5]
                .iter()
                .any(|alto| tablero.choca(suma(centro, por(arriba, *alto))))
    }

    /// Lo que hay del suelo a sus pies: si es menor que cero, está más alto.
    fn suelo(tablero: &Tablero, centro: V3, arriba: V3) -> Option<f32> {
        let pies = suma(centro, por(arriba, -CENTRO));
        let llega = ESCALON + GORDO;
        if arriba[1] > 0.9 && tablero.a_bordo([pies[0], 1.0, pies[2]]) {
            let suelo = tablero.bajo_los_pies(pies, GORDO, ESCALON + 0.02);
            return Some(pies[1] - suelo);
        }
        let desde = suma(pies, por(arriba, llega));
        let lejos = llega + 4.0;
        let da = tablero.alcanza(desde, por(arriba, -1.0), lejos)?;
        Some(da - llega)
    }

    /// Un instante: devuelve dónde queda el centro y, si ha caído, lo deprisa que iba.
    pub fn andar(
        &mut self,
        nave: &mut Nave,
        segundos: f32,
        desde: V3,
        ordenes: &Ordenes,
        fuerzas: &Fuerzas,
        tablero: &Tablero,
    ) -> (V3, Option<f32>) {
        let antes = nave.base;
        // Junto a algo estrecho, como un brazo de la nave, abajo no siempre es hacia él, y podría caer dándole vueltas: si
        // tarda, los repulsores lo llevan hacia lo que tenga más cerca.
        let cae = !self.pisa && !self.vuela;
        self.cayendo = if cae { self.cayendo + segundos } else { 0.0 };
        let en_cubierta = antes.arriba()[1] > 0.9 && tablero.a_bordo([desde[0], 1.0, desde[2]]);
        let busca = self.cayendo > PERDIDO && !en_cubierta;
        let cerca = busca.then(|| tablero.casco_cerca(desde, LEJOS)).flatten();
        let cerca = cerca.map(|toca| resta(desde, toca));
        match cerca {
            Some(hasta) => nave.base.cayendo(unitario(hasta), segundos),
            None => nave.base.volando(tablero, desde, segundos, nave.cada),
        }
        // Al girar los pies hacia el casco, la cabeza no se mete en otra parte de él.
        if Self::dentro(tablero, desde, nave.base.arriba())
            && !Self::dentro(tablero, desde, antes.arriba())
        {
            nave.base = antes;
        }
        (nave.rumbo, nave.alza, nave.alabeo) = (ordenes.frente, ordenes.alza, 0.0);
        nave.aturdida = (nave.aturdida - segundos).max(0.0);
        nave.rebote.1 = (nave.rebote.1 - segundos).max(0.0);
        let arriba = nave.base.arriba();
        let frente = nave.base.hacia(direccion(nave.rumbo, 0.0));
        let derecha = nave.base.hacia(direccion(nave.rumbo + FRAC_PI_2, 0.0));

        let [lado, gas] = ordenes.mover;
        let quieto = ordenes.mover == [0.0; 2];
        // Parado, los repulsores lo levantan; andando, corre más. Y si tiene algo delante, sube por ello.
        if !fuerzas.empuja {
            self.vuela = false;
        } else if !self.pisa || quieto || self.tapado && self.desliza {
            if self.pisa {
                self.despegue = desde;
                self.cuerpo.ruidos.push(crate::mecha::Ruido::Despega);
            }
            self.vuela = true;
        }
        self.desliza = fuerzas.empuja && self.pisa && !self.vuela;

        let hacia = suma(por(frente, gas), por(derecha, lado));
        let hacia = por(hacia, 1.0 / largo(hacia).max(1.0));
        let veces = match (self.desliza, self.pisa) {
            (true, _) => fuerzas.con_repulsores,
            (_, false) if cerca.is_some() => 0.3,
            (_, false) => POR_EL_AIRE,
            _ if gas < 0.0 => DE_ESPALDAS,
            _ => 1.0,
        };
        let coge = COGE[match (self.desliza, self.pisa) {
            (true, _) => 1,
            (_, true) => 0,
            _ => 2,
        }];
        // Lo que llevaba, sin lo que ya no es llano porque ha cambiado de cara.
        let llevaba = resta(self.anda, por(arriba, escalar(self.anda, arriba)));
        self.anda = tira(
            llevaba,
            por(hacia, fuerzas.velocidad * veces),
            coge,
            segundos,
        );

        // Al lado de donde se va a posar, despacio: así no le da la vuelta.
        let al_lado = cerca.is_some_and(|hasta| largo(hasta) < 1.6);
        let tope = if al_lado { 0.35 * CAIDA } else { CAIDA };
        if self.vuela {
            let llega = escalar(resta(desde, self.despegue), arriba);
            let sube = ((fuerzas.salto - llega) * 4.0).clamp(-2.0, SUBIR);
            self.sube += (sube - self.sube) * (1.0 - (-7.0 * segundos).exp());
        } else if self.encajado > ENCAJA {
            self.sube = -ROZA;
        } else if !self.pisa {
            self.sube = (self.sube - TIRON * segundos).max(-tope);
        }

        let queda = nave.rebote.1 / REBOTANDO;
        let empujon = nave.rebote.0;
        let empujon = resta(empujon, por(arriba, escalar(empujon, arriba)));
        let llano = suma(por(self.anda, 1.0 - queda), por(empujon, queda));
        let veces = ((largo(llano) + self.sube.abs()) * segundos / PASO)
            .ceil()
            .max(1.0);
        let parte = segundos / veces;
        let (mut sitio, mut cae) = (desde, None);
        for _ in 0..veces as usize {
            let antes = sitio;
            sitio = self.un_paso(sitio, llano, parte, arriba, tablero, &mut cae);
            if Self::dentro(tablero, sitio, arriba) && !Self::dentro(tablero, antes, arriba) {
                sitio = antes;
                self.sube = self.sube.min(0.0) * 0.5;
            }
        }
        let va = por(resta(sitio, desde), 1.0 / segundos.max(1e-4));
        let baja = -escalar(va, arriba);
        // Entre dos cosas puede botar: cuenta lo que baja de verdad.
        self.baja += (baja - self.baja) * (1.0 - (-10.0 * segundos).exp());
        let encajado = !self.vuela && self.encajado > ENCAJA;
        if encajado {
            // Sigue mientras no pueda bajar.
            self.encajado = if baja > 0.5 * ROZA {
                0.0
            } else {
                self.encajado
            };
        } else if !self.pisa
            && (self.sube < -1.0 && self.baja < 0.15 * -self.sube
                || self.sube <= 0.0 && largo(va) < 0.05)
        {
            self.encajado += segundos;
        } else {
            self.encajado = 0.0;
        }
        if !self.vuela && self.encajado > ENCAJA {
            (self.pisa, self.sube) = (true, 0.0);
        }
        let quiere = largo(llano);
        let avanza = escalar(va, por(llano, 1.0 / quiere.max(1e-3)));
        self.tapado = quiere > 1.0 && avanza < TAPADO * quiere;
        nave.velocidad = va;
        nave.rapidez = largo(resta(va, por(arriba, escalar(va, arriba))));
        nave.toca = None;
        if let Some(rapidez) = cae {
            self.cuerpo.caer(rapidez);
        }
        let vuela_algo = !self.pisa && self.sube < -2.0;
        let animo = Animo {
            va: nave.base.traer(va),
            mira: [nave.rumbo, nave.alza],
            pisa: self.pisa,
            patina: self.desliza,
            empuja: match (self.vuela || self.desliza, vuela_algo) {
                (true, _) => 1.0,
                // Cayendo, lo justo para no dar un golpe.
                (_, true) => 0.35,
                _ => 0.0,
            },
            de_hombros: fuerzas.de_hombros,
            ..Animo::default()
        };
        self.cuerpo.avanzar(segundos, &animo);
        (sitio, cae)
    }

    /// Un trozo del camino: hacia los lados, lo que lo echa el casco, y hacia arriba o hacia abajo.
    fn un_paso(
        &mut self,
        desde: V3,
        llano: V3,
        segundos: f32,
        arriba: V3,
        tablero: &Tablero,
        cae: &mut Option<f32>,
    ) -> V3 {
        let mut sitio = desde;
        let paso = por(llano, segundos);
        // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
        for eje in 0..3 {
            let mut nuevo = sitio;
            nuevo[eje] += paso[eje];
            if !Self::choca(tablero, nuevo, arriba) && self.cabe(tablero, nuevo) {
                sitio = nuevo;
            }
        }
        let alto = por(arriba, self.sube * segundos);
        if self.sube != 0.0 {
            let nuevo = suma(sitio, alto);
            if !Self::choca(tablero, nuevo, arriba) {
                sitio = nuevo;
            } else if self.sube > 0.0 {
                self.sube = 0.0;
            }
        }
        // El casco, liso y curvo, lo echa hacia fuera.
        for _ in 0..3 {
            let bolas = Self::bolas(sitio, arriba);
            let Some((fuera, mete)) = bolas.iter().find_map(|b| tablero.sale(*b, GORDO)) else {
                break;
            };
            let nuevo = suma(sitio, por(fuera, mete.min(PASO)));
            if Self::choca(tablero, nuevo, arriba) {
                break;
            }
            sitio = nuevo;
            if self.sube > 0.0 && escalar(fuera, arriba) < -0.5 {
                self.sube = 0.0;
            }
        }
        // Lo que pisa.
        let falta = Self::suelo(tablero, sitio, arriba);
        let pega = if self.pisa && self.sube <= 0.0 {
            PEGADO
        } else {
            0.0
        };
        match falta {
            Some(falta) if falta <= pega && self.sube <= 0.0 => {
                // Los escalones, poco a poco.
                let sube = (-falta).clamp(-PASO, PASO.max(8.0 * segundos));
                let nuevo = suma(sitio, por(arriba, sube));
                if !Self::choca(tablero, nuevo, arriba) {
                    sitio = nuevo;
                }
                if !self.pisa {
                    *cae = Some(-self.sube);
                }
                (self.pisa, self.sube) = (true, 0.0);
            }
            // Mientras sube, también se sale de un escalón.
            Some(falta) if falta < 0.0 => {
                let nuevo = suma(sitio, por(arriba, (-falta).min(PASO)));
                if !Self::choca(tablero, nuevo, arriba) {
                    sitio = nuevo;
                }
                self.pisa = false;
            }
            _ => self.pisa = false,
        }
        sitio
    }

    /// Sin nada que tire de él por fuera, no se sale de la cubierta.
    fn cabe(&self, tablero: &Tablero, [x, _, z]: V3) -> bool {
        tablero.con_gravedad() || {
            let cabe = |n: f32, total: usize| n >= GORDO && n <= total as f32 - GORDO;
            cabe(x, tablero.columnas) && cabe(z, tablero.filas)
        }
    }

    /// Lo lleva otro, por la escena que va de una nave a otra.
    pub fn llevar(&mut self, segundos: f32, animo: &Animo) {
        (self.pisa, self.desliza, self.vuela, self.sube) = (false, false, false, 0.0);
        self.anda = [0.0; 3];
        self.cuerpo.avanzar(segundos, animo);
    }
}
