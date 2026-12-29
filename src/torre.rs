//! Los ortoedros: torres que flotan de pie por fuera del tablero y lo vigilan yendo y viniendo: una en la
//! proa, otra en la popa y las demás por los costados. Disparan con el cañón giratorio que llevan encima.

use crate::mates::*;
use crate::mundo::RADIO;
use crate::tablero::Tablero;

/// Las que caben: una a proa, otra a popa y cuatro en cada costado.
pub const PUESTOS: usize = 10;
/// Lo que mide de alto, y la mitad de lo que mide a lo largo de su lado y de fondo.
pub const ALTO: f32 = 11.16;
pub const MEDIO_ANCHO: f32 = 1.32;
pub const MEDIO_FONDO: f32 = 1.14;
/// A qué altura flota su base: cinco veces la de la nave.
pub const ALTURA: f32 = 5.0 * 2.0 * RADIO;
/// Lo que hay del borde del tablero a su centro, y lo que se queda de cada esquina, para no chocar con
/// la del lado de al lado.
pub const FUERA: f32 = 2.2;
const ESQUINA: f32 = 1.0;
/// Y lo que se queda del tramo de la siguiente.
const ENTRE: f32 = MEDIO_ANCHO + 0.3;
/// La mitad de lo que mide la cabeza en la que gira el cañón, y lo que hay de su centro a la boca.
pub const CABEZA: V3 = [0.85, 0.7, 0.85];
/// Lo más alto que llegan, que es lo más alto que se puede volar.
pub const TECHO: f32 = ALTURA + ALTO + 2.0 * CABEZA[1];
pub const CANON: f32 = 2.7;
/// Lo que mira hacia abajo cuando no ve a nadie.
const CAIDA: f32 = -0.45;
/// Radianes que gira el cañón por segundo, y lo que se puede desviar para disparar.
const GIRO: f32 = 2.5;
const PUNTERIA: f32 = 0.02;

/// Gira una dirección hacia otra, como mucho un ángulo.
fn girar_hacia(de: V3, a: V3, maximo: f32) -> V3 {
    let eje = vectorial(de, a);
    let angulo = largo(eje).atan2(escalar(de, a));
    // Justo al revés no hay un eje: vale cualquiera de pie.
    let eje = if largo(eje) < 1e-4 {
        [0.0, 1.0, 0.0]
    } else {
        unitario(eje)
    };
    unitario(Giro::new(eje, angulo.min(maximo)).girar(de))
}

#[derive(Clone)]
pub struct Torre {
    /// Arriba, abajo, izquierda y derecha.
    lado: usize,
    /// De dónde a dónde va por su lado, que se reparte con las demás.
    tramo: [f32; 2],
    /// Hacia dónde va por su lado: 1 o -1.
    sentido: f32,
    /// Hacia dónde apunta el cañón.
    pub canon: V3,
}

impl Torre {
    /// Dice qué puesto ocupa y cuántas hay en total. `parte` es por dónde de su tramo empieza, de 0 a 1.
    pub fn new([puesto, total]: [usize; 2], parte: f32, tablero: &Tablero) -> (Self, [f32; 2]) {
        // Las dos primeras, a proa y a popa; las demás, una a cada costado por turnos.
        let (lado, orden) = if puesto < 2 {
            (puesto, 0)
        } else {
            (puesto % 2 + 2, (puesto - 2) / 2)
        };
        let suyas = if puesto < 2 {
            1
        } else {
            (total.max(puesto + 1) - lado).div_ceil(2)
        };
        let mut torre = Self {
            lado,
            tramo: [0.0; 2],
            sentido: if parte < 0.5 { 1.0 } else { -1.0 },
            canon: [0.0; 3],
        };
        torre.canon = torre.al_frente();
        let ([ancho, largo], eje) = (medidas(tablero), torre.eje());
        let mut sitio = [
            [0.0, -FUERA],
            [0.0, largo + FUERA],
            [-FUERA, 0.0],
            [ancho + FUERA, 0.0],
        ][lado];
        let trozo = [ancho, largo][eje] / suyas as f32;
        // Sin llegar al de la de al lado.
        let [desde, hasta] = [orden, orden + 1].map(|n| {
            let borde = n == 0 || n == suyas;
            let falta = if borde { ESQUINA } else { ENTRE };
            n as f32 * trozo + if n == orden { falta } else { -falta }
        });
        torre.tramo = [desde, hasta.max(desde)];
        sitio[eje] = desde + (hasta - desde).max(0.0) * parte;
        (torre, sitio)
    }

    /// Lo que mide desde el centro hasta cada lado, según hacia dónde esté puesta.
    pub fn medios(&self) -> V3 {
        let mut medios = [MEDIO_ANCHO, ALTO / 2.0, MEDIO_FONDO];
        if self.eje() == 1 {
            medios.reverse();
        }
        medios
    }

    /// El eje por el que va y viene.
    pub fn eje(&self) -> usize {
        self.lado / 2
    }

    /// Hacia el tablero, y algo hacia el suelo.
    pub fn al_frente(&self) -> V3 {
        let [x, z] = [[0.0, 1.0], [0.0, -1.0], [1.0, 0.0], [-1.0, 0.0]][self.lado];
        unitario([x, CAIDA, z])
    }

    /// Avanza por su tramo. Al llegar al final se da la vuelta.
    pub fn patrullar(&mut self, sitio: &mut [f32; 2], paso: f32) {
        let (eje, [desde, hasta]) = (self.eje(), self.tramo);
        sitio[eje] += self.sentido * paso;
        if sitio[eje] <= desde {
            self.sentido = 1.0;
        } else if sitio[eje] >= hasta {
            self.sentido = -1.0;
        }
        sitio[eje] = sitio[eje].clamp(desde, hasta);
    }

    /// Gira el cañón hacia un punto, o al frente si no hay ninguno. `desde` es el centro de la cabeza.
    /// Devuelve si ya le apunta.
    pub fn apuntar(&mut self, desde: V3, blanco: Option<V3>, segundos: f32) -> bool {
        let hacia = blanco.map_or(self.al_frente(), |b| unitario(resta(b, desde)));
        self.canon = girar_hacia(self.canon, hacia, GIRO * segundos);
        blanco.is_some() && largo(resta(self.canon, hacia)) < PUNTERIA
    }
}

fn medidas(tablero: &Tablero) -> [f32; 2] {
    [tablero.columnas as f32, tablero.filas as f32]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn va_y_viene_por_fuera_de_su_lado() {
        let config = Config {
            columnas: 11,
            filas: 15,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for lado in 0..4 {
            let (mut torre, mut sitio) = Torre::new([lado, 4], 0.3, &tablero);
            let (eje, fijo) = (torre.eje(), sitio[1 - torre.eje()]);
            let (mut min, mut max) = (f32::MAX, f32::MIN);
            for _ in 0..3000 {
                torre.patrullar(&mut sitio, 0.03);
                (min, max) = (min.min(sitio[eje]), max.max(sitio[eje]));
                assert_eq!(sitio[1 - eje], fijo);
            }
            let total = medidas(&tablero);
            assert!(fijo < -MEDIO_FONDO || fijo > total[1 - eje] + MEDIO_FONDO);
            assert_eq!([min, max], [ESQUINA, total[eje] - ESQUINA]);
            // Al frente es hacia el tablero.
            let medio = total[1 - eje] / 2.0;
            assert!(torre.canon[[2, 0][eje]] * (medio - fijo) > 0.0);
        }
    }

    #[test]
    fn se_reparten_los_costados_sin_chocar() {
        let config = Config {
            columnas: 20,
            filas: 80,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for total in 1..=PUESTOS {
            let todas: Vec<_> = (0..total)
                .map(|i| Torre::new([i, total], 0.5, &tablero).0)
                .collect();
            let de = |lado| todas.iter().filter(move |t| t.lado == lado);
            for (lado, largo) in [20.0, 20.0, 80.0, 80.0].into_iter().enumerate() {
                let mut tramos: Vec<_> = de(lado).map(|t| t.tramo).collect();
                tramos.sort_by(|a, b| a[0].total_cmp(&b[0]));
                // Entre todas vigilan el lado entero.
                if let (Some(a), Some(b)) = (tramos.first(), tramos.last()) {
                    assert_eq!([a[0], b[1]], [ESQUINA, largo - ESQUINA], "{total}");
                }
                for par in tramos.windows(2) {
                    let hueco = par[1][0] - par[0][1];
                    assert!(hueco > 2.0 * MEDIO_ANCHO && hueco < 4.0, "{total}: {par:?}");
                }
            }
            if total == PUESTOS {
                assert_eq!([0, 1, 2, 3].map(|l| de(l).count()), [1, 1, 4, 4]);
            }
        }
    }

    #[test]
    fn el_canon_gira_hasta_apuntar() {
        let tablero = Tablero::new(&Config::default(), Some("")).unwrap();
        let (mut torre, [x, z]) = Torre::new([0, 1], 0.5, &tablero);
        let (desde, blanco) = ([x, 15.0, z], [x + 9.0, 0.3, z + 6.0]);
        assert!(!torre.apuntar(desde, Some(blanco), 0.01));
        let mut veces = 0;
        while !torre.apuntar(desde, Some(blanco), 0.01) {
            veces += 1;
            assert!(veces < 200);
        }
        for _ in 0..200 {
            assert!(!torre.apuntar(desde, None, 0.01));
        }
        assert!(largo(resta(torre.canon, torre.al_frente())) < 1e-3);
    }
}
