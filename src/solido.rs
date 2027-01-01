//! Los cuerpos geométricos: sus caras, y cómo las pierden.

use crate::mates::*;

/// Una cara, o una punta en los estrellados: lo que se pierde con cada impacto.
#[derive(Clone)]
struct Cara {
    normal: V3,
    centro: V3,
}

/// Un cuerpo de radio 1 centrado en el origen.
#[derive(Clone)]
pub struct Forma {
    caras: Vec<Cara>,
    /// Lo que puede tocar el suelo.
    vertices: Vec<V3>,
    /// Direcciones que mira hacia abajo cuando descansa.
    apoyos: Vec<V3>,
}

fn vertices_6() -> Vec<V3> {
    let mut v = vec![[0.0; 3]; 6];
    for (i, vertice) in v.iter_mut().enumerate() {
        vertice[i / 2] = if i % 2 == 0 { -1.0 } else { 1.0 };
    }
    v
}

pub fn media(puntos: &[V3]) -> V3 {
    let total = puntos.iter().fold([0.0; 3], |a, b| suma(a, *b));
    por(total, 1.0 / puntos.len() as f32)
}

impl Forma {
    /// Una torre de pie, que ya mide lo suyo: se usa con radio 1. Cada lado tiene unas cuantas caras, una encima
    /// de otra.
    pub fn ortoedro(medio: V3, pisos: usize) -> Self {
        let punto = |signos: V3| [0, 1, 2].map(|i| medio[i] * signos[i]);
        let cara = |borde: [V3; 4], normal: V3| {
            let centro = media(&borde);
            Cara { normal, centro }
        };
        // Alrededor, vistas desde arriba.
        let esquinas = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]];
        let mut caras = Vec::new();
        for i in 0..4 {
            let ([xa, za], [xb, zb]) = (esquinas[i], esquinas[(i + 1) % 4]);
            for piso in 0..pisos {
                let [a, b] = [piso, piso + 1].map(|k| k as f32 * 2.0 / pisos as f32 - 1.0);
                caras.push(cara(
                    [[xa, a, za], [xb, a, zb], [xb, b, zb], [xa, b, za]].map(punto),
                    [(xa + xb) / 2.0, 0.0, (za + zb) / 2.0],
                ));
            }
        }
        let tapa = |y: f32| esquinas.map(|[x, z]| punto([x, y, z]));
        let mut abajo = tapa(-1.0);
        abajo.reverse();
        caras.push(cara(abajo, [0.0, -1.0, 0.0]));
        caras.push(cara(tapa(1.0), [0.0, 1.0, 0.0]));
        Self {
            caras,
            vertices: [tapa(-1.0), tapa(1.0)].concat(),
            apoyos: vertices_6(),
        }
    }

    /// Un cuerpo hecho de placas. Cada una son sus polígonos y hacia dónde mira.
    pub fn de_placas(placas: Vec<(Vec<Vec<V3>>, V3)>) -> Self {
        let mut vertices = Vec::new();
        let caras = (placas.into_iter())
            .map(|(poligonos, normal)| {
                let todos = poligonos.concat();
                vertices.extend_from_slice(&todos);
                Cara {
                    normal,
                    centro: media(&todos),
                }
            })
            .collect();
        Self {
            caras,
            vertices,
            apoyos: vertices_6(),
        }
    }
}

#[cfg(test)]
impl Forma {
    pub fn placas(&self) -> usize {
        self.caras.len()
    }
}

#[derive(Clone)]
pub struct Solido {
    forma: Forma,
    radio: f32,
    giro: Giro,
    /// Las caras que conserva, y las que ha perdido, por orden.
    vivas: Vec<bool>,
    perdidas: Vec<usize>,
}

impl Solido {
    /// Un cuerpo entero, apoyado en una cara.
    pub fn new(forma: Forma, radio: f32) -> Self {
        let mut solido = Self {
            vivas: vec![true; forma.caras.len()],
            perdidas: Vec::new(),
            forma,
            radio,
            giro: Giro::NINGUNO,
        };
        solido.asentar();
        solido
    }

    pub fn total(&self) -> usize {
        self.vivas.len()
    }

    /// Si conserva una cara.
    #[cfg(test)]
    pub fn conserva(&self, cara: usize) -> bool {
        self.vivas.get(cara).is_none_or(|v| *v)
    }

    /// Caras que le quedan.
    pub fn quedan(&self) -> usize {
        self.total() - self.perdidas.len()
    }

    /// Pierde la cara que más mira hacia una dirección. Devuelve su centro, respecto al del
    /// cuerpo, y hacia dónde miraba.
    pub fn perder(&mut self, hacia: V3) -> Option<(V3, V3)> {
        self.perder_la_de_mas(|solido, i| {
            escalar(solido.giro.girar(solido.forma.caras[i].normal), hacia)
        })
    }

    /// Lo mismo, pero la que tiene el centro más cerca de un punto, respecto al del cuerpo.
    pub fn perder_cerca(&mut self, punto: V3) -> Option<(V3, V3)> {
        self.perder_la_de_mas(|solido, i| -largo(resta(solido.centro_de(i), punto)))
    }

    fn perder_la_de_mas(&mut self, cuanto: impl Fn(&Self, usize) -> f32) -> Option<(V3, V3)> {
        let i = (0..self.vivas.len())
            .filter(|i| self.vivas[*i])
            .max_by(|a, b| cuanto(self, *a).total_cmp(&cuanto(self, *b)))?;
        self.vivas[i] = false;
        self.perdidas.push(i);
        Some((
            self.centro_de(i),
            self.giro.girar(self.forma.caras[i].normal),
        ))
    }

    /// Recupera la última cara perdida. Devuelve su centro, respecto al del cuerpo.
    pub fn recuperar(&mut self) -> Option<V3> {
        let i = self.perdidas.pop()?;
        self.vivas[i] = true;
        Some(self.centro_de(i))
    }

    fn centro_de(&self, cara: usize) -> V3 {
        por(self.giro.girar(self.forma.caras[cara].centro), self.radio)
    }

    /// Se pone de una manera.
    pub fn orientar(&mut self, giro: Giro) {
        self.giro = giro;
    }

    /// Da vueltas en el aire.
    pub fn girar(&mut self, eje: V3, angulo: f32) {
        self.giro = self.giro.luego(Giro::new(unitario(eje), angulo));
    }

    /// Altura del centro sobre el suelo: la del vértice más bajo.
    pub fn altura(&self) -> f32 {
        let bajo = (self.forma.vertices.iter()).map(|v| -self.giro.girar(*v)[1]);
        bajo.fold(0.0, f32::max) * self.radio
    }

    /// Lo apoya en la cara que tiene más cerca del suelo.
    fn asentar(&mut self) {
        const ABAJO: V3 = [0.0, -1.0, 0.0];
        let normal = (self.forma.apoyos.iter())
            .map(|n| self.giro.girar(*n))
            .max_by(|a, b| escalar(*a, ABAJO).total_cmp(&escalar(*b, ABAJO)))
            .expect("tiene caras");
        let eje = vectorial(normal, ABAJO);
        let angulo = largo(eje).atan2(escalar(normal, ABAJO));
        if angulo > 1e-4 {
            self.giro = self.giro.luego(Giro::new(unitario(eje), angulo));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{aerodeslizador, caza, mecha};

    #[test]
    fn pierde_las_caras_de_una_en_una_empezando_por_la_que_recibe() {
        let cazas = (caza::MODELOS.iter()).map(|m| (caza::forma(*m), 12));
        use mecha::Hechura::*;
        let mechas = [(Pesado, 6), (Ligero, 4), (Bipedo, 4), (Acorazado, 6)]
            .map(|(hechura, caras)| (mecha::forma(hechura), caras));
        let aerodeslizadores =
            (aerodeslizador::MODELOS.iter()).map(|m| (aerodeslizador::forma(*m), 4));
        let todas = cazas.chain(mechas).chain(aerodeslizadores);
        for (forma, caras) in todas {
            let mut s = Solido::new(forma, 0.4);
            let lado = unitario([1.0, 0.2, 0.1]);
            for quedan in (0..caras).rev() {
                let (centro, _) = s.perder(lado).unwrap();
                if quedan == caras - 1 {
                    assert!(escalar(centro, lado) > 0.0);
                }
                assert_eq!(s.quedan(), quedan);
            }
            assert!(s.perder(lado).is_none());
            for quedan in 1..=caras {
                assert!(s.recuperar().is_some());
                assert_eq!(s.quedan(), quedan);
            }
            assert!(s.recuperar().is_none() && (0..caras).all(|i| s.conserva(i)));
        }
    }
}
