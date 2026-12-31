//! Lo que ralentiza a alguien un disparo de los que no hacen daño: los de los aerodeslizadores a la nave, y los
//! del ralentizador de la nave a los enemigos.

/// Lo más que frenan, de 0 a 1: siempre se avanza algo.
pub const LENTITUD_MAXIMA: f32 = 0.7;

/// Lo que frena cada disparo, en tanto por ciento, y los segundos que dura.
pub type Frenazo = [f32; 2];

#[derive(Clone, Copy, Default)]
pub struct Freno {
    /// Segundos que le quedan de ir más despacio, y desde que empezó.
    queda: f32,
    hace: f32,
}

impl Freno {
    /// Otro disparo. Antes de que se le pase el anterior, va más despacio todavía, pero sin llegar a pararse.
    pub fn otro(&mut self, frenazo: Frenazo) {
        let [quita, dura] = frenazo;
        if quita == 0.0 {
            return;
        }
        if self.queda == 0.0 {
            self.hace = 0.0;
        }
        // Cada uno dura lo suyo entero, y al pasarse se queda en el anterior.
        let caben = (100.0 * LENTITUD_MAXIMA / quita).ceil();
        self.queda = (self.cuantos(dura) + 1.0).min(caben) * dura;
    }

    pub fn avanzar(&mut self, segundos: f32) {
        self.queda = (self.queda - segundos).max(0.0);
        self.hace += segundos;
    }

    /// Los disparos que lo frenan: se le pasan de uno en uno.
    fn cuantos(&self, dura: f32) -> f32 {
        // El margen, por el redondeo.
        (self.queda / dura - 1e-3).ceil().max(0.0)
    }

    /// Lo que va más despacio, de 0 a 1.
    pub fn lentitud(&self, [quita, dura]: Frenazo) -> f32 {
        (self.cuantos(dura) * quita / 100.0).min(LENTITUD_MAXIMA)
    }

    /// Si va más despacio: los segundos que lleva así y los que le quedan.
    pub fn tiempos(&self) -> Option<(f32, f32)> {
        (self.queda > 0.0).then_some((self.hace, self.queda))
    }
}
