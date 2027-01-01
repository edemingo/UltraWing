//! Las piezas del tanque bípedo pesado: un ojo rojo entre dos escudos largos, un cañón corto y grueso a la derecha, y dos
//! patas muy abiertas con garras.
use super::piezas::{Tono::*, *};
use super::taller::*;
use crate::mates::*;
use std::sync::OnceLock;

/// Las articulaciones de la derecha como están dibujadas, el eje del cañón y donde empieza el torso. Aquí +z es hacia delante.
const CADERA: V3 = [0.2, 0.88, 0.0];
const RODILLA: V3 = [0.41, 0.69, 0.27];
const TOBILLO: V3 = [0.43, 0.16, 0.04];
const EJE: V3 = [0.4, 1.27, 0.0];
const TORRE: V3 = [0.0, 1.0, 0.0];

/// Lo que es más ancho, alto y largo que como está dibujado: el torso, el cañón y las patas; y lo que baja el cuerpo.
const TORSO_MAS: V3 = [1.12, 1.08, 1.0];
const CANON_MAS: [f32; 2] = [1.42, 0.74];
const PATAS_MAS: [f32; 2] = [1.15, 1.1];
const ESCUDO_MAS: f32 = 1.12;
const BAJA: f32 = 0.02;
/// Las articulaciones, donde quedan con eso.
const PUESTAS: [V3; 3] = [[0.22, 0.86, 0.0], [0.44, 0.69, 0.25], [0.46, 0.16, 0.03]];

/// Los largos del muslo y de la espinilla, lo que hay del tobillo a la suela, y lo que se separan del centro la cadera y el pie,
/// y lo que se adelanta este.
pub const PATA: [f32; 2] = [0.3739, 0.5742];
pub const SUELA: f32 = PUESTAS[2][1];
pub const LADOS: [f32; 2] = [PUESTAS[0][0], PUESTAS[2][0]];
pub const DELANTE: f32 = PUESTAS[2][2];
pub const ALTO_DE_LA_CADERA: f32 = PUESTAS[0][1];
/// Hacia dónde se dobla la rodilla de la derecha: hacia delante y hacia fuera.
pub const DOBLA: V3 = [0.59, 0.245, -1.0];
/// Desde donde empieza el torso, mirando hacia -z: los ejes del cañón y de la antena, la boca de la ráfaga y las toberas.
pub const TORSO_SOBRE_LA_CADERA: f32 = TORRE[1] - BAJA - PUESTAS[0][1];
pub const EJE_DEL_CANON: V3 = en_el_torso(EJE);
pub const BASE_DE_ANTENA: V3 = en_el_torso([-0.14, 1.52, -0.57]);
pub const RAFAGA: V3 = en_el_torso([-0.36, 1.172, 0.4]);
pub const TOBERA: V3 = en_el_torso([0.1, 1.32, -0.74]);
/// La boca del cañón, desde su eje.
pub const BOCA: f32 = -1.583 * CANON_MAS[1];

const fn en_el_torso([x, y, z]: V3) -> V3 {
    [
        x * TORSO_MAS[0],
        (y - TORRE[1]) * TORSO_MAS[1],
        -z * TORSO_MAS[2],
    ]
}

/// Dónde queda un punto de los dibujados.
fn retoque(hueso: usize, p: V3) -> V3 {
    let torso = |p: V3| {
        let q = resta(p, TORRE);
        let q = [0, 1, 2].map(|i| q[i] * TORSO_MAS[i]);
        suma(suma(TORRE, [0.0, -BAJA, 0.0]), q)
    };
    let [cadera, rodilla, tobillo] = PUESTAS;
    match hueso {
        PELVIS => [p[0] * cadera[0] / CADERA[0], p[1] - BAJA, p[2]],
        // El escudo de la cadera cuelga: no se estira con el muslo.
        1 | 2 => {
            let fuera = cadera[0] - CADERA[0] + 0.5 * (rodilla[0] - RODILLA[0]);
            suma(p, [fuera, -BAJA, 0.0])
        }
        3 | 4 => estirar(p, [CADERA, RODILLA], [cadera, rodilla]),
        5 | 6 => estirar(p, [RODILLA, TOBILLO], [rodilla, tobillo]),
        7 | 8 => {
            let q = resta(p, TOBILLO);
            let y = tobillo[1] + q[1];
            [
                tobillo[0] + q[0] * PATAS_MAS[0],
                y,
                tobillo[2] + q[2] * PATAS_MAS[1],
            ]
        }
        CANON | TUBO => {
            let q = resta(p, EJE);
            let [ancho, largo] = CANON_MAS;
            suma(torso(EJE), [q[0] * ancho, q[1] * ancho, q[2] * largo])
        }
        ESCUDO => {
            let medio = [0.6, 1.2, -0.2];
            let q = resta(p, medio);
            suma(torso(medio), [q[0], q[1], q[2] * ESCUDO_MAS])
        }
        _ => torso(p),
    }
}

/// Lo de un hueso que va de un punto a otro, puesto entre otros dos.
fn estirar(p: V3, [a, b]: [V3; 2], [c, d]: [V3; 2]) -> V3 {
    let (antes, ahora, q) = (resta(b, a), resta(d, c), resta(p, a));
    let angulo = |v: V3| v[2].atan2(-v[1]);
    let mide = |v: V3| v[1].hypot(v[2]);
    let (s, c0) = angulo(antes).sin_cos();
    let [ancho, fondo] = PATAS_MAS;
    // A lo largo del hueso y a través.
    let (l, t) = (q[2] * s - q[1] * c0, (q[1] * s + q[2] * c0) * fondo);
    let parte = l / mide(antes);
    let l = parte * mide(ahora);
    let (s, c1) = angulo(ahora).sin_cos();
    let x = c[0] + q[0] * ancho + ahora[0] * parte.clamp(0.0, 1.0);
    [x, c[1] - l * c1 + t * s, c[2] + l * s + t * c1]
}

/// Todas las piezas. Solo se hacen una vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut o = Obra::new(&super::ACORAZADO, &retoque);
        cintura(&mut o);
        cabeza(&mut o);
        casco(&mut o);
        canon(&mut o);
        brazo(&mut o);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            escudo(&mut o, s);
            pata(&mut o, i, s);
        }
        o.piezas
    })
}

fn cintura(o: &mut Obra) {
    let p = Parte {
        hueso: PELVIS,
        placa: 0,
        s: 1.0,
    };
    o.pon(
        p,
        Oscuro,
        bloque([-0.13, 0.13], [0.79, 0.97], [-0.15, 0.12], 0.03),
    );
    // El aro en el que gira el torso.
    o.pon(
        p,
        Claro,
        torno(
            [0.0, 0.965, 0.03],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.22], [0.01, 0.245], [0.025, 0.245], [0.032, 0.23]],
            18,
        ),
    );
    o.pon(
        p,
        Oscuro,
        torno(
            [0.0, 0.99, 0.03],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.17], [0.06, 0.15]],
            12,
        ),
    );
    // El pecho, con sus tres ranuras.
    let sec = |y: f32, w: f32, a: f32, b: f32| {
        Plano::arriba([0.0, y, (a + b) / 2.0])
            .seccion(&octo([w, (b - a) / 2.0], [0.035, 0.01]), 0.0)
    };
    o.pon(
        p,
        Claro,
        loft(&[
            sec(0.7, 0.05, 0.1, 0.17),
            sec(0.76, 0.085, 0.08, 0.23),
            sec(0.88, 0.105, 0.06, 0.27),
            sec(0.955, 0.1, 0.06, 0.25),
        ]),
    );
    for x in [-0.045, 0.0, 0.045] {
        o.fina(
            p,
            Canon,
            chapa(
                &Plano::frente([x, 0.9, 0.268], 0.04),
                &octo([0.012, 0.045], [0.004, 0.004]),
                [-0.02, 0.006],
                0.003,
            ),
        )
    }
    o.pon(
        p,
        Oscuro,
        cil([-0.26, 0.88, 0.0], [0.26, 0.88, 0.0], 0.07, 10),
    );
    o.pon(
        p,
        Blindaje,
        bloque([-0.11, 0.11], [0.8, 0.95], [-0.24, -0.13], 0.035),
    );
    for k in 0..3 {
        let y = 0.84 + 0.03 * k as f32;
        o.fina(
            p,
            Canon,
            caja([-0.07, 0.07], [y, y + 0.014], [-0.246, -0.23]),
        )
    }
    for s in [1.0, -1.0] {
        let p = Parte { s, ..p };
        // Los pilotos, naranjas y verdes.
        o.pon(
            p,
            Blindaje,
            loft(&[
                Plano::frente([0.16, 1.01, 0.2], 0.0)
                    .seccion(&octo([0.03, 0.02], [0.008, 0.008]), 0.0),
                Plano::frente([0.155, 1.01, 0.32], 0.0)
                    .seccion(&octo([0.045, 0.032], [0.01, 0.01]), 0.0),
            ]),
        );
        o.pon(
            p,
            Canon,
            prisma(
                &Plano::frente([0.155, 1.01, 0.32], 0.0),
                &octo([0.039, 0.027], [0.006, 0.006]),
                [-0.01, 0.003],
            ),
        );
        o.fina(
            p,
            Adorno,
            caja([0.155, 0.182], [0.99, 1.03], [0.315, 0.327]),
        );
        o.fina(p, Luz, caja([0.126, 0.145], [1.008, 1.03], [0.315, 0.327]));
        o.fina(
            p,
            Adorno,
            caja([0.126, 0.145], [0.99, 1.003], [0.315, 0.327]),
        );
        o.fina(
            p,
            Oscuro,
            cil([0.1, 0.83, 0.1], [0.2, 0.85, 0.08], 0.022, 8),
        );
    }
}

fn cabeza(o: &mut Obra) {
    let p = Parte {
        hueso: TORSO,
        placa: 0,
        s: 1.0,
    };
    let sec = |z: f32, w: f32, y0: f32, y1: f32, c: P2| {
        Plano::frente([0.0, (y0 + y1) / 2.0, z], 0.0).seccion(&octo([w, (y1 - y0) / 2.0], c), 0.0)
    };
    // El bulto de atrás, y el morro hundido del que sale el ojo.
    o.pon(
        p,
        Blindaje,
        loft(&[
            sec(-0.08, 0.19, 1.05, 1.33, [0.07, 0.05]),
            sec(-0.02, 0.235, 1.04, 1.35, [0.08, 0.06]),
            sec(0.14, 0.24, 1.045, 1.345, [0.09, 0.06]),
            sec(0.25, 0.2, 1.05, 1.285, [0.08, 0.05]),
        ]),
    );
    o.pon(
        p,
        Oscuro,
        loft(&[
            sec(0.24, 0.15, 1.05, 1.24, [0.05, 0.03]),
            sec(0.36, 0.1, 1.06, 1.17, [0.03, 0.03]),
        ]),
    );
    // La tapa clara.
    o.pon(
        p,
        Claro,
        loft(&[
            vec![
                [-0.14, 1.34, -0.03],
                [0.14, 1.34, -0.03],
                [0.15, 1.34, 0.13],
                [-0.15, 1.34, 0.13],
            ],
            vec![
                [-0.12, 1.365, -0.01],
                [0.12, 1.365, -0.01],
                [0.13, 1.362, 0.12],
                [-0.13, 1.362, 0.12],
            ],
        ]),
    );
    o.fina(
        p,
        Oscuro,
        caja([-0.05, 0.05], [1.335, 1.35], [0.145, 0.165]),
    );
    for s in [1.0, -1.0] {
        let p = Parte {
            s,
            placa: if s > 0.0 { 1 } else { 2 },
            ..p
        };
        // Las dos cejas, que bajan a los lados del ojo.
        let c = |a: V3, w: f32, h: f32| {
            vec![
                [a[0] - w, a[1] - h, a[2]],
                [a[0] + w, a[1] - h, a[2]],
                [a[0] + w, a[1] + 0.3 * h, a[2]],
                [a[0] + 0.4 * w, a[1] + h, a[2]],
                [a[0] - w, a[1] + h, a[2]],
            ]
        };
        o.pon(
            p,
            Claro,
            loft(&[
                c([0.105, 1.285, 0.14], 0.055, 0.06),
                c([0.12, 1.25, 0.26], 0.05, 0.055),
                c([0.135, 1.175, 0.39], 0.034, 0.045),
                c([0.135, 1.14, 0.43], 0.025, 0.03),
            ]),
        );
        // La mejilla, con su racimo de focos apagados.
        o.pon(
            p,
            Blindaje,
            loft(&[
                c([0.18, 1.17, 0.12], 0.06, 0.1),
                c([0.18, 1.15, 0.28], 0.05, 0.08),
                c([0.165, 1.12, 0.37], 0.035, 0.05),
            ]),
        );
        o.pon(
            p,
            Canon,
            loft(&[
                c([0.175, 1.11, 0.33], 0.055, 0.045),
                c([0.17, 1.105, 0.405], 0.045, 0.036),
            ]),
        );
        for (a, b) in [
            (-0.02, 0.012),
            (0.008, 0.012),
            (-0.02, -0.016),
            (0.008, -0.016),
        ] {
            o.fina(
                p,
                Oscuro,
                cil(
                    [0.17 + a, 1.103 + b, 0.395],
                    [0.17 + a, 1.103 + b, 0.414],
                    0.011,
                    6,
                ),
            )
        }
        // El costado: la placa marcada y el eje de atrás.
        o.fina(
            p,
            Claro,
            prisma(
                &Plano::lado([0.236, 1.2, 0.07]),
                &octo([0.04, 0.003], [0.0; 2]),
                [0.0, 0.008],
            ),
        );
        o.fina(
            p,
            Claro,
            prisma(
                &Plano::lado([0.236, 1.17, 0.045]),
                &octo([0.015, 0.003], [0.0; 2]),
                [0.0, 0.008],
            ),
        );
        o.pon(
            p,
            Oscuro,
            disco([0.2, 1.14, -0.03], [0.265, 1.14, -0.03], 0.055, 10),
        );
        for (z, y) in [(0.12, 1.24), (0.0, 1.24), (0.12, 1.11)] {
            o.fina(p, Oscuro, cil([0.23, y, z], [0.247, y, z], 0.007, 6))
        }
    }
    // El ojo.
    o.pon(p, Claro, bola([0.0, 1.13, 0.4], 0.07, [0.0, 0.0, 1.0], 14));
    o.pon(
        p,
        Canon,
        torno(
            [0.0, 1.13, 0.452],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.052], [0.018, 0.045]],
            14,
        ),
    );
    o.pon(
        p,
        Ojo,
        torno(
            [0.0, 1.13, 0.462],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.038], [0.014, 0.032], [0.022, 0.018]],
            12,
        ),
    );
    o.pon(
        p,
        Oscuro,
        bloque([-0.05, 0.05], [1.03, 1.075], [0.28, 0.42], 0.015),
    );
}

fn casco(o: &mut Obra) {
    let p = Parte {
        hueso: TORSO,
        placa: 3,
        s: 1.0,
    };
    // El cuello y lo mecánico que lo une todo.
    o.pon(
        p,
        Oscuro,
        bloque([-0.3, 0.33], [1.04, 1.3], [-0.34, -0.06], 0.04),
    );
    o.pon(
        p,
        Canon,
        bloque([-0.2, 0.34], [1.18, 1.36], [-0.16, 0.0], 0.03),
    );
    // El casco grande, echado hacia su izquierda y atrás.
    let sec = |z: f32, x0: f32, x1: f32, y0: f32, y1: f32, c: P2| {
        Plano::frente([(x0 + x1) / 2.0, (y0 + y1) / 2.0, z], 0.0)
            .seccion(&octo([(x1 - x0) / 2.0, (y1 - y0) / 2.0], c), 0.0)
    };
    o.pon(
        p,
        Blindaje,
        loft(&[
            sec(-0.68, -0.38, 0.1, 1.2, 1.44, [0.05, 0.05]),
            sec(-0.6, -0.46, 0.18, 1.14, 1.5, [0.07, 0.08]),
            sec(-0.2, -0.48, 0.19, 1.12, 1.52, [0.08, 0.08]),
            sec(-0.02, -0.46, 0.12, 1.16, 1.45, [0.07, 0.07]),
            sec(0.06, -0.44, 0.02, 1.22, 1.39, [0.05, 0.05]),
        ]),
    );
    // La tapa más clara del techo y la escotilla redonda.
    o.pon(
        p,
        Claro,
        chapa(
            &Plano::arriba([-0.15, 1.517, -0.38]),
            &octo([0.25, 0.19], [0.05, 0.05]),
            [0.0, 0.014],
            0.006,
        ),
    );
    o.pon(
        p,
        Blindaje,
        torno(
            [-0.18, 1.525, -0.37],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.16], [0.012, 0.165], [0.024, 0.165], [0.028, 0.15]],
            20,
        ),
    );
    o.pon(
        p,
        Claro,
        torno(
            [-0.18, 1.55, -0.37],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.152], [0.014, 0.155], [0.024, 0.145], [0.028, 0.11]],
            20,
        ),
    );
    for a in 0..4 {
        let (s, c) = (0.5 + std::f32::consts::FRAC_PI_2 * a as f32).sin_cos();
        let q = [-0.18 + 0.16 * c, 1.535, -0.37 + 0.16 * s];
        o.fina(
            p,
            Oscuro,
            bloque(
                [q[0] - 0.014, q[0] + 0.014],
                [1.53, 1.555],
                [q[2] - 0.014, q[2] + 0.014],
                0.004,
            ),
        )
    }
    // Los paneles oscuros de la parte de delante, entre él y la cabeza.
    o.pon(
        p,
        Oscuro,
        chapa(
            &Plano::arriba([-0.16, 1.37, 0.06]),
            &octo([0.11, 0.1], [0.03, 0.03]),
            [-0.05, 0.045],
            0.014,
        ),
    );
    o.fina(
        p,
        Canon,
        chapa(
            &Plano::arriba([-0.16, 1.415, 0.06]),
            &octo([0.08, 0.07], [0.02, 0.02]),
            [0.0, 0.006],
            0.003,
        ),
    );
    // La toma de aire de debajo.
    o.pon(
        p,
        Oscuro,
        loft(&[
            sec(-0.5, -0.38, 0.06, 1.05, 1.16, [0.0, 0.04]),
            sec(-0.1, -0.42, 0.06, 1.03, 1.18, [0.0, 0.04]),
            sec(0.02, -0.4, -0.05, 1.07, 1.2, [0.0, 0.03]),
        ]),
    );
    for k in 0..4 {
        let x = -0.35 + 0.085 * k as f32;
        o.fina(p, Canon, caja([x, x + 0.045], [1.085, 1.14], [-0.02, 0.01]))
    }
    // Las toberas de atrás.
    for x in [-0.28, 0.0] {
        o.pon(
            p,
            Oscuro,
            bloque([x - 0.09, x + 0.09], [1.23, 1.41], [-0.73, -0.64], 0.03),
        );
        for k in 0..4 {
            let y = 1.255 + 0.035 * k as f32;
            o.fina(
                p,
                Canon,
                caja([x - 0.065, x + 0.065], [y, y + 0.018], [-0.737, -0.72]),
            )
        }
    }
    // El costado: el ave de tres trazos, las juntas y los tornillos.
    let l = Plano {
        n: [-1.0, 0.0, 0.0],
        ..Plano::lado([-0.479, 1.33, -0.25])
    };
    for k in 0..3 {
        let k = k as f32;
        o.fina(
            p,
            Claro,
            prisma(
                &l.corre([0.1 + 0.014 * k, 0.05 - 0.016 * k], 0.0),
                &[
                    [-0.04 + 0.01 * k, 0.005],
                    [0.03, 0.005],
                    [0.022, -0.005],
                    [-0.025 + 0.01 * k, -0.005],
                ],
                [-0.01, 0.004],
            ),
        )
    }
    o.fina(
        p,
        Canon,
        prisma(
            &l.corre([-0.05, 0.0], 0.0),
            &octo([0.0025, 0.11], [0.0; 2]),
            [-0.01, 0.003],
        ),
    );
    o.fina(
        p,
        Canon,
        prisma(
            &l.corre([0.08, -0.06], 0.0),
            &octo([0.06, 0.0025], [0.0; 2]),
            [-0.01, 0.003],
        ),
    );
    for (z, y) in [
        (-0.02, 0.1),
        (-0.02, -0.1),
        (-0.25, 0.08),
        (-0.25, -0.08),
        (-0.08, 0.1),
    ] {
        o.fina(
            p,
            Oscuro,
            prisma(&l.corre([z, y], 0.0), &circulo(0.008, 6), [-0.01, 0.006]),
        )
    }
    // Las antenas: dos largas y una corta con su remate.
    let a = Parte {
        hueso: ANTENA,
        placa: 3,
        s: 1.0,
    };
    for (x, z, h) in [(-0.38, -0.58, 0.5), (0.1, -0.56, 0.48)] {
        o.fina(
            p,
            Oscuro,
            bloque(
                [x - 0.03, x + 0.03],
                [1.48, 1.53],
                [z - 0.035, z + 0.035],
                0.01,
            ),
        );
        o.pon(
            a,
            Canon,
            torno(
                [x, 1.52, z],
                [0.0, 1.0, -0.03],
                &[[0.0, 0.007], [0.1, 0.005], [h, 0.0025]],
                4,
            ),
        );
    }
    o.pon(
        a,
        Oscuro,
        torno(
            [-0.4, 1.5, -0.14],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.018], [0.02, 0.006], [0.15, 0.005]],
            6,
        ),
    );
    o.pon(
        a,
        Canon,
        torno(
            [-0.4, 1.645, -0.14],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.014], [0.02, 0.014], [0.024, 0.008]],
            8,
        ),
    );
}

fn canon(o: &mut Obra) {
    let [x, y, _] = EJE;
    let c = Parte {
        hueso: CANON,
        placa: 1,
        s: 1.0,
    };
    let t = Parte { hueso: TUBO, ..c };
    let p = Parte { hueso: TORSO, ..c };
    // La caja en la que va: dos costados gruesos, con sus paneles hundidos.
    for d in [-1.0, 1.0] {
        let q = Plano {
            n: [d, 0.0, 0.0],
            ..Plano::lado([x + d * 0.085, y, 0.0])
        };
        o.pon(
            p,
            Blindaje,
            chapa(
                &q,
                &[
                    [-0.3, -0.15],
                    [-0.34, -0.1],
                    [-0.34, 0.1],
                    [-0.28, 0.16],
                    [0.06, 0.16],
                    [0.11, 0.1],
                    [0.09, -0.1],
                    [0.04, -0.17],
                    [-0.2, -0.17],
                ],
                [0.0, 0.05],
                0.012,
            ),
        );
        o.pon(
            p,
            Oscuro,
            prisma(
                &q,
                &[
                    [-0.27, -0.09],
                    [-0.28, 0.07],
                    [-0.23, 0.115],
                    [0.02, 0.115],
                    [0.055, 0.07],
                    [0.03, -0.09],
                ],
                [0.04, 0.054],
            ),
        );
        for (k, z) in [-0.2, -0.11, -0.02].into_iter().enumerate() {
            o.fina(
                p,
                Canon,
                chapa(
                    &q.corre([z, 0.01], 0.0),
                    &octo([0.034, 0.075 - 0.01 * k as f32], [0.014, 0.014]),
                    [0.045, 0.058],
                    0.003,
                ),
            )
        }
    }
    o.pon(
        p,
        Oscuro,
        bloque(
            [x - 0.09, x + 0.09],
            [y - 0.13, y + 0.12],
            [-0.33, 0.0],
            0.03,
        ),
    );
    for k in 0..4 {
        let z = -0.29 + 0.055 * k as f32;
        o.fina(
            p,
            Canon,
            chapa(
                &Plano::arriba([x, y + 0.12, z]),
                &octo([0.07, 0.02], [0.005, 0.005]),
                [0.0, 0.05 - 0.007 * k as f32],
                0.004,
            ),
        )
    }
    // El tramo cuadrado.
    let f = |z: f32| Plano::frente([x, y, z], 0.0);
    let sec = |z: f32, w: f32, h: f32| f(z).seccion(&octo([w, h], [0.022, 0.022]), 0.0);
    o.pon(
        c,
        Blindaje,
        loft(&[
            sec(-0.05, 0.07, 0.078),
            sec(0.22, 0.07, 0.078),
            sec(0.31, 0.058, 0.066),
            sec(0.33, 0.05, 0.056),
        ]),
    );
    o.fina(
        c,
        Claro,
        loft(&[sec(0.17, 0.0715, 0.0795), sec(0.185, 0.0715, 0.0795)]),
    );
    for d in [1.0, -1.0] {
        o.fina(
            c,
            Oscuro,
            bloque(
                [x + d * 0.072 - 0.012, x + d * 0.072 + 0.012],
                [y - 0.02, y + 0.025],
                [0.02, 0.09],
                0.005,
            ),
        );
        o.fina(
            c,
            Claro,
            caja(
                [x + d * 0.07 - 0.0025, x + d * 0.07 + 0.0025],
                [y - 0.015, y + 0.02],
                [0.2, 0.208],
            ),
        );
    }
    // La mordaza, con su celosía por debajo.
    o.pon(
        t,
        Blindaje,
        chapa(
            &f(0.395),
            &octo([0.052, 0.058], [0.016, 0.016]),
            [-0.07, 0.07],
            0.01,
        ),
    );
    o.pon(
        t,
        Oscuro,
        chapa(
            &Plano::lado([x, y - 0.07, 0.395]),
            &[[-0.07, 0.02], [-0.05, -0.02], [0.05, -0.02], [0.07, 0.02]],
            [-0.046, 0.046],
            0.006,
        ),
    );
    for z in [-0.03, 0.0, 0.03] {
        o.fina(
            t,
            Canon,
            caja(
                [x - 0.05, x + 0.05],
                [y - 0.083, y - 0.065],
                [0.387 + z, 0.403 + z],
            ),
        )
    }
    for d in [1.0, -1.0] {
        o.fina(
            t,
            Oscuro,
            bloque(
                [x + d * 0.055 - 0.01, x + d * 0.055 + 0.01],
                [y - 0.028, y + 0.028],
                [0.34, 0.37],
                0.005,
            ),
        );
        o.fina(
            t,
            Oscuro,
            bloque(
                [x + d * 0.055 - 0.01, x + d * 0.055 + 0.01],
                [y - 0.028, y + 0.028],
                [0.42, 0.45],
                0.005,
            ),
        )
    }
    // El tubo redondo, con sus aros.
    let n = 14;
    o.pon(
        t,
        Blindaje,
        torno(
            [x, y, 0.46],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.055], [0.19, 0.053]],
            n,
        ),
    );
    for z in [0.475, 0.555, 0.635] {
        o.pon(
            t,
            Claro,
            torno(
                [x, y, z],
                [0.0, 0.0, 1.0],
                &[[0.0, 0.054], [0.005, 0.063], [0.02, 0.063], [0.025, 0.054]],
                n,
            ),
        )
    }
    o.pon(
        t,
        Oscuro,
        bloque(
            [x - 0.014, x + 0.014],
            [y + 0.05, y + 0.068],
            [0.49, 0.64],
            0.005,
        ),
    );
    o.pon(
        t,
        Blindaje,
        torno(
            [x, y, 0.65],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.049], [0.05, 0.047], [0.76, 0.034]],
            n,
        ),
    );
    o.pon(
        t,
        Claro,
        torno(
            [x, y, 1.21],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.0385], [0.04, 0.0378]],
            n,
        ),
    );
    // El freno de la boca.
    o.pon(
        t,
        Boca,
        torno(
            [x, y, 1.4],
            [0.0, 0.0, 1.0],
            &[
                [0.0, 0.044],
                [0.008, 0.05],
                [0.045, 0.05],
                [0.05, 0.042],
                [0.075, 0.042],
                [0.08, 0.052],
                [0.17, 0.052],
                [0.18, 0.046],
            ],
            n,
        ),
    );
    o.pon(
        t,
        Oscuro,
        bloque(
            [x - 0.016, x + 0.016],
            [y + 0.04, y + 0.066],
            [1.41, 1.55],
            0.006,
        ),
    );
    o.fina(t, Canon, cil([x, y, 1.575], [x, y, 1.583], 0.032, 12));
}

/// El brazo corto de su izquierda: el foco rojo de abajo y la torreta pequeña de encima.
fn brazo(o: &mut Obra) {
    let p = Parte {
        hueso: TORSO,
        placa: 2,
        s: -1.0,
    };
    let (x, y) = (0.36, 1.16);
    o.pon(
        p,
        Oscuro,
        disco(
            [x - 0.1, y + 0.01, 0.03],
            [x + 0.09, y + 0.01, 0.03],
            0.07,
            12,
        ),
    );
    o.pon(
        p,
        Blindaje,
        bloque(
            [x - 0.085, x + 0.085],
            [y - 0.085, y + 0.08],
            [0.0, 0.3],
            0.03,
        ),
    );
    o.pon(
        p,
        Claro,
        chapa(
            &Plano::frente([x, y, 0.19], 0.0),
            &octo([0.088, 0.085], [0.031, 0.031]),
            [-0.02, 0.02],
            0.003,
        ),
    );
    o.pon(
        p,
        Blindaje,
        bloque(
            [x - 0.075, x + 0.075],
            [y - 0.075, y + 0.07],
            [0.29, 0.36],
            0.026,
        ),
    );
    o.pon(
        p,
        Canon,
        prisma(
            &Plano::frente([x, y, 0.36], 0.0),
            &octo([0.06, 0.056], [0.018, 0.018]),
            [-0.01, 0.003],
        ),
    );
    o.pon(
        p,
        Oscuro,
        bloque(
            [x - 0.028, x + 0.028],
            [y - 0.05, y + 0.05],
            [0.35, 0.385],
            0.01,
        ),
    );
    o.pon(
        p,
        Ojo,
        torno(
            [x, y + 0.012, 0.384],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.019], [0.006, 0.016], [0.01, 0.008]],
            10,
        ),
    );
    for d in [1.0, -1.0] {
        o.fina(
            p,
            Oscuro,
            bloque(
                [x + d * 0.066 - 0.01, x + d * 0.066 + 0.01],
                [y - 0.045, y + 0.04],
                [0.355, 0.37],
                0.004,
            ),
        )
    }
    // La de encima.
    o.pon(
        p,
        Oscuro,
        torno(
            [x, y + 0.08, 0.1],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.08], [0.012, 0.085], [0.022, 0.075]],
            14,
        ),
    );
    o.pon(
        p,
        Blindaje,
        torno(
            [x, y + 0.1, 0.1],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.062], [0.1, 0.062], [0.14, 0.05], [0.158, 0.025]],
            14,
        ),
    );
    o.pon(
        p,
        Canon,
        chapa(
            &Plano::frente([x, y + 0.175, 0.15], 0.0),
            &octo([0.032, 0.055], [0.014, 0.008]),
            [-0.01, 0.018],
            0.004,
        ),
    );
    o.pon(
        p,
        Ojo,
        torno(
            [x, y + 0.19, 0.165],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.024], [0.01, 0.02], [0.016, 0.01]],
            10,
        ),
    );
    for d in [1.0, -1.0] {
        o.fina(
            p,
            Oscuro,
            disco(
                [x + d * 0.055, y + 0.19, 0.1],
                [x + d * 0.07, y + 0.19, 0.1],
                0.02,
                8,
            ),
        )
    }
    // Los soportes de debajo.
    o.fina(
        p,
        Oscuro,
        bloque(
            [x - 0.05, x + 0.05],
            [y - 0.12, y - 0.07],
            [0.02, 0.16],
            0.015,
        ),
    );
}

/// El escudo largo que cuelga fuera, a un lado.
fn escudo(o: &mut Obra, s: f32) {
    let t = Parte {
        hueso: TORSO,
        placa: if s > 0.0 { 1 } else { 2 },
        s,
    };
    o.pon(
        t,
        Oscuro,
        bloque([0.44, 0.54], [1.2, 1.38], [-0.32, -0.1], 0.025),
    );
    o.pon(
        t,
        Canon,
        bloque([0.52, 0.585], [1.16, 1.34], [-0.28, -0.14], 0.02),
    );
    let p = Parte { hueso: ESCUDO, ..t };
    let q = Plano::lado([0.58, 1.2, -0.2]);
    let forma = [
        [-0.07, -0.49],
        [0.11, -0.49],
        [0.17, -0.43],
        [0.185, 0.02],
        [0.2, 0.33],
        [0.15, 0.4],
        [-0.11, 0.4],
        [-0.17, 0.34],
        [-0.165, 0.0],
        [-0.14, -0.42],
    ];
    o.pon(p, Blindaje, chapa(&q, &forma, [0.0, 0.075], 0.014));
    // La chapa de fuera y el canto claro de delante.
    let dentro: Vec<P2> = forma
        .iter()
        .map(|[a, b]| [a * 0.84 - 0.005, b * 0.93 - 0.003])
        .collect();
    o.pon(p, Blindaje, chapa(&q, &dentro, [0.06, 0.088], 0.008));
    o.pon(
        p,
        Claro,
        prisma(
            &q,
            &[[0.18, 0.05], [0.196, 0.32], [0.205, 0.32], [0.19, 0.05]],
            [0.014, 0.06],
        ),
    );
    o.fina(
        p,
        Adorno,
        prisma(
            &q,
            &[[0.186, 0.26], [0.19, 0.335], [0.206, 0.325], [0.202, 0.26]],
            [0.01, 0.07],
        ),
    );
    // Las franjas y las marcas.
    o.pon(
        p,
        Claro,
        prisma(
            &q,
            &[[0.0, -0.28], [0.045, -0.28], [0.06, 0.14], [0.015, 0.14]],
            [0.07, 0.0905],
        ),
    );
    o.pon(
        p,
        Claro,
        prisma(
            &q,
            &[
                [-0.065, 0.27],
                [-0.025, 0.27],
                [-0.02, 0.365],
                [-0.06, 0.365],
            ],
            [0.07, 0.0905],
        ),
    );
    for k in 0..3 {
        let z = 0.055 - 0.05 * k as f32;
        for a in [1.0, -1.0] {
            o.fina(
                p,
                Claro,
                prisma(
                    &q,
                    &if a > 0.0 {
                        [
                            [z, 0.208],
                            [z + 0.012, 0.208],
                            [z - 0.008, 0.234],
                            [z - 0.02, 0.234],
                        ]
                    } else {
                        [
                            [z - 0.02, 0.182],
                            [z - 0.008, 0.182],
                            [z + 0.012, 0.208],
                            [z, 0.208],
                        ]
                    },
                    [0.07, 0.0905],
                ),
            )
        }
    }
    for (a, b, w, h) in [
        (0.0, -0.335, 0.014, 0.0025),
        (0.0, -0.36, 0.014, 0.0025),
        (-0.0125, -0.3475, 0.0025, 0.0125),
        (0.0125, -0.3475, 0.0025, 0.0125),
    ] {
        o.fina(
            p,
            Claro,
            prisma(
                &q.corre([a, b], 0.0),
                &octo([w, h], [0.0; 2]),
                [0.07, 0.0905],
            ),
        )
    }
    // Los dos agarraderos de abajo, los pasadores y los tornillos.
    for a in [0.045, -0.065] {
        o.pon(
            p,
            Oscuro,
            chapa(
                &q.corre([a, -0.36], 0.0),
                &octo([0.013, 0.062], [0.01, 0.01]),
                [0.07, 0.108],
                0.006,
            ),
        )
    }
    for (a, b) in [
        (0.13, 0.3),
        (-0.13, 0.32),
        (0.135, -0.05),
        (0.11, -0.4),
        (-0.1, -0.4),
        (-0.14, 0.02),
        (0.14, 0.12),
    ] {
        o.fina(
            p,
            Oscuro,
            prisma(&q.corre([a, b], 0.0), &circulo(0.011, 6), [0.06, 0.096]),
        )
    }
    for (a, b) in [(0.15, -0.1), (-0.145, -0.03)] {
        o.fina(
            p,
            Canon,
            bloque(
                [0.58, 0.675],
                [1.2 + b - 0.02, 1.2 + b + 0.02],
                [-0.2 + a - 0.014, -0.2 + a + 0.014],
                0.005,
            ),
        )
    }
    o.fina(
        p,
        Canon,
        prisma(
            &q,
            &[[0.15, -0.43], [0.172, -0.41], [0.18, -0.3], [0.165, -0.3]],
            [0.01, 0.065],
        ),
    );
}

fn pata(o: &mut Obra, i: usize, s: f32) {
    let placa = 4 + i;
    // ---- El muslo: un cajón que sale hacia delante y hacia fuera ----
    let m = Parte {
        hueso: MUSLO + i,
        placa,
        s,
    };
    let d = resta(RODILLA, CADERA);
    let n = unitario(d);
    let u = unitario(vectorial([0.0, 1.0, 0.0], n));
    let v = vectorial(n, u);
    let pl = |t: f32, a: f32, b: f32| Plano {
        o: suma(CADERA, suma(por(d, t), suma(por(u, a), por(v, b)))),
        u,
        v,
        n,
    };
    o.pon(m, Oscuro, bola([0.21, 0.88, 0.0], 0.1, [1.0, 0.0, 0.0], 10));
    o.pon(
        m,
        Oscuro,
        loft(&[
            pl(0.0, 0.0, 0.0).seccion(&octo([0.08, 0.08], [0.02; 2]), 0.0),
            pl(1.0, 0.0, -0.01).seccion(&octo([0.08, 0.06], [0.02; 2]), 0.0),
        ]),
    );
    let caj = |t: f32, w: f32, a: f32, b: f32| {
        pl(t, 0.0, (a + b) / 2.0).seccion(&octo([w, (b - a) / 2.0], [0.04, 0.02]), 0.0)
    };
    o.pon(
        m,
        Blindaje,
        loft(&[
            caj(0.02, 0.09, -0.03, 0.1),
            caj(0.15, 0.115, -0.07, 0.13),
            caj(0.62, 0.115, -0.1, 0.13),
            caj(0.9, 0.1, -0.06, 0.08),
        ]),
    );
    // La chapa clara de encima, con su pico blanco, y las pestañas.
    let w = Plano {
        o: pl(0.4, 0.0, 0.128).o,
        u,
        v: n,
        n: v,
    };
    o.pon(
        m,
        Blindaje,
        chapa(&w, &octo([0.09, 0.1], [0.03, 0.03]), [-0.01, 0.018], 0.006),
    );
    for a in [1.0, -1.0] {
        o.fina(
            m,
            Claro,
            prisma(
                &w,
                &[
                    [0.0, -0.035],
                    [0.0, -0.06],
                    [a * 0.05, -0.005],
                    [a * 0.05, 0.02],
                ],
                [0.01, 0.021],
            ),
        )
    }
    for a in [-0.05, 0.0, 0.05] {
        o.fina(
            m,
            Oscuro,
            chapa(
                &w.corre([a, -0.105], 0.0),
                &octo([0.014, 0.03], [0.006; 2]),
                [-0.02, 0.03],
                0.004,
            ),
        )
    }
    // Los costados, con el hueco de varios lados.
    for a in [1.0, -1.0] {
        let q = Plano {
            o: pl(0.45, a * 0.115, 0.0).o,
            u: n,
            v,
            n: por(u, a),
        };
        o.pon(
            m,
            Oscuro,
            prisma(
                &q,
                &[
                    [-0.07, -0.06],
                    [-0.09, -0.01],
                    [-0.04, 0.05],
                    [0.05, 0.03],
                    [0.07, -0.03],
                    [0.03, -0.08],
                ],
                [-0.01, 0.006],
            ),
        );
        o.fina(
            m,
            Blindaje,
            prisma(
                &q.corre([0.03, -0.02], 0.0),
                &circulo(0.03, 6),
                [0.0, 0.012],
            ),
        );
        o.fina(
            m,
            Blindaje,
            prisma(
                &q.corre([-0.035, -0.015], 0.0),
                &circulo(0.036, 6),
                [0.0, 0.012],
            ),
        );
        for (x, y) in [(-0.1, 0.09), (0.05, 0.085), (0.1, 0.05)] {
            o.fina(
                m,
                Oscuro,
                prisma(&q.corre([x, y], 0.0), &circulo(0.009, 6), [-0.01, 0.008]),
            )
        }
    }
    o.fina(
        m,
        Oscuro,
        cil(pl(0.3, 0.05, -0.1).o, pl(1.0, 0.05, -0.05).o, 0.016, 6),
    );
    // ---- El escudo de la cadera, con sus tres ladrillos ----
    let c = Parte {
        hueso: FALDON + i,
        placa,
        s,
    };
    o.pon(
        c,
        Oscuro,
        bloque([0.27, 0.54], [0.84, 0.92], [-0.07, 0.01], 0.02),
    );
    o.pon(
        c,
        Blindaje,
        disco([0.47, 0.88, -0.03], [0.54, 0.88, -0.03], 0.06, 12),
    );
    let q = Plano::lado_torcido([0.54, 0.72, -0.05], 0.1, 0.16);
    o.pon(
        c,
        Blindaje,
        chapa(
            &q,
            &[
                [-0.13, -0.23],
                [0.06, -0.26],
                [0.12, -0.2],
                [0.125, 0.18],
                [0.08, 0.245],
                [-0.1, 0.245],
                [-0.14, 0.2],
            ],
            [0.0, 0.085],
            0.014,
        ),
    );
    o.pon(
        c,
        Claro,
        prisma(
            &q,
            &[[0.118, -0.18], [0.13, -0.18], [0.134, 0.17], [0.12, 0.17]],
            [0.015, 0.07],
        ),
    );
    o.pon(
        c,
        Blindaje,
        chapa(
            &q,
            &[
                [-0.105, -0.19],
                [0.03, -0.215],
                [0.09, -0.16],
                [0.09, 0.15],
                [0.055, 0.205],
                [-0.085, 0.205],
                [-0.115, 0.17],
            ],
            [0.075, 0.1],
            0.008,
        ),
    );
    for k in 0..3 {
        let b = Plano {
            o: q.en([-0.02, 0.085 - 0.075 * k as f32], 0.0),
            u: suma(por(q.u, 0.95), por(q.v, 0.31)),
            v: suma(por(q.v, 0.95), por(q.u, -0.31)),
            n: q.n,
        };
        o.pon(
            c,
            Oscuro,
            chapa(&b, &octo([0.07, 0.026], [0.01; 2]), [0.09, 0.13], 0.008),
        );
    }
    for (a, b) in [
        (0.07, 0.19),
        (-0.09, 0.19),
        (-0.1, -0.16),
        (0.03, -0.19),
        (0.08, 0.0),
    ] {
        o.fina(
            c,
            Oscuro,
            prisma(&q.corre([a, b], 0.0), &circulo(0.011, 6), [0.07, 0.105]),
        )
    }
    for a in [1.0, -1.0] {
        o.fina(
            c,
            Claro,
            prisma(
                &q.corre([0.03, 0.155], 0.0),
                &[
                    [0.0, 0.0],
                    [-0.022, a * 0.02],
                    [-0.022, a * 0.024],
                    [0.004, 0.0],
                ],
                [0.09, 0.103],
            ),
        )
    }
    // La pala oscura de detrás.
    let q = Plano::lado_torcido([0.5, 0.47, -0.13], 0.06, 0.2);
    o.pon(
        c,
        Oscuro,
        chapa(
            &q,
            &[[-0.06, -0.19], [0.03, -0.19], [0.06, 0.16], [-0.05, 0.16]],
            [0.0, 0.045],
            0.01,
        ),
    );
    o.fina(
        c,
        Canon,
        chapa(
            &q,
            &[[-0.035, -0.15], [0.01, -0.15], [0.03, 0.08], [-0.03, 0.08]],
            [0.03, 0.05],
            0.004,
        ),
    );
    // ---- La rodilla y la espinilla ----
    let t = Parte {
        hueso: TIBIA + i,
        placa,
        s,
    };
    let [kx, ky, kz] = RODILLA;
    o.pon(
        t,
        Oscuro,
        cil([kx - 0.1, ky, kz], [kx + 0.1, ky, kz], 0.06, 12),
    );
    for a in [1.0, -1.0] {
        o.pon(
            t,
            Blindaje,
            disco([kx + a * 0.1, ky, kz], [kx + a * 0.15, ky, kz], 0.072, 14),
        );
        o.fina(
            t,
            Oscuro,
            disco([kx + a * 0.14, ky, kz], [kx + a * 0.156, ky, kz], 0.03, 10),
        );
    }
    // La losa que cuelga por delante.
    let f = Plano::frente([kx + 0.005, 0.47, kz + 0.095], 0.05);
    let losa = [
        [-0.1, -0.26],
        [0.1, -0.26],
        [0.125, -0.15],
        [0.14, -0.1],
        [0.14, 0.22],
        [0.115, 0.25],
        [-0.115, 0.25],
        [-0.14, 0.22],
        [-0.14, -0.1],
        [-0.125, -0.15],
    ];
    o.pon(t, Blindaje, chapa(&f, &losa, [-0.01, 0.05], 0.016));
    o.pon(
        t,
        Oscuro,
        cil(
            f.en([-0.085, 0.255], 0.0),
            f.en([0.085, 0.255], 0.0),
            0.042,
            12,
        ),
    );
    for a in [1.0, -1.0] {
        o.pon(
            t,
            Blindaje,
            chapa(
                &f.corre([a * 0.108, 0.23], 0.0),
                &octo([0.026, 0.055], [0.022, 0.006]),
                [-0.035, 0.056],
                0.008,
            ),
        );
        o.fina(
            t,
            Claro,
            prisma(
                &f.corre([a * 0.108, 0.215], 0.0),
                &octo([0.007, 0.036], [0.0; 2]),
                [0.05, 0.058],
            ),
        );
        o.pon(
            t,
            Oscuro,
            chapa(
                &f.corre([a * 0.1, -0.055], 0.0),
                &octo([0.015, 0.045], [0.012; 2]),
                [0.04, 0.068],
                0.006,
            ),
        );
        o.pon(
            t,
            Blindaje,
            bloque(
                [kx + 0.005 + a * 0.08 - 0.022, kx + 0.005 + a * 0.08 + 0.022],
                [0.19, 0.25],
                [kz + 0.085, kz + 0.16],
                0.008,
            ),
        );
        o.fina(
            t,
            Canon,
            prisma(
                &f.corre([a * 0.045, -0.2], 0.0),
                &[
                    [-0.008, -0.03],
                    [0.004, -0.03],
                    [0.008, 0.03],
                    [-0.004, 0.03],
                ],
                [0.04, 0.056],
            ),
        );
        o.pon(
            t,
            Blindaje,
            chapa(
                &Plano {
                    n: [a, 0.0, 0.0],
                    ..Plano::lado([kx + 0.005, 0.5, kz + 0.06])
                },
                &[[-0.06, -0.14], [0.05, -0.2], [0.05, 0.15], [-0.03, 0.15]],
                [0.1, 0.135],
                0.01,
            ),
        );
    }
    o.fina(
        t,
        Oscuro,
        prisma(
            &f.corre([0.0, -0.2], 0.0),
            &octo([0.062, 0.045], [0.0; 2]),
            [0.04, 0.0535],
        ),
    );
    o.pon(
        t,
        Adorno,
        prisma(
            &f,
            &[
                [0.035, -0.045],
                [0.062, -0.045],
                [0.058, 0.165],
                [0.031, 0.165],
            ],
            [0.04, 0.0535],
        ),
    );
    o.fina(
        t,
        Canon,
        prisma(
            &f.corre([-0.08, 0.13], 0.0),
            &circulo(0.022, 8),
            [0.04, 0.053],
        ),
    );
    for (a, b) in [(0.085, -0.13), (-0.085, -0.13)] {
        o.fina(
            t,
            Canon,
            prisma(&f.corre([a, b], 0.0), &circulo(0.01, 6), [0.04, 0.054]),
        )
    }
    // El hueso de la espinilla, el émbolo y sus dos chapas.
    let d = resta(TOBILLO, RODILLA);
    let pl = |t: f32| {
        let n = unitario(d);
        Plano {
            o: suma(RODILLA, por(d, t)),
            u: [1.0, 0.0, 0.0],
            v: vectorial(n, [1.0, 0.0, 0.0]),
            n,
        }
    };
    let sec = |t: f32, w: f32, g: f32| pl(t).seccion(&octo([w, g], [0.014; 2]), 0.0);
    o.pon(
        t,
        Oscuro,
        loft(&[
            sec(0.05, 0.065, 0.06),
            sec(0.5, 0.055, 0.06),
            sec(0.75, 0.04, 0.045),
            sec(0.97, 0.035, 0.035),
        ]),
    );
    o.pon(
        t,
        Claro,
        cil(
            suma(pl(0.5).o, [0.0, 0.03, 0.07]),
            suma(pl(0.95).o, [0.0, 0.0, 0.055]),
            0.016,
            8,
        ),
    );
    o.pon(
        t,
        Oscuro,
        cil(
            suma(pl(0.3).o, [0.0, 0.03, 0.07]),
            suma(pl(0.62).o, [0.0, 0.0, 0.066]),
            0.026,
            8,
        ),
    );
    let sesgo = unitario([0.0, -d[1], -d[2]]);
    for a in [1.0, -1.0] {
        let q = Plano {
            o: suma(pl(0.62).o, [0.0, 0.0, -0.01]),
            u: unitario(vectorial([1.0, 0.0, 0.0], sesgo)),
            v: sesgo,
            n: [a, 0.0, 0.0],
        };
        o.pon(
            t,
            Blindaje,
            chapa(
                &q,
                &[
                    [-0.05, -0.17],
                    [0.035, -0.17],
                    [0.06, -0.12],
                    [0.06, 0.13],
                    [0.035, 0.18],
                    [-0.04, 0.18],
                    [-0.06, 0.14],
                    [-0.065, -0.12],
                ],
                [0.07, 0.11],
                0.012,
            ),
        );
        o.fina(
            t,
            Oscuro,
            prisma(&q.corre([0.0, 0.14], 0.0), &circulo(0.009, 6), [0.1, 0.116]),
        );
        o.fina(
            t,
            Oscuro,
            prisma(
                &q.corre([0.0, -0.13], 0.0),
                &circulo(0.009, 6),
                [0.1, 0.116],
            ),
        );
    }
    // ---- El pie: garras con una placa en cada dedo ----
    let g = Parte {
        hueso: PIE + i,
        placa,
        s,
    };
    let [x, y, z] = TOBILLO;
    o.pon(g, Oscuro, bola([x, y, z], 0.052, [1.0, 0.0, 0.0], 12));
    o.pon(
        g,
        Oscuro,
        loft(&[
            Plano::arriba([x, 0.05, z]).seccion(&octo([0.06, 0.09], [0.02; 2]), 0.0),
            Plano::arriba([x, 0.13, z]).seccion(&octo([0.045, 0.05], [0.015; 2]), 0.0),
        ]),
    );
    let mut dedo = |dx: f32, dz: f32, gira: f32, w: f32, alto: f32, largo_: f32| {
        let (s1, c1) = gira.sin_cos();
        let en = |a: f32, b: f32, c: f32| [x + dx + a * c1 + c * s1, b, z + dz - a * s1 + c * c1];
        let sec = |c: f32, w: f32, y0: f32, y1: f32| {
            vec![en(-w, y0, c), en(w, y0, c), en(w, y1, c), en(-w, y1, c)]
        };
        o.pon(
            g,
            Oscuro,
            loft(&[sec(-largo_, 0.022, 0.05, 0.1), sec(0.0, 0.022, 0.03, 0.09)]),
        );
        o.pon(
            g,
            Blindaje,
            loft(&[
                sec(-0.02, w, 0.03, alto - 0.03),
                sec(0.0, w, 0.0, alto),
                sec(0.03, w, 0.0, alto),
                sec(0.045, w * 0.85, 0.01, alto - 0.02),
            ]),
        );
        o.pon(
            g,
            Oscuro,
            loft(&[
                sec(-0.005, w * 0.7, alto - 0.02, alto + 0.012),
                sec(0.045, w * 0.7, alto - 0.05, alto - 0.006),
            ]),
        );
        o.fina(
            g,
            Canon,
            loft(&[
                sec(0.04, w * 0.4, 0.02, 0.07),
                sec(0.05, w * 0.35, 0.02, 0.065),
            ]),
        );
        o.fina(
            g,
            Claro,
            loft(&[
                sec(0.045, w * 0.28, 0.0, 0.04),
                sec(0.085, w * 0.2, 0.0, 0.012),
            ]),
        );
    };
    dedo(0.055, 0.17, 0.05, 0.042, 0.23, 0.12);
    dedo(-0.055, 0.17, -0.05, 0.042, 0.23, 0.12);
    dedo(0.135, 0.03, 1.2, 0.036, 0.17, 0.1);
    dedo(-0.135, 0.03, -1.2, 0.036, 0.17, 0.1);
    dedo(0.075, -0.14, 2.7, 0.044, 0.21, 0.1);
    dedo(-0.075, -0.14, -2.7, 0.044, 0.21, 0.1);
}
