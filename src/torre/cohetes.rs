//! La lanzadera de las torres de cohetes: una caja con sus tubos, que se rompe entera. Lanza una salva con los de arriba, un
//! cohete detrás de otro, y después otra con los de abajo; cada mitad se recarga por su cuenta.

use super::{EJE_DE_COHETES, Torre};
use crate::config::Config;
use crate::enemigos::Tipo;
use crate::mates::*;

/// Los tubos de cada fila, de arriba abajo, y los que son.
pub const FILAS: [usize; 6] = [3, 4, 3, 4, 3, 4];
pub const TUBOS: usize = 21;
/// Los de cada mitad: los cohetes que caben en una salva. El que sobra se va con el último de la segunda.
pub const SALVA: usize = 10;
/// La mitad de lo que mide la caja de ancho y de alto, y de dónde a dónde llega desde su eje.
pub const MEDIOS: [f32; 2] = [0.66, 0.84];
pub const Z: [f32; 2] = [-1.15, 1.35];
/// Lo que hay del eje a la boca de los tubos.
pub const BOCA: f32 = 1.4;
/// Los dos pilares y la mesa que gira: la mitad de lo que ocupan de ancho y de fondo, y su altura desde el eje.
const PILARES: [f32; 2] = [1.3, 0.65];
const ALTO: [f32; 2] = [-EJE_DE_COHETES, 0.38];
/// Segundos sin lanzar con una salva a medias a partir de los que se recarga.
const PARADA: f32 = 1.0;

/// Dónde está cada tubo en la caja.
pub fn tubo(cual: usize) -> [f32; 2] {
    let [a, b] = MEDIOS;
    let (sube, paso) = (2.0 * b * 0.86 / FILAS.len() as f32, 2.0 * a * 0.92 / 4.0);
    let (mut fila, mut sitio) = (0, cual);
    while sitio >= FILAS[fila] {
        sitio -= FILAS[fila];
        fila += 1;
    }
    [
        (sitio as f32 - (FILAS[fila] as f32 - 1.0) / 2.0) * paso,
        b * 0.84 - sube * (fila as f32 + 0.5),
    ]
}

/// Una mitad de los tubos: los cohetes que le quedan por lanzar, y los segundos que le faltan para recargarse.
#[derive(Clone, Copy, Debug)]
struct Mitad {
    carga: usize,
    recarga: f32,
}

impl Mitad {
    fn lista(&self) -> bool {
        self.recarga <= 0.0 && self.carga > 0
    }
}

#[derive(Clone, Debug)]
pub struct Lanzadera {
    mitades: [Mitad; 2],
    /// La que lanza, y los segundos hasta su siguiente cohete.
    turno: usize,
    espera: f32,
    /// Segundos que lleva sin poder lanzar.
    parada: f32,
    /// El daño que aún aguanta la caja.
    pub vida: usize,
    /// Los cohetes de una salva, y los segundos entre dos de ellos y los que tarda en recargarse.
    pub salva: usize,
    ritmo: f32,
    recarga: f32,
    /// Huecos por segundo de sus cohetes, y cuánto se adelanta a lo que va a hacer el jugador, de 0 a 1.
    pub velocidad: f32,
    pub correccion: f32,
    /// El tubo del que sale un cohete en este instante.
    pub sale: Option<usize>,
}

impl Lanzadera {
    pub fn new(config: &Config) -> Self {
        let cohetes = &config.cohetes;
        let mitad = Mitad {
            carga: cohetes.salva,
            recarga: 0.0,
        };
        Self {
            mitades: [mitad; 2],
            turno: 0,
            espera: 0.0,
            parada: 0.0,
            vida: cohetes.vida_caja,
            salva: cohetes.salva,
            ritmo: cohetes.ritmo,
            recarga: config.clases[Tipo::Lanzacohetes as usize].espera,
            velocidad: cohetes.velocidad,
            correccion: cohetes.correccion / 100.0,
            sale: None,
        }
    }

    /// Pasa el tiempo. Devuelve si sale un cohete.
    pub fn avanzar(&mut self, segundos: f32, puede: bool) -> bool {
        self.sale = None;
        self.espera = (self.espera - segundos).max(0.0);
        for m in self.mitades.iter_mut().filter(|m| m.recarga > 0.0) {
            m.recarga -= segundos;
            if m.recarga <= 0.0 {
                m.carga = self.salva;
            }
        }
        if !puede || self.vida == 0 {
            self.parada += segundos;
            let m = &mut self.mitades[self.turno];
            if self.parada > PARADA && m.lista() && m.carga < self.salva {
                m.recarga = self.recarga;
            }
            return false;
        }
        self.parada = 0.0;
        if !self.mitades[self.turno].lista() {
            let otra = 1 - self.turno;
            if !self.mitades[otra].lista() {
                return false;
            }
            self.turno = otra;
        }
        if self.espera > 0.0 {
            return false;
        }
        let m = &mut self.mitades[self.turno];
        self.sale = Some(SALVA * self.turno + self.salva - m.carga);
        m.carga -= 1;
        self.espera = self.ritmo;
        if m.carga == 0 {
            m.recarga = self.recarga;
        }
        true
    }

    /// Los cohetes que se ven en una mitad: desde qué tubo suyo.
    pub fn quedan_desde(&self, cual: usize) -> usize {
        self.salva - self.mitades[cual].carga
    }
}

impl Torre {
    /// Un punto de la caja, desde el eje en el que sube y baja.
    fn de_la_caja(&self, [x, y, z]: V3) -> V3 {
        let [lado, alto, canon] = self.ejes();
        suma(suma(por(lado, x), por(alto, y)), por(canon, z))
    }

    /// El centro de la caja, el de las bocas de la mitad que lanza y la boca de un tubo.
    pub fn centro_de_la_caja(&self) -> V3 {
        self.de_la_caja([0.0, 0.0, (Z[0] + Z[1]) / 2.0])
    }

    pub fn boca_de_la_caja(&self) -> V3 {
        // Las filas de cada mitad quedan igual de lejos de su medio.
        let turno = self.lanzadera.as_ref().map_or(0, |l| l.turno);
        let [_, alto] = tubo(SALVA * turno + FILAS[0]);
        self.de_la_caja([0.0, alto, BOCA])
    }

    pub fn boca_de_tubo(&self, cual: usize) -> V3 {
        let [x, y] = tubo(cual);
        self.de_la_caja([x, y, BOCA])
    }

    /// Lo que mide la caja hacia cada lado de su centro.
    pub fn medios_de_la_caja() -> V3 {
        [MEDIOS[0], MEDIOS[1], (Z[1] - Z[0]) / 2.0]
    }

    /// Si un punto, desde el eje, toca la caja y aún está.
    pub fn toca_caja(&self, punto: V3, margen: f32) -> bool {
        let d = resta(punto, self.centro_de_la_caja());
        let suyo = self.ejes().map(|eje| escalar(d, eje).abs());
        let medios = Self::medios_de_la_caja();
        self.lanzadera.as_ref().is_some_and(|l| l.vida > 0)
            && (0..3).all(|i| suyo[i] < medios[i] + margen)
    }

    /// Si toca los pilares o la mesa. Entre los dos, por encima de la mesa, está la caja o el hueco que deja.
    pub fn toca_pilares(&self, punto: V3, margen: f32) -> bool {
        let [lado, _, frente] = self.ejes_de_la_cabina();
        let [x, z] = [lado, frente].map(|eje| escalar(punto, eje).abs());
        let hueco = x < MEDIOS[0] - margen && punto[1] > -MEDIOS[1];
        self.lanzadera.is_some()
            && !hueco
            && x < PILARES[0] + margen
            && z < PILARES[1] + margen
            && (ALTO[0] - margen..ALTO[1] + margen).contains(&punto[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Los cohetes que salen en un tiempo: cuándo y de qué tubo.
    fn salen(l: &mut Lanzadera, segundos: f32) -> Vec<(f32, usize)> {
        (0..(segundos / DT) as usize)
            .filter_map(|i| {
                l.avanzar(DT, true);
                Some((i as f32 * DT, l.sale?))
            })
            .collect()
    }

    #[test]
    fn lanza_diez_con_los_de_arriba_y_diez_con_los_de_abajo_y_cada_mitad_tarda_tres_segundos() {
        let mut l = Lanzadera::new(&Config::default());
        let todos = salen(&mut l, 12.0);
        for (i, (_, tubo)) in todos.iter().enumerate() {
            assert_eq!(*tubo, i % 20, "{i}");
        }
        // Del último de una salva al primero de la siguiente de la misma mitad.
        for i in [10, 20, 30] {
            let pasa = todos[i + 10].0 - todos[i - 1].0;
            assert!((3.0..3.1).contains(&pasa), "{i} {pasa}");
        }
        // Uno a uno.
        assert!(todos.windows(2).all(|p| p[1].0 - p[0].0 > 0.1));
    }

    #[test]
    fn rota_no_lanza_y_una_salva_a_medias_se_repone() {
        let mut l = Lanzadera::new(&Config::default());
        l.vida = 0;
        assert!(salen(&mut l, 8.0).is_empty());
        let mut l = Lanzadera::new(&Config::default());
        assert!(salen(&mut l, 0.5).len() < 10 && l.quedan_desde(0) > 0);
        for _ in 0..(4.2 / DT) as usize {
            assert!(!l.avanzar(DT, false));
        }
        assert_eq!([0, 1].map(|c| l.quedan_desde(c)), [0, 0]);
    }

    #[test]
    fn los_tubos_estan_en_la_caja_y_los_pilares_a_sus_lados() {
        assert_eq!(FILAS.iter().sum::<usize>(), TUBOS);
        assert_eq!(FILAS[..3].iter().sum::<usize>(), SALVA);
        for (i, a) in (0..TUBOS).map(tubo).enumerate() {
            assert!(a[0].abs() < MEDIOS[0] - 0.05 && a[1].abs() < MEDIOS[1] - 0.05);
            for b in (0..i).map(tubo) {
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) > 0.2);
            }
        }
        let mut torre = Torre::mirando(false);
        torre.lanzadera = Some(Lanzadera::new(&Config::default()));
        while !torre.apuntar([0.0; 3], Some([4.0, 3.0, 9.0]), 0.01) {}
        for tubo in 0..TUBOS {
            assert!(torre.toca_caja(torre.boca_de_tubo(tubo), 0.1));
        }
        let lado = torre.ejes()[0];
        assert!(!torre.toca_pilares([0.0; 3], 0.1) && torre.toca_pilares(por(lado, 1.0), 0.0));
        assert!(torre.toca_pilares([0.0, -2.0, 0.0], 0.0));
        torre.lanzadera.as_mut().unwrap().vida = 0;
        assert!(!torre.toca_caja([0.0; 3], 0.0));
    }
}
