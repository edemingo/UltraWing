//! La estela que deja la nave en el aire: dos hilos de luz que salen de las puntas de las alas.

use crate::mates::*;
use std::collections::VecDeque;

/// Segundos entre dos puntos.
const CADA: f32 = 0.03;
/// Los huecos de golpe que ya no son volar: la han llevado a otro sitio.
const SALTO: f32 = 2.0;

pub struct Estela {
    /// Por dónde han pasado las dos puntas, de lo más nuevo a lo más viejo, y los segundos que hace.
    puntos: VecDeque<([V3; 2], f32)>,
    /// Lo que tarda en apagarse. Con 0 no hay.
    dura: f32,
}

impl Estela {
    pub fn new(dura: f32) -> Self {
        Self {
            puntos: VecDeque::new(),
            dura,
        }
    }

    /// Pasa un instante, con las puntas de las alas ahí o, si no hay nave, sin dejar más.
    pub fn avanzar(&mut self, segundos: f32, alas: Option<[V3; 2]>) {
        for (_, edad) in &mut self.puntos {
            *edad += segundos;
        }
        self.puntos.retain(|(_, edad)| *edad < self.dura);
        let Some(alas) = alas.filter(|_| self.dura > 0.0) else {
            return;
        };
        if (self.puntos.front()).is_some_and(|(p, _)| largo(resta(p[0], alas[0])) > SALTO) {
            self.puntos.clear();
        }
        // El primero va siempre pegado al ala, y se queda atrás cuando el siguiente ya está lejos.
        if self.puntos.len() > 1 && self.puntos[1].1 < CADA {
            self.puntos.pop_front();
        }
        self.puntos.push_front((alas, 0.0));
    }

    pub fn borrar(&mut self) {
        self.puntos.clear();
    }

    /// Los puntos de una de las dos, desde el ala, y lo que le queda a cada uno, de 1 a 0.
    pub fn hilo(&self, cual: usize) -> impl Iterator<Item = (V3, f32)> {
        (self.puntos.iter()).map(move |(p, edad)| (p[cual], 1.0 - edad / self.dura))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn volando(dura: f32, segundos: f32) -> Estela {
        let mut estela = Estela::new(dura);
        for i in 0..=(segundos / DT) as usize {
            let z = -5.0 * i as f32 * DT;
            estela.avanzar(DT, Some([[0.5, 3.0, z], [-0.5, 3.0, z]]));
        }
        estela
    }

    #[test]
    fn mide_lo_que_se_vuela_en_su_tiempo_y_se_va_apagando() {
        let estela = volando(0.65, 3.0);
        for cual in 0..2 {
            let hilo: Vec<_> = estela.hilo(cual).collect();
            let (a, b) = (hilo[0], hilo[hilo.len() - 1]);
            assert_eq!(a.1, 1.0);
            let mide = largo(resta(a.0, b.0));
            assert!((3.0..3.3).contains(&mide), "{mide}");
            assert!(hilo.is_sorted_by(|a, b| a.1 > b.1) && b.1 >= 0.0);
        }
    }

    #[test]
    fn se_apaga_sola_y_no_une_dos_sitios_lejanos() {
        let mut estela = volando(0.65, 1.0);
        estela.avanzar(DT, Some([[30.0; 3]; 2]));
        assert_eq!(estela.hilo(0).count(), 1);
        for _ in 0..40 {
            estela.avanzar(DT, None);
        }
        assert_eq!(estela.hilo(0).count(), 0);
        assert_eq!(volando(0.0, 1.0).hilo(0).count(), 0);
    }
}
