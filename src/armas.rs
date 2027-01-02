//! Las armas de la nave y las ayudas que dan las dianas.

use crate::config::Config;
use crate::fichas::Ficha;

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
            Self::Rompescudos => "armas.rompescudos",
            Self::Ralentizador => "armas.ralentizador",
        }
    }

    pub fn en_fichero(self) -> &'static str {
        match self {
            Self::Rompescudos => "Rompescudos",
            Self::Ralentizador => "Ralentizador",
        }
    }

    pub fn color(self, ficha: &Ficha) -> u32 {
        match self {
            Self::Rompescudos => ficha.color_rompescudos,
            Self::Ralentizador => ficha.color_ralentizador,
        }
    }

    /// Los disparos que caben en su barra y los que hace por segundo.
    pub fn numeros(self, config: &Config) -> (usize, f32) {
        match self {
            Self::Rompescudos => {
                let suyo = &config.ficha().rompescudos;
                (suyo.maximo, suyo.cadencia)
            }
            Self::Ralentizador => (
                config.ficha().ralentizadores,
                config.ficha().cadencia_ralentizador,
            ),
        }
    }

    /// Los que recupera por segundo.
    pub fn recarga(self, config: &Config) -> f32 {
        ritmo(self.numeros(config).1, config.ficha().recarga_lenta_armas)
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
            Self::Normal => "armas.blaster",
            Self::Rapida => "armas.fuego-rapido",
            Self::Tridente => "armas.trigun",
            Self::Canon => "armas.canon",
            Self::Bombas => "armas.bombas",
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
    pub fn color(self, ficha: &Ficha) -> u32 {
        match self {
            Self::Normal => ficha.color_disparos,
            Self::Rapida => 0x2EE6D6,
            Self::Tridente => 0x8CF01E,
            Self::Canon => 0xDCE4F5,
            Self::Bombas => COLOR_BOMBAS,
        }
    }

    /// Disparos por segundo.
    pub fn cadencia(self, ficha: &Ficha) -> f32 {
        match self {
            Self::Normal => ficha.cadencia,
            Self::Rapida => ficha.cadencia_rapida,
            Self::Tridente => ficha.cadencia_tridente,
            Self::Canon => ficha.cadencia_canon,
            Self::Bombas => ficha.cadencia_bombas,
        }
    }

    /// Los disparos que caben en su barra.
    pub fn capacidad(self, config: &Config) -> f32 {
        self.caben_en(config.ficha()) as f32
    }

    /// Los que caben con otra nave, que no es la que se lleva.
    pub fn caben_en(self, ficha: &Ficha) -> usize {
        match self {
            Self::Normal => ficha.disparos,
            Self::Bombas => ficha.bombas,
            _ => ficha.de(self).map_or(1, |suya| suya.maximo),
        }
    }

    /// Los que recupera por segundo. El Blaster, que es con lo que se cuenta siempre, va aparte.
    pub fn recarga(self, config: &Config) -> f32 {
        let lenta = match self {
            Self::Normal => config.ficha().recarga_lenta,
            _ => config.ficha().recarga_lenta_armas,
        };
        ritmo(self.cadencia(config.ficha()), lenta)
    }
}

/// Los disparos que se recuperan por segundo, si es un tanto por ciento más despacio de lo que se gastan.
fn ritmo(cadencia: f32, lenta: f32) -> f32 {
    cadencia * (1.0 - lenta / 100.0)
}

/// Lo que tiene que haber en una barra para un disparo: el margen perdona los errores de redondeo.
pub const UN_DISPARO: f32 = 0.999;

/// Las armas que se llevan y los disparos que hay en la barra de cada una.
#[derive(Clone, PartialEq, Debug)]
pub struct Arsenal {
    pub actual: Arma,
    /// Las que lleva la nave, en el orden de sus huecos.
    llevadas: Vec<Arma>,
    barras: [f32; ARMAS.len()],
}

impl Arsenal {
    /// Las de la nave, con las barras llenas.
    pub fn new(config: &Config) -> Self {
        let llevadas = config.ficha().llevadas();
        let actual = match llevadas.contains(&Arma::Normal) {
            true => Arma::Normal,
            false => llevadas.first().copied().unwrap_or(Arma::Normal),
        };
        Self {
            actual,
            llevadas,
            barras: ARMAS.map(|a| a.capacidad(config)),
        }
    }

    pub fn llenar(&mut self, config: &Config) {
        self.barras = ARMAS.map(|a| a.capacidad(config));
    }

    /// Los disparos que hay en la barra de un arma, con la parte que lleve del siguiente.
    pub fn queda(&self, arma: Arma) -> f32 {
        self.barras[arma as usize]
    }

    /// Lo llena que está, de 0 a 1.
    pub fn parte(&self, arma: Arma, config: &Config) -> f32 {
        (self.queda(arma) / arma.capacidad(config)).min(1.0)
    }

    /// Si no le llega para un disparo.
    pub fn agotada(&self, arma: Arma) -> bool {
        self.queda(arma) < UN_DISPARO
    }

    pub fn tiene(&self, arma: Arma) -> bool {
        self.llevadas.contains(&arma)
    }

    /// Si una ayuda le sirve: la lleva la nave y le falta algún disparo.
    pub fn le_falta(&self, arma: Arma, config: &Config) -> bool {
        self.tiene(arma) && self.queda(arma) + UN_DISPARO <= arma.capacidad(config)
    }

    /// Recoge una ayuda: le llena la barra.
    pub fn coger(&mut self, arma: Arma, config: &Config) {
        self.barras[arma as usize] = arma.capacidad(config);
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
        if let Some(i) = suyas.iter().position(|a| *a == self.actual) {
            self.actual = suyas[(i + 1) % suyas.len()];
        }
    }

    /// Gasta un disparo del arma que lleva.
    pub fn gastar(&mut self) {
        let barra = &mut self.barras[self.actual as usize];
        *barra = (*barra - 1.0).max(0.0);
    }

    /// Se recargan todas a la vez. La que se lleva, solo los segundos en los que ya podría volver a disparar: así,
    /// sin soltar el gatillo, la barra da justo para los disparos que caben en ella.
    pub fn recargar(&mut self, segundos: f32, parada: f32, config: &Config) {
        for arma in ARMAS {
            let tiempo = if arma == self.actual {
                parada
            } else {
                segundos
            };
            let barra = &mut self.barras[arma as usize];
            *barra = (*barra + arma.recarga(config) * tiempo).min(arma.capacidad(config));
        }
    }

    #[cfg(test)]
    pub fn poner(&mut self, arma: Arma, disparos: f32) {
        self.barras[arma as usize] = disparos;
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
            Self::Arma(arma) => arma.color(config.ficha()),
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
    use crate::nave::{Modelo, TODOS};

    fn con(nave: Modelo) -> Config {
        Config {
            nave,
            ..Config::default()
        }
    }

    #[test]
    fn solo_se_cambia_a_las_armas_que_lleva_la_nave() {
        // La Arrow: Blaster, Fuego rápido y Cañón.
        let config = con(Modelo::Arrow);
        let mut a = Arsenal::new(&config);
        a.elegir(Arma::Tridente);
        assert_eq!(a.actual, Arma::Normal);
        let vuelta = [0; 3].map(|_| {
            a.siguiente();
            a.actual
        });
        assert_eq!(vuelta, [Arma::Rapida, Arma::Canon, Arma::Normal]);
        // Al vaciarla no se pierde ni se cambia a otra.
        a.elegir(Arma::Canon);
        for quedan in (0..20).rev() {
            assert!(!a.agotada(Arma::Canon));
            a.gastar();
            assert_eq!(a.queda(Arma::Canon), quedan as f32);
        }
        a.gastar();
        assert!(a.agotada(Arma::Canon) && a.queda(Arma::Canon) == 0.0);
        assert!(a.actual == Arma::Canon && a.tiene(Arma::Canon));
    }

    #[test]
    fn todas_empiezan_llenas_y_una_ayuda_llena_la_suya() {
        for nave in TODOS {
            let config = con(nave);
            let mut a = Arsenal::new(&config);
            for arma in ARMAS {
                assert_eq!(a.tiene(arma), config.ficha().lleva(arma));
                assert_eq!(a.parte(arma, &config), 1.0, "{nave:?} {arma:?}");
                assert!(!a.le_falta(arma, &config));
                a.poner(arma, 0.0);
                assert_eq!(a.le_falta(arma, &config), a.tiene(arma));
                a.coger(arma, &config);
                assert_eq!(a.queda(arma), arma.capacidad(&config));
            }
        }
    }

    #[test]
    fn lo_que_cabe_es_lo_de_cada_nave() {
        let config = con(Modelo::Arrow);
        let gunner = &config.fichas[Modelo::Gunner as usize];
        let caben = ARMAS.map(|a| a.caben_en(gunner));
        assert_eq!(caben, [5, 200, 120, 40, 10]);
    }

    #[test]
    fn cada_barra_tarda_en_llenarse_lo_que_dice_su_tanto_por_ciento() {
        let mut config = con(Modelo::Claw);
        for (lenta, veces) in [(90.0, 10.0), (50.0, 2.0), (0.0, 1.0)] {
            config.ficha_mut().recarga_lenta_armas = lenta;
            let mut a = Arsenal::new(&config);
            for arma in ARMAS {
                a.poner(arma, 0.0);
            }
            for arma in [Arma::Rapida, Arma::Tridente, Arma::Canon, Arma::Bombas] {
                let vacia_en = arma.capacidad(&config) / arma.cadencia(config.ficha());
                let mut otra = a.clone();
                otra.recargar(vacia_en * veces * 0.5, 0.0, &config);
                assert!((otra.parte(arma, &config) - 0.5).abs() < 1e-3, "{arma:?}");
                // La que se lleva no, mientras no pueda disparar.
                assert_eq!(otra.queda(Arma::Normal), 0.0);
            }
            // El Blaster tiene el suyo.
            a.recargar(1.0, 1.0, &config);
            assert_eq!(a.queda(Arma::Normal), 5.0 * 0.8);
        }
    }
}
