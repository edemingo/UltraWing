//! Los tanques: van por el suelo sobre orugas, y giran la torreta aparte para apuntar.

use crate::mates::*;
use crate::nave::direccion;
use crate::solido::{Forma, abanico, media};
use std::f32::consts::{FRAC_PI_3, PI, TAU};

/// Lo que mide, en veces el modelo, y la altura de su centro.
const TAMANO: f32 = 0.9;
pub const CENTRO: f32 = 0.27;
/// La placa que es la torreta, que gira con los cañones.
pub const TORRETA: usize = 5;
/// Radianes por segundo que giran el casco y la torreta.
const GIRO: f32 = 5.0;
const GIRO_TORRETA: f32 = 3.0;
/// Lo que baja y sube los cañones: al que tiene justo encima no le llega.
const BAJA: f32 = -0.1;
const SUBE: f32 = 1.35;
/// Lo que se puede desviar para disparar.
const PUNTERIA: f32 = 0.04;

/// Los modelos de tanque que se pueden elegir. Solo cambia cómo se ven y de dónde sale el disparo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Clasico,
    Cuna,
    Antiaereo,
}

pub const MODELOS: [Modelo; 3] = [Modelo::Clasico, Modelo::Cuna, Modelo::Antiaereo];

/// Las medidas de un modelo: por dónde pasa el eje de la torreta, y sus cañones cuando miran al frente.
struct Medidas {
    eje: f32,
    /// Lo que se separan los cañones del centro; con 0 solo hay uno. Su altura y de dónde a dónde van.
    lado: f32,
    alto: f32,
    desde: f32,
    hasta: f32,
    /// Lo que los sube cuando no apunta a nadie.
    reposo: f32,
    /// Desde el centro del cuerpo hasta cada lado, y hasta arriba, para recibir los disparos.
    medios: V3,
}

impl Modelo {
    /// Como se escribe en la configuración.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Clasico => "Clasico",
            Self::Cuna => "Cuña",
            Self::Antiaereo => "Antiaereo",
        }
    }

    /// Lo que mide de largo, en huecos.
    pub fn largo(self) -> f32 {
        2.0 * self.medidas().medios[2]
    }

    fn medidas(self) -> Medidas {
        match self {
            Self::Clasico => Medidas {
                eje: 0.08,
                lado: 0.0,
                alto: 0.48,
                desde: -0.1,
                hasta: -1.1,
                reposo: 0.06,
                medios: [0.45, 0.26, 0.6],
            },
            Self::Cuna => Medidas {
                eje: 0.1,
                lado: 0.28,
                alto: 0.45,
                desde: 0.1,
                hasta: -0.82,
                reposo: 0.0,
                medios: [0.5, 0.27, 0.62],
            },
            Self::Antiaereo => Medidas {
                eje: 0.08,
                lado: 0.225,
                alto: 0.62,
                desde: 0.0,
                hasta: -0.72,
                reposo: 0.52,
                medios: [0.46, 0.45, 0.58],
            },
        }
    }

    /// El centro de giro de los cañones, sin girar.
    fn eje(self) -> V3 {
        let suyas = self.medidas();
        al_centro([0.0, suyas.alto, suyas.eje])
    }
}

#[derive(Clone)]
pub struct Tanque {
    modelo: Modelo,
    /// Hacia dónde va el casco; 0 es hacia -z.
    rumbo: f32,
    /// Hacia dónde apuntan los cañones: el ángulo en horizontal y sobre el horizonte.
    torreta: f32,
    alza: f32,
    /// El cañón al que le toca disparar: 1 o -1.
    lado: f32,
}

/// Un ángulo, entre -PI y PI.
fn recortar(angulo: f32) -> f32 {
    (angulo + PI).rem_euclid(TAU) - PI
}

/// De un punto del modelo, que se apoya en y = 0, a uno alrededor del centro del cuerpo.
fn al_centro([x, y, z]: V3) -> V3 {
    [x * TAMANO, y * TAMANO - CENTRO, z * TAMANO]
}

impl Tanque {
    pub fn new(modelo: Modelo, rumbo: f32) -> Self {
        let rumbo = recortar(rumbo);
        Self {
            modelo,
            rumbo,
            torreta: rumbo,
            alza: modelo.medidas().reposo,
            lado: 1.0,
        }
    }

    /// Hacia dónde mira, sin contar lo que sube o baja.
    pub fn frente(&self) -> V3 {
        direccion(self.rumbo, 0.0)
    }

    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 1.0, 0.0], -self.rumbo)
    }

    /// Pone el casco hacia donde se mueve.
    pub fn girar(&mut self, [dx, dz]: [f32; 2], segundos: f32) {
        if dx.hypot(dz) > 0.2 * segundos {
            let falta = recortar(dx.atan2(-dz) - self.rumbo);
            let tope = GIRO * segundos;
            self.rumbo = recortar(self.rumbo + falta.clamp(-tope, tope));
        }
    }

    /// Gira la torreta hacia un punto, que va desde el centro del cuerpo, o hacia el frente si no hay
    /// ninguno. Devuelve si ya le apunta.
    pub fn apuntar(&mut self, blanco: Option<V3>, segundos: f32) -> bool {
        let hacia = blanco.map(|b| resta(b, self.giro().girar(self.modelo.eje())));
        let reposo = self.modelo.medidas().reposo;
        let (quiere, alza) = hacia.map_or((self.rumbo, reposo), |[x, y, z]| {
            (x.atan2(-z), y.atan2(x.hypot(z)))
        });
        let tope = GIRO_TORRETA * segundos;
        let falta = recortar(quiere - self.torreta);
        self.torreta = recortar(self.torreta + falta.clamp(-tope, tope));
        let sube = alza.clamp(BAJA, SUBE) - self.alza;
        self.alza += sube.clamp(-tope, tope);
        let desvio = recortar(quiere - self.torreta).abs() * alza.cos();
        blanco.is_some() && desvio < PUNTERIA && (alza - self.alza).abs() < PUNTERIA
    }

    pub fn otro_canon(&mut self) {
        self.lado = -self.lado;
    }

    /// Lleva un punto de la torreta, que ya ha girado con el casco, a donde está.
    pub fn con_la_torreta(&self, punto: V3) -> V3 {
        let eje = self.giro().girar(self.modelo.eje());
        let giro = Giro::new([0.0, 1.0, 0.0], self.rumbo - self.torreta);
        suma(eje, giro.girar(resta(punto, eje)))
    }

    /// Lleva un punto del modelo que se mueve con los cañones a donde está.
    fn con_los_canones(&self, punto: V3) -> V3 {
        let giro =
            Giro::new([1.0, 0.0, 0.0], self.alza).luego(Giro::new([0.0, 1.0, 0.0], -self.torreta));
        let eje = self.modelo.eje();
        suma(
            self.giro().girar(eje),
            giro.girar(resta(al_centro(punto), eje)),
        )
    }

    /// La boca del cañón al que le toca.
    pub fn boca(&self) -> V3 {
        let suyas = self.modelo.medidas();
        self.con_los_canones([suyas.lado * self.lado, suyas.alto, suyas.hasta])
    }

    #[cfg(test)]
    pub fn bocas(&self) -> [V3; 2] {
        let suyas = self.modelo.medidas();
        [suyas.lado, -suyas.lado].map(|x| self.con_los_canones([x, suyas.alto, suyas.hasta]))
    }

    /// Si algo que está en un punto, desde su centro, lo toca.
    pub fn toca(&self, punto: V3, margen: f32) -> bool {
        let suyo = Giro::new([0.0, 1.0, 0.0], self.rumbo).girar(punto);
        let medios = self.modelo.medidas().medios;
        let cabe = |i: usize| suyo[i].abs() < medios[i] + margen;
        cabe(0) && cabe(1) && cabe(2) && suyo[1] > -CENTRO - margen
    }

    /// Los triángulos de los cañones, de seis lados.
    pub fn canones(&self) -> Vec<[V3; 3]> {
        let Medidas {
            lado,
            alto,
            desde,
            hasta,
            ..
        } = self.modelo.medidas();
        let mut tubos = Vec::new();
        if lado == 0.0 {
            // Uno largo, con el freno en la boca.
            tubos.extend(tubo([0.0, alto], [desde, hasta + 0.16], [0.055, 0.045]));
            tubos.extend(tubo([0.0, alto], [hasta + 0.16, hasta], [0.075, 0.075]));
        } else {
            tubos.extend(tubo([lado, alto], [desde, hasta], [0.055, 0.04]));
            tubos.extend(tubo([-lado, alto], [desde, hasta], [0.055, 0.04]));
        }
        (tubos.iter())
            .flat_map(|poligono| abanico(&poligono.map_en(|p| self.con_los_canones(p))))
            .collect()
    }
}

trait MapEn {
    fn map_en(&self, f: impl Fn(V3) -> V3) -> Vec<V3>;
}

impl MapEn for Vec<V3> {
    fn map_en(&self, f: impl Fn(V3) -> V3) -> Vec<V3> {
        self.iter().map(|p| f(*p)).collect()
    }
}

/// Un trozo convexo entre dos tapas con los mismos puntos: sus lados, y las tapas al final. Todos
/// miran hacia fuera.
pub fn unir(a: Vec<V3>, b: Vec<V3>) -> Vec<Vec<V3>> {
    let n = a.len();
    let dentro = media(&[a.clone(), b.clone()].concat());
    let mut caras: Vec<_> = (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            vec![a[i], a[j], b[j], b[i]]
        })
        .collect();
    caras.extend([a, b]);
    for cara in &mut caras {
        let medio = media(cara);
        let normal = vectorial(resta(cara[0], medio), resta(cara[1], medio));
        if escalar(normal, resta(medio, dentro)) < 0.0 {
            cara.reverse();
        }
    }
    caras
}

/// Un tubo de seis lados a lo largo de z.
fn tubo([x, y]: [f32; 2], [desde, hasta]: [f32; 2], radios: [f32; 2]) -> Vec<Vec<V3>> {
    let anillo = |z: f32, radio: f32| -> Vec<V3> {
        (0..6)
            .map(|i| {
                let (s, c) = (i as f32 * FRAC_PI_3).sin_cos();
                [x + c * radio, y + s * radio, z]
            })
            .collect()
    };
    unir(anillo(desde, radios[0]), anillo(hasta, radios[1]))
}

/// Unos puntos vistos desde arriba, a una altura.
fn plano(puntos: &[[f32; 2]], y: f32) -> Vec<V3> {
    puntos.iter().map(|[x, z]| [*x, y, *z]).collect()
}

fn rect(x: f32, a: f32, b: f32) -> [[f32; 2]; 4] {
    [[-x, a], [x, a], [x, b], [-x, b]]
}

/// Un perfil visto de lado, con su altura y su fondo, de un lado a otro.
fn prisma(perfil: &[[f32; 2]], x0: f32, x1: f32) -> Vec<Vec<V3>> {
    let en = |x: f32| perfil.iter().map(|[y, z]| [x, *y, *z]).collect();
    unir(en(x0), en(x1))
}

/// Una placa: sus polígonos y hacia dónde mira.
type Placa = (Vec<Vec<V3>>, V3);

/// Las seis placas de un casco con el perfil de seis puntos, empezando por abajo y por delante.
fn con_casco(
    perfil: &[[f32; 2]; 6],
    ancho: f32,
    orugas: impl Fn(f32) -> Vec<Vec<V3>>,
    torreta: Vec<Vec<V3>>,
) -> Vec<Placa> {
    // Delante, los dos primeros; arriba, uno; detrás y debajo, tres; y las tapas de los lados.
    let mut frente = prisma(perfil, -ancho, ancho);
    let tapas = frente.split_off(6);
    let atras = frente.split_off(3);
    let arriba = frente.split_off(2);
    let lado = |signo: f32, tapa: &Vec<V3>| [orugas(signo), vec![tapa.clone()]].concat();
    vec![
        (frente, [0.0, 0.4, -0.9]),
        (lado(1.0, &tapas[1]), [0.9, 0.4, 0.0]),
        (atras, [0.0, 0.2, 0.9]),
        (lado(-1.0, &tapas[0]), [-0.9, 0.4, 0.0]),
        (arriba, [0.0, 0.9, 0.3]),
        (torreta, [0.0, 1.0, 0.0]),
    ]
}

/// Orugas largas a los lados, y una torreta con un cañón.
fn clasico() -> Vec<Placa> {
    let oruga = [
        [0.0, -0.45],
        [0.14, -0.66],
        [0.27, -0.6],
        [0.27, 0.6],
        [0.14, 0.66],
        [0.0, 0.45],
    ];
    let casco = [
        [0.1, -0.5],
        [0.24, -0.6],
        [0.36, -0.3],
        [0.36, 0.5],
        [0.24, 0.58],
        [0.1, 0.5],
    ];
    let torreta = unir(
        plano(
            &[
                [-0.18, -0.3],
                [0.18, -0.3],
                [0.31, -0.08],
                [0.27, 0.34],
                [-0.27, 0.34],
                [-0.31, -0.08],
            ],
            0.36,
        ),
        plano(
            &[
                [-0.12, -0.16],
                [0.12, -0.16],
                [0.2, -0.02],
                [0.18, 0.26],
                [-0.18, 0.26],
                [-0.2, -0.02],
            ],
            0.58,
        ),
    );
    let orugas = |lado: f32| prisma(&oruga, 0.27 * lado, 0.48 * lado);
    con_casco(&casco, 0.27, orugas, torreta)
}

/// Cuatro orugas sueltas, y una torreta alta con dos cañones.
fn antiaereo() -> Vec<Placa> {
    let casco = [
        [0.14, -0.5],
        [0.26, -0.54],
        [0.34, -0.3],
        [0.34, 0.4],
        [0.26, 0.54],
        [0.14, 0.5],
    ];
    let orugas = |lado: f32| {
        let una = |a: f32, b: f32| {
            let medio = (a + b) / 2.0;
            let perfil = [
                [0.0, a + 0.08],
                [0.0, b - 0.08],
                [0.26, medio + 0.1],
                [0.26, medio - 0.1],
            ];
            prisma(&perfil, 0.3 * lado, 0.5 * lado)
        };
        [una(-0.64, -0.12), una(0.12, 0.64)].concat()
    };
    let cuello = unir(
        plano(&rect(0.13, -0.05, 0.21), 0.34),
        plano(&rect(0.1, -0.02, 0.18), 0.5),
    );
    let cabeza = [
        [0.46, -0.1],
        [0.46, 0.26],
        [0.62, 0.38],
        [0.8, 0.22],
        [0.72, -0.12],
    ];
    let caja = [[0.5, -0.06], [0.5, 0.2], [0.7, 0.26], [0.72, -0.04]];
    let torreta = [
        cuello,
        prisma(&cabeza, -0.13, 0.13),
        prisma(&caja, 0.15, 0.3),
        prisma(&caja, -0.15, -0.3),
    ];
    con_casco(&casco, 0.29, orugas, torreta.concat())
}

/// Una cuña de una pieza, con las orugas a los lados.
fn cuna() -> Vec<Placa> {
    let mut casco = unir(
        plano(
            &[
                [-0.24, -0.72],
                [0.24, -0.72],
                [0.56, -0.1],
                [0.56, 0.52],
                [0.36, 0.62],
                [-0.36, 0.62],
                [-0.56, 0.52],
                [-0.56, -0.1],
            ],
            0.1,
        ),
        plano(
            &[
                [-0.12, -0.3],
                [0.12, -0.3],
                [0.3, 0.0],
                [0.32, 0.38],
                [0.22, 0.44],
                [-0.22, 0.44],
                [-0.32, 0.38],
                [-0.3, 0.0],
            ],
            0.38,
        ),
    );
    let oruga = |lado: f32| {
        let perfil = [[0.0, -0.3], [0.13, -0.42], [0.13, 0.56], [0.0, 0.46]];
        prisma(&perfil, 0.3 * lado, 0.46 * lado)
    };
    let torreta = unir(
        plano(&rect(0.24, -0.14, 0.34), 0.38),
        plano(&rect(0.15, 0.02, 0.28), 0.52),
    );
    // Los lados del casco van en orden: frente, los tres de la derecha, atrás y los de la izquierda.
    let (arriba, abajo) = (casco.pop(), casco.pop());
    let izquierda = casco.split_off(5);
    let mut atras = casco.split_off(4);
    let derecha = casco.split_off(1);
    atras.extend(abajo);
    vec![
        (casco, [0.0, 0.4, -0.9]),
        ([derecha, oruga(1.0)].concat(), [0.9, 0.4, 0.0]),
        (atras, [0.0, 0.2, 0.9]),
        ([izquierda, oruga(-1.0)].concat(), [-0.9, 0.4, 0.0]),
        (arriba.into_iter().collect(), [0.0, 0.9, 0.3]),
        (torreta, [0.0, 1.0, 0.0]),
    ]
}

/// El casco y la torreta de un modelo: seis placas.
pub fn forma(modelo: Modelo) -> Forma {
    let placas = match modelo {
        Modelo::Clasico => clasico(),
        Modelo::Cuna => cuna(),
        Modelo::Antiaereo => antiaereo(),
    };
    Forma::de_placas(
        (placas.into_iter())
            .map(|(poligonos, normal)| {
                let suyos = poligonos.iter().map(|p| p.map_en(al_centro)).collect();
                (suyos, unitario(normal))
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solido::Solido;

    #[test]
    fn tiene_seis_placas_y_se_apoya_en_el_suelo() {
        for modelo in MODELOS {
            let solido = Solido::new(forma(modelo), 1.0);
            assert_eq!(solido.total(), 6);
            assert!((solido.altura() - CENTRO).abs() < 1e-3, "{modelo:?}");
            // Todo él está donde le dan los disparos.
            let tanque = Tanque::new(modelo, 0.0);
            for v in solido.triangulos().flat_map(|t| t.esquinas) {
                assert!(tanque.toca(v, 0.03), "{modelo:?} {v:?}");
            }
        }
    }

    #[test]
    fn la_torreta_gira_aparte_hasta_apuntar_y_dispara_por_sus_canones() {
        for modelo in MODELOS {
            let mut t = Tanque::new(modelo, 0.0);
            let blanco = [5.0, 4.0, 1.0];
            assert!(!t.apuntar(Some(blanco), 0.1));
            assert!((0..60).any(|_| t.apuntar(Some(blanco), 0.02)));
            assert_eq!(t.rumbo, 0.0);
            // Las dos bocas están hacia el blanco, una a cada lado.
            let una = t.boca();
            t.otro_canon();
            let otra = t.boca();
            let medio = resta(media(&[una, otra]), modelo.eje());
            let hacia = unitario(resta(blanco, modelo.eje()));
            assert!(
                escalar(unitario(medio), hacia) > 0.99,
                "{medio:?} {hacia:?}"
            );
            assert!((largo(resta(una, otra)) - 2.0 * modelo.medidas().lado * TAMANO).abs() < 1e-3);
            // Justo encima no llega, y sin nadie vuelve al frente.
            assert!((0..200).all(|_| !t.apuntar(Some([0.0, 9.0, -0.3]), 0.02)));
            (0..200).for_each(|_| assert!(!t.apuntar(None, 0.02)));
            assert!(t.torreta.abs() < 1e-3 && (t.alza - modelo.medidas().reposo).abs() < 1e-3);
        }
    }

    #[test]
    fn le_dan_en_todo_el_casco_segun_hacia_donde_mire() {
        let mut t = Tanque::new(Modelo::Cuna, 0.0);
        assert!(t.toca([0.0, 0.0, -0.6], 0.0) && !t.toca([0.6, 0.0, 0.0], 0.0));
        (0..60).for_each(|_| t.girar([0.1, 0.0], 0.02));
        assert!(!t.toca([0.0, 0.0, -0.6], 0.0) && t.toca([0.6, 0.0, 0.0], 0.0));
    }
}
