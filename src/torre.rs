//! Las Torres (ortoedros): de pie sobre la nave capital, quietas: unas en el borde de la cubierta, repartidas por igual a
//! lo largo de los dos costados, y otras por el resto del casco, perpendiculares a él. Encima de la base gira una cabina
//! con dos cañones, que disparan a la vez y se les pueden romper. Las de cohetes son más bajas y ligeras: sin base, con
//! cuatro patas y dos cabezas que lanzan por turnos.

pub mod cohetes;
pub mod piezas;
pub mod piezas_de_cohetes;

use cohetes::Lanzadera;

use crate::mates::*;
use crate::tablero::Tablero;
use std::f32::consts::{PI, TAU};

/// Las que caben, la mitad en cada costado.
pub const PUESTOS: usize = 10;
/// Lo que mide de alto su base, y su radio.
pub const ALTO: f32 = 4.32;
pub const RADIO_BASE: f32 = 1.1;
/// Lo que hay del borde del tablero a su centro.
pub const FUERA: f32 = 2.2;
/// La mitad de lo que mide la cabina en la que giran los cañones. Su centro es el eje en el que suben y bajan.
pub const CABEZA: V3 = [0.75, 0.98, 0.75];
/// Lo más alto que se puede volar encima de la cubierta.
pub const TECHO: f32 = 16.56;
/// De un cañón: lo que hay de su eje a la boca y a su otra punta, la mitad de lo que mide de ancho y lo que está hacia un
/// lado del centro.
pub const CANON: f32 = 2.7;
pub const CULATA: f32 = 0.75;
pub const GRUESO: f32 = 0.36;
pub const LADO: f32 = 0.92;
/// Lo que mira hacia abajo cuando no ve a nadie.
const CAIDA: f32 = -0.45;
/// Radianes que giran la cabina y los cañones por segundo, y lo que se puede desviar para disparar.
const GIRO: f32 = 2.5;
const PUNTERIA: f32 = 0.02;

/// Lo que mide cada modelo: el radio y la altura de su base, y lo alto que está el eje de lo que apunta.
pub struct Medidas {
    pub radio: f32,
    pub alto: f32,
    pub eje: f32,
}

impl Medidas {
    pub const CANONES: Self = Self {
        radio: RADIO_BASE,
        alto: ALTO,
        eje: ALTO + CABEZA[1],
    };
    pub const COHETES: Self = Self {
        radio: 1.6,
        alto: 1.0,
        eje: 1.5,
    };
}

/// Huecos que se aparta una de cohetes del borde de la cubierta de otra Torre, y lo que está fuera de ella.
const APARTE: f32 = 7.0;
const JUNTO: f32 = 1.2;
/// Dónde pisan sus patas, y entre qué alturas puede estar lo que hay debajo.
const PATAS: f32 = 1.63;
const LLANO: f32 = 0.2;
const HONDO: f32 = -1.1;

/// Lo que hay que girar y que subir para mirar hacia una dirección.
fn angulos(hacia: V3) -> [f32; 2] {
    [hacia[0].atan2(hacia[2]), hacia[1].clamp(-1.0, 1.0).asin()]
}

/// Si una de las de la cubierta está a la derecha, y su sitio: dice qué puesto ocupa y cuántas hay en total. Van una a
/// cada costado por turnos.
pub fn en_el_borde([puesto, total]: [usize; 2], [ancho, largo]: [f32; 2]) -> (bool, [f32; 2]) {
    let derecha = puesto % 2 == 1;
    let suyas = (total.max(puesto + 1) - derecha as usize).div_ceil(2);
    let x = if derecha { ancho + FUERA } else { -FUERA };
    let z = ((puesto / 2) as f32 + 0.5) * largo / suyas as f32;
    (derecha, [x, z])
}

#[derive(Clone)]
pub struct Torre {
    /// Si está a la derecha, mirando hacia la proa del revés: en la x más alta.
    derecha: bool,
    /// Hacia dónde apuntan los cañones: lo que ha girado la cabina, desde +z hacia +x, y lo que suben ellos.
    rumbo: f32,
    alza: f32,
    /// Las cabezas, si es de cohetes.
    pub lanzadera: Option<Lanzadera>,
}

impl Torre {
    /// Una de las del borde de la cubierta, y su sitio.
    pub fn new(puesto: [usize; 2], tablero: &Tablero) -> (Self, [f32; 2]) {
        let medidas = [tablero.columnas, tablero.filas].map(|n| n as f32);
        let (derecha, sitio) = en_el_borde(puesto, medidas);
        (Self::mirando(derecha), sitio)
    }

    /// Una de cohetes, entre las otras: no se pone al lado de ninguna.
    pub fn de_cohetes(puesto: [usize; 2], otras: usize, tablero: &Tablero) -> (Self, [f32; 2]) {
        let medidas = [tablero.columnas, tablero.filas].map(|n| n as f32);
        let (derecha, [_, z]) = en_el_borde(puesto, medidas);
        let x = if derecha { medidas[0] + JUNTO } else { -JUNTO };
        let suyas: Vec<f32> = (0..otras)
            .map(|i| en_el_borde([i, otras], medidas))
            .filter(|(lado, _)| *lado == derecha)
            .map(|(_, sitio)| sitio[1])
            .collect();
        let sola = |z: f32| suyas.iter().all(|otra| (z - otra).abs() >= APARTE);
        // Lo que sobresale o se hunde lo que hay debajo de sus patas: el borde de alguna nave tiene resaltes y canales.
        let sobra = |z: f32| -> f32 {
            let Some(f) = &tablero.fuera else { return 0.0 };
            [
                [0.0, 0.0],
                [1.0, 1.0],
                [1.0, -1.0],
                [-1.0, 1.0],
                [-1.0, -1.0],
            ]
            .into_iter()
            .map(|[a, b]| f.chapa.suelo([x + PATAS * a, 2.0, z + PATAS * b]))
            .map(|alto| (alto - LLANO).max(HONDO - alto).max(0.0))
            .sum()
        };
        // El sitio más llano, y de los que lo son igual, el más cercano al suyo.
        let mejor = (0..=48u32)
            .map(|i| z + 0.5 * i.div_ceil(2) as f32 * if i % 2 == 0 { 1.0 } else { -1.0 })
            .filter(|z| (0.0..=medidas[1]).contains(z) && sola(*z))
            .min_by(|a, b| sobra(*a).total_cmp(&sobra(*b)));
        (Self::mirando(derecha), [x, mejor.unwrap_or(z)])
    }

    pub fn medidas(&self) -> &'static Medidas {
        match self.lanzadera {
            Some(_) => &Medidas::COHETES,
            None => &Medidas::CANONES,
        }
    }

    /// Una quieta, que mira hacia un lado de donde está.
    pub fn mirando(derecha: bool) -> Self {
        let mut torre = Self {
            derecha,
            rumbo: 0.0,
            alza: 0.0,
            lanzadera: None,
        };
        [torre.rumbo, torre.alza] = angulos(torre.al_frente());
        torre
    }

    /// Lo que mide desde el centro hasta cada lado.
    pub fn medios(&self) -> V3 {
        let Medidas { radio, alto, .. } = self.medidas();
        [*radio, alto / 2.0, *radio]
    }

    /// Hacia el tablero, y algo hacia el suelo.
    pub fn al_frente(&self) -> V3 {
        unitario([if self.derecha { -1.0 } else { 1.0 }, CAIDA, 0.0])
    }

    /// Hacia dónde apuntan los cañones.
    pub fn canon(&self) -> V3 {
        self.ejes()[2]
    }

    /// Los ejes de los cañones: el lado, lo alto y hacia dónde apuntan.
    pub fn ejes(&self) -> [V3; 3] {
        let ((sr, cr), (sa, ca)) = (self.rumbo.sin_cos(), self.alza.sin_cos());
        [
            [cr, 0.0, -sr],
            [-sa * sr, ca, -sa * cr],
            [ca * sr, sa, ca * cr],
        ]
    }

    /// Los de la cabina, que solo gira.
    pub fn ejes_de_la_cabina(&self) -> [V3; 3] {
        let (s, c) = self.rumbo.sin_cos();
        [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
    }

    /// Las bocas de los dos cañones, desde el centro de la cabina.
    pub fn bocas(&self) -> [V3; 2] {
        let [lado, _, canon] = self.ejes();
        [LADO, -LADO].map(|l| suma(por(lado, l), por(canon, CANON)))
    }

    /// Si algo que está en un punto, desde el centro de la cabina, toca uno de los cañones.
    pub fn toca_canones(&self, punto: V3, margen: f32) -> bool {
        let [lado, _, canon] = self.ejes();
        [LADO, -LADO].iter().any(|l| {
            let d = resta(punto, por(lado, *l));
            let a_lo_largo = escalar(d, canon).clamp(-CULATA, CANON);
            largo(resta(d, por(canon, a_lo_largo))) < GRUESO + margen
        })
    }

    /// Gira los cañones hacia un punto, o al frente si no hay ninguno. `desde` es el centro de la cabina.
    /// Devuelve si ya le apuntan.
    pub fn apuntar(&mut self, desde: V3, blanco: Option<V3>, segundos: f32) -> bool {
        let hacia = blanco.map_or(self.al_frente(), |b| unitario(resta(b, desde)));
        let [rumbo, alza] = angulos(hacia);
        let maximo = GIRO * segundos;
        // Justo encima da igual hacia dónde mire la cabina.
        if hacia[0].hypot(hacia[2]) > 1e-3 {
            let falta = (rumbo - self.rumbo + PI).rem_euclid(TAU) - PI;
            self.rumbo += falta.clamp(-maximo, maximo);
        }
        self.alza += (alza - self.alza).clamp(-maximo, maximo);
        blanco.is_some() && largo(resta(self.canon(), hacia)) < PUNTERIA
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn estan_repartidas_por_igual_en_los_costados() {
        let config = Config {
            columnas: 20,
            filas: 80,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for total in 1..=PUESTOS {
            let todas: Vec<_> = (0..total)
                .map(|i| Torre::new([i, total], &tablero))
                .collect();
            for (x, cuantas) in [(-FUERA, total.div_ceil(2)), (20.0 + FUERA, total / 2)] {
                let suyas: Vec<_> = todas.iter().filter(|(_, s)| s[0] == x).collect();
                assert_eq!(suyas.len(), cuantas);
                for (i, (torre, [_, z])) in suyas.iter().enumerate() {
                    // A la misma distancia unas de otras, y la mitad hasta la punta.
                    let trozo = 80.0 / cuantas as f32;
                    assert!((z - (i as f32 + 0.5) * trozo).abs() < 1e-3);
                    // Al frente es hacia el tablero.
                    assert!(torre.canon()[0] * (10.0 - x) > 0.0);
                }
            }
        }
    }

    #[test]
    fn el_canon_gira_hasta_apuntar() {
        let tablero = Tablero::new(&Config::default(), Some("")).unwrap();
        let (mut torre, [x, z]) = Torre::new([0, 1], &tablero);
        let (desde, blanco) = ([x, 15.0, z], [x + 6.0, 0.3, z + 9.0]);
        assert!(!torre.apuntar(desde, Some(blanco), 0.01));
        let mut veces = 0;
        while !torre.apuntar(desde, Some(blanco), 0.01) {
            veces += 1;
            assert!(veces < 200);
        }
        for _ in 0..200 {
            assert!(!torre.apuntar(desde, None, 0.01));
        }
        assert!(largo(resta(torre.canon(), torre.al_frente())) < 1e-3);
    }

    #[test]
    fn los_canones_salen_uno_a_cada_lado_y_se_les_da_a_los_dos() {
        let mut torre = Torre::mirando(false);
        for blanco in [[4.0, -3.0, 9.0], [-6.0, 5.0, 1.0], [0.0, 9.0, 0.0]] {
            while !torre.apuntar([0.0; 3], Some(blanco), 0.01) {}
            let [a, b] = torre.bocas();
            assert!((largo(resta(a, b)) - 2.0 * LADO).abs() < 1e-4);
            // La cabina no se ladea: están a la misma altura.
            assert!((a[1] - b[1]).abs() < 1e-4);
            let medio = por(suma(a, b), 0.5);
            assert!(largo(resta(medio, por(unitario(blanco), CANON))) < 0.06);
            assert!([a, b].iter().all(|p| torre.toca_canones(*p, 0.0)));
            // Entre los dos no hay nada.
            assert!(!torre.toca_canones(medio, 0.0));
        }
    }
}
