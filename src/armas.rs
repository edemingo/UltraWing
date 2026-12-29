//! Las armas de la nave y las ayudas que dan las dianas.

use crate::config::Config;
use crate::fichas::se_recarga;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arma {
    /// La de siempre: sin límite, pero gasta energía.
    Normal,
    /// Automática y muy rápida.
    Rapida,
    /// Tres proyectiles a la vez, en triángulo.
    Tridente,
    /// Lenta, y cada disparo vale por muchos.
    Canon,
    /// Caen al suelo y estallan. Se tienen siempre y se recuperan solas: las cuenta el mundo.
    Bombas,
}

/// En el orden de sus huecos y de sus teclas.
pub const ARMAS: [Arma; 5] = [
    Arma::Normal,
    Arma::Rapida,
    Arma::Tridente,
    Arma::Canon,
    Arma::Bombas,
];

/// Las que van aparte de las principales: se disparan sin dejar la que se lleve, y se recargan solas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Auxiliar {
    /// Gasta los escudos, y nada más.
    Rompescudos,
    /// Frena a los enemigos.
    Ralentizador,
}

pub const AUXILIARES: [Auxiliar; 2] = [Auxiliar::Rompescudos, Auxiliar::Ralentizador];

impl Auxiliar {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Rompescudos => "Shield breaker",
            Self::Ralentizador => "Slowdown",
        }
    }

    pub fn en_fichero(self) -> &'static str {
        match self {
            Self::Rompescudos => "Rompescudos",
            Self::Ralentizador => "Ralentizador",
        }
    }

    pub fn color(self, config: &Config) -> u32 {
        match self {
            Self::Rompescudos => config.color_rompescudos,
            Self::Ralentizador => config.color_ralentizador,
        }
    }

    /// Los disparos que caben, los segundos que tarda en volver cada uno y los que hace por segundo.
    pub fn numeros(self, config: &Config) -> (usize, f32, f32) {
        match self {
            Self::Rompescudos => {
                let suyo = &config.ficha().rompescudos;
                (suyo.maximo, suyo.recarga, suyo.cadencia)
            }
            Self::Ralentizador => (
                config.ralentizadores,
                config.recarga_ralentizador,
                config.cadencia_ralentizador,
            ),
        }
    }
}

/// Un arma de cualquiera de las dos clases: lo que se pone en un hueco.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    Principal(Arma),
    Auxiliar(Auxiliar),
}

pub const COLOR_BOMBAS: u32 = 0xFFD84A;

impl Arma {
    /// Como sale en la pantalla.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Normal => "Blaster",
            Self::Rapida => "Rapid fire",
            Self::Tridente => "triGun",
            Self::Canon => "Cannon",
            Self::Bombas => "Bombs",
        }
    }

    /// Como se escribe en la configuración.
    pub fn en_fichero(self) -> &'static str {
        match self {
            Self::Normal => "Blaster",
            Self::Rapida => "Rapida",
            Self::Tridente => "Tridente",
            Self::Canon => "Canon",
            Self::Bombas => "Bombas",
        }
    }

    /// Ninguno se parece al de un enemigo: así se sabe de quién es cada disparo.
    pub fn color(self, config: &Config) -> u32 {
        match self {
            Self::Normal => config.color,
            Self::Rapida => 0x2EE6D6,
            Self::Tridente => 0x8CF01E,
            Self::Canon => 0xDCE4F5,
            Self::Bombas => COLOR_BOMBAS,
        }
    }

    /// Disparos por segundo.
    pub fn cadencia(self, config: &Config) -> f32 {
        match self {
            Self::Normal => config.ficha().cadencia,
            Self::Rapida => config.cadencia_rapida,
            Self::Tridente => config.cadencia_tridente,
            Self::Canon => config.cadencia_canon,
            Self::Bombas => config.cadencia_bombas,
        }
    }

    /// Disparos que trae al recogerla.
    pub fn municion(self, config: &Config) -> usize {
        match self {
            Self::Normal | Self::Bombas => 0,
            Self::Rapida => config.municion_rapida,
            Self::Tridente => config.municion_tridente,
            Self::Canon => config.municion_canon,
        }
    }
}

/// Las armas que se tienen y lo que les queda.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Arsenal {
    pub actual: Arma,
    /// Las que lleva la nave, en el orden de sus huecos.
    llevadas: Vec<Arma>,
    municion: [usize; ARMAS.len()],
}

impl Arsenal {
    /// Vacío, y con sitio para todas: las de la nave las pone `completar`.
    pub fn new() -> Self {
        Self {
            actual: Arma::Normal,
            llevadas: ARMAS.to_vec(),
            municion: [0; ARMAS.len()],
        }
    }

    /// Las del principio de la partida: la normal y las que digan la nave y la configuración, o todas las que
    /// lleva con el truco.
    pub fn inicial(config: &Config) -> Self {
        let mut arsenal = Self::new();
        arsenal.asegurar(config);
        arsenal.completar(config);
        arsenal
    }

    /// Al empezar una serie de niveles, no se tiene menos de lo que da al principio. Lo que dé el nivel puede
    /// ser más de lo que le cabe a la nave.
    pub fn asegurar(&mut self, config: &Config) {
        let ficha = config.ficha();
        self.llevadas = ficha.llevadas();
        for (arma, inicio) in ARMAS[1..].iter().zip(config.inicio) {
            if let Some(suya) = ficha.de(*arma).filter(|_| ficha.lleva(*arma)) {
                let quedan = &mut self.municion[*arma as usize];
                *quedan = inicio.max(suya.inicio).max(*quedan);
            }
        }
    }

    /// Quita las armas que la nave no lleva y, con el truco, añade las que falten.
    pub fn completar(&mut self, config: &Config) {
        self.llevadas = config.ficha().llevadas();
        for arma in ARMAS {
            if !config.ficha().lleva(arma) {
                self.municion[arma as usize] = 0;
            } else if config.todas_las_armas && !self.tiene(arma) {
                self.coger(arma, config);
            }
        }
        if !self.tiene(self.actual) {
            self.actual = self.de_siempre();
        }
    }

    /// La que no se acaba: el Blaster o, si la nave no lo lleva, las bombas.
    fn de_siempre(&self) -> Arma {
        match self.llevadas.contains(&Arma::Normal) {
            true => Arma::Normal,
            false => Arma::Bombas,
        }
    }

    /// Los disparos que le caben de los que trae una ayuda.
    pub fn caben(&self, arma: Arma, config: &Config) -> usize {
        let ficha = config.ficha();
        let suya = ficha.de(arma).filter(|_| ficha.lleva(arma));
        let maximo = suya.map_or(0, |a| a.maximo);
        let quedan = self.quedan(arma);
        arma.municion(config).min(maximo.saturating_sub(quedan))
    }

    /// Recoge una ayuda, sin pasar de lo que le cabe a la nave. Devuelve los que ha cogido.
    pub fn coger(&mut self, arma: Arma, config: &Config) -> usize {
        let disparos = self.caben(arma, config);
        self.recoger(arma, disparos);
        disparos
    }

    /// Los disparos que le quedan a un arma; la normal y las bombas no los cuentan aquí.
    pub fn quedan(&self, arma: Arma) -> usize {
        self.municion[arma as usize]
    }

    pub fn tiene(&self, arma: Arma) -> bool {
        self.llevadas.contains(&arma) && (se_recarga(arma) || self.quedan(arma) > 0)
    }

    pub fn recoger(&mut self, arma: Arma, disparos: usize) {
        self.municion[arma as usize] += disparos;
    }

    /// Cambia a un arma si la tiene.
    pub fn elegir(&mut self, arma: Arma) {
        if self.tiene(arma) {
            self.actual = arma;
        }
    }

    /// Pasa a la siguiente de las que tiene.
    pub fn siguiente(&mut self) {
        let suyas = &self.llevadas;
        let desde = suyas.iter().position(|a| *a == self.actual).unwrap_or(0);
        let mut otras = (1..=suyas.len()).map(|i| suyas[(desde + i) % suyas.len()]);
        self.actual = (otras.find(|a| self.tiene(*a))).unwrap_or_else(|| self.de_siempre());
    }

    /// Gasta un disparo del arma que lleva. Al acabarse, vuelve a la que no se acaba.
    pub fn gastar(&mut self) {
        let quedan = &mut self.municion[self.actual as usize];
        *quedan = quedan.saturating_sub(1);
        if !self.tiene(self.actual) {
            self.actual = self.de_siempre();
        }
    }
}

/// Lo que da una diana.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Premio {
    Salud,
    Arma(Arma),
}

pub const PREMIOS: [Premio; 4] = [
    Premio::Salud,
    Premio::Arma(Arma::Rapida),
    Premio::Arma(Arma::Tridente),
    Premio::Arma(Arma::Canon),
];

impl Premio {
    pub fn color(self, config: &Config) -> u32 {
        match self {
            Self::Salud => 0xFF4FA0,
            Self::Arma(arma) => arma.color(config),
        }
    }
}

/// Una diana con un premio dentro, o el premio si ya se ha roto.
pub struct Ayuda {
    pub sitio: [f32; 2],
    pub premio: Premio,
    pub color: u32,
    pub abierta: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_se_cambia_a_las_armas_que_se_tienen() {
        let mut a = Arsenal::new();
        a.siguiente();
        a.elegir(Arma::Canon);
        // Las bombas se tienen siempre, y no se pierden al gastarlas.
        assert_eq!(a.actual, Arma::Bombas);
        a.gastar();
        assert_eq!(a.actual, Arma::Bombas);
        a.siguiente();
        assert_eq!(a.actual, Arma::Normal);
        a.recoger(Arma::Tridente, 2);
        a.recoger(Arma::Canon, 1);
        let vuelta: Vec<_> = (0..4)
            .map(|_| {
                a.siguiente();
                a.actual
            })
            .collect();
        assert_eq!(
            vuelta,
            [Arma::Tridente, Arma::Canon, Arma::Bombas, Arma::Normal]
        );
        // Al gastarla se pierde y vuelve la normal, que no se acaba.
        a.elegir(Arma::Canon);
        a.gastar();
        assert!(a.actual == Arma::Normal && !a.tiene(Arma::Canon));
        a.gastar();
        assert!(a.tiene(Arma::Normal) && a.quedan(Arma::Tridente) == 2);
        a.recoger(Arma::Tridente, 50);
        assert_eq!(a.quedan(Arma::Tridente), 52);
    }

    #[test]
    fn cada_nave_lleva_las_suyas_y_no_mas_de_lo_que_le_cabe() {
        use crate::nave::{MODELOS, Modelo};
        let con = |nave, todas| Config {
            nave,
            todas_las_armas: todas,
            ..Config::default()
        };
        for nave in MODELOS {
            for todas in [false, true] {
                let config = con(nave, todas);
                let a = Arsenal::inicial(&config);
                for (i, arma) in ARMAS[1..4].iter().enumerate() {
                    let suya = config.ficha().armas[i];
                    let lleva = config.ficha().lleva(*arma);
                    let tiene = lleva && (suya.inicio > 0 || todas);
                    assert_eq!(a.tiene(*arma), tiene, "{nave:?} {arma:?}");
                    assert!(a.quedan(*arma) <= suya.maximo);
                }
            }
        }
        // La Garra empieza con 100, le caben 300 y cada ayuda trae 100.
        let config = con(Modelo::Garra, false);
        let mut a = Arsenal::inicial(&config);
        let cogidos = [0; 3].map(|_| a.coger(Arma::Rapida, &config));
        assert_eq!((cogidos, a.quedan(Arma::Rapida)), ([100, 100, 0], 300));
        assert_eq!(a.coger(Arma::Canon, &config), 0);
        // Un nivel puede dar más de lo que cabe, pero no un arma que no se lleva.
        let config = Config {
            inicio: [2000, 0, 50],
            ..config
        };
        a.asegurar(&config);
        assert_eq!((a.quedan(Arma::Rapida), a.quedan(Arma::Canon)), (2000, 0));
        assert_eq!(a.coger(Arma::Rapida, &config), 0);
        // Las de una partida guardada con otra nave se quedan en el hangar.
        a.recoger(Arma::Canon, 9);
        a.elegir(Arma::Canon);
        a.completar(&config);
        assert!(!a.tiene(Arma::Canon) && a.actual == Arma::Normal);
    }
}
