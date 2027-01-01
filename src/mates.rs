//! Vectores, giros y azar.

use std::hash::{BuildHasher, RandomState};

pub type V3 = [f32; 3];

pub fn suma(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn resta(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn por(a: V3, n: f32) -> V3 {
    a.map(|c| c * n)
}

pub fn escalar(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn vectorial(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn largo(a: V3) -> f32 {
    escalar(a, a).sqrt()
}

pub fn unitario(a: V3) -> V3 {
    por(a, 1.0 / largo(a).max(1e-9))
}

/// Si una dirección cae dentro de un cono de tantos grados de lado a lado, abierto hacia el frente.
pub fn dentro_del_cono(frente: V3, hacia: V3, grados: f32) -> bool {
    let desvio = escalar(unitario(frente), unitario(hacia)).clamp(-1.0, 1.0);
    grados >= 360.0 || desvio.acos() <= (grados / 2.0).to_radians()
}

/// Orientación en el espacio, como cuaternión (x, y, z, w).
#[derive(Clone, Copy, Debug)]
pub struct Giro([f32; 4]);

impl Default for Giro {
    fn default() -> Self {
        Self::NINGUNO
    }
}

impl Giro {
    pub const NINGUNO: Self = Self([0.0, 0.0, 0.0, 1.0]);

    /// Giro alrededor de un eje unitario.
    pub fn new(eje: V3, angulo: f32) -> Self {
        let (s, c) = (angulo / 2.0).sin_cos();
        Self([eje[0] * s, eje[1] * s, eje[2] * s, c])
    }

    /// Una parte de este giro, de 0 a 1.
    pub fn parte(self, parte: f32) -> Self {
        let [x, y, z, w] = self.0;
        let q = [x * parte, y * parte, z * parte, 1.0 + (w - 1.0) * parte];
        let mide = q.iter().map(|n| n * n).sum::<f32>().sqrt();
        Self(q.map(|n| n / mide))
    }

    /// Este giro y, después, el otro.
    pub fn luego(self, otro: Self) -> Self {
        let ([bx, by, bz, bw], [ax, ay, az, aw]) = (self.0, otro.0);
        let q = [
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ];
        // Los errores de redondeo se irían acumulando.
        let n = q.iter().map(|c| c * c).sum::<f32>().sqrt();
        Self(q.map(|c| c / n))
    }

    /// El que lo deshace.
    pub fn al_reves(self) -> Self {
        let [x, y, z, w] = self.0;
        Self([-x, -y, -z, w])
    }

    pub fn girar(self, v: V3) -> V3 {
        let [x, y, z, w] = self.0;
        let t = por(vectorial([x, y, z], v), 2.0);
        suma(suma(v, por(t, w)), vectorial([x, y, z], t))
    }
}

/// Un sitio con sus propios ejes: dónde está, y hacia dónde van en él lo ancho, lo alto y lo largo.
#[derive(Clone, Copy, Debug)]
pub struct Marco {
    pub o: V3,
    pub e: [V3; 3],
}

impl Marco {
    /// Uno con los ejes de siempre.
    pub fn recto(o: V3) -> Self {
        Self {
            o,
            e: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// Una dirección suya, en las de fuera, y al revés.
    pub fn hacia(&self, v: V3) -> V3 {
        (0..3).fold([0.0; 3], |s, i| suma(s, por(self.e[i], v[i])))
    }

    pub fn traer(&self, v: V3) -> V3 {
        self.e.map(|eje| escalar(eje, v))
    }

    /// Un punto suyo, en el espacio de fuera, y al revés.
    pub fn en(&self, p: V3) -> V3 {
        suma(self.o, self.hacia(p))
    }

    pub fn desde(&self, p: V3) -> V3 {
        self.traer(resta(p, self.o))
    }

    pub fn mueve(&self, p: V3) -> Self {
        Self {
            o: self.en(p),
            ..*self
        }
    }
}

/// Números al azar, distintos en cada ejecución.
pub struct Azar(u64);

impl Azar {
    pub fn new() -> Self {
        Self(RandomState::new().hash_one(0) | 1)
    }

    /// Uno que siempre da lo mismo.
    #[cfg(test)]
    pub fn de(semilla: u64) -> Self {
        Self(semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// Un número de 0 a `hasta`, sin incluirlo.
    pub fn menor(&mut self, hasta: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % hasta.max(1) as u64) as usize
    }

    /// Un número de 0 a 1.
    pub fn parte(&mut self) -> f32 {
        self.menor(1 << 20) as f32 / (1 << 20) as f32
    }

    /// Una dirección cualquiera, y de paso un largo de 0 a 1.
    pub fn flecha(&mut self) -> V3 {
        loop {
            let v = [0; 3].map(|_| self.parte() * 2.0 - 1.0);
            if (0.01..1.0).contains(&largo(v)) {
                return v;
            }
        }
    }

    pub fn barajar<T>(&mut self, lista: &mut [T]) {
        for i in (1..lista.len()).rev() {
            lista.swap(i, self.menor(i + 1));
        }
    }
}
