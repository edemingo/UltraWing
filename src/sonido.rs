//! Los sonidos: se fabrican al empezar, sin ficheros, y se mezclan en un hilo aparte.

use crate::mates::*;
use std::f32::consts::TAU;
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

const RITMO: usize = 48_000;
/// Instantes que se mezclan de una vez, y microsegundos que se adelanta la tarjeta: lo que
/// tarda en oírse algo.
const TROZO: usize = 256;
const ADELANTO: c_uint = 35_000;
/// Sonidos que pueden oírse a la vez.
const VOCES: usize = 28;
/// Distancia a la que algo se oye la mitad.
const MEDIA: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sonido {
    TiroNormal,
    TiroRapido,
    TiroTridente,
    TiroCanon,
    TiroBomba,
    TiroRompescudos,
    TiroRalentizador,
    TiroHelicoptero,
    TiroTanque,
    TiroCaza,
    TiroTorre,
    /// Un disparo contra el laberinto.
    Choque,
    /// Una cara que salta, de un enemigo, del motor o propia.
    HiereEnemigo,
    HierePropio,
    /// Una ayuda o una diana que se rompe.
    Rompe,
    EstallaEnemigo,
    EstallaPropio,
    EstallaBomba,
    /// Un enemigo ha descubierto al jugador.
    Alarma,
    RecogeArma,
    RecogeSalud,
    /// Cada segundo de la cuenta atrás, y el final.
    Cuenta,
    Salida,
    /// Al superar un nivel, y al ganar la partida.
    Superado,
    Victoria,
    /// La nave de un nivel que revienta, y la propia que acelera hacia la siguiente.
    EstallaNave,
    Acelera,
    /// Un helicóptero que pasa flotando, y el disparo suyo que hace ir más despacio.
    Levita,
    Frena,
    PasaCaza,
    /// El motor de la nave.
    Motor,
    /// Un tanque que pasa cerca.
    RuedaTanque,
    LevitaOrtoedro,
}

use Sonido::*;

/// En el mismo orden que el enumerado.
pub const SONIDOS: [Sonido; 33] = [
    TiroNormal,
    TiroRapido,
    TiroTridente,
    TiroCanon,
    TiroBomba,
    TiroRompescudos,
    TiroRalentizador,
    TiroHelicoptero,
    TiroTanque,
    TiroCaza,
    TiroTorre,
    Choque,
    HiereEnemigo,
    HierePropio,
    Rompe,
    EstallaEnemigo,
    EstallaPropio,
    EstallaBomba,
    Alarma,
    RecogeArma,
    RecogeSalud,
    Cuenta,
    Salida,
    Superado,
    Victoria,
    EstallaNave,
    Acelera,
    Levita,
    Frena,
    PasaCaza,
    Motor,
    RuedaTanque,
    LevitaOrtoedro,
];

impl Sonido {
    /// Los disparos, que nunca suenan dos veces exactamente igual.
    fn es_disparo(self) -> bool {
        (self as usize) <= TiroTorre as usize
    }

    /// Los de las armas de los enemigos, incluidas las que también lleva el jugador de auxiliares.
    #[cfg(test)]
    pub fn de_enemigo(self) -> bool {
        (TiroRompescudos as usize..=TiroTorre as usize).contains(&(self as usize))
    }
}

/// Algo que ha sonado en el mundo.
#[derive(Clone, Copy, Debug)]
pub struct Suceso {
    pub sonido: Sonido,
    pub sitio: V3,
    /// Por encima de 1 suena más agudo; por debajo, más grave.
    pub tono: f32,
}

/// Lo fuerte que llega a cada oído algo que está en un sitio, con el frente en un ángulo.
pub fn oidos(yo: V3, frente: f32, sitio: V3) -> [f32; 2] {
    let hasta = resta(sitio, yo);
    let lejos = largo(hasta);
    let fuerza = 1.0 / (1.0 + (lejos / MEDIA).powi(2));
    let [fx, fz] = crate::mundo::hacia(frente);
    // De -1, a la izquierda, a 1. Lo que está muy cerca suena en el centro.
    let lado = (hasta[2] * fx - hasta[0] * fz) / lejos.max(2.0) * 0.75;
    let angulo = (lado + 1.0) * TAU / 8.0;
    [fuerza * angulo.cos(), fuerza * angulo.sin()].map(|v| v * std::f32::consts::SQRT_2)
}

// --- Fabricar los sonidos ---

/// Una onda de la que se va sumando todo lo que suena.
struct Onda {
    muestras: Vec<f32>,
    ruido: Azar,
}

impl Onda {
    fn new(segundos: f32) -> Self {
        Self {
            muestras: vec![0.0; (segundos * RITMO as f32) as usize],
            ruido: Azar::new(),
        }
    }

    /// Un tono que baja de una frecuencia a otra y se apaga. `caida` son los segundos en los
    /// que queda en un tercio; `aspereza`, de 0, una onda pura, a 1.
    fn tono(
        mut self,
        cuando: f32,
        de: f32,
        a: f32,
        caida: f32,
        fuerza: f32,
        aspereza: f32,
    ) -> Self {
        let mut fase = 0.0;
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            let frecuencia = a + (de - a) * (-t / (caida * 0.8)).exp();
            fase = (fase + frecuencia / RITMO as f32).fract();
            let pura = (fase * TAU).sin();
            // Al recortarla salen los armónicos.
            let aspera = (pura * (1.0 + 7.0 * aspereza)).tanh();
            *m += aspera * fuerza * (-t / caida).exp();
        }
        self
    }

    /// Ruido que se va oscureciendo: de dejar pasar una frecuencia a otra.
    fn soplo(mut self, cuando: f32, de: f32, a: f32, caida: f32, fuerza: f32) -> Self {
        let (mut uno, mut dos) = (0.0, 0.0);
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            let corte = a + (de - a) * (-t / caida).exp();
            let k = 1.0 - (-TAU * corte / RITMO as f32).exp();
            uno += (self.ruido.parte() * 2.0 - 1.0 - uno) * k;
            dos += (uno - dos) * k;
            // Cuanto más grave, menos se oye: se compensa.
            *m += dos * fuerza * (-t / caida).exp() / k.sqrt();
        }
        self
    }

    /// Un golpe en cristal o en metal: varios tonos que no casan entre sí.
    fn timbre(mut self, cuando: f32, tonos: &[f32], caida: f32, fuerza: f32) -> Self {
        for (i, tono) in tonos.iter().enumerate() {
            let i = i as f32;
            let parte = fuerza / (1.0 + 0.5 * i);
            self = self.tono(cuando, *tono, *tono, caida / (1.0 + 0.35 * i), parte, 0.0);
        }
        self
    }

    /// Entra y sale poco a poco, de forma que al empezar otra igual a la mitad no se nota.
    fn ola(mut self) -> Self {
        let total = self.muestras.len() as f32;
        for (i, m) in self.muestras.iter_mut().enumerate() {
            *m *= (i as f32 / total * TAU / 2.0).sin().powi(2);
        }
        self
    }

    /// Ruido por una banda que baja de una frecuencia a otra: el cuerpo de un disparo. `baja` y `cae` son
    /// los segundos en los que la frecuencia y la fuerza quedan en un tercio, y `sube`, lo que tarda en
    /// entrar. Con más `finura`, más estrecha.
    fn banda(
        mut self,
        cuando: f32,
        [de, a, baja]: [f32; 3],
        finura: f32,
        [sube, cae]: [f32; 2],
        fuerza: f32,
    ) -> Self {
        let (mut uno, mut dos) = (0.0, 0.0);
        let k = 1.0 / finura;
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            let frecuencia = a + (de - a) * (-t / baja).exp();
            let g = (TAU / 2.0 * frecuencia / RITMO as f32).tan();
            let ruido = self.ruido.parte() * 2.0 - 1.0;
            let medio = (uno + g * (ruido - dos)) / (1.0 + g * (g + k));
            let bajo = dos + g * medio;
            (uno, dos) = (2.0 * medio - uno, 2.0 * bajo - dos);
            // Cuanto más estrecha, menos se oye: se compensa.
            let pasa = (4.0 * frecuencia * k / RITMO as f32).sqrt();
            let forma = (t / sube).min(1.0) * (-t / cae).exp();
            *m += medio * k * 0.7 * fuerza * forma / pasa;
        }
        self
    }

    /// El golpe grave: una onda pura que baja muy deprisa.
    fn golpe(mut self, cuando: f32, [de, a, baja]: [f32; 3], cae: f32, fuerza: f32) -> Self {
        let mut fase = 0.0;
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            fase = (fase + (a + (de - a) * (-t / baja).exp()) / RITMO as f32).fract();
            *m += (fase * TAU).sin() * fuerza * (t / 0.0015).min(1.0) * (-t / cae).exp();
        }
        self
    }

    /// Una pieza de metal: el enganche de una bomba.
    fn metal(mut self, cuando: f32, grave: f32, cae: f32, fuerza: f32) -> Self {
        for (j, tono) in [2310.0, 3470.0, 5190.0, 7030.0].into_iter().enumerate() {
            let j = j as f32;
            let (cae, fuerza) = (cae / (1.0 + 0.3 * j), fuerza / (1.0 + 0.4 * j));
            for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
                let t = i as f32 / RITMO as f32;
                *m += (t * tono * grave * TAU + j).sin() * fuerza * (-t / cae).exp();
            }
        }
        self
    }

    /// Chasquidos sueltos, cada vez más separados y más flojos.
    fn chispas(mut self, cuando: f32, dura: f32, cuantas: usize, tono: f32, fuerza: f32) -> Self {
        for i in 0..cuantas {
            let [sitio, agudo, fuerte] = [0; 3].map(|_| self.ruido.parte());
            let x = (i as f32 + sitio) / cuantas as f32;
            let tono = tono * (0.5 + agudo);
            let fuerza = fuerza * (0.3 + 0.7 * fuerte) * (1.0 - 0.7 * x);
            let banda = [tono, tono, 1.0];
            self = self.banda(cuando + dura * x * x, banda, 1.5, [0.0002, 0.0022], fuerza);
        }
        self
    }

    /// La energía de un disparo: un tono que baja, y que otro, `razon` veces más agudo, hace temblar. Con algo
    /// de ruido, `sucio`, para que no quede en un pitido.
    fn plasma(
        mut self,
        cuando: f32,
        [de, a, baja]: [f32; 3],
        [razon, tiembla, sucio]: [f32; 3],
        cae: f32,
        fuerza: f32,
    ) -> Self {
        let (mut fase, mut ruido) = (0.0, 0.0);
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            fase += (a + (de - a) * (-t / baja).exp()) / RITMO as f32;
            ruido += (self.ruido.parte() * 2.0 - 1.0 - ruido) * 0.25;
            let otro = tiembla * (-t / (cae * 0.7)).exp() * (fase * razon * TAU).sin();
            let forma = (t / 0.001).min(1.0) * (-t / cae).exp();
            *m += (fase * TAU + otro + sucio * ruido).sin() * fuerza * forma;
        }
        self
    }

    /// Sube y baja unas veces por segundo.
    fn tiembla(mut self, veces: f32, hondo: f32) -> Self {
        for (i, m) in self.muestras.iter_mut().enumerate() {
            let onda = 0.5 + 0.5 * (i as f32 / RITMO as f32 * veces * TAU).cos();
            *m *= 1.0 - hondo * onda;
        }
        self
    }

    /// La aprieta, como si sonara muy fuerte, después de realzar lo que no es grave: en unos altavoces
    /// pequeños lo demás no se oye.
    fn apretada(mut self, cuanto: f32) -> Self {
        let mut bajo = 0.0;
        let k = 1.0 - (-TAU * 450.0 / RITMO as f32).exp();
        for m in &mut self.muestras {
            bajo += (*m - bajo) * k;
            *m += (*m - bajo) * 1.3;
        }
        let mayor = self.mayor();
        (self.muestras.iter_mut()).for_each(|m| *m = (*m / mayor * cuanto).tanh());
        self
    }

    /// El eco del sitio, durante unos segundos: cuatro retardos que se mezclan y van perdiendo agudos.
    fn eco(mut self, dura: f32, brillo: f32, fuerza: f32) -> Self {
        const LARGOS: [usize; 4] = [1327, 1787, 2203, 2741];
        let mut colas = LARGOS.map(|n| vec![0.0; n]);
        let quedan = LARGOS.map(|n| (-6.9 * n as f32 / RITMO as f32 / dura).exp());
        let mut suaves = [0.0; 4];
        for (i, m) in self.muestras.iter_mut().enumerate() {
            let vuelve: [f32; 4] = std::array::from_fn(|j| {
                suaves[j] += (colas[j][i % LARGOS[j]] - suaves[j]) * brillo;
                suaves[j] * quedan[j]
            });
            let medio = vuelve.iter().sum::<f32>() / 2.0;
            for (j, cola) in colas.iter_mut().enumerate() {
                cola[i % LARGOS[j]] = *m * 0.5 + vuelve[j] - medio;
            }
            *m += (vuelve[0] - vuelve[1] + vuelve[2] - vuelve[3]) * fuerza;
        }
        self
    }

    fn mayor(&self) -> f32 {
        self.muestras.iter().fold(1e-6, |a: f32, b| a.max(b.abs()))
    }

    /// Un disparo acabado: sin lo que es tan grave que no se oye, y apagándose en el último cuarto.
    fn tiro(mut self, maximo: f32) -> Vec<f32> {
        let mut bajo = 0.0;
        let k = 1.0 - (-TAU * 25.0 / RITMO as f32).exp();
        let total = self.muestras.len() as f32;
        for (i, m) in self.muestras.iter_mut().enumerate() {
            bajo += (*m - bajo) * k;
            *m = (*m - bajo) * ((total - i as f32) / (total * 0.25)).min(1.0);
        }
        self.acabada(maximo)
    }

    /// La deja con un máximo, sin chasquidos al empezar ni al acabar.
    fn acabada(mut self, maximo: f32) -> Vec<f32> {
        let total = self.muestras.len();
        let (entra, sale) = (RITMO / 1000, RITMO / 40);
        for (i, m) in self.muestras.iter_mut().enumerate() {
            *m *= (i as f32 / entra as f32).min(1.0);
            *m *= ((total - 1 - i) as f32 / sale as f32).min(1.0);
        }
        let mayor = self.mayor();
        self.muestras.iter_mut().for_each(|m| *m *= maximo / mayor);
        self.muestras
    }
}

fn desde(cuando: f32) -> usize {
    (cuando * RITMO as f32) as usize
}

const CRISTAL: [f32; 5] = [2093.0, 3170.0, 4310.0, 5630.0, 7040.0];

/// Unas notas seguidas, cada una con su octava alta para que brillen.
fn notas(segundos: f32, entre: f32, caida: f32, aspereza: f32, tonos: &[f32]) -> Onda {
    (tonos.iter().enumerate()).fold(Onda::new(segundos), |onda, (i, t)| {
        let cuando = i as f32 * entre;
        onda.tono(cuando, *t, *t, caida, 0.6, aspereza).tono(
            cuando,
            t * 2.0,
            t * 2.0,
            caida * 0.6,
            0.2,
            0.0,
        )
    })
}

fn fabricar(sonido: Sonido) -> Vec<f32> {
    match sonido {
        // Los disparos: un chasquido, la energía, el cuerpo, un golpe grave y el eco. Los del jugador son más
        // largos cuanto más pesada es el arma.
        TiroNormal => Onda::new(0.42)
            .banda(0.0, [6500.0, 3500.0, 0.01], 0.8, [0.0003, 0.006], 0.7)
            .plasma(0.0, [390.0, 135.0, 0.03], [1.41, 5.0, 1.6], 0.06, 0.7)
            .banda(0.0, [2600.0, 420.0, 0.05], 1.0, [0.001, 0.055], 0.55)
            .golpe(0.0, [170.0, 55.0, 0.025], 0.07, 0.27)
            .apretada(1.9)
            .eco(0.35, 0.45, 0.35)
            .tiro(0.4),
        TiroRapido => Onda::new(0.24)
            .banda(0.0, [8000.0, 4500.0, 0.01], 0.8, [0.0003, 0.004], 0.7)
            .plasma(0.0, [560.0, 260.0, 0.015], [2.76, 3.5, 1.8], 0.026, 0.5)
            .banda(0.0, [4200.0, 1300.0, 0.02], 1.0, [0.0005, 0.024], 0.6)
            .golpe(0.0, [210.0, 85.0, 0.015], 0.032, 0.24)
            .apretada(1.8)
            .eco(0.18, 0.5, 0.25)
            .tiro(0.3),
        // Tres rayos casi a la vez, cada uno algo más grave.
        TiroTridente => [(0.0, 1.0), (0.022, 0.87), (0.047, 0.74)]
            .into_iter()
            .fold(Onda::new(0.6), |onda, (cuando, tono)| {
                let baja = [300.0 * tono, 95.0 * tono, 0.03];
                onda.banda(cuando, [5200.0, 2500.0, 0.01], 0.8, [0.0003, 0.006], 0.6)
                    .plasma(cuando, baja, [1.5, 6.0, 1.6], 0.075, 0.5)
            })
            .banda(0.0, [1900.0, 260.0, 0.08], 0.9, [0.001, 0.1], 0.6)
            .golpe(0.0, [130.0, 46.0, 0.03], 0.12, 0.3)
            .apretada(2.0)
            .eco(0.5, 0.4, 0.4)
            .tiro(0.46),
        TiroCanon => Onda::new(1.7)
            .banda(0.0, [5000.0, 1800.0, 0.02], 0.7, [0.0004, 0.014], 0.8)
            .plasma(0.0, [190.0, 42.0, 0.07], [1.41, 8.0, 1.8], 0.24, 0.6)
            .banda(0.0, [1500.0, 90.0, 0.14], 0.8, [0.002, 0.26], 0.7)
            .golpe(0.0, [105.0, 31.0, 0.05], 0.36, 0.54)
            .chispas(0.06, 0.6, 16, 4200.0, 0.22)
            .apretada(2.4)
            .eco(1.2, 0.3, 0.5)
            .tiro(0.8),
        // Se suelta el enganche, y se oye el aire al caer.
        TiroBomba => Onda::new(1.0)
            .metal(0.0, 0.36, 0.03, 0.2)
            .golpe(0.0, [140.0, 60.0, 0.02], 0.05, 0.27)
            .banda(0.0, [2200.0, 1200.0, 0.02], 1.0, [0.0004, 0.012], 0.7)
            .plasma(0.05, [150.0, 70.0, 0.4], [1.5, 2.5, 1.5], 0.3, 0.18)
            .banda(0.05, [1300.0, 380.0, 0.35], 3.0, [0.12, 0.35], 0.5)
            .apretada(1.6)
            .eco(0.5, 0.35, 0.35)
            .tiro(0.38),
        // Una descarga eléctrica, que chisporrotea.
        TiroRompescudos => Onda::new(0.5)
            .chispas(0.0, 0.22, 18, 5200.0, 0.8)
            .plasma(0.0, [880.0, 610.0, 0.05], [3.31, 4.0, 2.4], 0.07, 0.35)
            .banda(0.0, [7000.0, 2400.0, 0.05], 1.4, [0.0005, 0.05], 0.6)
            .golpe(0.0, [180.0, 70.0, 0.02], 0.05, 0.18)
            .apretada(1.8)
            .eco(0.4, 0.65, 0.4)
            .tiro(0.34),
        // Una onda que late mientras se hunde.
        TiroRalentizador => Onda::new(0.75)
            .plasma(0.0, [210.0, 58.0, 0.16], [0.5, 4.5, 1.2], 0.2, 0.7)
            .banda(0.0, [1700.0, 240.0, 0.13], 2.2, [0.012, 0.17], 0.7)
            .tiembla(27.0, 0.65)
            .golpe(0.0, [120.0, 48.0, 0.04], 0.11, 0.24)
            .apretada(1.6)
            .eco(0.6, 0.35, 0.5)
            .tiro(0.38),
        // Los de los enemigos, más apagados, y más graves cuanto mayor es.
        TiroHelicoptero => Onda::new(0.4)
            .banda(0.0, [5500.0, 2600.0, 0.01], 1.0, [0.0004, 0.007], 0.7)
            .plasma(0.0, [460.0, 210.0, 0.02], [1.73, 4.0, 2.2], 0.04, 0.6)
            .banda(0.0, [2100.0, 700.0, 0.03], 1.2, [0.001, 0.04], 0.6)
            .golpe(0.0, [160.0, 75.0, 0.02], 0.04, 0.18)
            .apretada(1.7)
            .eco(0.35, 0.35, 0.4)
            .tiro(0.32),
        TiroTanque => Onda::new(0.8)
            .banda(0.0, [3200.0, 1100.0, 0.02], 0.8, [0.0005, 0.012], 0.7)
            .plasma(0.0, [210.0, 62.0, 0.05], [1.33, 6.0, 2.0], 0.11, 0.6)
            .banda(0.0, [1100.0, 170.0, 0.09], 0.9, [0.001, 0.13], 0.7)
            .golpe(0.0, [115.0, 42.0, 0.035], 0.15, 0.33)
            .apretada(2.1)
            .eco(0.7, 0.28, 0.45)
            .tiro(0.42),
        // Dos seguidos.
        TiroCaza => [0.0, 0.055]
            .into_iter()
            .fold(Onda::new(0.5), |onda, cuando| {
                onda.banda(cuando, [6000.0, 3000.0, 0.01], 1.0, [0.0003, 0.005], 0.7)
                    .plasma(cuando, [330.0, 150.0, 0.03], [2.4, 4.5, 2.2], 0.045, 0.6)
                    .banda(cuando, [3000.0, 600.0, 0.04], 1.3, [0.001, 0.045], 0.6)
                    .golpe(cuando, [150.0, 62.0, 0.02], 0.05, 0.21)
            })
            .apretada(1.9)
            .eco(0.4, 0.4, 0.4)
            .tiro(0.36),
        TiroTorre => Onda::new(1.3)
            .banda(0.0, [2600.0, 700.0, 0.03], 0.8, [0.0006, 0.02], 0.7)
            .plasma(0.0, [130.0, 38.0, 0.09], [1.5, 7.0, 1.8], 0.22, 0.7)
            .banda(0.0, [800.0, 100.0, 0.15], 1.0, [0.003, 0.24], 0.7)
            .golpe(0.0, [88.0, 32.0, 0.05], 0.28, 0.5)
            .apretada(2.2)
            .eco(1.1, 0.22, 0.55)
            .tiro(0.5),
        Choque => Onda::new(0.16)
            .soplo(0.0, 2600.0, 300.0, 0.025, 0.4)
            .tono(0.0, 240.0, 90.0, 0.035, 0.6, 0.0)
            .acabada(0.22),
        HiereEnemigo => Onda::new(0.34)
            .timbre(0.0, &CRISTAL, 0.09, 0.5)
            .soplo(0.0, 9000.0, 2500.0, 0.02, 0.25)
            .tono(0.0, 330.0, 140.0, 0.04, 0.4, 0.2)
            .acabada(0.36),
        // El propio, más grave: no se confunde con acertar.
        HierePropio => Onda::new(0.55)
            .tono(0.0, 190.0, 60.0, 0.13, 1.0, 0.4)
            .timbre(0.0, &CRISTAL.map(|t| t * 0.55), 0.12, 0.35)
            .soplo(0.0, 3500.0, 400.0, 0.05, 0.25)
            .acabada(0.62),
        Rompe => [0.0, 0.03, 0.07, 0.12, 0.18]
            .into_iter()
            .enumerate()
            .fold(Onda::new(0.6), |onda, (i, cuando)| {
                let agudo = [1.0, 1.31, 0.87, 1.52, 1.17][i];
                onda.timbre(cuando, &CRISTAL.map(|t| t * agudo), 0.08, 0.35)
            })
            .soplo(0.0, 9000.0, 1800.0, 0.05, 0.25)
            .acabada(0.36),
        EstallaEnemigo => Onda::new(1.1)
            .soplo(0.0, 5000.0, 160.0, 0.22, 0.6)
            .tono(0.0, 170.0, 38.0, 0.2, 0.9, 0.3)
            .timbre(0.05, &CRISTAL, 0.12, 0.12)
            .timbre(0.13, &CRISTAL.map(|t| t * 1.27), 0.1, 0.09)
            .acabada(0.62),
        // Un golpe hondo, y los rayos, que chisporrotean detrás.
        EstallaBomba => (0..9)
            .fold(Onda::new(1.3), |onda, i| {
                let cuando = 0.04 + 0.05 * i as f32 + 0.012 * (i * i % 5) as f32;
                let fuerza = 0.30 - 0.025 * i as f32;
                onda.soplo(cuando, 11000.0, 4000.0, 0.012, fuerza)
            })
            .soplo(0.0, 4200.0, 110.0, 0.26, 0.7)
            .tono(0.0, 140.0, 32.0, 0.28, 1.0, 0.4)
            .acabada(0.78),
        // Dos pitidos, el segundo más agudo.
        Alarma => Onda::new(0.34)
            .tono(0.0, 830.0, 830.0, 0.035, 0.7, 0.35)
            .tono(0.0, 835.0, 835.0, 0.035, 0.4, 0.35)
            .tono(0.095, 1245.0, 1245.0, 0.06, 0.8, 0.35)
            .tono(0.095, 1252.0, 1252.0, 0.06, 0.4, 0.35)
            .acabada(0.36),
        // Tres notas que suben deprisa.
        RecogeArma => notas(0.55, 0.055, 0.12, 0.25, &[523.3, 784.0, 1046.5]).acabada(0.40),
        // Dos, más suaves y largas.
        RecogeSalud => notas(0.8, 0.10, 0.17, 0.0, &[659.3, 987.8]).acabada(0.42),
        Cuenta => notas(0.22, 0.0, 0.05, 0.15, &[660.0]).acabada(0.38),
        Salida => notas(0.6, 0.0, 0.15, 0.15, &[1320.0]).acabada(0.45),
        Superado => notas(1.0, 0.11, 0.17, 0.2, &[523.3, 659.3, 784.0, 1046.5]).acabada(0.50),
        // Una fanfarria que acaba en un acorde.
        Victoria => notas(
            3.2,
            0.16,
            0.17,
            0.25,
            &[523.3, 523.3, 523.3, 698.5, 880.0, 784.0, 880.0],
        )
        .tono(1.12, 523.3, 523.3, 0.55, 0.5, 0.2)
        .tono(1.12, 698.5, 698.5, 0.55, 0.5, 0.2)
        .tono(1.12, 880.0, 880.0, 0.55, 0.5, 0.2)
        .tono(1.12, 1046.5, 1046.5, 0.55, 0.6, 0.2)
        .acabada(0.65),
        // Un golpe enorme, otros detrás y un retumbar que tarda en irse.
        EstallaNave => [0.35, 0.62, 1.0, 1.45]
            .into_iter()
            .fold(Onda::new(4.5), |onda, cuando| {
                onda.soplo(cuando, 3000.0, 120.0, 0.25, 0.35)
                    .tono(cuando, 120.0, 34.0, 0.3, 0.4, 0.4)
            })
            .soplo(0.0, 5500.0, 90.0, 0.9, 1.0)
            .tono(0.0, 130.0, 24.0, 0.9, 1.0, 0.5)
            .tono(0.0, 62.0, 30.0, 1.6, 0.5, 0.6)
            .acabada(0.95),
        // Los motores que se lanzan, y se van quedando atrás.
        Acelera => Onda::new(4.0)
            .soplo(0.0, 700.0, 2600.0, 1.4, 0.55)
            .soplo(0.0, 260.0, 260.0, 2.0, 0.5)
            .tono(0.0, 62.0, 168.0, 1.6, 0.5, 0.6)
            .tono(0.0, 93.0, 254.0, 1.6, 0.25, 0.4)
            .acabada(0.55),
        // Un zumbido suave que late: dos tonos casi iguales y su quinta. Más flojo que los pasitos,
        // porque no para. Los tonos encajan con los del siguiente, que empieza a 0,6 s.
        Levita => Onda::new(1.2)
            .tono(0.0, 220.0, 220.0, 1e6, 0.6, 0.0)
            .tono(0.0, 225.0, 225.0, 1e6, 0.5, 0.0)
            .tono(0.0, 330.0, 330.0, 1e6, 0.35, 0.0)
            .tono(0.0, 445.0, 445.0, 1e6, 0.2, 0.0)
            .ola()
            .acabada(0.032),
        // Un motor grande y grave que late despacio. Es áspero para que tenga armónicos: en unos
        // altavoces pequeños los graves solos no se oirían. También encaja con el siguiente.
        Motor => Onda::new(1.2)
            .tono(0.0, 70.0, 70.0, 1e6, 0.6, 0.35)
            .tono(0.0, 215.0 / 3.0, 215.0 / 3.0, 1e6, 0.3, 0.35)
            .tono(0.0, 105.0, 105.0, 1e6, 0.3, 0.2)
            .tono(0.0, 210.0, 210.0, 1e6, 0.15, 0.1)
            .ola()
            .acabada(0.045),
        // Como las máquinas de un barco.
        LevitaOrtoedro => Onda::new(1.2)
            .tono(0.0, 82.0, 82.0, 1e6, 0.7, 0.15)
            .tono(0.0, 88.0, 88.0, 1e6, 0.4, 0.15)
            .tono(0.0, 164.0, 164.0, 1e6, 0.3, 0.0)
            .ola()
            .acabada(0.032),
        // Un motor diésel, y las orugas, que traquetean diez veces por segundo. También encaja con el
        // siguiente.
        RuedaTanque => (0..12)
            .fold(Onda::new(1.2), |onda, i| {
                let cuando = i as f32 * 0.1;
                onda.soplo(cuando, 2400.0, 700.0, 0.018, 0.10)
                    .tono(cuando, 420.0, 300.0, 0.014, 0.35, 0.3)
            })
            .tono(0.0, 120.0, 120.0, 1e6, 0.5, 0.35)
            .tono(0.0, 130.0, 130.0, 1e6, 0.25, 0.2)
            .tono(0.0, 240.0, 240.0, 1e6, 0.2, 0.0)
            .ola()
            .acabada(0.040),
        // Un silbido de reactor. También encaja con el siguiente.
        PasaCaza => Onda::new(1.2)
            .soplo(0.0, 1500.0, 1500.0, 1e6, 0.30)
            .tono(0.0, 620.0, 620.0, 1e6, 0.22, 0.0)
            .tono(0.0, 635.0, 635.0, 1e6, 0.16, 0.0)
            .tono(0.0, 155.0, 155.0, 1e6, 0.30, 0.3)
            .ola()
            .acabada(0.045),
        // Algo que se queda sin fuerza.
        Frena => Onda::new(0.7)
            .tono(0.0, 760.0, 150.0, 0.17, 0.7, 0.05)
            .tono(0.0, 1140.0, 226.0, 0.13, 0.3, 0.0)
            .acabada(0.32),
        // Una explosión y algo que se apaga.
        EstallaPropio => Onda::new(1.8)
            .soplo(0.0, 4500.0, 130.0, 0.3, 0.55)
            .tono(0.0, 160.0, 34.0, 0.3, 0.9, 0.3)
            .tono(0.08, 880.0, 70.0, 0.5, 0.35, 0.15)
            .timbre(0.04, &CRISTAL.map(|t| t * 0.7), 0.3, 0.15)
            .acabada(0.80),
    }
}

// --- Mezclarlos ---

/// Un sonido que hay que empezar: lo fuerte que va a cada oído y su tono.
struct Pedido {
    sonido: Sonido,
    oidos: [f32; 2],
    tono: f32,
}

struct Voz {
    pedido: Pedido,
    /// Por dónde va, en muestras.
    sitio: f32,
}

struct Mezcla {
    ondas: Vec<Vec<f32>>,
    voces: Vec<Voz>,
    volumen: f32,
    azar: Azar,
}

impl Mezcla {
    fn new(volumen: f32) -> Self {
        Self {
            ondas: SONIDOS.map(fabricar).into(),
            voces: Vec::new(),
            volumen,
            azar: Azar::new(),
        }
    }

    fn empezar(&mut self, mut pedido: Pedido) {
        if pedido.sonido.es_disparo() {
            pedido.tono *= 0.95 + 0.1 * self.azar.parte();
        }
        if self.voces.len() >= VOCES {
            // La que menos le queda por sonar deja su sitio.
            let queda = |v: &Voz| self.ondas[v.pedido.sonido as usize].len() as f32 - v.sitio;
            let i = (0..self.voces.len())
                .min_by(|a, b| queda(&self.voces[*a]).total_cmp(&queda(&self.voces[*b])));
            self.voces.swap_remove(i.unwrap_or(0));
        }
        self.voces.push(Voz { pedido, sitio: 0.0 });
    }

    /// Llena un trozo, con los dos oídos alternos.
    fn llenar(&mut self, salida: &mut [i16]) {
        for par in salida.chunks_exact_mut(2) {
            let mut suma = [0.0; 2];
            for voz in &mut self.voces {
                let onda = &self.ondas[voz.pedido.sonido as usize];
                let i = voz.sitio as usize;
                if i + 1 < onda.len() {
                    let parte = voz.sitio.fract();
                    let m = onda[i] * (1.0 - parte) + onda[i + 1] * parte;
                    for (s, oido) in suma.iter_mut().zip(voz.pedido.oidos) {
                        *s += m * oido;
                    }
                }
                voz.sitio += voz.pedido.tono;
            }
            for (hueco, s) in par.iter_mut().zip(suma) {
                // Si se juntan muchos, se aprietan en vez de romperse.
                *hueco = ((s * self.volumen).tanh() * 32_000.0) as i16;
            }
        }
        let ondas = &self.ondas;
        (self.voces).retain(|v| (v.sitio as usize) + 1 < ondas[v.pedido.sonido as usize].len());
    }
}

// --- La tarjeta de sonido ---

/// La salida de audio de ALSA. Se busca al arrancar en vez de al compilar: así no hay que
/// instalar nada para compilar el juego, y sin ella se juega en silencio.
struct Tarjeta {
    pcm: *mut c_void,
    escribir: unsafe extern "C" fn(*mut c_void, *const c_void, c_ulong) -> c_long,
    recuperar: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
    cerrar: unsafe extern "C" fn(*mut c_void) -> c_int,
    /// Las funciones valen mientras siga cargada.
    _biblioteca: libloading::Library,
}

type Abrir = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
type Ajustar =
    unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;

impl Tarjeta {
    fn abrir() -> Result<Self, String> {
        let error = |e: libloading::Error| e.to_string();
        // SAFETY: los tipos son los de alsa/pcm.h, y el puntero solo se usa si se ha abierto.
        unsafe {
            let biblioteca = libloading::Library::new("libasound.so.2").map_err(error)?;
            let abrir: Abrir = *biblioteca.get(b"snd_pcm_open\0").map_err(error)?;
            let ajustar: Ajustar = *biblioteca.get(b"snd_pcm_set_params\0").map_err(error)?;
            let mut pcm = std::ptr::null_mut();
            // Para sonar (0), y esperando a que haya sitio (0).
            let codigo = abrir(&mut pcm, c"default".as_ptr(), 0, 0);
            if codigo < 0 {
                return Err(format!("no se puede abrir la salida (error {codigo})"));
            }
            let tarjeta = Self {
                pcm,
                escribir: *biblioteca.get(b"snd_pcm_writei\0").map_err(error)?,
                recuperar: *biblioteca.get(b"snd_pcm_recover\0").map_err(error)?,
                cerrar: *biblioteca.get(b"snd_pcm_close\0").map_err(error)?,
                _biblioteca: biblioteca,
            };
            // Enteros de 16 bits (2, los de Intel y ARM) en pares alternos (3), dos oídos, y que
            // cambie el ritmo si la tarjeta no admite este.
            let codigo = ajustar(pcm, 2, 3, 2, RITMO as c_uint, 1, ADELANTO);
            if codigo < 0 {
                return Err(format!("la salida no admite el formato (error {codigo})"));
            }
            Ok(tarjeta)
        }
    }

    /// Manda un trozo y espera a que haya sitio para otro. Devuelve si sigue funcionando.
    fn mandar(&self, trozo: &[i16]) -> bool {
        let mut mandados = 0;
        while mandados < trozo.len() / 2 {
            let resto = &trozo[mandados * 2..];
            // SAFETY: la salida está abierta y se le dice lo que mide el trozo.
            let n = unsafe {
                (self.escribir)(
                    self.pcm,
                    resto.as_ptr().cast(),
                    (resto.len() / 2) as c_ulong,
                )
            };
            if n >= 0 {
                mandados += n as usize;
            // SAFETY: como arriba. Si se quedó sin datos, sigue después de avisarla.
            } else if unsafe { (self.recuperar)(self.pcm, n as c_int, 1) } < 0 {
                return false;
            }
        }
        true
    }
}

impl Drop for Tarjeta {
    fn drop(&mut self) {
        // SAFETY: está abierta, y no se vuelve a usar.
        unsafe { (self.cerrar)(self.pcm) };
    }
}

/// Por donde el juego pide que suene algo.
pub struct Altavoz {
    #[cfg(test)]
    pub historia: Vec<Sonido>,
    pedidos: Option<Sender<Pedido>>,
    azar: Azar,
}

impl Altavoz {
    /// Uno que no suena.
    pub fn mudo() -> Self {
        Self {
            #[cfg(test)]
            historia: Vec::new(),
            pedidos: None,
            azar: Azar::new(),
        }
    }

    /// Con un volumen de 0 a 1.
    pub fn new(volumen: f32) -> Self {
        if volumen <= 0.0 {
            return Self::mudo();
        }
        let (pedidos, recibe) = channel();
        std::thread::spawn(move || {
            if let Err(e) = sonar(volumen, &recibe) {
                eprintln!("aviso: se juega sin sonido: {e}");
            }
        });
        Self {
            #[cfg(test)]
            historia: Vec::new(),
            pedidos: Some(pedidos),
            azar: Azar::new(),
        }
    }

    /// Hace sonar lo que ha pasado en un instante, oído desde un sitio.
    pub fn sonar(&mut self, sucesos: &[Suceso], yo: V3, frente: f32) {
        #[cfg(test)]
        self.historia.extend(sucesos.iter().map(|s| s.sonido));
        let Some(pedidos) = &self.pedidos else { return };
        for (i, suceso) in sucesos.iter().enumerate() {
            // Muchos iguales a la vez solo harían más ruido.
            let iguales = sucesos[..i].iter().filter(|s| s.sonido == suceso.sonido);
            let oidos = oidos(yo, frente, suceso.sitio);
            if iguales.count() >= 2 || oidos[0].max(oidos[1]) < 0.02 {
                continue;
            }
            // Ninguno suena exactamente igual que el anterior.
            let tono = suceso.tono * (0.96 + 0.08 * self.azar.parte());
            // Si el hilo ha acabado, no hay quien lo oiga.
            let _ = pedidos.send(Pedido {
                sonido: suceso.sonido,
                oidos,
                tono,
            });
        }
    }
}

/// Lo que hace el hilo del sonido hasta que se cierra el juego.
fn sonar(volumen: f32, pedidos: &Receiver<Pedido>) -> Result<(), String> {
    let mut mezcla = Mezcla::new(volumen);
    let tarjeta = Tarjeta::abrir()?;
    let mut trozo = [0; TROZO * 2];
    loop {
        loop {
            match pedidos.try_recv() {
                Ok(pedido) => mezcla.empezar(pedido),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        mezcla.llenar(&mut trozo);
        if !tarjeta.mandar(&trozo) {
            return Err("la salida ha dejado de funcionar".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La frecuencia media, por las veces que cruza el cero mientras se oye bien.
    fn agudeza(onda: &[f32]) -> f32 {
        let (mut cruces, mut oidas) = (0.0, 0.0);
        let medio = onda.iter().map(|m| m.abs()).sum::<f32>() / onda.len() as f32;
        for trozo in onda.chunks(480) {
            let media = trozo.iter().map(|m| m.abs()).sum::<f32>() / trozo.len() as f32;
            if media > medio {
                oidas += trozo.len() as f32;
                cruces += trozo.windows(2).filter(|p| p[0] * p[1] < 0.0).count() as f32;
            }
        }
        cruces / 2.0 / (oidas / RITMO as f32)
    }

    #[test]
    fn los_sonidos_no_chasquean_ni_se_pasan_y_cada_arma_tiene_el_suyo() {
        for (i, sonido) in SONIDOS.into_iter().enumerate() {
            assert_eq!(sonido as usize, i);
            let onda = fabricar(sonido);
            let mayor = onda.iter().fold(0.0, |a: f32, m| a.max(m.abs()));
            assert!((0.03..=1.0).contains(&mayor), "{sonido:?} {mayor}");
            assert!(
                onda[0].abs() < 0.01 && onda[onda.len() - 1].abs() < 0.01,
                "{sonido:?}"
            );
            // Al final ya casi no se oía: no se corta de golpe.
            let final_ = &onda[onda.len() * 9 / 10..];
            let resto = final_.iter().fold(0.0, |a: f32, m| a.max(m.abs()));
            assert!(resto < mayor * 0.2, "{sonido:?} {resto} de {mayor}");
        }
        // De la más ligera a la más pesada, cada vez más larga. La primera es la más aguda, y la última, la
        // más grave; las otras dos, casi iguales.
        let armas = [TiroRapido, TiroNormal, TiroTridente, TiroCanon].map(fabricar);
        assert!(armas.windows(2).all(|par| par[0].len() < par[1].len()));
        let [rapido, normal, tridente, canon] = armas.map(|onda| graves(&onda));
        println!("graves: {rapido} {normal} {tridente} {canon}");
        assert!(rapido < normal.min(tridente) && normal.max(tridente) < canon);
    }

    /// La parte de lo que suena que queda al quitarle los agudos. En lo que es casi todo ruido, los cruces
    /// por cero no dicen lo grave que es.
    fn graves(onda: &[f32]) -> f32 {
        let (mut bajo, mut pasa) = (0.0, 0.0);
        let k = 1.0 - (-TAU * 500.0 / RITMO as f32).exp();
        for m in onda {
            bajo += (m - bajo) * k;
            pasa += bajo * bajo;
        }
        pasa / onda.iter().map(|m| m * m).sum::<f32>()
    }

    /// Lo más fuerte que suena una onda, en trozos de 20 ms.
    fn fuerza(onda: &[f32]) -> f32 {
        let media = |t: &[f32]| (t.iter().map(|m| m * m).sum::<f32>() / t.len() as f32).sqrt();
        onda.chunks(RITMO / 50).map(media).fold(0.0, f32::max)
    }

    #[test]
    fn el_motor_es_mas_grave_que_los_helicopteros_no_tapa_nada_y_no_se_corta() {
        let (motor, helicoptero) = (fabricar(Motor), fabricar(Levita));
        assert!(agudeza(&motor) * 2.0 < agudeza(&helicoptero));
        // Suena siempre: no tapa lo que importa.
        for otro in [TiroNormal, TiroHelicoptero, EstallaEnemigo, HierePropio] {
            assert!(fuerza(&motor) < fuerza(&fabricar(otro)) * 0.5, "{otro:?}");
        }
        // Late, pero no llega a callarse entre uno y otro.
        let medio = motor.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| motor[i] + motor[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 10).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 3.0, "{menos} {mas}");
    }

    #[test]
    fn los_ortoedros_zumban_mas_grave_que_los_tanques_y_sin_cortes() {
        let [orto, hexa] = [LevitaOrtoedro, RuedaTanque].map(fabricar);
        let tiro = fuerza(&fabricar(TiroNormal));
        println!("{} {}", fuerza(&orto) / tiro, agudeza(&orto));
        assert!(agudeza(&orto) * 1.3 < agudeza(&hexa));
        assert!(fuerza(&orto) * 2f32.sqrt() < tiro * 0.95);
        let medio = orto.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| orto[i] + orto[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 5).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 1.25, "{menos} {mas}");
    }

    #[test]
    fn los_helicopteros_se_oyen_menos_que_los_disparos_y_sin_cortes() {
        let (levita, tiro) = (fabricar(Levita), fabricar(TiroNormal));
        // Dos a la vez, que son los que suenan como mucho.
        let (dos, uno) = (fuerza(&levita) * 2f32.sqrt(), fuerza(&tiro));
        println!("zumbido {dos}, disparo {uno}");
        assert!(dos < uno * 0.8, "{dos} {uno}");
        // Uno detrás de otro, el volumen no sube ni baja más que por su latido.
        let medio = levita.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| levita[i] + levita[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 5).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 1.15, "{menos} {mas}");
    }

    #[test]
    fn se_oye_mas_lo_cercano_y_por_su_lado() {
        let yo = [5.0, 0.3, 5.0];
        let [i, d] = oidos(yo, 0.0, yo);
        assert!((i - 1.0).abs() < 0.01 && (d - 1.0).abs() < 0.01);
        // Con el frente hacia -z, +x queda a la derecha.
        let [i, d] = oidos(yo, 0.0, [11.0, 0.3, 5.0]);
        assert!(d > i * 2.0, "{i} {d}");
        let [i, d] = oidos(yo, std::f32::consts::PI, [11.0, 0.3, 5.0]);
        assert!(i > d * 2.0, "{i} {d}");
        let lejos = oidos(yo, 0.0, [5.0, 0.3, -40.0]);
        assert!(lejos[0] < 0.1);
    }

    #[test]
    fn la_mezcla_acaba_en_silencio_y_no_se_rompe_con_muchos() {
        let mut mezcla = Mezcla::new(1.0);
        let mut trozo = [0; TROZO * 2];
        mezcla.llenar(&mut trozo);
        assert!(trozo.iter().all(|m| *m == 0));
        for i in 0..100 {
            let sonido = SONIDOS[i % SONIDOS.len()];
            let (oidos, tono) = ([1.0, 0.0], 1.0);
            mezcla.empezar(Pedido {
                sonido,
                oidos,
                tono,
            });
        }
        assert_eq!(mezcla.voces.len(), VOCES);
        mezcla.llenar(&mut trozo);
        // Solo por el oído izquierdo.
        assert!(trozo.iter().step_by(2).any(|m| *m != 0));
        assert!(trozo.iter().skip(1).step_by(2).all(|m| *m == 0));
        for _ in 0..RITMO * 5 / TROZO {
            mezcla.llenar(&mut trozo);
        }
        assert!(mezcla.voces.is_empty() && trozo.iter().all(|m| *m == 0));
    }
}
