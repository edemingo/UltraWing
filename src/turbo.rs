//! El turbo de la nave: mientras se aprieta corre más, y su energía se gasta. Al soltarlo se recarga solo.

use crate::config::Config;

#[derive(Clone, Copy, Debug)]
pub struct Turbo {
    /// Los segundos que le quedan.
    queda: f32,
    /// Se ha vaciado sin soltarlo: hasta que se suelte no vuelve a empujar, o iría a tirones.
    vaciado: bool,
}

impl Turbo {
    /// Lleno.
    pub fn new(config: &Config) -> Self {
        Self {
            queda: config.ficha().turbo,
            vaciado: false,
        }
    }

    /// Pasa un instante. Dice si empuja.
    pub fn avanzar(&mut self, segundos: f32, aprieta: bool, config: &Config) -> bool {
        self.vaciado &= aprieta;
        let empuja = aprieta && !self.vaciado && self.queda > 0.0;
        if empuja {
            self.queda = (self.queda - segundos).max(0.0);
            self.vaciado = self.queda == 0.0;
        } else {
            // Cada segundo gastado tarda en volver lo que diga la recarga.
            let vuelve = segundos / config.ficha().recarga_turbo.max(1e-3);
            self.queda = (self.queda + vuelve).min(config.ficha().turbo);
        }
        empuja
    }

    /// Lo llena que está su barra, de 0 a 1.
    pub fn parte(&self, config: &Config) -> f32 {
        match config.ficha().turbo {
            entero if entero > 0.0 => (self.queda / entero).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Lo aprieta o no durante un rato. Devuelve los segundos que ha empujado.
    fn pasar(t: &mut Turbo, segundos: f32, aprieta: bool, c: &Config) -> f32 {
        let pasos = (segundos / DT).round() as usize;
        (0..pasos).filter(|_| t.avanzar(DT, aprieta, c)).count() as f32 * DT
    }

    #[test]
    fn dura_cuatro_segundos_y_cada_uno_tarda_1_4_en_volver() {
        let c = Config::default();
        let mut t = Turbo::new(&c);
        assert!((pasar(&mut t, 10.0, true, &c) - 4.0).abs() < 0.05);
        // Mientras no se suelta se recarga, pero no empuja.
        assert_eq!(pasar(&mut t, 1.0, true, &c), 0.0);
        let mut t = Turbo::new(&c);
        assert!((pasar(&mut t, 1.0, true, &c) - 1.0).abs() < 0.02);
        assert!((t.parte(&c) - 0.75).abs() < 0.01);
        pasar(&mut t, 1.3, false, &c);
        assert!(t.parte(&c) < 1.0);
        pasar(&mut t, 0.2, false, &c);
        assert_eq!(t.parte(&c), 1.0);
    }

    #[test]
    fn al_soltarlo_deja_de_gastar_y_vacio_hay_que_volver_a_apretarlo() {
        let c = Config::default();
        let mut t = Turbo::new(&c);
        pasar(&mut t, 2.0, true, &c);
        let antes = t.parte(&c);
        assert_eq!(pasar(&mut t, 0.5, false, &c), 0.0);
        assert!(t.parte(&c) > antes);
        pasar(&mut t, 6.0, true, &c);
        assert!(!t.avanzar(DT, true, &c));
        t.avanzar(DT, false, &c);
        assert!(t.avanzar(DT, true, &c));
        // Con 0 segundos no hay turbo.
        let c = c.con_ficha(|f| f.turbo = 0.0);
        let mut t = Turbo::new(&c);
        assert_eq!((pasar(&mut t, 1.0, true, &c), t.parte(&c)), (0.0, 0.0));
    }
}
