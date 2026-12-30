//! La lanzadera de las torres de cohetes: dos cabezas con sus tubos. Lanza con una a la vez, un cohete detrás de otro,
//! y cada una se recarga por su cuenta.

use super::Torre;
use crate::config::Config;
use crate::enemigos::Tipo;
use crate::mates::*;

/// Los tubos de cada cabeza: los cohetes que caben en una salva.
pub const TUBOS: usize = 10;
/// Lo que hay del centro de la torre al de cada cabeza, hacia un lado, y de su eje a la boca de los tubos.
pub const LADO: f32 = 1.42;
pub const BOCA: f32 = 1.12;
/// La mitad de lo que mide una cabeza, y lo que su centro queda por detrás del eje.
pub const MEDIOS: V3 = [0.92, 0.47, 1.2];
const DETRAS: f32 = 0.12;
/// La mitad de lo que mide la cabina que hay entre las dos.
const CABINA: V3 = [0.5, 0.6, 1.0];
/// Segundos sin lanzar con una salva a medias a partir de los que la cabeza se recarga.
const PARADA: f32 = 1.0;

/// Dónde está cada tubo en su cabeza: dos filas de cinco.
pub fn tubo(cual: usize) -> [f32; 2] {
    let (fila, sitio) = (cual / 5, cual % 5);
    [
        0.31 * sitio as f32 - 0.62,
        if fila == 0 { 0.18 } else { -0.18 },
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct Cabeza {
    /// Los cohetes que le quedan por lanzar, y los segundos que le faltan para recargarse.
    pub carga: usize,
    recarga: f32,
    /// El daño que aún aguanta.
    pub vida: usize,
}

impl Cabeza {
    fn lista(&self) -> bool {
        self.vida > 0 && self.recarga <= 0.0 && self.carga > 0
    }
}

#[derive(Clone, Debug)]
pub struct Lanzadera {
    pub cabezas: [Cabeza; 2],
    /// La que lanza, y los segundos hasta su siguiente cohete.
    pub turno: usize,
    espera: f32,
    /// Segundos que lleva sin poder lanzar.
    parada: f32,
    /// Los cohetes de una salva, y los segundos entre dos de ellos y los que tarda en recargarse.
    pub salva: usize,
    ritmo: f32,
    recarga: f32,
    /// Huecos por segundo de sus cohetes, y cuánto se adelanta a lo que va a hacer el jugador, de 0 a 1.
    pub velocidad: f32,
    pub correccion: f32,
    /// El cohete que sale en este instante: la cabeza y el tubo.
    pub sale: Option<[usize; 2]>,
}

impl Lanzadera {
    pub fn new(config: &Config) -> Self {
        let cohetes = &config.cohetes;
        let cabeza = Cabeza {
            carga: cohetes.salva,
            recarga: 0.0,
            vida: cohetes.vida_cabezas,
        };
        Self {
            cabezas: [cabeza; 2],
            turno: 0,
            espera: 0.0,
            parada: 0.0,
            salva: cohetes.salva,
            ritmo: cohetes.ritmo,
            recarga: config.clases[Tipo::Lanzacohetes as usize].espera,
            velocidad: cohetes.velocidad,
            correccion: cohetes.correccion / 100.0,
            sale: None,
        }
    }

    /// Lo que aguantan entre las dos.
    pub fn vida(&self) -> usize {
        self.cabezas.iter().map(|c| c.vida).sum()
    }

    /// Hacia qué lado está una cabeza.
    pub fn lado(cual: usize) -> f32 {
        if cual == 0 { LADO } else { -LADO }
    }

    /// Pasa el tiempo. Devuelve si sale un cohete.
    pub fn avanzar(&mut self, segundos: f32, puede: bool) -> bool {
        self.sale = None;
        self.espera = (self.espera - segundos).max(0.0);
        for c in self.cabezas.iter_mut().filter(|c| c.recarga > 0.0) {
            c.recarga -= segundos;
            if c.recarga <= 0.0 {
                c.carga = self.salva;
            }
        }
        if !puede {
            self.parada += segundos;
            let c = &mut self.cabezas[self.turno];
            if self.parada > PARADA && c.lista() && c.carga < self.salva {
                c.recarga = self.recarga;
            }
            return false;
        }
        self.parada = 0.0;
        if !self.cabezas[self.turno].lista() {
            let otra = 1 - self.turno;
            if !self.cabezas[otra].lista() {
                return false;
            }
            self.turno = otra;
        }
        if self.espera > 0.0 {
            return false;
        }
        let c = &mut self.cabezas[self.turno];
        self.sale = Some([self.turno, self.salva - c.carga]);
        c.carga -= 1;
        self.espera = self.ritmo;
        if c.carga == 0 {
            c.recarga = self.recarga;
        }
        true
    }

    /// Los cohetes que se ven en una cabeza: desde qué tubo.
    pub fn quedan_desde(&self, cual: usize) -> usize {
        self.salva - self.cabezas[cual].carga
    }
}

impl Torre {
    /// Un punto de una cabeza, desde el eje en el que suben y bajan.
    fn de_la_cabeza(&self, cual: usize, [x, y, z]: V3) -> V3 {
        let [lado, alto, canon] = self.ejes();
        let ancho = suma(por(lado, Lanzadera::lado(cual) + x), por(alto, y));
        suma(ancho, por(canon, z))
    }

    /// El centro de una cabeza, la boca de sus tubos y la de uno de ellos.
    pub fn centro_de_cabeza(&self, cual: usize) -> V3 {
        self.de_la_cabeza(cual, [0.0, 0.0, -DETRAS])
    }

    pub fn boca_de_cabeza(&self, cual: usize) -> V3 {
        self.de_la_cabeza(cual, [0.0, 0.0, BOCA])
    }

    pub fn boca_de_tubo(&self, [cual, tubo]: [usize; 2]) -> V3 {
        let [x, y] = self::tubo(tubo);
        self.de_la_cabeza(cual, [x, y, BOCA])
    }

    /// La cabeza en pie que hay en un punto, desde el eje, o la más cercana si caben las dos en el margen.
    pub fn cabeza_en(&self, punto: V3, margen: f32) -> Option<usize> {
        let lanzadera = self.lanzadera.as_ref()?;
        let lejos = |cual: usize| largo(resta(punto, self.centro_de_cabeza(cual)));
        let dentro = |cual: &usize| {
            let d = resta(punto, self.centro_de_cabeza(*cual));
            let suyo = self.ejes().map(|eje| escalar(d, eje).abs());
            lanzadera.cabezas[*cual].vida > 0 && (0..3).all(|i| suyo[i] < MEDIOS[i] + margen)
        };
        (0..2)
            .filter(dentro)
            .min_by(|a, b| lejos(*a).total_cmp(&lejos(*b)))
    }

    /// Si un punto, desde el eje, toca lo que hay entre las dos cabezas.
    pub fn toca_cabina(&self, punto: V3, margen: f32) -> bool {
        let suyo = self
            .ejes_de_la_cabina()
            .map(|eje| escalar(punto, eje).abs());
        (0..3).all(|i| suyo[i] < CABINA[i] + margen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Los cohetes que salen en un tiempo: cuándo, de qué cabeza y de qué tubo.
    fn salen(l: &mut Lanzadera, segundos: f32) -> Vec<(f32, [usize; 2])> {
        (0..(segundos / DT) as usize)
            .filter_map(|i| {
                l.avanzar(DT, true);
                Some((i as f32 * DT, l.sale?))
            })
            .collect()
    }

    #[test]
    fn lanza_diez_con_una_cabeza_y_diez_con_la_otra_y_cada_una_tarda_tres_segundos() {
        let mut l = Lanzadera::new(&Config::default());
        let todos = salen(&mut l, 12.0);
        for (i, (_, [cabeza, tubo])) in todos.iter().enumerate() {
            assert_eq!([*cabeza, *tubo], [i / 10 % 2, i % 10], "{i}");
        }
        // Del último de una salva al primero de la siguiente de la misma cabeza.
        for i in [10, 20, 30] {
            let pasa = todos[i + 10].0 - todos[i - 1].0;
            assert!((3.0..3.1).contains(&pasa), "{i} {pasa}");
        }
        // Uno a uno.
        assert!(todos.windows(2).all(|p| p[1].0 - p[0].0 > 0.1));
    }

    #[test]
    fn sin_una_cabeza_sigue_con_la_otra_y_una_salva_a_medias_se_repone() {
        let mut l = Lanzadera::new(&Config::default());
        l.cabezas[0].vida = 0;
        assert!(salen(&mut l, 8.0).iter().all(|(_, s)| s[0] == 1));
        let mut l = Lanzadera::new(&Config::default());
        assert!(salen(&mut l, 0.5).len() < 10 && l.quedan_desde(0) > 0);
        for _ in 0..(4.2 / DT) as usize {
            assert!(!l.avanzar(DT, false));
        }
        assert_eq!([0, 1].map(|c| l.quedan_desde(c)), [0, 0]);
    }

    #[test]
    fn cada_tubo_esta_en_su_cabeza() {
        let mut torre = Torre::mirando(false);
        torre.lanzadera = Some(Lanzadera::new(&Config::default()));
        while !torre.apuntar([0.0; 3], Some([4.0, 3.0, 9.0]), 0.01) {}
        for cabeza in 0..2 {
            for tubo in 0..TUBOS {
                let boca = torre.boca_de_tubo([cabeza, tubo]);
                assert_eq!(torre.cabeza_en(boca, 0.1), Some(cabeza));
            }
            assert!(!torre.toca_cabina(torre.centro_de_cabeza(cabeza), 0.0));
        }
        assert_eq!(torre.cabeza_en([0.0; 3], 0.0), None);
        torre.lanzadera.as_mut().unwrap().cabezas[1].vida = 0;
        assert_eq!(torre.cabeza_en(torre.centro_de_cabeza(1), 0.0), None);
    }
}
