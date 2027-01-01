//! La gravedad de la nave capital: tira siempre hacia su superficie. Por fuera de la cubierta, abajo es el trozo de
//! casco que se tiene más cerca.

use crate::casco::{Casco, Plano};
use crate::chapa::{Chapa, GRUESO, Triangulo};
use crate::mates::*;
use crate::tablero::Tablero;
use std::collections::BTreeMap;

/// Hacia dónde está lo alto en la cubierta.
pub const ARRIBA: V3 = [0.0, 1.0, 0.0];
/// Lo más largo que es un trozo del casco de los que tiran, en huecos.
const TROZO: f32 = 6.0;
/// Lo que suaviza: cuanto mayor es, menos se notan los escalones del casco y más redondos quedan los bordes.
const SUAVE: f32 = 2.5;
/// Donde lo que tira hacia un lado se compensa con lo del otro casi del todo, como en medio de un aro, no hay abajo:
/// cada uno se queda como estaba.
const COMPENSADAS: f32 = 0.25;
/// Las veces por segundo que se acerca a donde tiene que estar.
const SEGUIR: f32 = 3.0;

/// Un trozo del casco: su centro, hacia dónde mira y lo que mide.
#[derive(Clone, Debug)]
struct Trozo {
    sitio: V3,
    mira: V3,
    mide: f32,
}

#[derive(Clone, Debug)]
pub struct Gravedad {
    trozos: Vec<Trozo>,
    /// Lo que gira como mucho quien pasa de una cara a otra, en radianes por segundo.
    pub giro: f32,
}

/// Parte un triángulo por su lado más largo hasta que todos son pequeños.
fn partir([a, b, c]: Triangulo, trozos: &mut Vec<Trozo>) {
    let lados = [[a, b, c], [b, c, a], [c, a, b]];
    let mide = |t: &Triangulo| largo(resta(t[1], t[0]));
    let mayor = lados.into_iter().max_by(|s, t| mide(s).total_cmp(&mide(t)));
    let [a, b, c] = mayor.unwrap_or([a, b, c]);
    if mide(&[a, b, c]) > TROZO {
        let medio = por(suma(a, b), 0.5);
        partir([a, medio, c], trozos);
        partir([medio, b, c], trozos);
        return;
    }
    let cruz = vectorial(resta(b, a), resta(c, a));
    if largo(cruz) > 1e-4 {
        trozos.push(Trozo {
            sitio: por(suma(a, suma(b, c)), 1.0 / 3.0),
            mira: unitario(cruz),
            mide: largo(cruz) / 2.0,
        });
    }
}

/// Hace uno solo de los que están juntos y miran hacia el mismo lado.
fn juntar(trozos: Vec<Trozo>) -> Vec<Trozo> {
    let mut grupos = BTreeMap::<[i32; 6], Trozo>::new();
    for t in trozos {
        let en = t.sitio.map(|n| (n / TROZO).floor() as i32);
        let mira = t.mira.map(|n| (n * 1.5).round() as i32);
        let grupo = [en[0], en[1], en[2], mira[0], mira[1], mira[2]];
        let vacio = Trozo {
            sitio: [0.0; 3],
            mira: [0.0; 3],
            mide: 0.0,
        };
        // De momento, las sumas.
        let suyo = grupos.entry(grupo).or_insert(vacio);
        suyo.sitio = suma(suyo.sitio, por(t.sitio, t.mide));
        suyo.mira = suma(suyo.mira, por(t.mira, t.mide));
        suyo.mide += t.mide;
    }
    let mut juntos: Vec<_> = grupos.into_values().collect();
    for t in &mut juntos {
        t.sitio = por(t.sitio, 1.0 / t.mide);
        t.mira = unitario(t.mira);
    }
    juntos
}

impl Gravedad {
    /// La del casco liso: ni las construcciones ni las Torres tiran.
    pub fn new(plano: &Plano, chapa: &Chapa, giro: f32) -> Self {
        let mut casco = Casco::new(Plano::pelado(plano.capital, [plano.ancho, plano.largo]));
        casco.losa([0.0, -GRUESO, 0.0], [plano.ancho, 0.0, plano.largo]);
        let mut trozos = Vec::new();
        for t in casco.macizo {
            partir(t, &mut trozos);
        }
        // Lo que queda por dentro no se ve ni tira.
        trozos.retain(|t| !chapa.dentro(suma(t.sitio, por(t.mira, 0.3))));
        Self {
            trozos: juntar(trozos),
            giro,
        }
    }

    /// Hacia dónde está lo alto en un punto: hacia donde miran, de media, las caras que lo ven, y las cercanas
    /// mucho más que las lejanas. Dentro del casco, y donde unas tiran tanto como otras, cero.
    pub fn arriba(&self, punto: V3) -> V3 {
        let (mut total, mut suman) = ([0.0; 3], 0.0);
        for t in &self.trozos {
            let hasta = resta(punto, t.sitio);
            let lejos = escalar(hasta, hasta) + SUAVE * SUAVE;
            let de_frente = escalar(hasta, t.mira).max(0.0);
            let peso = t.mide * de_frente / (lejos * lejos * lejos.sqrt());
            total = suma(total, por(t.mira, peso));
            suman += peso;
        }
        if largo(total) <= COMPENSADAS * suman {
            return [0.0; 3];
        }
        unitario(total)
    }
}

/// Hacia dónde tiene cada uno lo alto. Todo lo que gira, lo gira después de ponerse como si estuviera en la
/// cubierta.
#[derive(Clone, Copy, Debug)]
pub struct Base {
    giro: Giro,
    /// Hacia dónde tiene que quedar lo alto, y los segundos que faltan para volver a mirarlo.
    meta: V3,
    mirar: f32,
}

impl Base {
    pub const RECTA: Self = Self {
        giro: Giro::NINGUNO,
        meta: ARRIBA,
        mirar: 0.0,
    };

    pub fn giro(&self) -> Giro {
        self.giro
    }

    pub fn arriba(&self) -> V3 {
        self.giro.girar(ARRIBA)
    }

    /// Una dirección suya, en las de fuera, y al revés.
    pub fn hacia(&self, v: V3) -> V3 {
        self.giro.girar(v)
    }

    pub fn traer(&self, v: V3) -> V3 {
        self.giro.al_reves().girar(v)
    }

    /// Se va poniendo como toca en un punto del tablero. Mira hacia dónde cae de tanto en tanto.
    pub fn volando(&mut self, tablero: &Tablero, punto: V3, segundos: f32, cada: f32) {
        self.mirar -= segundos;
        if self.mirar <= 0.0 {
            self.mirar = cada;
            let arriba = tablero.arriba(punto);
            if arriba != [0.0; 3] {
                self.meta = arriba;
            }
        }
        self.seguir(self.meta, segundos, tablero.giro_gravedad());
    }

    /// Se pone enseguida con los pies hacia donde cae.
    pub fn cayendo(&mut self, arriba: V3, segundos: f32) {
        self.meta = arriba;
        self.seguir(arriba, 4.0 * segundos, 2.0);
    }

    /// Se va poniendo con lo alto hacia un lado, girando lo justo y sin pasar de un tope por segundo.
    fn seguir(&mut self, arriba: V3, segundos: f32, tope: f32) {
        self.girar(arriba, |falta| {
            (falta * (1.0 - (-SEGUIR * segundos).exp())).min(tope * segundos)
        });
    }

    /// Lo mismo, de golpe.
    pub fn poner(&mut self, arriba: V3) {
        self.girar(arriba, |falta| falta);
    }

    fn girar(&mut self, arriba: V3, cuanto: impl Fn(f32) -> f32) {
        if arriba == [0.0; 3] {
            return;
        }
        let ahora = self.arriba();
        let cruz = vectorial(ahora, arriba);
        let falta = largo(cruz).atan2(escalar(ahora, arriba));
        if falta < 1e-4 {
            return;
        }
        // Justo al revés vale cualquier lado: rueda sobre su morro.
        let eje = if largo(cruz) > 1e-3 {
            unitario(cruz)
        } else {
            self.hacia([0.0, 0.0, 1.0])
        };
        self.giro = self.giro.luego(Giro::new(eje, cuanto(falta)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::{CAPITALES, Capital};

    fn de(capital: Capital) -> (Chapa, Gravedad) {
        let plano = Plano::pelado(capital, [60.0, 240.0]);
        let chapa = Chapa::new(plano);
        let gravedad = Gravedad::new(&plano, &chapa, 2.0);
        (chapa, gravedad)
    }

    #[test]
    fn abajo_es_el_casco_por_todas_partes() {
        for capital in CAPITALES {
            let (chapa, gravedad) = de(capital);
            let (mut azar, mut vistos, mut bien) = (Azar::new(), 0, 0);
            while vistos < 400 {
                let p = [0, 1, 2].map(|i| {
                    let [a, b] = [chapa.min[i] - 12.0, chapa.max[i] + 12.0];
                    a + (b - a) * azar.parte()
                });
                let Some(toca) = chapa.roza(p, 12.0).filter(|_| !chapa.dentro(p)) else {
                    continue;
                };
                vistos += 1;
                let sube = unitario(resta(p, toca));
                bien += (escalar(sube, gravedad.arriba(p)) > 0.5) as usize;
            }
            assert!(bien > 360, "{capital:?}: {bien} de {vistos}");
            // Debajo de la panza, lo alto está hacia abajo.
            let panza = gravedad.arriba([30.0, chapa.min[1] - 4.0, 120.0]);
            assert!(panza[1] < -0.8, "{capital:?}: {panza:?}");
        }
    }

    #[test]
    fn cambia_poco_a_poco_al_moverse() {
        for capital in CAPITALES {
            let (chapa, gravedad) = de(capital);
            let mut azar = Azar::new();
            for _ in 0..300 {
                let p = [0, 1, 2].map(|i| {
                    let [a, b] = [chapa.min[i] - 20.0, chapa.max[i] + 20.0];
                    a + (b - a) * azar.parte()
                });
                let q = suma(p, por(unitario(azar.flecha()), 0.1));
                if [p, q]
                    .iter()
                    .any(|p| chapa.roza(*p, 1.0).is_some() || chapa.dentro(*p))
                {
                    continue;
                }
                let gira = escalar(gravedad.arriba(p), gravedad.arriba(q))
                    .clamp(-1.0, 1.0)
                    .acos();
                let hay = [p, q].iter().all(|p| gravedad.arriba(*p) != [0.0; 3]);
                assert!(!hay || gira < 0.4, "{capital:?} en {p:?}: {gira}");
            }
        }
    }

    #[test]
    fn la_base_gira_lo_justo_y_sin_pasarse() {
        let mut base = Base::RECTA;
        // Al irse lo alto hacia la derecha, el frente no cambia.
        for _ in 0..300 {
            let antes = base.arriba();
            base.seguir([1.0, 0.0, 0.0], 1.0 / 60.0, 1.5);
            assert!(escalar(antes, base.arriba()).min(1.0).acos() < 1.5 / 60.0 + 1e-3);
        }
        assert!(escalar(base.arriba(), [1.0, 0.0, 0.0]) > 0.999);
        assert!(largo(resta(base.hacia([0.0, 0.0, -1.0]), [0.0, 0.0, -1.0])) < 1e-3);
        let v = [0.3, -0.4, 0.8];
        assert!(largo(resta(base.traer(base.hacia(v)), v)) < 1e-5);
        // También del todo al revés.
        base.poner([-1.0, 0.0, 0.0]);
        assert!(escalar(base.arriba(), [-1.0, 0.0, 0.0]) > 0.999);
    }

    /// `cargo test --release gravedad_mide -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn gravedad_mide() {
        let reloj = std::time::Instant::now();
        let (_, gravedad) = de(CAPITALES[0]);
        println!(
            "hacerla: {:?}, {} trozos",
            reloj.elapsed(),
            gravedad.trozos.len()
        );
        let reloj = std::time::Instant::now();
        let mut total = [0.0; 3];
        for i in 0..1000 {
            total = suma(total, gravedad.arriba([-10.0, 0.0, i as f32 * 0.2]));
        }
        println!("mil veces: {:?} {total:?}", reloj.elapsed());
    }
}
