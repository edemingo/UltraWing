//! Las herramientas con las que se arman las corbetas: cuerpos redondeados por secciones, y lo que va encima de su
//! piel, con cada punto dado por lo que está hacia atrás y por el ángulo, de 0 arriba a 180 abajo.

use crate::caza::piezas::{Trozo, barra, caja, caras, redondo, tubo};
use crate::disenos::taller::{Obra, TAPA, casco, plancha};
use crate::mates::*;
use crate::mecha::piezas::unir;

pub const BLANCO: usize = 0;
pub const GRIS: usize = 1;
pub const SOMBRA: usize = 2;
pub const NEGRO: usize = 3;
pub const MAQUINA: usize = 4;
pub const ADORNO: usize = 5;
pub const ROJO: usize = 6;
pub const LUZ: usize = 7;

/// Los puntos de una sección, y los grados que hay de uno al siguiente.
const N: usize = 24;
const PASO: f32 = 360.0 / N as f32;

/// Una sección: dónde está hacia atrás y su altura, lo que mide de medio a lo ancho, hacia arriba y hacia abajo, y lo
/// cuadrada que es: 2, un óvalo.
pub type Seccion = [f32; 6];

pub struct Cuerpo {
    /// Lo que está hacia la derecha.
    x: f32,
    secciones: Vec<Seccion>,
    /// Los puntos de cada una.
    cortes: Vec<Vec<V3>>,
}

/// El azar de los dibujos: siempre el mismo.
pub fn suerte(n: usize) -> f32 {
    let n = (n as u32).wrapping_mul(2_654_435_769);
    let n = (n ^ (n >> 15)).wrapping_mul(2_246_822_519);
    ((n ^ (n >> 13)) % 1000) as f32 / 1000.0
}

fn entre(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

impl Cuerpo {
    pub fn new(x: f32, secciones: &[Seccion]) -> Self {
        Self {
            x,
            secciones: secciones.to_vec(),
            cortes: secciones.iter().map(|s| corte(x, *s)).collect(),
        }
    }

    /// Una placa suelta, sin reflejo.
    pub fn una(&self, tono: usize, z: [f32; 2], g: [f32; 2], saca: f32) -> Trozo {
        self.placa(tono, z, g, saca, 0.0)
    }

    /// Un punto de la piel.
    pub fn en(&self, z: f32, grados: f32) -> V3 {
        let s = &self.secciones;
        let i = (s.windows(2).position(|p| z <= p[1][0])).unwrap_or(s.len() - 2);
        let k = ((z - s[i][0]) / (s[i + 1][0] - s[i][0])).clamp(0.0, 1.0);
        let u = (grados / PASO - 0.5).rem_euclid(N as f32);
        let (j, parte) = (u as usize % N, u.fract());
        let punto = |i: usize| {
            let (a, b) = (self.cortes[i][j], self.cortes[i][(j + 1) % N]);
            suma(a, por(resta(b, a), parte))
        };
        let (a, b) = (punto(i), punto(i + 1));
        let mut p = suma(a, por(resta(b, a), k));
        p[2] = z;
        p
    }

    /// Hacia dónde mira la piel en un punto.
    fn fuera(&self, z: f32, grados: f32) -> V3 {
        let a_lo_largo = resta(self.en(z + 0.01, grados), self.en(z - 0.01, grados));
        let alrededor = resta(self.en(z, grados + 4.0), self.en(z, grados - 4.0));
        let n = unitario(vectorial(alrededor, a_lo_largo));
        let p = resta(self.en(z, grados), self.en(z, grados + 180.0));
        if escalar(n, p) < 0.0 { por(n, -1.0) } else { n }
    }

    /// Una placa sobre la piel, que sobresale lo que se diga. Con `sesgo`, el lado de más abajo va más atrás.
    fn placa(
        &self,
        tono: usize,
        [z0, z1]: [f32; 2],
        [a, b]: [f32; 2],
        saca: f32,
        sesgo: f32,
    ) -> Trozo {
        // Se parte donde dobla la piel, para que vaya pegada a ella.
        let mut us = vec![a, b];
        let primero = (a / PASO - 0.5).ceil() as i32;
        let dobleces = (primero..).map(|i| (i as f32 + 0.5) * PASO);
        us.extend(dobleces.take_while(|u| *u < b).filter(|u| *u > a));
        us.sort_by(f32::total_cmp);
        us.dedup_by(|a, b| (*a - *b).abs() < 0.3);
        let mut zs = vec![z0, z1];
        zs.extend(
            self.secciones
                .iter()
                .map(|s| s[0])
                .filter(|z| *z > z0 + 0.004 && *z < z1 - 0.004),
        );
        zs.sort_by(f32::total_cmp);
        let punto = |z: f32, u: f32, alto: f32| {
            let z = z + sesgo * (u - a) / (b - a);
            suma(self.en(z, u), por(self.fuera(z, u), alto))
        };
        let mut t: Vec<_> = Vec::new();
        let mut mete = |p: [V3; 4], lisos: [bool; 4], fuera: V3| {
            for (i, l) in [
                ([0, 1, 2], [lisos[1], true, lisos[0]]),
                ([0, 2, 3], [lisos[2], lisos[3], true]),
            ] {
                let (mut p, mut l) = (i.map(|i| p[i]), l);
                let n = vectorial(resta(p[1], p[0]), resta(p[2], p[0]));
                if largo(n) < 1e-8 {
                    continue;
                }
                if escalar(n, fuera) < 0.0 {
                    p.swap(1, 2);
                    l.swap(1, 2);
                }
                t.push((p, l, None));
            }
        };
        let alto = saca.max(0.004);
        for (i, z) in zs.windows(2).enumerate() {
            for (j, u) in us.windows(2).enumerate() {
                let p = [
                    punto(z[0], u[0], alto),
                    punto(z[0], u[1], alto),
                    punto(z[1], u[1], alto),
                    punto(z[1], u[0], alto),
                ];
                let borde = [i == 0, j + 2 == us.len(), i + 2 == zs.len(), j == 0].map(|b| !b);
                mete(
                    p,
                    borde,
                    self.fuera((z[0] + z[1]) / 2.0, (u[0] + u[1]) / 2.0),
                );
            }
        }
        if saca > 0.004 {
            let medio = punto((z0 + z1) / 2.0, (a + b) / 2.0, 0.0);
            let mut canto = |p: [f32; 2], q: [f32; 2]| {
                let e = [
                    punto(p[0], p[1], 0.0),
                    punto(q[0], q[1], 0.0),
                    punto(q[0], q[1], alto),
                    punto(p[0], p[1], alto),
                ];
                mete(e, [true; 4], resta(e[0], medio));
            };
            for u in us.windows(2) {
                canto([z0, u[0]], [z0, u[1]]);
                canto([z1, u[0]], [z1, u[1]]);
            }
            for z in zs.windows(2) {
                canto([z[0], a], [z[1], a]);
                canto([z[0], b], [z[1], b]);
            }
        }
        (tono, t)
    }
}

/// Los puntos de una sección.
fn corte(x: f32, [z, y, w, sube, baja, n]: Seccion) -> Vec<V3> {
    (0..N)
        .map(|i| {
            let (s, c) = ((i as f32 + 0.5) * PASO).to_radians().sin_cos();
            let curva = |v: f32| v.signum() * v.abs().powf(2.0 / n);
            let alto = if c > 0.0 { sube } else { baja };
            [x + w * curva(s), y + alto * curva(c), z]
        })
        .collect()
}

/// Un cuerpo con su piel, sin las tapas o con ellas.
pub struct Astillero(pub Obra);

impl Astillero {
    pub fn new() -> Self {
        Self(Obra::default())
    }

    fn poner(&mut self, pares: bool, fina: bool, trozos: Vec<Trozo>) {
        if pares {
            self.0.pares(fina, trozos);
        } else {
            self.0.pon(fina, trozos);
        }
    }

    /// La piel de un cuerpo. `boca` y `cola`, lo que se hunde el morro y la popa: 0, planos.
    pub fn cuerpo(&mut self, c: &Cuerpo, [boca, cola]: [f32; 2], tono: usize) {
        let encoge = |s: Seccion, k: f32, z: f32| {
            let [_, y, w, sube, baja, n] = s;
            [z, y, w * k, sube * k, baja * k, n]
        };
        let (p, u) = (
            c.secciones[0],
            *c.secciones.last().expect("tiene secciones"),
        );
        let mut todas = Vec::new();
        if boca > 0.0 {
            todas.extend([encoge(p, 0.8, p[0] + boca), encoge(p, 0.86, p[0])]);
        }
        todas.extend(&c.secciones);
        if cola > 0.0 {
            todas.extend([encoge(u, 0.86, u[0]), encoge(u, 0.8, u[0] - cola)]);
        }
        let cortes: Vec<_> = todas.iter().map(|s| corte(c.x, *s)).collect();
        let tramos = cortes.len() - 1;
        let piel = casco(&cortes, [true, true], 38.0, |i, lado| {
            let hundido = boca > 0.0 && i == 0 || cola > 0.0 && i + 1 == tramos;
            if hundido || lado == TAPA && (if i == 0 { boca } else { cola }) > 0.0 {
                NEGRO
            } else {
                tono
            }
        });
        self.poner(c.x != 0.0, false, piel);
    }

    /// Una placa y su reflejo, salvo que ya esté centrada. En un cuerpo de un lado, siempre con su reflejo.
    pub fn placa(&mut self, c: &Cuerpo, tono: usize, z: [f32; 2], g: [f32; 2], saca: f32) {
        self.sesgada(c, tono, z, g, saca, 0.0);
    }

    pub fn sesgada(
        &mut self,
        c: &Cuerpo,
        tono: usize,
        z: [f32; 2],
        g: [f32; 2],
        saca: f32,
        sesgo: f32,
    ) {
        let centrada = g[0] == -g[1] || g[0] + g[1] == 360.0;
        let placa = c.placa(tono, z, g, saca, sesgo);
        self.poner(c.x != 0.0 || !centrada, saca < 0.02, vec![placa]);
    }

    /// Las juntas de las planchas: rayas alrededor, cada una en su sitio, y a lo largo.
    pub fn juntas(
        &mut self,
        c: &Cuerpo,
        alrededor: &[f32],
        g: [f32; 2],
        largas: &[([f32; 2], f32)],
    ) {
        for z in alrededor {
            self.placa(c, SOMBRA, [*z, z + 0.006], g, 0.0);
        }
        for (z, g) in largas {
            self.placa(c, SOMBRA, *z, [*g, g + 1.6], 0.0);
        }
    }

    /// Maquinaria a la vista: fondo negro, lleno de piezas de distinto grueso.
    pub fn maquinas(&mut self, c: &Cuerpo, [z0, z1]: [f32; 2], [a, b]: [f32; 2], semilla: usize) {
        self.placa(c, NEGRO, [z0, z1], [a, b], 0.0);
        let filas = ((b - a) / 13.0).ceil().max(1.0) as usize;
        let centrada = a == -b || a + b == 360.0;
        for fila in 0..filas {
            let alto = (b - a) / filas as f32;
            let (desde, mut z, mut i) = (a + alto * fila as f32, z0 + 0.01, 0);
            while z < z1 - 0.02 {
                let n = semilla * 911 + fila * 97 + i;
                let ancho = (0.018 + 0.07 * suerte(n).powi(2)).min(z1 - 0.006 - z);
                let g = [
                    desde + alto * (0.06 + 0.2 * suerte(n + 31)),
                    desde + alto * (0.94 - 0.3 * suerte(n + 57)),
                ];
                let tono = [MAQUINA, NEGRO, MAQUINA, SOMBRA, MAQUINA, GRIS]
                    [(suerte(n + 7) * 5.6) as usize];
                let saca = 0.006 + 0.02 * suerte(n + 13);
                let pieza = c.placa(tono, [z, z + ancho], g, saca, 0.0);
                self.poner(c.x != 0.0 || !centrada, true, vec![pieza]);
                z += ancho + 0.008;
                i += 1;
            }
        }
    }

    /// Un hueco con su marco, que sobresale, y maquinaria dentro.
    pub fn hueco(&mut self, c: &Cuerpo, z: [f32; 2], g: [f32; 2], semilla: usize) {
        self.maquinas(c, z, g, semilla);
        self.marco(c, BLANCO, z, g, 0.022, 0.02);
    }

    /// Un marco alrededor de un trozo de piel: su ancho y lo que sobresale.
    pub fn marco(
        &mut self,
        c: &Cuerpo,
        tono: usize,
        [z0, z1]: [f32; 2],
        [a, b]: [f32; 2],
        ancho: f32,
        saca: f32,
    ) {
        let arco = largo(resta(c.en(z0, a), c.en(z0, b))).max(0.02);
        let g = ancho * (b - a) / arco;
        self.placa(c, tono, [z0 - ancho, z1 + ancho], [a - g, a], saca);
        self.placa(c, tono, [z0 - ancho, z1 + ancho], [b, b + g], saca);
        self.placa(c, tono, [z0 - ancho, z0], [a, b], saca);
        self.placa(c, tono, [z1, z1 + ancho], [a, b], saca);
    }

    /// Ranuras negras, una detrás de otra.
    pub fn ranuras(&mut self, c: &Cuerpo, [z0, z1]: [f32; 2], g: [f32; 2], cuantas: usize) {
        let paso = (z1 - z0) / cuantas as f32;
        for i in 0..cuantas {
            let z = z0 + paso * i as f32;
            self.placa(c, NEGRO, [z, z + paso * 0.5], g, 0.0);
        }
    }

    /// Lo que asoma por un morro hundido: rejas y piezas.
    pub fn reja(&mut self, [y, w, alto]: V3, z: f32, semilla: usize) {
        let columnas = 7;
        for i in 0..columnas {
            for j in 0..4 {
                let n = semilla * 77 + i * 9 + j;
                let paso = [2.0 * w / columnas as f32, 2.0 * alto / 4.0];
                let a = [
                    -w + paso[0] * (i as f32 + 0.1),
                    y - alto + paso[1] * (j as f32 + 0.1),
                ];
                let b = [
                    a[0] + paso[0] * 0.8,
                    a[1] + paso[1] * (0.4 + 0.45 * suerte(n)),
                ];
                let tono = [MAQUINA, SOMBRA, MAQUINA, NEGRO][(suerte(n + 5) * 3.9) as usize];
                let pieza = caja(
                    tono,
                    [a[0], a[1], z - 0.05 * suerte(n + 3)],
                    [b[0], b[1], z + 0.02],
                );
                self.poner(false, true, vec![pieza]);
            }
        }
    }

    /// Un cañón de los de delante y su pareja. El sitio es el de la boca.
    pub fn canon(&mut self, boca: V3, largo: f32) {
        self.poner(true, false, trozos_de_canon(boca, largo));
    }

    /// Una lanzadera de cohetes metida en su cajón, y su pareja.
    pub fn lanzadera(&mut self, boca: V3, fondo: f32) {
        self.poner(true, false, trozos_de_lanzadera(boca, fondo));
    }

    /// Una tobera, y su pareja si no está en el centro.
    pub fn tobera(&mut self, [x, y, z]: V3, r: f32) {
        self.poner(
            x != 0.0,
            false,
            vec![
                redondo(
                    MAQUINA,
                    [[x, y, z - 0.1], [x, y, z]],
                    16,
                    &[
                        [0.0, r * 0.8],
                        [0.6, r],
                        [1.0, r * 0.94],
                        [1.0, r * 0.76],
                        [0.4, r * 0.6],
                    ],
                    1.0,
                    [true, false],
                ),
                tubo(
                    LUZ,
                    [x, y],
                    16,
                    &[[z - 0.07, r * 0.66], [z - 0.055, r * 0.66]],
                ),
            ],
        );
    }

    pub fn antenas(&mut self, bases: &[V3], alto: f32) {
        for [x, y, z] in bases {
            let punta = [*x, y + alto, z + alto * 0.12];
            self.poner(false, true, vec![barra(NEGRO, [*x, *y, *z], punta, 0.0035)]);
        }
    }

    /// Cajas sueltas: su tono y dos esquinas. Las del centro van solas; las demás, con su reflejo.
    pub fn cajas(&mut self, cajas: &[(usize, V3, V3)]) {
        for (tono, a, b) in cajas {
            self.poner(a[0] != -b[0], false, vec![caja(*tono, *a, *b)]);
        }
    }

    /// Lo mismo, con la proa y la popa en cuña.
    pub fn cunas(&mut self, cajas: &[(usize, V3, V3, [f32; 2])]) {
        for (tono, a, b, [delante, detras]) in cajas {
            let abajo = vec![
                [a[0], a[1], a[2]],
                [b[0], a[1], a[2]],
                [b[0], a[1], b[2]],
                [a[0], a[1], b[2]],
            ];
            let d = 0.12 * (b[0] - a[0]);
            let arriba = vec![
                [a[0] + d, b[1], a[2] + delante],
                [b[0] - d, b[1], a[2] + delante],
                [b[0] - d, b[1], b[2] - detras],
                [a[0] + d, b[1], b[2] - detras],
            ];
            self.poner(
                a[0] != -b[0],
                false,
                vec![caras(*tono, unir(abajo, arriba))],
            );
        }
    }

    /// Un disco en el costado, con su aro: su sitio, su radio y lo que sobresale.
    pub fn disco(&mut self, [x, y, z]: V3, r: f32, saca: f32) {
        let eje = |a: f32, b: f32| [[x + a, y, z], [x + b, y, z]];
        let recto = |tono, a, b, r0: f32, r1: f32| {
            redondo(
                tono,
                eje(a, b),
                24,
                &[[0.0, r0], [1.0, r1]],
                1.0,
                [false, true],
            )
        };
        self.poner(
            true,
            false,
            vec![
                recto(BLANCO, -0.06, saca * 0.5, r * 1.16, r * 1.12),
                recto(NEGRO, 0.0, saca * 0.6, r * 1.02, r * 1.02),
                recto(BLANCO, 0.0, saca * 0.85, r * 0.86, r * 0.84),
                recto(GRIS, 0.0, saca, r * 0.7, r * 0.62),
            ],
        );
        for i in 0..6 {
            let (s, c) = (i as f32 * 1.047 + 0.5).sin_cos();
            let p = [y + 0.4 * r * s, z + 0.4 * r * c];
            let t = barra(
                SOMBRA,
                [x, p[0], p[1]],
                [x + saca + 0.006, p[0], p[1]],
                0.012,
            );
            self.poner(true, true, vec![t]);
        }
    }

    /// El lomo, con la maquinaria que asoma entre las planchas.
    pub fn lomo(&mut self, c: &Cuerpo, [z0, z1]: [f32; 2], semilla: usize) {
        for i in 0..7 {
            let n = semilla * 71 + i * 13;
            let z = entre(z0, z1 - 0.12, i as f32 / 6.0) + 0.03 * suerte(n);
            let g = 9.0 + 20.0 * suerte(n + 1);
            let largo = 0.05 + 0.07 * suerte(n + 2);
            if i % 3 == 1 {
                self.placa(c, GRIS, [z, z + largo], [g, g + 9.0], 0.03);
                self.placa(
                    c,
                    NEGRO,
                    [z + 0.02, z + largo - 0.02],
                    [g + 2.0, g + 7.0],
                    0.034,
                );
            } else {
                self.maquinas(c, [z, z + largo], [g, g + 8.0], n);
            }
        }
    }

    /// La barriga: maquinaria oscura colgando y el tren de aterrizaje recogido, entre dos sitios.
    pub fn barriga(&mut self, c: &Cuerpo, [z0, z1]: [f32; 2], semilla: usize) {
        self.maquinas(c, [z0, z1], [131.0, 229.0], semilla);
        for i in 0..16 {
            let n = semilla * 53 + i * 11;
            let z = entre(z0 + 0.03, z1 - 0.14, i as f32 / 15.0);
            let x = 0.01 + 0.13 * suerte(n);
            let y = c.en(z, 180.0)[1] + 0.02;
            let baja = 0.05 + 0.055 * suerte(n + 1);
            let tono = [MAQUINA, NEGRO, SOMBRA][(suerte(n + 2) * 2.9) as usize];
            let hasta = z + 0.05 + 0.08 * suerte(n + 3);
            self.cunas(&[(
                tono,
                [x, y, z],
                [x + 0.05 + 0.05 * suerte(n + 4), y - baja, hasta],
                [0.015, 0.02],
            )]);
        }
        // Las ruedas, plegadas contra la barriga.
        for z in [entre(z0, z1, 0.25), entre(z0, z1, 0.8)] {
            let y = c.en(z, 180.0)[1] - 0.035;
            for dz in [0.0, 0.055] {
                let rueda = barra(NEGRO, [0.1, y, z + dz], [0.14, y, z + dz], 0.024);
                self.poner(true, true, vec![rueda]);
            }
        }
    }

    /// El ojo de un morro: un foco encendido, con su aro.
    pub fn tobera_de_proa(&mut self, [x, y, z]: V3, r: f32) {
        self.poner(
            false,
            false,
            vec![
                tubo(
                    MAQUINA,
                    [x, y],
                    20,
                    &[[z - 0.01, r * 1.4], [z + 0.06, r * 1.5]],
                ),
                tubo(NEGRO, [x, y], 20, &[[z - 0.018, r * 1.12], [z, r * 1.12]]),
                tubo(LUZ, [x, y], 20, &[[z - 0.035, r * 0.6], [z - 0.02, r]]),
            ],
        );
    }

    /// Las palas que se ven dentro de un motor, y su pareja.
    pub fn turbina(&mut self, [x, y, z]: V3, r: f32) {
        let mut t = vec![
            tubo(NEGRO, [x, y], 20, &[[z, r], [z + 0.02, r]]),
            tubo(SOMBRA, [x, y], 12, &[[z - 0.05, r * 0.1], [z, r * 0.3]]),
        ];
        for i in 0..12 {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 12.0).sin_cos();
            let (a, b) = (
                [x + r * 0.25 * c, y + r * 0.25 * s, z - 0.01],
                [x + r * 0.95 * c, y + r * 0.95 * s, z - 0.004],
            );
            t.push(barra(MAQUINA, a, b, 0.007));
        }
        self.poner(true, true, t);
    }

    /// Una rejilla que tapa un morro plano: su altura y sus medios.
    pub fn frente_oscuro(&mut self, [y, w, alto]: V3, z: f32, semilla: usize) {
        self.cajas(&[(
            NEGRO,
            [-w, y - alto, z - 0.006],
            [w, y + alto * 0.8, z + 0.02],
        )]);
        self.reja([y - 0.01, w * 0.95, alto * 0.85], z - 0.002, semilla);
    }

    /// Un ala plana, y su pareja.
    pub fn ala(&mut self, borde: &[V3], medio: f32) {
        self.poner(true, false, vec![plancha(BLANCO, borde, medio)]);
    }

    /// Tubos largos hacia atrás, y sus parejas.
    pub fn largas(&mut self, tubos: &[(V3, f32)]) {
        for ([x, y, z], largo) in tubos {
            let t = vec![
                tubo(
                    MAQUINA,
                    [*x, *y],
                    8,
                    &[[*z, 0.022], [z + largo * 0.5, 0.018]],
                ),
                tubo(
                    NEGRO,
                    [*x, *y],
                    8,
                    &[[z + largo * 0.5, 0.01], [z + largo, 0.009]],
                ),
            ];
            self.poner(true, true, t);
        }
    }

    /// Vigas de un punto a otro, y sus parejas.
    pub fn vigas(&mut self, vigas: &[(V3, V3)], r: f32) {
        for (a, b) in vigas {
            self.poner(true, false, vec![barra(BLANCO, *a, *b, r)]);
        }
    }
}

/// Un cañón de los de delante. El sitio es el de la boca.
pub fn trozos_de_canon([x, y, z]: V3, largo: f32) -> Vec<Trozo> {
    vec![
        tubo(MAQUINA, [x, y], 8, &[[z, 0.011], [z + largo, 0.013]]),
        tubo(NEGRO, [x, y], 8, &[[z - 0.004, 0.017], [z + 0.05, 0.017]]),
        caja(
            SOMBRA,
            [x - 0.026, y - 0.026, z + largo * 0.55],
            [x + 0.026, y + 0.026, z + largo + 0.04],
        ),
    ]
}

/// Una lanzadera de cohetes metida en su cajón: seis tubos que miran hacia delante.
pub fn trozos_de_lanzadera([x, y, z]: V3, fondo: f32) -> Vec<Trozo> {
    const MEDIO: [f32; 2] = [0.066, 0.046];
    let [a, b] = MEDIO;
    let en = |k: f32, z: f32| {
        vec![
            [x - a * k, y - b * k, z],
            [x + a * k, y - b * k, z],
            [x + a * k, y + b * k, z],
            [x - a * k, y + b * k, z],
        ]
    };
    let mut t = vec![
        caras(BLANCO, unir(en(1.0, z), en(1.0, z + fondo * 0.7))),
        caras(BLANCO, unir(en(1.0, z + fondo * 0.7), en(0.6, z + fondo))),
        caras(NEGRO, unir(en(0.9, z - 0.003), en(0.9, z + 0.01))),
    ];
    for i in 0..6 {
        let p = [
            x - 0.04 + 0.04 * (i % 3) as f32,
            y - 0.019 + 0.038 * (i / 3) as f32,
        ];
        t.push(tubo(SOMBRA, p, 8, &[[z - 0.008, 0.016], [z, 0.016]]));
        t.push(tubo(
            BLANCO,
            p,
            8,
            &[[z - 0.012, 0.0085], [z - 0.004, 0.0085]],
        ));
    }
    // La funda que la une al lomo.
    t.push(caras(
        GRIS,
        unir(
            vec![
                [x - a * 1.25, y - b * 2.4, z + 0.01],
                [x + a * 1.35, y - b * 2.8, z + 0.01],
                [x + a * 1.35, y - b * 2.8, z + fondo + 0.1],
                [x - a * 1.25, y - b * 2.4, z + fondo + 0.1],
            ],
            vec![
                [x - a * 1.12, y - b * 0.35, z + 0.03],
                [x + a * 1.12, y - b * 0.35, z + 0.03],
                [x + a * 0.9, y - b * 0.35, z + fondo],
                [x - a * 0.9, y - b * 0.35, z + fondo],
            ],
        ),
    ));
    t
}
