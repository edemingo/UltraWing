//! Las piezas de una torre de cohetes: cuatro patas con un aro, la cabina con su visor y las dos cabezas en cuña con sus
//! tubos. Como las de la otra: trozos convexos de caras planas, cada uno unido a un hueso. Miran hacia +z.

use super::cohetes::{LADO, TUBOS, tubo as sitio_de_tubo};
use super::piezas::{
    BASE, CABINA, Obra, Pieza, Tono, caja, de_frente, entre, ochavada, perfil, prisma, regular,
};
use crate::cohetes::RADIO;
use crate::mates::*;
use crate::mecha::piezas::{Poligonos, unir};
use std::f32::consts::PI;
use std::sync::OnceLock;

/// Los huesos, además de la base y la cabina. El origen de una cabeza está en el eje de las dos.
pub const CABEZAS: [usize; 2] = [2, 3];
pub const HUESOS: usize = 4;

/// Todas, una sola vez.
pub fn piezas() -> &'static [Pieza] {
    static PIEZAS: OnceLock<Vec<Pieza>> = OnceLock::new();
    PIEZAS.get_or_init(|| {
        let mut obra = Obra::default();
        base(&mut obra);
        cabina(&mut obra);
        for (cual, lado) in [1.0, -1.0].into_iter().enumerate() {
            cabeza(&mut obra, cual, lado);
        }
        obra.piezas()
    })
}

/// Un corte de una pata: a qué distancia y altura, la mitad de su ancho y la de su grueso.
fn corte(rumbo: f32, [lejos, y, ancho, grueso]: [f32; 4]) -> Vec<V3> {
    let (s, c) = rumbo.sin_cos();
    [(-1.0, -1.0), (1.0, -1.0), (0.8, 1.0), (-0.8, 1.0)]
        .map(|(a, b)| {
            [
                s * lejos + c * ancho * a,
                y + grueso * b,
                c * lejos - s * ancho * a,
            ]
        })
        .to_vec()
}

fn base(obra: &mut Obra) {
    obra.pon(BASE, Tono::Oscuro, prisma([0.3, 0.62], [1.2, 1.25]));
    obra.pon(BASE, Tono::Negro, prisma([0.62, 0.72], [1.05, 1.05]));
    for i in 0..4 {
        let rumbo = PI / 4.0 + i as f32 * PI / 2.0;
        let tramos = [
            [0.95, 0.46, 0.42, 0.16],
            [1.5, 0.44, 0.4, 0.15],
            [2.0, 0.2, 0.3, 0.09],
            [2.2, 0.1, 0.28, 0.05],
        ];
        let tonos = [Tono::Cuerpo, Tono::Claro, Tono::Oscuro];
        for (par, tono) in tramos.windows(2).zip(tonos) {
            obra.pon(BASE, tono, unir(corte(rumbo, par[0]), corte(rumbo, par[1])));
        }
        // El pie, que se mete en el casco: ni es plano del todo, ni el borde de la cubierta está a su altura.
        let (s, c) = rumbo.sin_cos();
        let pie = |y: f32, parte: f32| -> Vec<V3> {
            [(-1.0, 1.0), (1.0, 0.7), (1.0, -0.7), (-1.0, -1.0)]
                .map(|(largo, ancho)| {
                    let (l, a) = (2.3 + 0.3 * largo * parte, 0.42 * ancho * parte);
                    [s * l + c * a, y, c * l - s * a]
                })
                .to_vec()
        };
        obra.pon(BASE, Tono::Claro, unir(pie(-1.15, 1.0), pie(0.13, 0.85)));
    }
}

fn cabina(obra: &mut Obra) {
    let mut pon = |tono, trozo| obra.pon(CABINA, tono, trozo);
    pon(Tono::Cuerpo, prisma([0.72, 0.88], [1.15, 1.15]));
    let cuello = ochavada([-0.4, 0.4], [0.86, 1.75], [-0.85, 0.5], 0.12);
    pon(Tono::Oscuro, cuello);
    // El morro, con su visor.
    let detras = de_frente([0.34, 0.95], [0.3, 1.7], [0.48; 2]);
    let delante = de_frente([0.24, 1.05], [0.2, 1.4], [0.85, 0.72]);
    pon(Tono::Cuerpo, unir(detras, delante));
    let visor = |z: f32| de_frente([0.15, 1.16], [0.13, 1.3], [z, z - 0.04]);
    pon(Tono::Luz, unir(visor(0.8), visor(0.85)));
    let arriba = ochavada([-0.44, 0.44], [1.62, 1.95], [-1.0, 0.15], 0.1);
    pon(Tono::Cuerpo, arriba);
    pon(
        Tono::Claro,
        caja([-0.28, 0.28], [1.92, 2.0], [-0.85, 0.0], 0.0),
    );
    // El eje de las cabezas.
    let en = |x: f32| -> Vec<V3> {
        [[0.0, 0.14], [0.14, 0.0], [0.0, -0.14], [-0.14, 0.0]]
            .map(|[y, z]| [x, 1.5 + y, z])
            .to_vec()
    };
    pon(Tono::Negro, unir(en(-0.62), en(0.62)));
}

/// Una caja de pie con las esquinas cortadas: la mitad de lo que mide y dónde está.
fn octogono([ancho, alto]: [f32; 2], corta: f32, z: f32) -> Vec<V3> {
    let (w, h, c) = (ancho, alto, corta);
    [
        [-w + c, -h],
        [w - c, -h],
        [w, -h + c],
        [w, h - c],
        [w - c, h],
        [-w + c, h],
        [-w, h - c],
        [-w, -h + c],
    ]
    .map(|[x, y]| [x, y, z])
    .to_vec()
}

/// Un tubo o un cohete, alrededor de un sitio de la boca.
fn redondo([x, y]: [f32; 2], [z0, z1]: [f32; 2], [r0, r1]: [f32; 2]) -> Poligonos {
    let en = |z: f32, r: f32| -> Vec<V3> {
        let borde = regular(8, 0.0, r).into_iter();
        borde.map(|[a, _, b]| [x + a, y + b, z]).collect()
    };
    unir(en(z0, r0), en(z1, r1))
}

/// Una de las dos: el cuerpo en cuña, el marco de la boca y los tubos, cada uno con su cohete.
fn cabeza(obra: &mut Obra, cual: usize, lado: f32) {
    const ANCHO: f32 = 0.86;
    const ALTO: f32 = 0.44;
    const CORTA: f32 = 0.13;
    const Z: [f32; 2] = [-1.3, 1.05];
    let hueso = CABEZAS[cual];
    let desde = obra.cuantas();
    let mide = |k: f32| [ANCHO * k, ALTO * k];
    let largo = Z[1] - Z[0];
    let codo = Z[0] + 0.45 * largo;
    let mut pon = |tono, trozo| obra.pon(hueso, tono, trozo);
    let cola = octogono([0.72 * ANCHO, 0.7 * ALTO], 0.7 * CORTA, Z[0]);
    pon(Tono::Cuerpo, unir(cola, octogono(mide(1.0), CORTA, codo)));
    pon(
        Tono::Cuerpo,
        unir(
            octogono(mide(1.0), CORTA, codo),
            octogono(mide(1.0), CORTA, Z[1] - 0.2),
        ),
    );
    pon(
        Tono::Oscuro,
        unir(
            octogono(mide(0.97), CORTA, Z[1] - 0.2),
            octogono(mide(0.97), CORTA, Z[1] - 0.08),
        ),
    );
    // El marco de la boca, hueco.
    let [w, h] = mide(1.07);
    let fuera = |z: f32| octogono([w, h], 1.1 * CORTA, z);
    let dentro = |z: f32| octogono([w - 0.12, h - 0.12], 0.88 * CORTA, z);
    let marco = [Z[1] - 0.24, Z[1] + 0.06].map(|z| (fuera(z), dentro(z)));
    for i in 0..8 {
        let j = (i + 1) % 8;
        let en = |k: usize| {
            let (f, d) = &marco[k];
            vec![d[i], f[i], f[j], d[j]]
        };
        pon(Tono::Claro, unir(en(0), en(1)));
    }
    // Las planchas del costado y del techo, y la franja.
    let costado = caja(
        entre(lado * (ANCHO - 0.03), lado * (ANCHO + 0.04)),
        [-0.1 * ALTO, 0.55 * ALTO],
        [Z[0] + 0.5 * largo, Z[1] - 0.42],
        0.0,
    );
    pon(Tono::Claro, costado);
    pon(
        Tono::Claro,
        caja(
            [-0.5 * ANCHO, 0.5 * ANCHO],
            [0.9 * ALTO, ALTO + 0.03],
            [codo, Z[1] - 0.45],
            0.0,
        ),
    );
    pon(
        Tono::Franja,
        caja(
            [-0.34 * ANCHO, 0.34 * ANCHO],
            [0.9 * ALTO, ALTO + 0.05],
            [Z[1] - 0.42, Z[1] - 0.33],
            0.0,
        ),
    );
    let franja = [[0.62, -0.42], [0.5, -0.42], [0.1, 0.42], [0.22, 0.42]];
    pon(
        Tono::Franja,
        perfil(&franja, [lado * (ANCHO - 0.02), lado * (ANCHO + 0.03)], 0.0),
    );
    // Las toberas de detrás.
    for x in [-0.3, 0.3] {
        for y in [-0.28, 0.28] {
            let sitio = [x * ANCHO, y * ALTO];
            let tobera = redondo(sitio, [Z[0] - 0.09, Z[0] + 0.02], [0.1375, 0.1125]);
            obra.fina(hueso, Tono::Negro, tobera);
        }
    }
    let fondo = Z[1] - 0.07;
    for tubo in 0..TUBOS {
        let sitio = sitio_de_tubo(tubo);
        obra.pon(
            hueso,
            Tono::Negro,
            redondo(sitio, [fondo - 0.02, fondo + 0.012], [0.13; 2]),
        );
        // El cohete, que se ve mientras no ha salido.
        let desde = obra.cuantas();
        // Asoma la cabeza, con su aro.
        let tramos = [
            (Tono::Blanco, [0.0, 0.19], [1.0, 1.0]),
            (Tono::Carga, [0.1, 0.12], [1.03, 1.03]),
            (Tono::Blanco, [0.19, 0.213], [1.0, 0.87]),
            (Tono::Blanco, [0.213, 0.236], [0.87, 0.3]),
        ];
        for (tono, z, radios) in tramos {
            let tramo = redondo(sitio, z.map(|z| fondo + z), radios.map(|r| r * RADIO));
            obra.pon(hueso, tono, tramo);
        }
        obra.es_cohete(desde, cual * TUBOS + tubo);
    }
    // Cada una, a su lado.
    obra.correr(desde, lado * LADO);
}

#[cfg(test)]
mod tests {
    use super::super::cohetes::{BOCA, MEDIOS};
    use super::super::{Medidas, piezas::Pieza as P};
    use super::*;

    #[test]
    fn las_piezas_son_macizas_y_miran_hacia_fuera() {
        for (i, pieza) in piezas().iter().enumerate() {
            let volumen: f32 = (pieza.triangulos.iter())
                .map(|([a, b, c], _)| escalar(*a, vectorial(*b, *c)) / 6.0)
                .sum();
            assert!(volumen > 1e-6, "{i} {:?} {volumen}", pieza.tono);
        }
        let total: usize = piezas().iter().map(|p| p.triangulos.len()).sum();
        assert!((1500..4500).contains(&total), "{total}");
    }

    #[test]
    fn cada_cabeza_lleva_sus_diez_cohetes_y_mide_lo_que_dice() {
        let suyas = |hueso: usize| piezas().iter().filter(move |p| p.hueso == hueso);
        for (cual, hueso) in CABEZAS.into_iter().enumerate() {
            let mut cohetes: Vec<_> = suyas(hueso).filter_map(|p| p.cohete).collect();
            cohetes.dedup();
            let quiero: Vec<_> = (0..TUBOS).map(|t| cual * TUBOS + t).collect();
            assert_eq!(cohetes, quiero);
            let puntos = |p: &P| -> Vec<V3> { p.triangulos.iter().flat_map(|(t, _)| *t).collect() };
            let lado = if cual == 0 { LADO } else { -LADO };
            for [x, y, z] in suyas(hueso).flat_map(puntos) {
                assert!((x - lado).abs() < MEDIOS[0] + 0.01 && y.abs() < MEDIOS[1] + 0.03);
                assert!(z < BOCA + 0.2 && z > -MEDIOS[2] - 0.25);
            }
        }
        let alto = (suyas(CABINA).flat_map(|p| &p.triangulos))
            .flat_map(|(t, _)| t.map(|v| v[1]))
            .fold(0.0, f32::max);
        assert!((alto - 2.0).abs() < 0.01 && alto > Medidas::COHETES.eje);
    }
}
