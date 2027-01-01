//! La nave del jugador: avanza siempre hacia donde mira, y se ladea al girar. Los mechas, que también se eligen aquí,
//! andan.

pub mod andar;

use crate::armas::Arma;
use crate::caza::piezas::{Pieza, TONOS};
use crate::disenos::{self, DISENOS, Diseno};
use crate::gravedad::Base;
use crate::mates::*;
use crate::mecha::pilotables;
use crate::mundo::Ordenes;
use crate::solido::Forma;
use crate::tablero::Tablero;
use std::f32::consts::FRAC_PI_2;

/// Lo que ocupa alrededor de su centro, y lo grande que se ve, en huecos.
pub const CASCO: f32 = 0.45;
pub const TAMANO: f32 = 0.62;
/// Lo que le falta para tocar el techo al aparecer: sale lo más alta posible.
const SALIDA: f32 = 0.1;
/// Lo que corre al acelerar y al frenar, en veces su velocidad: nunca se para.
pub const DEPRISA: f32 = 1.6;
const DESPACIO: f32 = 0.5;
/// Lo que se desliza de lado, en veces su velocidad.
const DE_LADO: f32 = 0.6;
/// Rapidez con la que coge el rumbo, la velocidad y el balanceo, y los radianes que gira por segundo.
const RUMBO: f32 = 7.0;
const ACELERAR: f32 = 2.5;
/// Con la que entra el turbo, que se nota al momento.
const ARRANCAR: f32 = 6.0;
const BALANCEO: f32 = 6.0;
const GIRO: f32 = 3.4;
/// Lo más que se ladea.
const LADEO: f32 = 1.1;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.08;
/// Lo que se separa del casco de la nave capital: algo más que de lo demás, para que no metan las alas.
const ALEROS: f32 = 0.75;
/// La parte de su velocidad que tiene que ir contra algo para que sea un golpe: de refilón, resbala.
const DE_FRENTE: f32 = 0.5;
/// Los huecos por segundo y los segundos que rebota, y lo que tarda en poder darse otro golpe.
const REBOTE: f32 = 6.0;
const REBOTANDO: f32 = 0.35;
const ATURDIDA: f32 = 0.8;

/// Las naves y los mechas que se pueden elegir. Cada uno tiene su ficha, con lo que corre, lo que aguanta y sus armas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Arrow,
    Claw,
    Gunner,
    Harpoon,
    Falcon,
    Kross,
    FlatWing,
    Bullhorn,
    Bruiser,
    Rampart,
    Warden,
}

pub const MODELOS: [Modelo; 7] = [
    Modelo::Arrow,
    Modelo::Claw,
    Modelo::Gunner,
    Modelo::Harpoon,
    Modelo::Falcon,
    Modelo::Kross,
    Modelo::FlatWing,
];

pub const MECHAS: [Modelo; 4] = [
    Modelo::Bullhorn,
    Modelo::Bruiser,
    Modelo::Rampart,
    Modelo::Warden,
];

/// Las naves y, detrás, los mechas: el orden de sus fichas.
pub const TODOS: [Modelo; 11] = [
    Modelo::Arrow,
    Modelo::Claw,
    Modelo::Gunner,
    Modelo::Harpoon,
    Modelo::Falcon,
    Modelo::Kross,
    Modelo::FlatWing,
    Modelo::Bullhorn,
    Modelo::Bruiser,
    Modelo::Rampart,
    Modelo::Warden,
];

impl Modelo {
    /// Cuál de los mechas es, si lo es.
    pub const fn mecha(self) -> Option<usize> {
        (self as usize).checked_sub(MODELOS.len())
    }

    /// Como se escribe en la configuración, y como se lee en la pantalla.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Arrow => "Arrow",
            Self::Claw => "Claw",
            Self::Gunner => "Gunner",
            Self::Harpoon => "Harpoon",
            Self::Falcon => "Falcon",
            Self::Kross => "Kross",
            Self::FlatWing => "FlatWing",
            Self::Bullhorn => "Bullhorn",
            Self::Bruiser => "Bruiser",
            Self::Rampart => "Rampart",
            Self::Warden => "Warden",
        }
    }

    /// Como acaban los nombres de sus parámetros.
    pub fn clave(self) -> &'static str {
        match self {
            Self::Arrow => "-arrow",
            Self::Claw => "-claw",
            Self::Gunner => "-gunner",
            Self::Harpoon => "-harpoon",
            Self::Falcon => "-falcon",
            Self::Kross => "-kross",
            Self::FlatWing => "-flatwing",
            Self::Bullhorn => "-bullhorn",
            Self::Bruiser => "-bruiser",
            Self::Rampart => "-rampart",
            Self::Warden => "-warden",
        }
    }

    /// El que se llamaba de otra manera en las versiones de antes.
    pub fn de_antes(nombre: &str) -> Option<Self> {
        match nombre.to_lowercase().as_str() {
            "xwing" => Some(Self::Kross),
            "ala" => Some(Self::FlatWing),
            "flecha" => Some(Self::Arrow),
            "garra" => Some(Self::Claw),
            "bastion" | "bastión" => Some(Self::Gunner),
            "arpon" | "arpón" => Some(Self::Harpoon),
            "halcon" | "halcón" => Some(Self::Falcon),
            _ => None,
        }
    }

    /// La que se llama así, ahora o en las versiones de antes.
    pub fn llamado(nombre: &str) -> Option<Self> {
        (TODOS.into_iter().find(|m| m.nombre() == nombre)).or_else(|| Self::de_antes(nombre))
    }

    fn diseno(self) -> Option<&'static Diseno> {
        DISENOS.get(self as usize).copied()
    }

    /// Las de una nave. Las de un mecha son de otra clase, y van aparte.
    pub fn piezas(self) -> &'static [Pieza] {
        self.diseno().map_or(&[], |d| (d.piezas)())
    }

    /// Los colores de sus piezas, según el general.
    pub fn tonos(self, color: V3, brillo: f32) -> [f32; 4 * TONOS] {
        self.diseno()
            .map_or([0.0; 4 * TONOS], |d| (d.tonos)(color, brillo))
    }

    /// Las placas que pierde.
    pub fn forma(self) -> Forma {
        match self.mecha() {
            Some(_) => pilotables::forma(),
            None => disenos::forma(self.piezas()),
        }
    }

    /// Los proyectiles que salen a la vez de un arma.
    pub fn bocas_de(self, arma: Arma) -> usize {
        match self.mecha() {
            Some(cual) => pilotables::cuantas_bocas(cual, pilotables::de_hombros(arma)),
            None => self.canones().len(),
        }
    }

    /// Los cañones que se ven en su diseño, en las medidas de sus piezas: de cada uno sale un proyectil en cada
    /// disparo.
    pub fn canones(self) -> &'static [V3] {
        self.diseno().map_or(&[], |d| d.canones)
    }

    /// Si su cañón lanza misiles. Hacen lo mismo: solo cambia cómo se ven.
    pub fn con_misiles(self) -> bool {
        self == Self::Gunner
    }

    /// La punta del ala derecha, en las medidas de sus piezas: de ella sale la estela, y de la otra.
    pub fn ala(self) -> V3 {
        self.diseno().map_or([0.0; 3], |d| d.ala)
    }

    /// El centro de cada motor, por donde salen las llamas, y su radio.
    pub fn motores(self) -> &'static [(V3, f32)] {
        self.diseno().map_or(&[], |d| d.motores)
    }
}

pub struct Nave {
    /// Hacia dónde tiene lo alto. Los ángulos se cuentan desde ella.
    pub base: Base,
    /// Cada cuántos segundos mira hacia dónde cae.
    pub cada: f32,
    /// Hacia dónde va: el ángulo en horizontal, 0 hacia el fondo, y sobre el horizonte.
    pub rumbo: f32,
    pub alza: f32,
    alabeo: f32,
    /// Lo que le queda de ladeada de cuando se acabó la partida.
    volcada: f32,
    rapidez: f32,
    /// Huecos por segundo que se desliza hacia la derecha.
    deslizar: f32,
    /// Lo que la aparta un golpe, y los segundos que le quedan.
    rebote: (V3, f32),
    aturdida: f32,
    /// Lo que se ha movido de verdad, en huecos por segundo.
    pub velocidad: V3,
    /// Hacia dónde mira lo que ha tocado en este instante, si ha tocado algo.
    pub toca: Option<V3>,
    /// Lo que corre con el turbo, en veces lo que corre al acelerar, mientras empuja.
    pub turbo: Option<f32>,
}

/// Hacia dónde apunta un ángulo en horizontal y otro sobre el horizonte.
pub fn direccion(rumbo: f32, alza: f32) -> V3 {
    let ((s, c), (sube, llano)) = (rumbo.sin_cos(), alza.sin_cos());
    [s * llano, sube, -c * llano]
}

/// Lo que está ladeado algo que mira a un lado, si su derecha no está en el horizonte.
pub fn ladeo_de(rumbo: f32, frente: V3, derecha: V3) -> f32 {
    let recta = direccion(rumbo + FRAC_PI_2, 0.0);
    escalar(derecha, vectorial(recta, frente)).atan2(escalar(derecha, recta))
}

/// Segundos por delante a los que mira hacia dónde va a tener el casco.
const ANTICIPA: f32 = 0.35;

/// Lo rápido que se endereza lo que acaba la partida ladeado.
pub const ENDEREZA: f32 = 2.5;

/// Lo que falta de una cosa a otra al cabo de un tiempo, si se acerca con esa rapidez.
fn hacia(de: f32, a: f32, rapidez: f32, segundos: f32) -> f32 {
    a + (de - a) * (-rapidez * segundos).exp()
}

impl Nave {
    pub fn new(velocidad: f32) -> Self {
        Self {
            base: Base::RECTA,
            cada: 0.0,
            rumbo: 0.0,
            alza: 0.0,
            alabeo: 0.0,
            volcada: 0.0,
            rapidez: velocidad,
            deslizar: 0.0,
            rebote: ([0.0; 3], 0.0),
            aturdida: 0.0,
            velocidad: [0.0; 3],
            toca: None,
            turbo: None,
        }
    }

    /// Dónde aparece.
    pub fn salida(tablero: &Tablero) -> V3 {
        let [x, z] = tablero.inicio();
        [x, tablero.techo - CASCO - SALIDA, z]
    }

    /// Cómo está puesta. Sin girar mira hacia -z, con las alas en x.
    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 0.0, 1.0], self.alabeo)
            .luego(Giro::new([1.0, 0.0, 0.0], self.alza))
            .luego(Giro::new([0.0, 1.0, 0.0], -self.rumbo))
            .luego(self.base.giro())
    }

    /// Hacia dónde mira.
    pub fn frente(&self) -> V3 {
        self.base.hacia(direccion(self.rumbo, self.alza))
    }

    /// Vuelve a contar sus ángulos desde la cubierta, sin dejar de mirar a donde mira. Lo que queda ladeada se le
    /// va pasando.
    pub fn enderezar(&mut self) {
        let (frente, derecha) = (
            self.frente(),
            self.base.hacia(direccion(self.rumbo + FRAC_PI_2, 0.0)),
        );
        [self.rumbo, self.alza] = crate::caza::angulos(frente);
        self.volcada = ladeo_de(self.rumbo, frente, derecha);
        self.base = Base::RECTA;
    }

    /// La pone como diga otro: su rumbo, su alza y su balanceo, y lo que corre.
    pub fn posar(&mut self, [rumbo, alza, alabeo]: [f32; 3], rapidez: f32, segundos: f32) {
        self.volcada = hacia(self.volcada, 0.0, ENDEREZA, segundos);
        (self.rumbo, self.alza, self.alabeo) = (rumbo, alza, alabeo + self.volcada);
        self.rapidez = rapidez;
    }

    /// Lo que corre, en veces lo normal.
    pub fn empuje(&self, normal: f32) -> f32 {
        self.rapidez / normal.max(1e-3)
    }

    /// Algo la aparta en una dirección, en huecos por segundo.
    pub fn apartar(&mut self, hacia: V3) {
        self.rebote = (hacia, REBOTANDO);
    }

    /// Un golpe con otra cosa. Dice si cuenta: justo después de uno, no hay otro.
    pub fn aturdir(&mut self) -> bool {
        let cuenta = self.aturdida == 0.0;
        if cuenta {
            self.aturdida = ATURDIDA;
        }
        cuenta
    }

    /// Vuela un instante desde un sitio. Devuelve dónde queda, y hacia dónde miraba lo que ha golpeado, si
    /// se ha dado contra algo.
    pub fn volar(
        &mut self,
        segundos: f32,
        desde: V3,
        ordenes: &Ordenes,
        velocidad: f32,
        tablero: &Tablero,
    ) -> (V3, Option<V3>) {
        let [lado, gas] = ordenes.mover;
        let tope = GIRO * segundos;
        let gira = |de: f32, a: f32| (hacia(de, a, RUMBO, segundos) - de).clamp(-tope, tope);
        // Por fuera mira un poco por delante: así dobla los bordes sin perder de vista el casco.
        let mut mira = desde;
        if !tablero.a_bordo(desde) {
            let delante = suma(desde, por(self.velocidad, ANTICIPA));
            if !tablero.choca(delante) {
                mira = delante;
            }
        }
        (self.base).volando(tablero, mira, segundos, self.cada);
        let vira = gira(self.rumbo, ordenes.frente);
        self.rumbo += vira;
        self.alza += gira(self.alza, ordenes.alza);
        let quiere = if let Some(veces) = self.turbo {
            DEPRISA * veces
        } else if gas > 0.0 {
            DEPRISA
        } else if gas < 0.0 {
            DESPACIO
        } else {
            1.0
        };
        let coge = match self.turbo {
            Some(_) => ARRANCAR,
            None => ACELERAR,
        };
        self.rapidez = hacia(self.rapidez, velocidad * quiere, coge, segundos);
        self.deslizar = hacia(
            self.deslizar,
            lado * velocidad * DE_LADO,
            BALANCEO,
            segundos,
        );
        let ladeo = -vira / segundos.max(1e-4) * 0.45 - 0.5 * lado;
        self.alabeo = hacia(self.alabeo, ladeo.clamp(-LADEO, LADEO), BALANCEO, segundos);
        self.aturdida = (self.aturdida - segundos).max(0.0);
        self.rebote.1 = (self.rebote.1 - segundos).max(0.0);

        let derecha = self.base.hacia(direccion(self.rumbo + FRAC_PI_2, 0.0));
        let propia = suma(
            por(self.frente(), self.rapidez),
            por(derecha, self.deslizar),
        );
        // Mientras rebota, el motor empuja menos.
        let queda = self.rebote.1 / REBOTANDO;
        let total = suma(por(propia, 1.0 - queda), por(self.rebote.0, queda));
        let paso = por(total, segundos);
        let veces = (largo(paso) / PASO).ceil().max(1.0);
        let choca = |en: V3| tablero.topa(en, CASCO);
        let (mut sitio, mut golpe) = (desde, None);
        self.toca = None;
        for _ in 0..veces as usize {
            let antes = sitio;
            // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
            for eje in 0..3 {
                let mut nuevo = sitio;
                nuevo[eje] += paso[eje] / veces;
                if !choca(nuevo) {
                    sitio = nuevo;
                } else if tablero.dentro(nuevo, CASCO) && total[eje] != 0.0 {
                    // Los límites del tablero solo la paran.
                    let mut normal = [0.0; 3];
                    normal[eje] = -total[eje].signum();
                    self.toca = Some(normal);
                    if total[eje].abs() > DE_FRENTE * velocidad {
                        golpe = Some(normal);
                    }
                }
            }
            // El casco es liso y curvo: la echa hacia fuera, y así resbala por él.
            let radio = if tablero.a_bordo(sitio) {
                CASCO
            } else {
                ALEROS
            };
            for _ in 0..3 {
                let Some((fuera, mete)) = tablero.sale(sitio, radio) else {
                    break;
                };
                let nuevo = suma(sitio, por(fuera, mete.min(PASO)));
                if choca(nuevo) {
                    break;
                }
                sitio = nuevo;
                if escalar(total, fuera) < 0.0 {
                    self.toca = Some(fuera);
                }
                if escalar(total, fuera) < -DE_FRENTE * velocidad {
                    golpe = Some(fuera);
                }
            }
            // En un rincón, una cara la echa contra la otra: ahí no entra.
            if tablero.en_el_casco(sitio) && !tablero.en_el_casco(antes) {
                sitio = antes;
                let vuelve = por(unitario(total), -1.0);
                (self.toca, golpe) = (Some(vuelve), Some(vuelve));
                break;
            }
        }
        self.velocidad = por(resta(sitio, desde), 1.0 / segundos.max(1e-4));
        let golpe = golpe.filter(|_| self.aturdida == 0.0);
        if let Some(normal) = golpe {
            self.aturdida = ATURDIDA;
            // Si por ahí tampoco cabe, se vuelve por donde venía.
            let cabe = !choca(suma(sitio, por(normal, PASO)));
            let hacia = if cabe {
                normal
            } else {
                por(unitario(total), -1.0)
            };
            self.apartar(por(hacia, REBOTE));
        }
        (sitio, golpe)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disenos::{self, PLACAS};
    use crate::solido::Solido;

    #[test]
    fn las_siete_naves_tienen_veinte_placas_y_son_simetricas() {
        for cual in MODELOS {
            let piezas = cual.piezas();
            assert_eq!(Solido::new(disenos::forma(piezas), 1.0).total(), PLACAS);
            for placa in 0..PLACAS {
                assert!(
                    piezas.iter().any(|p| p.placa == placa && !p.fina),
                    "{cual:?} {placa}"
                );
            }
            let puntos: Vec<V3> = (piezas.iter().flat_map(|p| &p.triangulos))
                .flat_map(|t| t.0)
                .collect();
            for [x, y, z] in &puntos {
                let otro = |p: &V3| largo(resta(*p, [-x, *y, *z])) < 0.03;
                assert!(puntos.iter().any(otro), "{cual:?} {x} {y} {z}");
                // El morro, hacia -z, y caben en los túneles.
                assert!(z.abs() <= 1.001 && x.abs() * TAMANO < 1.0, "{cual:?}");
            }
            for [x, _, z] in cual.canones() {
                let otro = |p: &V3| p[2] == *z && (p[0] + x).abs() < 1e-4;
                assert!(cual.canones().iter().any(otro), "{cual:?}");
            }
        }
    }
}
