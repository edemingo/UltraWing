//! Las piezas del mecha ligero: patas de pájaro, el cuerpo como un huevo con morro, dos brazos con cañones y uno
//! largo en el techo. Aquí +z es hacia delante, al revés que en el juego: se les da la vuelta al ponerlas en su hueso.

use super::piezas::*;
use crate::mates::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

/// Las placas: lo que pierde con los impactos.
const FRENTE: usize = 0;
const DERECHA: usize = 1;
const IZQUIERDA: usize = 2;
const ATRAS: usize = 3;

/// Las articulaciones, de pie y sin doblar: la cadera, la rodilla y el tobillo de la derecha.
const CADERA: V3 = [0.215, 1.007, -0.06];
const RODILLA: V3 = [0.245, 0.7526, -0.245];
const TOBILLO: V3 = [0.245, 0.1325, 0.085];
/// Lo que se alargan las patas, y lo que se encogen el cuerpo y los brazos, de como están dibujados.
const ALARGA: f32 = 1.06;
const ENCOGE: [f32; 2] = [0.98, 0.97];
/// Donde se encoge el cuerpo, y lo que sube por las patas.
const MEDIO: [f32; 2] = [0.97, -0.05];
const SUBE: f32 = 0.0582;
/// Lo que se alarga el cañón del techo.
const LARGO: f32 = 1.25;
/// Dos caras que se doblan menos que esto parecen una sola: no llevan arista.
const LISO: f32 = 0.86;

/// Los largos de los huesos de una pata, del tobillo a la suela, y lo que se separan del centro la cadera y el pie.
pub const PATA: [f32; 2] = [0.316, 0.7025];
pub const SUELA: f32 = 0.143;
pub const LADOS: [f32; 2] = [CADERA[0], TOBILLO[0]];
/// Desde el centro de la cadera: el hombro, el codo desde él, los ejes del cañón y de la antena, y las toberas.
pub const HOMBRO: V3 = en_el_torso([0.355, 1.05, 0.05]);
pub const CODO: V3 = resta_fija(en_el_torso([0.42, 0.875, 0.02]), HOMBRO);
pub const EJE_DEL_CANON: V3 = en_el_torso([0.0, 1.665, -0.36]);
pub const BASE_DE_ANTENA: V3 = en_el_torso([0.09, 1.36, 0.13]);
pub const TOBERA: V3 = en_el_torso([0.265, 1.415, -0.68]);
/// La boca del cañón, desde su eje.
pub const BOCA: f32 = -1.482;

const fn resta_fija(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Un punto del cuerpo como está dibujado, desde el centro de la cadera y mirando hacia -z.
const fn en_el_torso([x, y, z]: V3) -> V3 {
    let y = MEDIO[0] + (y - MEDIO[0]) * ENCOGE[1] + SUBE;
    let z = MEDIO[1] + (z - MEDIO[1]) * ENCOGE[1];
    [x * ENCOGE[0], y - CADERA[1], CADERA[2] - z]
}

/// Un corte: su centro, medio ancho, y medio alto o medio fondo a cada lado. `cuadra` va de 2, redondo, en adelante.
struct Corte {
    en: V3,
    ancho: V3,
    mas: V3,
    menos: V3,
    cuadra: f32,
}

/// Uno a lo largo de z: dónde está, medio ancho, lo que sube, lo que baja y a qué altura.
fn de_frente(x: f32, [z, ancho, sube, baja, y]: [f32; 5], cuadra: f32) -> Corte {
    Corte {
        en: [x, y, z],
        ancho: [ancho, 0.0, 0.0],
        mas: [0.0, sube, 0.0],
        menos: [0.0, baja, 0.0],
        cuadra,
    }
}

/// Uno a lo alto: la altura, dónde acaba por delante y por detrás, y medio ancho.
fn de_canto(x: f32, [y, delante, detras, ancho]: [f32; 4], cuadra: f32) -> Corte {
    let fondo = [0.0, 0.0, (delante - detras) / 2.0];
    Corte {
        en: [x, y, (delante + detras) / 2.0],
        ancho: [ancho, 0.0, 0.0],
        mas: fondo,
        menos: fondo,
        cuadra,
    }
}

/// El ángulo de cada lado, con uno arriba del todo.
fn angulo(i: usize, lados: usize) -> f32 {
    TAU * (i as f32 + 0.5) / lados as f32
}

impl Corte {
    fn punto(&self, angulo: f32) -> V3 {
        let (s, c) = angulo.sin_cos();
        let f = |n: f32| n.abs().powf(2.0 / self.cuadra).copysign(n);
        let lado = if s >= 0.0 { self.mas } else { self.menos };
        suma(self.en, suma(por(self.ancho, f(c)), por(lado, f(s))))
    }

    fn borde(&self, lados: usize) -> Vec<V3> {
        (0..lados).map(|i| self.punto(angulo(i, lados))).collect()
    }
}

/// Una cara, y en qué tramo y a qué ángulo está. Las tapas, en ninguno.
type Cara = (Option<(usize, f32)>, Vec<V3>);

/// Un trozo redondeado que pasa por unos cortes. De cada cara dice su tramo y su ángulo, que son nada en las tapas.
fn piel(cortes: &[Corte], lados: usize) -> Vec<Cara> {
    let mut caras = Vec::new();
    for (tramo, par) in cortes.windows(2).enumerate() {
        let mut suyas = unir(par[0].borde(lados), par[1].borde(lados));
        let (fin, principio) = (suyas.pop(), suyas.pop());
        for (i, cara) in suyas.into_iter().enumerate() {
            caras.push((Some((tramo, TAU * (i as f32 + 1.0) / lados as f32)), cara));
        }
        if tramo == 0 {
            caras.extend(principio.map(|c| (None, c)));
        }
        if tramo + 2 == cortes.len() {
            caras.extend(fin.map(|c| (None, c)));
        }
    }
    caras
}

fn entera(cortes: &[Corte], lados: usize) -> Poligonos {
    piel(cortes, lados).into_iter().map(|(_, c)| c).collect()
}

/// Un cilindro de un punto a otro, con un radio en cada uno.
fn cilindro(a: V3, b: V3, [r0, r1]: [f32; 2], lados: usize) -> Poligonos {
    let d = unitario(resta(b, a));
    let otro = if d[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unitario(vectorial(d, otro));
    let v = vectorial(u, d);
    let corte = |en: V3, r: f32| Corte {
        en,
        ancho: por(u, r),
        mas: por(v, r),
        menos: por(v, r),
        cuadra: 2.0,
    };
    entera(&[corte(a, r0), corte(b, r1)], lados)
}

/// Un botón pegado a una superficie: dónde, hacia dónde mira, y lo que sobresale.
fn boton(en: V3, mira: V3, radio: f32, sale: f32, lados: usize) -> Poligonos {
    let mira = unitario(mira);
    let [dentro, fuera] = [-0.02, sale].map(|n| suma(en, por(mira, n)));
    cilindro(dentro, fuera, [radio; 2], lados)
}

fn bola(en: V3, [rx, ry, rz]: V3, lados: usize, pisos: usize) -> Poligonos {
    let cortes: Vec<_> = (0..=pisos)
        .map(|i| {
            let (s, c) = (-FRAC_PI_2 + 2.0 * FRAC_PI_2 * i as f32 / pisos as f32).sin_cos();
            let c = c.max(0.02);
            let y = en[1] + ry * s;
            de_canto(
                en[0],
                [y, en[2] + rz * c, en[2] - rz * c, rx * c].map(|n| n),
                2.0,
            )
        })
        .collect();
    entera(&cortes, lados)
}

/// Una caja torcida: su centro y medio largo hacia cada lado.
fn losa(en: V3, u: V3, v: V3, w: V3) -> Poligonos {
    let tapa = |k: f32| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(a, b)| suma(suma(en, por(w, k)), suma(por(u, a), por(v, b))))
            .to_vec()
    };
    unir(tapa(-1.0), tapa(1.0))
}

fn caja(x: [f32; 2], y: [f32; 2], z: [f32; 2]) -> Poligonos {
    let medio = |[a, b]: [f32; 2]| ((a + b) / 2.0, (b - a) / 2.0);
    let ((x, a), (y, b), (z, c)) = (medio(x), medio(y), medio(z));
    losa([x, y, z], [a, 0.0, 0.0], [0.0, b, 0.0], [0.0, 0.0, c])
}

/// Un rectángulo de esquinas cortadas, mirando hacia delante: lo que se corta de cada lado, por arriba y por abajo.
fn cortado(
    x: f32,
    z: f32,
    [ancho, alto, y]: [f32; 3],
    [corta, arriba, abajo]: [f32; 3],
) -> Vec<V3> {
    let (a, b, c) = (
        ancho * (1.0 - corta),
        alto * (1.0 - arriba),
        alto * (1.0 - abajo),
    );
    [
        (-a, -alto),
        (a, -alto),
        (ancho, -c),
        (ancho, b),
        (a, alto),
        (-a, alto),
        (-ancho, b),
        (-ancho, -c),
    ]
    .map(|(dx, dy)| [x + dx, y + dy, z])
    .to_vec()
}

/// Entre los puntos de una tabla, por orden de mayor a menor.
fn tabla(filas: &[[f32; 4]], cual: usize, y: f32) -> f32 {
    let par = (filas.windows(2))
        .find(|p| y >= p[1][0])
        .unwrap_or(&filas[filas.len() - 2..]);
    let t = ((y - par[1][0]) / (par[0][0] - par[1][0])).clamp(0.0, 1.0);
    par[1][cual] + (par[0][cual] - par[1][cual]) * t
}

/// Dónde está dibujado lo de un hueso, y cómo pasarlo a sus ejes.
#[derive(Clone, Copy)]
enum Sitio {
    /// Con el cuerpo: respecto a un punto del torso.
    Torso(V3),
    /// De una pata: de qué articulación cuelga y hacia cuál va, y si es la izquierda.
    Pata(V3, Option<V3>, f32),
}

impl Sitio {
    fn llevar(self, [x, y, z]: V3) -> V3 {
        match self {
            Self::Torso(desde) => resta(en_el_torso([x, y, z]), desde),
            Self::Pata(desde, hacia, s) => {
                // Las dos se dibujan como la derecha.
                let atras = |[x, y, z]: V3| [x, y, -z];
                let p = resta(atras([x * s, y * ALARGA, z]), atras(desde));
                let Some(hacia) = hacia else {
                    return [s * p[0], p[1], p[2]];
                };
                let alto = unitario(resta(atras(desde), atras(hacia)));
                let lado = unitario(resta([1.0, 0.0, 0.0], por(alto, alto[0])));
                let fondo = vectorial(lado, alto);
                [s * escalar(p, lado), escalar(p, alto), escalar(p, fondo)]
            }
        }
    }
}

/// Un hueso y la placa con la que se pierde lo que se le pone.
#[derive(Clone, Copy)]
struct Parte {
    hueso: usize,
    placa: usize,
    sitio: Sitio,
}

struct Obra(Vec<Pieza>);

impl Obra {
    fn pieza(&mut self, parte: Parte, tono: Tono, trozo: Poligonos, fina: bool) {
        let mut triangulos: Vec<Triangulo> = Vec::new();
        for cara in trozo {
            let mut cara: Vec<V3> = cara.iter().map(|p| parte.sitio.llevar(*p)).collect();
            // Como en un espejo: al darle la vuelta, mira hacia el otro lado.
            cara.reverse();
            triangulos.extend(triangular(&cara));
        }
        alisar(&mut triangulos);
        self.0.push(Pieza {
            hueso: parte.hueso,
            placa: parte.placa,
            tono,
            fina,
            triangulos,
        });
    }

    fn pon(&mut self, parte: Parte, tono: Tono, trozo: Poligonos) {
        self.pieza(parte, tono, trozo, false);
    }

    fn fina(&mut self, parte: Parte, tono: Tono, trozo: Poligonos) {
        self.pieza(parte, tono, trozo, true);
    }
}

/// Quita las aristas entre dos caras casi llanas: así se ve redondo.
fn alisar(triangulos: &mut [Triangulo]) {
    let normales: Vec<V3> = (triangulos.iter())
        .map(|([a, b, c], _)| unitario(vectorial(resta(*b, *a), resta(*c, *a))))
        .collect();
    let lado = |t: &Triangulo, i: usize| [t.0[(i + 1) % 3], t.0[(i + 2) % 3]];
    let junto = |a: V3, b: V3| largo(resta(a, b)) < 1e-4;
    for a in 0..triangulos.len() {
        for b in a + 1..triangulos.len() {
            if escalar(normales[a], normales[b]) < LISO {
                continue;
            }
            for i in 0..3 {
                let [p, q] = lado(&triangulos[a], i);
                for j in 0..3 {
                    let [r, s] = lado(&triangulos[b], j);
                    if junto(p, s) && junto(q, r) {
                        (triangulos[a].1[i], triangulos[b].1[j]) = (true, true);
                    }
                }
            }
        }
    }
}

/// Todas las piezas. Solo se hacen una vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut obra = Obra(Vec::new());
        casco(&mut obra);
        morro(&mut obra);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            pata(&mut obra, i, s);
            pie(&mut obra, i, s);
            costado(&mut obra, i, s);
            brazo(&mut obra, i, s);
        }
        canon(&mut obra);
        obra.0
    })
}

use Tono::*;

/// Lo que se ve dentro de un agujero.
const HUECO: Tono = Tono::Canon;

/// El cuerpo, de detrás adelante.
const CUERPO: [[f32; 5]; 8] = [
    [-0.53, 0.12, 0.09, 0.08, 1.31],
    [-0.49, 0.18, 0.14, 0.13, 1.3],
    [-0.38, 0.235, 0.185, 0.18, 1.28],
    [-0.18, 0.27, 0.215, 0.225, 1.25],
    [0.04, 0.27, 0.21, 0.225, 1.215],
    [0.24, 0.235, 0.18, 0.195, 1.18],
    [0.40, 0.18, 0.135, 0.15, 1.15],
    [0.50, 0.135, 0.1, 0.115, 1.13],
];

/// Lo que va unido al cuerpo. La pelvis no gira con él.
fn del_cuerpo(hueso: usize, placa: usize) -> Parte {
    Parte {
        hueso,
        placa,
        sitio: Sitio::Torso([0.0; 3]),
    }
}

fn casco(obra: &mut Obra) {
    let (delante, detras) = (del_cuerpo(TORSO, FRENTE), del_cuerpo(TORSO, ATRAS));
    let cortes = CUERPO.map(|c| de_frente(0.0, c, 2.3));
    // La capota, más ancha hacia el morro, y lo demás, en dos placas.
    let (mut capota, mut proa, mut popa) = (Vec::new(), Vec::new(), Vec::new());
    for (donde, cara) in piel(&cortes, 20) {
        let z = cara.iter().map(|p| p[2]).sum::<f32>() / cara.len() as f32;
        let tapa = donde.is_some_and(|(tramo, a)| {
            let desde = [9.0, 9.0, 9.0, 0.55, 0.3, 0.1, 0.1][tramo];
            a.sin() > desde
        });
        match (tapa, z > -0.18) {
            (true, _) => capota.push(cara),
            (_, true) => proa.push(cara),
            _ => popa.push(cara),
        }
    }
    obra.pon(delante, Blindaje, capota);
    obra.pon(delante, Claro, proa);
    obra.pon(detras, Claro, popa);
    // Los tres agujeros de cada costado.
    for s in [1.0, -1.0] {
        for (z, a) in [(0.12, 0.42), (0.18, 0.2), (0.235, -0.03_f32)] {
            let i = CUERPO.iter().rposition(|c| c[0] <= z).unwrap_or(0);
            let t = (z - CUERPO[i][0]) / (CUERPO[i + 1][0] - CUERPO[i][0]);
            let corte: [f32; 5] =
                std::array::from_fn(|n| CUERPO[i][n] + (CUERPO[i + 1][n] - CUERPO[i][n]) * t);
            let [x, y, z] = de_frente(0.0, corte, 2.3).punto(a);
            let mira = [s * a.cos(), 1.2 * a.sin(), 0.05];
            obra.fina(delante, HUECO, boton([s * x, y, z], mira, 0.027, 0.006, 10));
        }
    }
    // La cadera, que se queda con las patas.
    let cadera = del_cuerpo(PELVIS, ATRAS);
    let vientre = [[-0.24, 0.17, 0.1, 0.07, 1.0], [0.14, 0.17, 0.1, 0.07, 1.0]];
    let vientre = vientre.map(|c| de_frente(0.0, c, 2.3));
    obra.pon(cadera, Oscuro, entera(&vientre, 12));
    let eje = cilindro([-0.2, 0.97, -0.05], [0.2, 0.97, -0.05], [0.07; 2], 10);
    obra.pon(cadera, Oscuro, eje);
    // La antena, con su base.
    let base = boton([0.09, 1.36, 0.13], [0.3, 1.0, 0.3], 0.025, 0.012, 8);
    obra.fina(delante, Oscuro, base);
    let antena = Parte {
        hueso: ANTENA,
        placa: FRENTE,
        sitio: Sitio::Torso(BASE_DE_ANTENA),
    };
    let vara = cilindro([0.09, 1.36, 0.13], [0.12, 1.72, 0.02], [0.007, 0.003], 4);
    obra.pon(antena, Blindaje, vara);
}

fn morro(obra: &mut Obra) {
    let p = del_cuerpo(TORSO, FRENTE);
    let corte = |z: f32, m: [f32; 3]| cortado(0.0, z, m, [0.42; 3]);
    let medio = corte(0.6, [0.112, 0.098, 1.11]);
    let cuello = corte(0.46, [0.128, 0.11, 1.13]);
    obra.pon(p, Oscuro, unir(cuello, medio.clone()));
    obra.pon(p, Oscuro, unir(medio, corte(0.69, [0.082, 0.074, 1.095])));
    let lente = cilindro([0.0, 1.1, 0.68], [0.0, 1.097, 0.725], [0.062, 0.055], 12);
    obra.pon(p, Oscuro, lente);
    let visor = caja([-0.04, 0.04], [1.091, 1.119], [0.723, 0.731]);
    obra.pon(p, Luz, visor);
    let ojo = boton([0.0, 1.055, 0.69], [0.0, -0.2, 1.0], 0.016, 0.02, 8);
    obra.fina(p, HUECO, ojo);
    // El mentón.
    let detras = vec![
        [-0.1, 0.96, 0.2],
        [0.1, 0.96, 0.2],
        [0.12, 1.04, 0.18],
        [-0.12, 1.04, 0.18],
    ];
    let delante = vec![
        [-0.075, 0.945, 0.4],
        [0.075, 0.945, 0.4],
        [0.1, 1.04, 0.46],
        [-0.1, 1.04, 0.46],
    ];
    obra.pon(p, Blindaje, unir(detras, delante));
    let rejilla = caja([-0.06, 0.06], [0.965, 1.0], [0.40, 0.435]);
    obra.fina(p, HUECO, rejilla);
}

/// El motor, el hombro y la mejilla de un lado.
fn costado(obra: &mut Obra, i: usize, s: f32) {
    let p = del_cuerpo(TORSO, [DERECHA, IZQUIERDA][i]);
    obra.pon(
        p,
        Claro,
        bola([s * 0.235, 1.17, 0.0], [0.135, 0.155, 0.175], 14, 6),
    );
    for k in 0..4 {
        let k = k as f32;
        let en = [
            s * (0.352 - 0.004 * k),
            1.225 - 0.012 * k,
            -0.055 + k * 0.032,
        ];
        let raya = losa(
            en,
            [0.0, 0.03, -0.012],
            [0.0, 0.003, 0.006],
            [0.014, 0.0, 0.0],
        );
        obra.fina(p, Oscuro, raya);
    }
    // Desde la tobera hasta la toma de aire, con su banda.
    let motor = [
        (-0.66, 0.07, 1.415),
        (-0.63, 0.105, 1.412),
        (-0.53, 0.128, 1.405),
        (-0.50, 0.132, 1.403),
        (-0.44, 0.134, 1.4),
        (-0.2, 0.13, 1.375),
        (-0.1, 0.112, 1.36),
        (-0.07, 0.095, 1.357),
    ]
    .map(|(z, r, y)| de_frente(s * 0.265, [z, r, r, r, y], 2.1));
    let (mut claro, mut oscuro) = (Vec::new(), Vec::new());
    for (donde, cara) in piel(&motor, 14) {
        let suya = match donde {
            Some((0 | 3, _)) => &mut oscuro,
            _ => &mut claro,
        };
        suya.push(cara);
    }
    obra.pon(p, Claro, claro);
    obra.pon(p, Oscuro, oscuro);
    let en = |z: f32| [s * 0.265, 1.357, z];
    let tobera = [s * 0.265, 1.415, -0.65];
    let boca = boton(tobera, [0.0, 0.0, -1.0], 0.052, 0.014, 12);
    obra.fina(p, HUECO, boca);
    obra.pon(
        p,
        Oscuro,
        cilindro(en(-0.08), en(-0.045), [0.075, 0.068], 12),
    );
    obra.fina(
        p,
        Blindaje,
        cilindro(en(-0.05), en(-0.03), [0.04, 0.03], 10),
    );
    let chapa = losa(
        [s * 0.394, 1.4, -0.33],
        [0.0, 0.0, 0.05],
        [0.0, 0.022, 0.008],
        [0.006, 0.0, 0.0],
    );
    obra.fina(p, Blindaje, chapa);
    // La ametralladora de la mejilla.
    let f = del_cuerpo(TORSO, FRENTE);
    obra.pon(
        f,
        Claro,
        bola([s * 0.155, 1.075, 0.40], [0.07, 0.07, 0.08], 12, 5),
    );
    let [a, b, c] = [
        [s * 0.18, 1.06, 0.44],
        [s * 0.2, 1.035, 0.55],
        [s * 0.225, 1.0, 0.72],
    ];
    obra.pon(f, Oscuro, cilindro(a, b, [0.026, 0.022], 8));
    obra.pon(f, Oscuro, cilindro(b, c, [0.013, 0.012], 6));
}

fn brazo(obra: &mut Obra, i: usize, s: f32) {
    let placa = [DERECHA, IZQUIERDA][i];
    let espejo = |[x, y, z]: V3| [s * x, y, z];
    let parte = |hueso: usize, desde: V3| Parte {
        hueso,
        placa,
        sitio: Sitio::Torso(espejo(desde)),
    };
    let p = del_cuerpo(TORSO, placa);
    let anillo = cilindro(
        [s * 0.3, 1.13, 0.05],
        [s * 0.355, 1.05, 0.05],
        [0.082, 0.078],
        12,
    );
    obra.pon(p, Oscuro, anillo);
    let q = parte(BRAZO + i, HOMBRO);
    let tramo = cilindro(
        [s * 0.345, 1.065, 0.05],
        [s * 0.41, 0.9, 0.022],
        [0.064, 0.056],
        12,
    );
    obra.pon(q, Claro, tramo);
    let aro = cilindro(
        [s * 0.383, 0.975, 0.036],
        [s * 0.388, 0.96, 0.035],
        [0.066; 2],
        12,
    );
    obra.fina(q, Oscuro, aro);
    let q = parte(ANTEBRAZO + i, suma(HOMBRO, CODO));
    obra.pon(q, Oscuro, bola([s * 0.42, 0.875, 0.02], [0.058; 3], 10, 5));
    let tramo = cilindro(
        [s * 0.42, 0.875, 0.03],
        [s * 0.44, 0.775, 0.17],
        [0.05, 0.06],
        12,
    );
    obra.pon(q, Claro, tramo);
    let aro = cilindro(
        [s * 0.433, 0.81, 0.121],
        [s * 0.435, 0.8, 0.135],
        [0.063; 2],
        12,
    );
    obra.fina(q, Oscuro, aro);
    // El cañón de dos bocas.
    let (x, y) = (s * 0.45, 0.725);
    let corte = |z, w, h, sube: f32| cortado(x, z, [w, h, y + sube], [0.4, 0.38, 0.45]);
    let cortes = [
        corte(0.1, 0.045, 0.07, 0.01),
        corte(0.2, 0.078, 0.108, 0.0),
        corte(0.52, 0.086, 0.12, 0.0),
        corte(0.68, 0.082, 0.122, 0.0),
    ];
    for par in cortes.windows(2) {
        obra.pon(q, Oscuro, unir(par[0].clone(), par[1].clone()));
    }
    for (sube, r) in [(0.05, 0.055), (-0.062, 0.034)] {
        let [a, b] = [0.665, 0.683].map(|z| [x, y + sube, z]);
        obra.pon(q, HUECO, cilindro(a, b, [r; 2], 12));
    }
    for d in [1.0, -1.0] {
        let lobulo = [(0.24, 0.3), (0.28, 0.9), (0.46, 1.0), (0.52, 0.3)].map(|(z, k)| {
            let alto = 0.04 * k;
            de_frente(x + d * 0.075, [z, 0.03 * k, alto, alto, y - 0.045], 2.0)
        });
        obra.fina(q, Oscuro, entera(&lobulo, 8));
        for k in 0..4 {
            let en = [x + d * 0.062, y + 0.105, 0.25 + k as f32 * 0.035];
            let ranura = losa(
                en,
                [0.012, -0.012 * d, 0.0],
                [0.0, 0.0, 0.009],
                [0.006 * d, 0.006, 0.0],
            );
            obra.fina(q, HUECO, ranura);
        }
        let chapa = losa(
            [x + d * 0.086, y + 0.045, 0.6],
            [0.0, 0.0, 0.05],
            [0.0, 0.012, 0.006],
            [0.004, 0.0, 0.0],
        );
        obra.fina(q, Blindaje, chapa);
    }
}

/// La pernera, de arriba abajo: la altura, dónde acaba por delante y por detrás, y medio ancho.
const PERNERA: [[f32; 4]; 9] = [
    [0.82, -0.225, -0.295, 0.04],
    [0.80, -0.18, -0.335, 0.066],
    [0.71, -0.13, -0.355, 0.088],
    [0.58, -0.075, -0.31, 0.094],
    [0.46, -0.01, -0.245, 0.098],
    [0.36, 0.055, -0.195, 0.107],
    [0.33, 0.077, -0.182, 0.111],
    [0.25, 0.145, -0.15, 0.13],
    [0.185, 0.205, -0.13, 0.147],
];

fn pata(obra: &mut Obra, i: usize, s: f32) {
    let placa = [DERECHA, IZQUIERDA][i];
    let x = CADERA[0];
    let muslo = Parte {
        hueso: MUSLO + i,
        placa,
        sitio: Sitio::Pata(CADERA, Some(RODILLA), s),
    };
    obra.pon(
        muslo,
        Oscuro,
        bola([s * x * 0.92, 0.95, -0.05], [0.105, 0.12, 0.13], 12, 6),
    );
    let tapa = cilindro(
        [s * (x - 0.02), 0.97, -0.05],
        [s * (x + 0.105), 0.97, -0.05],
        [0.075, 0.07],
        10,
    );
    obra.fina(muslo, Blindaje, tapa);
    let baja = [s * 0.03, -0.24, -0.2];
    let fondo = unitario(vectorial([1.0, 0.0, 0.0], baja));
    let cortes = [
        (0.1, 0.085, 0.1),
        (0.3, 0.105, 0.125),
        (0.62, 0.1, 0.115),
        (0.68, 0.085, 0.095),
        (1.0, 0.075, 0.085),
    ]
    .map(|(t, ancho, grueso)| Corte {
        en: suma([s * x, 0.95, -0.06], por(baja, t)),
        ancho: [ancho, 0.0, 0.0],
        mas: por(fondo, grueso),
        menos: por(fondo, grueso),
        cuadra: 2.8,
    });
    obra.pon(muslo, Oscuro, entera(&cortes, 12));

    let tibia = Parte {
        hueso: TIBIA + i,
        placa,
        sitio: Sitio::Pata(RODILLA, Some(TOBILLO), s),
    };
    let x = RODILLA[0];
    let cortes = PERNERA.map(|c| de_canto(s * x, c, 2.6));
    // Una banda clara la rodea, menos por detrás.
    let (mut banda, mut lo_demas) = (Vec::new(), Vec::new());
    for (donde, cara) in piel(&cortes, 16) {
        match donde {
            Some((5, a)) if a.sin() > -0.5 => banda.push(cara),
            _ => lo_demas.push(cara),
        }
    }
    obra.pon(tibia, Oscuro, lo_demas);
    obra.pon(tibia, Claro, banda);
    // La rodilla: un disco a cada lado.
    let eje = |dx: f32| [s * (x + dx), 0.71, -0.245];
    for d in [1.0, -1.0] {
        obra.pon(
            tibia,
            Claro,
            cilindro(eje(d * 0.07), eje(d * 0.118), [0.098, 0.088], 14),
        );
        obra.fina(
            tibia,
            Oscuro,
            cilindro(eje(d * 0.11), eje(d * 0.124), [0.035; 2], 8),
        );
        for a in [0.8, 2.4, 3.9, 5.5_f32] {
            let en = suma(eje(d * 0.119), [0.0, 0.062 * a.sin(), 0.062 * a.cos()]);
            let marca = losa(en, [0.0, 0.008, 0.0], [0.0, 0.0, 0.014], [0.003, 0.0, 0.0]);
            obra.fina(tibia, Oscuro, marca);
        }
        obra.fina(
            tibia,
            HUECO,
            boton(
                [s * (x + d * 0.086), 0.6, -0.13],
                [s * d, 0.0, 0.0],
                0.018,
                0.014,
                8,
            ),
        );
    }
    // Los propulsores de la corva.
    for d in [-0.055, 0.0, 0.055] {
        let en = |y: f32, z: f32| [s * (x + d), y, z];
        let tubo = cilindro(en(0.64, -0.355), en(0.5, -0.35), [0.034, 0.04], 8);
        obra.pon(tibia, Blindaje, tubo);
        let boca = cilindro(en(0.505, -0.35), en(0.485, -0.35), [0.03; 2], 8);
        obra.fina(tibia, HUECO, boca);
    }
    // Las rejillas de fuera, pegadas a la chapa.
    let en = |y: f32, a: f32| {
        let corte = [1, 2, 3].map(|n| tabla(&PERNERA, n, y));
        let [dx, y, z] = de_canto(0.0, [y, corte[0], corte[1], corte[2]], 2.6).punto(a);
        [s * (x + dx), y, z]
    };
    for k in 0..4 {
        let y = 0.52 - 0.062 * k as f32;
        let e = [
            en(y - 0.017, -0.95),
            en(y + 0.004, -0.25),
            en(y + 0.036, -0.25),
            en(y + 0.015, -0.95),
        ];
        let mira = unitario(vectorial(resta(e[1], e[0]), resta(e[3], e[0])));
        let mira = por(mira, s * mira[0].signum());
        let tapa = |n: f32| e.map(|p| suma(p, por(mira, n))).to_vec();
        obra.fina(tibia, HUECO, unir(tapa(-0.02), tapa(0.005)));
    }
    // Y lo de la espinilla.
    let delante = |y: f32| tabla(&PERNERA, 1, y);
    let y = 0.26;
    let punto = boton(
        [s * (x + 0.075), y, delante(y) - 0.028],
        [s * 0.45, 0.55, 0.75],
        0.032,
        0.012,
        10,
    );
    obra.fina(tibia, HUECO, punto);
    for y in [0.285, 0.245] {
        let punto = boton(
            [s * (x - 0.045), y, delante(y) - 0.008],
            [-s * 0.2, 0.6, 0.8],
            0.015,
            0.01,
            8,
        );
        obra.fina(tibia, Claro, punto);
    }
}

fn pie(obra: &mut Obra, i: usize, s: f32) {
    let p = Parte {
        hueso: PIE + i,
        placa: [DERECHA, IZQUIERDA][i],
        sitio: Sitio::Pata(TOBILLO, None, s),
    };
    let x = s * TOBILLO[0];
    obra.pon(
        p,
        Claro,
        bola([x, 0.125, 0.06], [0.14, 0.135, 0.165], 14, 6),
    );
    obra.fina(
        p,
        HUECO,
        boton([x + s * 0.135, 0.1, 0.02], [s, 0.2, 0.0], 0.02, 0.008, 8),
    );
    // La lengüeta, con su punta.
    let corte = |ancho: f32, [y0, z0]: [f32; 2], [y1, z1]: [f32; 2]| {
        vec![
            [x - ancho, y0, z0],
            [x + ancho, y0, z0],
            [x + ancho, y1, z1],
            [x - ancho, y1, z1],
        ]
    };
    let lengua = unir(
        corte(0.05, [0.10, 0.2], [0.21, 0.16]),
        corte(0.034, [0.085, 0.315], [0.125, 0.29]),
    );
    obra.pon(p, Claro, lengua);
    let punta = unir(
        corte(0.036, [0.082, 0.31], [0.128, 0.285]),
        corte(0.026, [0.07, 0.345], [0.098, 0.33]),
    );
    obra.fina(p, Oscuro, punta);
    // Dos dedos por delante y dos por detrás.
    let delante = [
        [0.05, 0.0, 0.14, 0.10],
        [0.17, 0.004, 0.185, 0.115],
        [0.30, 0.016, 0.215, 0.09],
        [0.41, 0.03, 0.2, 0.055],
        [0.48, 0.055, 0.125, 0.022],
    ];
    let detras = [
        [0.03, 0.0, 0.11, 0.10],
        [-0.09, 0.008, 0.14, 0.095],
        [-0.19, 0.025, 0.135, 0.05],
        [-0.235, 0.045, 0.09, 0.02],
    ];
    for d in [1.0, -1.0] {
        let corte = |[z, dentro, fuera, alto]: [f32; 4]| {
            [
                (dentro, 0.0),
                (fuera, 0.0),
                (fuera, 0.35 * alto),
                (dentro + 0.62 * (fuera - dentro), 0.92 * alto),
                (dentro, alto),
            ]
            .map(|(a, y)| [x + d * a, y, z])
            .to_vec()
        };
        for dedo in [&delante[..], &detras[..]] {
            for par in dedo.windows(2) {
                obra.pon(p, Blindaje, unir(corte(par[0]), corte(par[1])));
            }
        }
    }
}

fn canon(obra: &mut Obra) {
    let soporte = del_cuerpo(TORSO, ATRAS);
    let cuello = [
        (1.44, -0.27, 0.085, 0.09),
        (1.50, -0.285, 0.06, 0.06),
        (1.56, -0.31, 0.055, 0.06),
        (1.61, -0.33, 0.07, 0.075),
    ]
    .map(|(y, z, ancho, h)| de_canto(0.0, [y, z + h, z - h, ancho], 2.6));
    obra.pon(soporte, Oscuro, entera(&cuello, 10));
    let parte = |hueso: usize| Parte {
        hueso,
        placa: ATRAS,
        sitio: Sitio::Torso(EJE_DEL_CANON),
    };
    let (caja_, tubo) = (parte(CANON), parte(TUBO));
    let y = 1.665;
    let bulto = [
        [-0.52, 0.05, 0.06, 0.06, y],
        [-0.47, 0.08, 0.085, 0.08, y],
        [-0.24, 0.085, 0.09, 0.085, y],
        [-0.17, 0.062, 0.066, 0.066, y],
    ]
    .map(|c| de_frente(0.0, c, 3.0));
    obra.pon(caja_, Oscuro, entera(&bulto, 12));
    for s in [1.0, -1.0] {
        let en = |x: f32| [s * x, y, -0.36];
        obra.pon(
            caja_,
            Claro,
            cilindro(en(0.07), en(0.096), [0.058, 0.052], 12),
        );
        obra.fina(caja_, Oscuro, cilindro(en(0.09), en(0.1), [0.02; 2], 8));
        // Las dos garras de atrás.
        let garra = caja(
            [-0.045, 0.045],
            [y + s * 0.035 - 0.017, y + s * 0.035 + 0.017],
            [-0.6, -0.51],
        );
        obra.pon(caja_, Oscuro, garra);
    }
    let tapa = caja([-0.03, 0.03], [y + 0.076, y + 0.104], [-0.38, -0.28]);
    obra.fina(caja_, Blindaje, tapa);
    // El tubo, que retrocede: un manguito, el tubo que se afina y la boca.
    let en = |z: f32| -0.17 + (z + 0.17) * LARGO;
    let manguito = [
        [-0.18, 0.052, 0.056, 0.056, y],
        [en(0.02), 0.056, 0.06, 0.056, y],
        [en(0.24), 0.043, 0.046, 0.042, y],
    ]
    .map(|c| de_frente(0.0, c, 3.0));
    obra.pon(tubo, Oscuro, entera(&manguito, 12));
    for s in [1.0, -1.0] {
        let chapa = losa(
            [s * 0.053, y + 0.012, en(0.05)],
            [0.0, 0.0, 0.09 * LARGO],
            [0.0, 0.012, 0.0],
            [0.004, 0.0, 0.0],
        );
        obra.fina(tubo, Claro, chapa);
    }
    let punto = |z: f32| [0.0, y, z];
    let fino = cilindro(punto(en(0.24)), punto(en(0.86)), [0.042, 0.029], 10);
    obra.pon(tubo, Oscuro, fino);
    let fin = en(0.9);
    obra.pon(
        tubo,
        Boca,
        cilindro(punto(fin - 0.075), punto(fin), [0.037; 2], 10),
    );
    obra.fina(
        tubo,
        HUECO,
        cilindro(punto(fin - 0.01), punto(fin + 0.002), [0.023; 2], 8),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_piezas_miran_hacia_fuera_y_no_son_demasiadas() {
        let (mut todos, mut de_lejos) = (0, 0);
        for pieza in piezas() {
            let hay = pieza.triangulos.len();
            todos += hay;
            de_lejos += if pieza.fina { 0 } else { hay };
            assert!(pieza.hueso < HUESOS && pieza.placa < 4);
            // El volumen de lo que mira hacia fuera es positivo. A una placa partida en dos tonos le faltan caras.
            let volumen: f32 = (pieza.triangulos.iter())
                .map(|([a, b, c], _)| escalar(*a, vectorial(*b, *c)) / 6.0)
                .sum();
            let cerrada = pieza.triangulos.iter().all(|(t, _)| {
                (0..3).all(|i| {
                    let (p, q) = (t[i], t[(i + 1) % 3]);
                    let junto = |a: V3, b: V3| largo(resta(a, b)) < 1e-4;
                    (pieza.triangulos.iter())
                        .any(|(o, _)| (0..3).any(|j| junto(o[j], q) && junto(o[(j + 1) % 3], p)))
                })
            });
            assert!(!cerrada || volumen > 0.0, "{volumen}");
            assert!(
                pieza
                    .triangulos
                    .iter()
                    .all(|(t, _)| t.iter().flatten().all(|n| n.is_finite()))
            );
        }
        assert!(todos < 9000 && de_lejos < 5500, "{todos} {de_lejos}");
    }

    #[test]
    fn la_boca_y_las_patas_miden_lo_que_dicen() {
        let punta = (piezas().iter().filter(|p| p.hueso == TUBO))
            .flat_map(|p| p.triangulos.iter().flat_map(|t| t.0))
            .fold(0.0, |n: f32, p| n.min(p[2]));
        assert!((punta - BOCA).abs() < 0.01, "{punta}");
        assert!((largo(resta(CADERA, RODILLA)) - PATA[0]).abs() < 1e-3);
        assert!((largo(resta(RODILLA, TOBILLO)) - PATA[1]).abs() < 1e-3);
    }
}
