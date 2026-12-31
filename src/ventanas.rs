//! Las ventanas de los edificios y de las Torres, y las luces de los costados de las naves capitales: líneas de luz de tres
//! estilos, que se pueden mezclar.

use crate::escena::rgb;
use crate::mates::*;

/// Cómo son las de un sitio.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estilo {
    /// Una línea fina que da la vuelta entera.
    Continua,
    /// Una banda ancha de cristal con el filo encendido.
    Ventanal,
    /// Una línea larga, un corte y un trazo corto.
    Corte,
}

pub const ESTILOS: [Estilo; 3] = [Estilo::Continua, Estilo::Ventanal, Estilo::Corte];
/// Para que haya de los tres.
pub const MEZCLADAS: &str = "Mezcladas";

impl Estilo {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Continua => "Continua",
            Self::Ventanal => "Ventanal",
            Self::Corte => "Corte",
        }
    }
}

/// Lo que ocupa una banda a lo alto, en veces lo que mide la ventana y desde su centro, y lo que brilla.
#[derive(Clone, Copy, Debug)]
pub struct Banda {
    pub altos: [f32; 2],
    pub luz: f32,
}

/// Lo que se ha elegido para todas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ventanas {
    /// Ninguno, si van mezclados.
    pub estilo: Option<Estilo>,
    /// En tanto por ciento.
    pub grosor: f32,
    pub color: u32,
    pub color_altas: u32,
}

impl Default for Ventanas {
    fn default() -> Self {
        Self {
            estilo: None,
            grosor: 100.0,
            color: 0xFFB84D,
            color_altas: 0x59D9FF,
        }
    }
}

impl Ventanas {
    /// El de un sitio, según un número que siempre es el suyo.
    pub fn toca(&self, cual: usize) -> Estilo {
        self.estilo.unwrap_or(ESTILOS[cual % ESTILOS.len()])
    }

    /// El color de las de abajo y el de las de arriba.
    pub fn colores(&self) -> [V3; 2] {
        [self.color, self.color_altas].map(rgb)
    }

    /// Las bandas de un estilo, una encima de otra.
    pub fn bandas(&self, estilo: Estilo) -> Vec<Banda> {
        let g = self.grosor / 100.0;
        let banda = |altos, luz| Banda { altos, luz };
        match estilo {
            Estilo::Continua => vec![banda([-0.28 * g, 0.28 * g], 1.0)],
            Estilo::Ventanal => vec![
                banda([-0.95, 0.95 - 0.35 * g], 0.4),
                banda([0.95 - 0.35 * g, 0.95], 1.0),
            ],
            Estilo::Corte => vec![banda([-0.4 * g, 0.4 * g], 1.0)],
        }
    }
}

/// Los trozos de una pared que ocupa la línea, de 0 a 1, desde la esquina que dobla.
pub fn trozos(estilo: Estilo) -> &'static [[f32; 2]] {
    match estilo {
        Estilo::Corte => &[[0.0, 0.64], [0.70, 0.80]],
        _ => &[[0.0, 1.0]],
    }
}

/// Lo que se repite el corte a lo largo de un costado: el trazo largo, y dónde está el corto.
const LARGO: f32 = 34.0;
const CORTO: [f32; 2] = [37.0, 44.0];
const CADA: f32 = 47.0;

/// Los trozos de un costado que ocupa la línea entre dos sitios. El dibujo del corte se cuenta desde otro, para que siga
/// igual aunque el costado tenga resaltes.
pub fn trozos_del_costado(estilo: Estilo, desde: f32, [a, b]: [f32; 2]) -> Vec<[f32; 2]> {
    if estilo != Estilo::Corte {
        return vec![[a, b]];
    }
    let de = ((a - desde) / CADA).floor() as i32;
    let hasta = ((b - desde) / CADA).ceil() as i32;
    (de..hasta)
        .map(|i| desde + CADA * i as f32)
        .flat_map(|z| [[z, z + LARGO], CORTO.map(|c| z + c)])
        .map(|[p, q]| [p.max(a), q.min(b)])
        .filter(|[p, q]| q - p > 0.05)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mezcladas_salen_los_tres_y_si_se_elige_uno_todas_son_de_ese() {
        let mut v = Ventanas::default();
        assert_eq!([0, 1, 2, 3].map(|i| v.toca(i)), {
            let [a, b, c] = ESTILOS;
            [a, b, c, a]
        });
        for estilo in ESTILOS {
            v.estilo = Some(estilo);
            assert!((0..9).all(|i| v.toca(i) == estilo));
        }
    }

    #[test]
    fn el_grosor_no_saca_la_linea_de_su_banda() {
        for grosor in [25.0, 100.0, 200.0] {
            let v = Ventanas {
                grosor,
                ..Ventanas::default()
            };
            for b in ESTILOS.into_iter().flat_map(|e| v.bandas(e)) {
                assert!(-1.0 < b.altos[0] && b.altos[0] < b.altos[1] && b.altos[1] < 1.0);
            }
        }
    }

    #[test]
    fn el_corte_sigue_igual_aunque_el_costado_vaya_por_partes() {
        let largo = |trozos: Vec<[f32; 2]>| trozos.iter().map(|[a, b]| b - a).sum::<f32>();
        let entero = largo(trozos_del_costado(Estilo::Corte, -6.0, [-6.0, 200.0]));
        let partes = [[-6.0, 50.0], [50.0, 131.0], [131.0, 200.0]]
            .map(|zs| largo(trozos_del_costado(Estilo::Corte, -6.0, zs)));
        assert!((entero - partes.iter().sum::<f32>()).abs() < 1e-3 && entero < 200.0);
        let entera = trozos_del_costado(Estilo::Continua, 0.0, [3.0, 90.0]);
        assert_eq!(entera, [[3.0, 90.0]]);
    }
}
