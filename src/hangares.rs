//! Los dos hangares de la cubierta de una nave capital: de uno salen los cazas y los aerodeslizadores que reponen a los
//! eliminados, y del otro los mechas. Son macizos: por la puerta, que es un campo de energía, solo salen ellos.

use crate::casco::{Casco, Tono};
use crate::enemigos::Tipo;
use crate::flota::azar;
use crate::mates::*;
use crate::objetivos;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase {
    Naves,
    Mechas,
}

pub const CLASES: [Clase; 2] = [Clase::Naves, Clase::Mechas];

/// Los dibujos están hechos más altos: al ponerlos se aplastan.
const APLASTA: f32 = 0.55;
/// El ancho de la cubierta con el que miden lo que dicen, y lo menos que encogen en una más estrecha.
const ANCHO: f32 = 60.0;
const MENOR: f32 = 0.5;
/// Lo que se deja libre delante de la puerta y alrededor, y hasta la salida del jugador.
const DELANTE: f32 = 7.0;
const CALLE: f32 = 2.4;
const DE_LA_SALIDA: f32 = 9.0;
/// La altura de lo que queda de uno destruido.
pub const RUINA: f32 = 0.75;
/// Lo que se separa de la puerta quien sale, y desde dónde lo hace.
const FUERA: f32 = 4.5;
const DENTRO: f32 = 3.4;

/// Dónde está uno. La puerta mira a proa.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hangar {
    pub clase: Clase,
    pub sitio: [f32; 2],
    escala: f32,
}

/// Uno de los de una partida.
#[derive(Clone, Copy, Debug)]
pub struct Estado {
    pub hangar: Hangar,
    pub vida: usize,
    pub escudo: usize,
    /// Segundos desde el último impacto.
    pub tocado: f32,
}

impl Estado {
    pub fn en_pie(&self) -> bool {
        self.vida > 0
    }
}

/// Lo que brilla en una puerta, con su fuerza: una placa, con sus cuatro puntas y dónde caen en la mancha de luz, o
/// una línea con su grosor.
pub enum Brillo {
    Placa([V3; 4], [[f32; 2]; 4], f32),
    Linea([V3; 2], f32, f32),
}

type Perfil = Vec<[f32; 2]>;

const G0: Tono = Tono::Tinte([0.10, 0.11, 0.135]);
const G1: Tono = Tono::Tinte([0.165, 0.18, 0.215]);
const G2: Tono = Tono::Tinte([0.235, 0.255, 0.30]);
const G3: Tono = Tono::Tinte([0.315, 0.34, 0.39]);
const QUEMADO: Tono = Tono::Tinte([0.05, 0.048, 0.05]);

/// Un color, tirando a blanco.
fn claro(color: V3, cuanto: f32) -> V3 {
    color.map(|c| c + (1.0 - c) * cuanto)
}

fn entre(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Un perfil de ocho lados: lo que se cortan las esquinas de arriba y las de abajo.
fn ocho(w: f32, h: f32, [cx, cy]: [f32; 2], [fx, fy]: [f32; 2]) -> Perfil {
    vec![
        [-w + fx, 0.0],
        [-w, fy],
        [-w, h - cy],
        [-w + cx, h],
        [w - cx, h],
        [w, h - cy],
        [w, fy],
        [w - fx, 0.0],
    ]
}

fn en_z(p: &[[f32; 2]], z: f32) -> Vec<V3> {
    p.iter().map(|[x, y]| [*x, *y, z]).collect()
}

impl Hangar {
    /// Lo que mide a cada lado, a lo ancho y a lo largo, y de alto, antes de aplastarlo.
    fn mide(&self) -> V3 {
        match self.clase {
            Clase::Naves => [5.2, 8.0, 6.0],
            // Más estrecho, un 40 % menos de largo y un 30 % más alto.
            Clase::Mechas => [4.3, 4.8, 7.8],
        }
    }

    fn marco(&self) -> Marco {
        let k = self.escala;
        Marco {
            o: [self.sitio[0], 0.0, self.sitio[1]],
            e: [[k, 0.0, 0.0], [0.0, APLASTA * k, 0.0], [0.0, 0.0, k]],
        }
    }

    /// Lo alto que es.
    pub fn alto(&self) -> f32 {
        self.mide()[2] * APLASTA * self.escala
    }

    /// Su centro, y lo que mide desde él hacia cada lado.
    pub fn bulto(&self) -> [V3; 2] {
        let ([w, l, _], k, alto) = (self.mide(), self.escala, self.alto());
        let [x, z] = self.sitio;
        [[x, alto / 2.0, z], [1.12 * w * k, alto / 2.0, l * k]]
    }

    /// Lo lejos que queda de un punto por fuera.
    pub fn lejos(&self, punto: V3) -> f32 {
        let [centro, medios] = self.bulto();
        let d = resta(punto, centro);
        largo([0, 1, 2].map(|i| (d[i].abs() - medios[i]).max(0.0)))
    }

    /// Lo que ocupa, de una esquina a otra.
    pub fn rectangulo(&self) -> [[f32; 2]; 2] {
        let ([w, l, _], k) = (self.mide(), self.escala);
        let [x, z] = self.sitio;
        [
            [x - 1.3 * w * k, z - (l + 1.5) * k],
            [x + 1.3 * w * k, z + l * k],
        ]
    }

    /// Eso, con lo que queda libre delante para salir.
    pub fn con_su_salida(&self) -> [[f32; 2]; 2] {
        let [[x, z], max] = self.rectangulo();
        [[x, z - DELANTE * self.escala.max(0.8)], max]
    }

    /// La altura a la que llega en un punto de la cubierta.
    pub fn altura(&self, [x, z]: [f32; 2]) -> f32 {
        let ([w, l, h], k) = (self.mide(), self.escala);
        let (a, z) = ((x - self.sitio[0]).abs() / k, (z - self.sitio[1]) / k);
        let mut alto = 0.0f32;
        if (-l..=l).contains(&z) {
            // El cuerpo, con las esquinas cortadas, que se estrecha y baja hacia atrás.
            let baja = (z - 0.25 * l) / (0.75 * l);
            let (medio, cima) = if z < 0.25 * l {
                (w * entre(1.0, 1.12, (z + l) / 1.1), 1.04 * h)
            } else {
                (w * entre(1.12, 0.92, baja), h * entre(1.04, 0.6, baja))
            };
            let corta = (a - (medio - 2.0)).max(0.0) / 2.0;
            if a <= medio {
                alto = cima - 1.6 * corta;
            }
            // Lo de encima.
            let cae = (z - 0.2 * l) / (0.42 * l);
            if a <= 0.9 * w * entre(1.0, 0.7, cae) && z < 0.62 * l {
                alto = alto.max(entre(h + 0.75, 0.82 * h, cae));
            }
        }
        if (w..=1.28 * w).contains(&a) && (-l - 1.2..=0.95 * l).contains(&z) {
            // Las defensas de los lados.
            let lomo = match z {
                z if z < 0.8 - l => entre(0.34, 0.52, (z + l + 1.2) / 2.0),
                z if z < 0.55 * l => entre(0.52, 0.46, (z + l - 0.8) / (1.55 * l - 0.8)),
                _ => entre(0.46, 0.3, (z - 0.55 * l) / (0.4 * l)),
            };
            alto = alto.max(0.9 * lomo * h);
        }
        alto * APLASTA * k
    }

    /// De dónde a dónde va quien sale: el centro de los que vuelan, y los pies de los que andan.
    pub fn salida(&self) -> [V3; 2] {
        let ([_, l, _], k) = (self.mide(), self.escala);
        let [x, z] = self.sitio;
        let puerta = z - l * k;
        let [dentro, fuera] = match self.clase {
            Clase::Naves => [1.4 * k, 2.6],
            Clase::Mechas => [0.0; 2],
        };
        [[x, dentro, puerta + DENTRO * k], [x, fuera, puerta - FUERA]]
    }

    /// Si de él sale un tipo de enemigo.
    pub fn saca(&self, tipo: Tipo) -> bool {
        match self.clase {
            Clase::Naves => matches!(tipo, Tipo::Caza | Tipo::Aerodeslizador),
            Clase::Mechas => tipo.es_mecha(),
        }
    }

    /// El hueco de la puerta: ocupa cuatro quintas partes de la pared.
    fn puerta(&self) -> Perfil {
        let [w, _, h] = self.mide();
        ocho(w * 0.92, h * 0.90, [1.45, 1.05], [0.9, 0.65])
    }

    /// El campo de energía: el halo del marco, el velo con sus líneas y lo que alumbra en la cubierta.
    pub fn brillos(&self) -> Vec<Brillo> {
        let (m, p, [w, l, h]) = (self.marco(), self.puerta(), self.mide());
        let (medio, alto, k) = (0.92 * w, 0.90 * h, self.escala);
        let mut todos = Vec::new();
        let borde = crecido(&p, 0.09);
        for i in 0..8 {
            let puntas = [borde[i], borde[(i + 1) % 8]].map(|[x, y]| m.en([x, y, 0.2 - l]));
            todos.push(Brillo::Linea(puntas, 0.6 * k, 0.9));
        }
        for i in 1..7 {
            let t = |i: usize| m.en([p[i][0], p[i][1], 0.5 - l]);
            let puntas = [t(0), t(i), t(i + 1), t(i + 1)];
            todos.push(Brillo::Placa(puntas, [[0.0; 2]; 4], 0.09));
        }
        const LINEAS: usize = 9;
        for i in 0..LINEAS {
            let y = alto * (i as f32 + 0.5) / LINEAS as f32;
            // Lo que se mete por las esquinas cortadas.
            let arriba = 1.45 * (y - (alto - 1.05)).max(0.0) / 1.05;
            let abajo = 0.9 * (0.65 - y).max(0.0) / 0.65;
            let x = medio - arriba.max(abajo);
            let puntas = [-x, x].map(|x| m.en([x, y, 0.5 - l]));
            todos.push(Brillo::Linea(puntas, 0.045 * k, 0.35));
        }
        let suelo = |x: f32, z: f32| m.en([x * 1.25 * medio, 0.07, z - l]);
        todos.push(Brillo::Placa(
            [
                suelo(-1.0, 0.0),
                suelo(1.0, 0.0),
                suelo(1.0, -5.5),
                suelo(-1.0, -5.5),
            ],
            [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]],
            0.55,
        ));
        todos
    }
}

/// El de la puerta, algo mayor: lo mismo hacia los lados que hacia arriba, ya aplastado.
fn crecido(boca: &[[f32; 2]], cuanto: f32) -> Perfil {
    let mayor = |i: usize| boca.iter().map(|p| p[i]).fold(0.0, f32::max);
    let [ancho, alto] = [mayor(0), mayor(1)];
    let nuevo = |[x, y]: &[f32; 2]| {
        let y = y + cuanto / APLASTA * (y / alto);
        [x * (1.0 + cuanto / ancho), y]
    };
    boca.iter().map(nuevo).collect()
}

/// Los de una cubierta, uno a cada lado, lejos de los puntos estratégicos y de la salida. Los mismos siempre en cada
/// nave.
pub fn de_la_cubierta(
    nave: usize,
    [ancho, largo]: [f32; 2],
    puntos: &[[f32; 2]],
    salida: [f32; 2],
) -> Vec<Hangar> {
    let mut puestos: Vec<Hangar> = Vec::new();
    for (i, clase) in CLASES.into_iter().enumerate() {
        let elegido = (0..800).find_map(|intento| {
            let n = |j: usize| azar(4021 + 10 * nave + i, intento * 2 + j);
            // Uno en la mitad de proa y otro en la de popa; si no cabe, donde sea.
            let tramo = match (intento < 400, clase) {
                (false, _) => [0.1, 0.92],
                (_, Clase::Naves) => [0.24, 0.46],
                (_, Clase::Mechas) => [0.54, 0.78],
            };
            let lado = match intento < 400 {
                true => {
                    0.5 * n(0)
                        + if (nave + i).is_multiple_of(2) {
                            0.0
                        } else {
                            0.5
                        }
                }
                false => n(0),
            };
            let hangar = Hangar {
                clase,
                sitio: [
                    (ancho * lado).round(),
                    (largo * entre(tramo[0], tramo[1], n(1))).round(),
                ],
                escala: (ancho / ANCHO).clamp(MENOR, 1.0),
            };
            let [min, max] = hangar.con_su_salida();
            let cabe = min[0] >= CALLE.min(ancho / 20.0)
                && min[1] >= 0.5
                && max[0] <= ancho - CALLE.min(ancho / 20.0)
                && max[1] <= largo - 0.5;
            let lejos =
                |[x, z]: [f32; 2]| (x - x.clamp(min[0], max[0])).hypot(z - z.clamp(min[1], max[1]));
            let vale = cabe
                && lejos(salida) > DE_LA_SALIDA
                && (puntos.iter()).all(|p| lejos(*p) > objetivos::RADIO + CALLE)
                && puestos.iter().all(|p| {
                    let [a, b] = p.con_su_salida();
                    (0..2).any(|i| a[i] - max[i] > CALLE || min[i] - b[i] > CALLE)
                });
            vale.then_some(hangar)
        });
        puestos.extend(elegido);
    }
    puestos
}

impl Casco {
    /// Un cuerpo por secciones: dónde está cada una y su perfil; el tono de las paredes y el de lo que mira hacia
    /// arriba, los filos que se marcan, y si se cierra por delante.
    fn secciones(
        &mut self,
        m: &Marco,
        s: &[(f32, Perfil)],
        tonos: [Tono; 2],
        filos: &[usize],
        cerrado: bool,
    ) {
        let medio = |p: &Perfil, eje: usize| p.iter().map(|q| q[eje]).sum::<f32>() / p.len() as f32;
        for par in s.windows(2) {
            let ((z0, a), (z1, b)) = (&par[0], &par[1]);
            let (fa, fb) = (en_z(a, *z0), en_z(b, *z1));
            let dentro = [
                (medio(a, 0) + medio(b, 0)) / 2.0,
                (medio(a, 1) + medio(b, 1)) / 2.0,
                (z0 + z1) / 2.0,
            ];
            for i in 0..a.len() {
                let j = (i + 1) % a.len();
                let techo = (a[j][1] - a[i][1]).abs() < (a[j][0] - a[i][0]).abs();
                let tono = tonos[techo as usize];
                self.plana(m, &[fa[i], fa[j], fb[j]], tono, dentro, false);
                self.plana(m, &[fa[i], fb[j], fb[i]], tono, dentro, false);
                if filos.contains(&i) {
                    self.filos.push([m.en(fa[i]), m.en(fb[i])]);
                }
            }
        }
        let tapas = [(&s[0], 1.0), (&s[s.len() - 1], -1.0)];
        for ((z, p), hacia) in tapas.into_iter().skip(!cerrado as usize) {
            let dentro = [medio(p, 0), medio(p, 1), z + hacia];
            self.plana(m, &en_z(p, *z), tonos[0], dentro, false);
        }
    }

    /// Un anillo entre dos perfiles, cada uno a su distancia, visto desde delante.
    fn anillo(&mut self, m: &Marco, (a, z0): (&Perfil, f32), (b, z1): (&Perfil, f32), tono: Tono) {
        let (fa, fb) = (en_z(a, z0), en_z(b, z1));
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            let detras = [0.0, 2.0, z0.max(z1) + 60.0];
            self.plana(m, &[fa[i], fa[j], fb[j], fb[i]], tono, detras, false);
        }
    }

    /// Una caja entre dos esquinas.
    fn bloque(&mut self, m: &Marco, a: V3, b: V3, tono: Tono) {
        let centro = por(suma(a, b), 0.5);
        for e in 0..3 {
            let (u, v) = ((e + 1) % 3, (e + 2) % 3);
            for l in [a[e], b[e]] {
                let p = |x: f32, y: f32| {
                    let mut q = [0.0; 3];
                    (q[e], q[u], q[v]) = (l, x, y);
                    q
                };
                let cara = [p(a[u], a[v]), p(b[u], a[v]), p(b[u], b[v]), p(a[u], b[v])];
                self.plana(m, &cara, tono, centro, false);
            }
        }
    }

    /// Una placa de luz: su centro y lo que mide a cada lado.
    fn tira(&mut self, m: &Marco, c: V3, medio: V3, color: V3) {
        self.bloque(m, resta(c, medio), suma(c, medio), Tono::Luz(color));
    }

    /// Placas y cajas pequeñas sobre un rectángulo: una esquina, sus dos lados y hacia dónde sobresalen.
    fn detalle(
        &mut self,
        m: &Marco,
        [o, u, v, n]: [V3; 4],
        cuantas: usize,
        semilla: usize,
        alto: f32,
    ) {
        let (lu, lv) = (largo(u), largo(v));
        let (eu, ev, en) = (unitario(u), unitario(v), unitario(n));
        for i in 0..cuantas {
            let r = |k: usize| azar(9000 + semilla, i * 7 + k);
            let (a, b) = match r(0) > 0.5 {
                true => (0.35 + 1.1 * r(1), 0.12 + 0.18 * r(2)),
                false => (0.2 + 0.45 * r(1), 0.2 + 0.45 * r(2)),
            };
            let (a, b) = (a.min(lu * 0.45), b.min(lv * 0.45));
            let (x, y) = (a / 2.0 + r(3) * (lu - a), b / 2.0 + r(4) * (lv - b));
            let suyo = Marco {
                o: m.en(suma(o, suma(por(eu, x), por(ev, y)))),
                e: [eu, en, ev].map(|e| m.hacia(e)),
            };
            let tono = [G0, G1, G2, G3][(r(6) * 3.99) as usize];
            self.bloque(
                &suyo,
                [-a / 2.0, -0.1, -b / 2.0],
                [a / 2.0, alto * (0.3 + 0.7 * r(5)), b / 2.0],
                tono,
            );
        }
    }

    /// La puerta: el marco en escalones, el neón y lo que se ve dentro a través del campo.
    fn puerta(&mut self, m: &Marco, pared: &Perfil, boca: &Perfil, z: f32, fondo: f32, color: V3) {
        let mayor = |i: usize| boca.iter().map(|p| p[i]).fold(0.0, f32::max);
        let [ancho, alto] = [mayor(0), mayor(1)];
        let (fuera, dentro) = (crecido(boca, 0.30), crecido(boca, 0.16));
        let hondo = z + 0.35;
        self.anillo(m, (pared, z), (&fuera, z), G2);
        self.anillo(m, (&fuera, z), (&fuera, hondo), G0);
        self.anillo(m, (&fuera, hondo), (&dentro, hondo), G1);
        let neon = Tono::Luz(claro(color, 0.35));
        self.anillo(m, (&dentro, z + 0.33), (boca, z + 0.33), neon);
        let filo = Tono::Luz(por(color, 0.8));
        self.anillo(m, (boca, z + 0.33), (boca, z + 0.7), filo);
        // Las paredes de dentro, con costillas de luz. El último lado es el suelo.
        let zf = z + fondo;
        for i in 0..boca.len() - 1 {
            let (p, q) = (boca[i], boca[i + 1]);
            let mut cara = |a: [f32; 2], b: [f32; 2], [z0, z1]: [f32; 2], tono: Tono| {
                let cara = [[a, b], [b, a]].concat();
                let zs = [z0, z0, z1, z1];
                let mut cara: Vec<V3> = (cara.iter().zip(zs))
                    .map(|([x, y], z)| m.en([*x, *y, z]))
                    .collect();
                // Se ven desde dentro.
                let medio = m.en([0.0, alto * 0.45, (z0 + z1) / 2.0]);
                let mira = vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0]));
                if escalar(mira, resta(medio, cara[0])) < 0.0 {
                    cara.reverse();
                }
                self.caras.push((cara, tono));
            };
            cara(p, q, [z + 0.7, zf], G0);
            const PASO: f32 = 1.7;
            for r in 0..((fondo - 1.0) / PASO) as usize {
                let zz = z + 1.4 + r as f32 * PASO;
                let [a, b] = [p, q].map(|p| p.map(|n| n * 0.965));
                cara(a, b, [zz, zz + 0.5], G2);
                let en = |t: f32| [0, 1].map(|i| (p[i] + (q[i] - p[i]) * t) * 0.955);
                let luz = Tono::Luz(claro(color, 0.55));
                cara(en(0.18), en(0.82), [zz + 0.18, zz + 0.32], luz);
            }
        }
        // El suelo, pulido, con los reflejos del neón.
        let pie = boca[boca.len() - 1][0];
        let mut suelo = |[x0, x1]: [f32; 2], [z0, z1]: [f32; 2], y: f32, tono: V3| {
            let cara = [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]];
            self.plana(m, &cara, Tono::Tinte(tono), [0.0, -5.0, z0], false);
        };
        suelo([-pie, pie], [z + 0.1, zf], 0.05, [0.085, 0.09, 0.11]);
        for s in [-1.0f32, 1.0] {
            let x = [0.80, 0.86].map(|n| s * n * pie);
            suelo(x, [z + 0.6, zf - 0.4], 0.09, por(color, 0.42));
        }
        for i in 0..4 {
            let zz = z + 1.3 + i as f32 * (fondo - 2.0) / 4.0;
            let x = [-0.62, 0.62].map(|n| n * pie);
            suelo(x, [zz, zz + 0.07], 0.09, [0.17, 0.18, 0.21]);
        }
        // Al fondo, dos galerías con luces.
        let detras = [0.0, 1.0, zf + 9.0];
        let oscuro = Tono::Tinte([0.06, 0.065, 0.08]);
        self.plana(m, &en_z(boca, zf), oscuro, detras, false);
        for (y, t) in [(0.34 * alto, 0.24), (0.62 * alto, 0.2)] {
            for x in [-4.0, -2.0, -1.0, 1.0, 2.0, 4.0].map(|n: f32| n * ancho * 0.17) {
                let centro = [x, y + t / 2.0, zf - 0.05];
                self.tira(m, centro, [0.28, t / 2.0, 0.02], [1.0, 0.78, 0.6]);
            }
            let [a, b] = [-0.8 * ancho, 0.8 * ancho];
            self.bloque(m, [a, y - 0.16, zf - 0.5], [b, y - 0.04, zf], G2);
        }
    }

    /// Un hangar entero, con el color de su puerta: una proa blindada, con la visera avanzada y dos defensas a los
    /// lados. De lejos sobran los detalles.
    pub fn hangar(&mut self, hangar: &Hangar, color: V3, detalles: bool) {
        let (m, [w, l, h]) = (&hangar.marco(), hangar.mide());
        let semilla = 400 + 50 * (hangar.clase == Clase::Mechas) as usize;
        let cuantas = |n: usize| if detalles { n } else { 0 };
        let nada = [0.02; 2];
        let luz = claro(color, 0.27);
        let pared = ocho(w, h, [1.5, 1.1], nada);
        self.puerta(m, &pared, &hangar.puerta(), -l, 1.22 * l, color);
        let cuerpo = ocho(w * 1.12, h * 1.04, [2.0, 1.6], nada);
        let popa = ocho(w * 0.92, h * 0.60, [1.7, 1.2], nada);
        let secciones = [
            (-l, pared),
            (1.1 - l, cuerpo.clone()),
            (0.25 * l, cuerpo),
            (l, popa),
        ];
        self.secciones(m, &secciones, [G1, G2], &[2, 3, 4, 5], false);
        let ala = |x: f32, y0: f32, y1: f32| {
            let hombro = y1 - 0.1;
            vec![
                [-x, y0],
                [-x, hombro],
                [1.4 - x, y1],
                [x - 1.4, y1],
                [x, hombro],
                [x, y0],
            ]
        };
        let visera = [
            (-l - 1.5, ala(w * 0.62, h + 0.02, h + 0.22)),
            (0.6 - l, ala(w * 0.98, h - 0.02, h + 0.75)),
            (l * 0.2, ala(w * 0.86, h - 0.02, h + 0.75)),
            (l * 0.62, ala(w * 0.6, h * 0.7, h * 0.82)),
        ];
        self.secciones(m, &visera, [G2, G3], &[2, 3], true);
        let encima = [
            [-w * 0.55, h + 0.75, 1.2 - l],
            [w * 1.1, 0.0, 0.0],
            [0.0, 0.0, l],
            [0.0, 1.0, 0.0],
        ];
        self.detalle(m, encima, cuantas(60), semilla, 0.28);
        // La trasera.
        let detras = [
            [-w * 0.6, 0.3, l],
            [w * 1.2, 0.0, 0.0],
            [0.0, h * 0.27, 0.0],
            [0.0, 0.0, 1.0],
        ];
        self.detalle(m, detras, cuantas(40), semilla + 30, 0.22);
        self.tira(m, [0.0, h * 0.41, l + 0.04], [w * 0.48, 0.1, 0.03], luz);
        for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let lado = |x0: f32, x1: f32, y: f32| {
                let [a, b] = [s * x0 * w, s * x1 * w];
                vec![[a, 0.0], [a, y * h], [b, y * h * 0.8], [b, 0.0]]
            };
            let defensa = [
                (-l - 1.2, lado(0.98, 1.06, 0.34)),
                (0.8 - l, lado(1.0, 1.30, 0.52)),
                (l * 0.55, lado(1.0, 1.27, 0.46)),
                (l * 0.95, lado(0.8, 1.02, 0.3)),
            ];
            self.secciones(m, &defensa, [G2, G3], &[1, 2], true);
            let encima = [
                [s * w * 1.13, h * 0.50, 1.4 - l],
                [0.0, 0.0, l * 1.1],
                [0.0, h * 0.28, 0.0],
                [s, 0.0, 0.0],
            ];
            self.detalle(m, encima, cuantas(46), semilla + 3 + i, 0.22);
            let centro = [s * w * 1.285, h * 0.24, -l * 0.15];
            self.tira(m, centro, [0.03, 0.11, l * 0.55], luz);
        }
    }

    /// Lo que queda de uno destruido: el arranque de las paredes, roto y quemado, y escombros.
    pub fn ruina(&mut self, hangar: &Hangar) {
        let (m, [w, l, _]) = (&hangar.marco(), hangar.mide());
        let semilla = 700 + hangar.clase as usize;
        let (medio, hondo) = (1.1 * w, 0.95 * l);
        self.bloque(m, [-medio, 0.0, -hondo], [medio, 0.12, hondo], QUEMADO);
        let mut n = 0;
        let mut trozo = |s: &mut Self, a: [f32; 2], b: [f32; 2], alto: f32| {
            n += 1;
            let sube = alto * (0.25 + 0.75 * azar(semilla, n));
            let tono = [QUEMADO, G0, G1][n % 3];
            s.bloque(m, [a[0], 0.0, a[1]], [b[0], sube, b[1]], tono);
        };
        const PASO: f32 = 0.8;
        for i in 0..(2.0 * hondo / PASO) as usize {
            let z = i as f32 * PASO - hondo;
            for s in [-1.0f32, 1.0] {
                let [a, b] = [s * (medio - 0.5), s * medio];
                trozo(self, [a.min(b), z], [a.max(b), z + PASO], 2.4);
            }
        }
        for i in 0..(2.0 * medio / PASO) as usize {
            let x = i as f32 * PASO - medio;
            trozo(self, [x, hondo - 0.5], [x + PASO, hondo], 2.8);
        }
        let escombros = [
            [-medio, 0.1, -hondo],
            [2.0 * medio, 0.0, 0.0],
            [0.0, 0.0, 2.0 * hondo],
            [0.0, 1.0, 0.0],
        ];
        self.detalle(m, escombros, 70, semilla + 5, 1.6);
        // Lo que sigue ardiendo.
        for i in 0..12 {
            let r = |k: usize| azar(semilla + 9, i * 3 + k) * 2.0 - 1.0;
            let centro = [0.85 * medio * r(0), 0.16, 0.85 * hondo * r(1)];
            self.tira(m, centro, [0.12, 0.06, 0.25], [1.0, 0.36, 0.08]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::CAPITALES;
    use crate::config::Config;
    use crate::tablero::Tablero;

    #[test]
    fn hay_uno_de_cada_en_todas_las_cubiertas_y_caben_quienes_salen() {
        for capital in CAPITALES {
            for (columnas, filas) in [(20, 80), (30, 120), (60, 240)] {
                let config = Config {
                    columnas,
                    filas,
                    capital,
                    ..Config::default()
                };
                let t = Tablero::new(&config, Some("")).unwrap();
                eprintln!("{capital:?} {columnas} {:?}", t.hangares);
                assert_eq!(t.hangares.len(), 2, "{capital:?} {columnas}");
                assert!(!t.aislados());
                for (i, h) in t.hangares.iter().enumerate() {
                    assert_eq!(h.clase, CLASES[i]);
                    let [x, z] = h.sitio;
                    // Macizo por dentro, y libre por encima y delante.
                    assert_eq!(t.hangar_en([x, 0.5, z]), Some(i));
                    assert!(t.choca([x, 0.9 * h.alto(), z]));
                    assert!(!t.choca([x, h.alto() * 1.3, z]));
                    let [dentro, fuera] = h.salida();
                    assert!(t.choca(suma(dentro, [0.0, 0.3, 0.0])));
                    assert_eq!(t.tope([fuera[0], fuera[2]], 0.5), 0.0);
                    assert!((t.puntos.iter()).all(|[a, b]| h.lejos([*a, 1.0, *b]) > 3.0));
                }
                // El de los mechas es más estrecho, un 40 % menos largo y un 30 % más alto.
                let [a, b] = [0, 1].map(|i| t.hangares[i]);
                assert!((b.alto() / a.alto() - 1.3).abs() < 1e-3);
                let [[_, ma], [_, mb]] = [a, b].map(|h| h.bulto());
                assert!((mb[2] / ma[2] - 0.6).abs() < 1e-3 && mb[0] < ma[0]);
            }
        }
        // Con el laberinto no hay sitio, y se pueden quitar.
        for config in [
            Config::default().con_mapa(),
            Config {
                hangares: false,
                ..Config::default()
            },
        ] {
            assert!(Tablero::new(&config, Some("")).unwrap().hangares.is_empty());
        }
    }

    #[test]
    fn la_puerta_ocupa_cuatro_quintas_partes_de_la_pared() {
        for clase in CLASES {
            let h = Hangar {
                clase,
                sitio: [0.0; 2],
                escala: 1.0,
            };
            let area = |p: &Perfil| {
                let n = p.len();
                let cruz = |i: usize| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1];
                (0..n).map(cruz).sum::<f32>().abs() / 2.0
            };
            let [w, _, alto] = h.mide();
            let parte = area(&h.puerta()) / area(&ocho(w, alto, [1.5, 1.1], [0.02; 2]));
            assert!((0.78..0.86).contains(&parte), "{parte}");
        }
    }
}
