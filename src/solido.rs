//! Los cuerpos geométricos: sus caras, y cómo las pierden.

use crate::mates::*;

/// Una cara, o una punta en los estrellados: lo que se pierde con cada impacto.
#[derive(Clone)]
struct Cara {
    triangulos: Vec<[V3; 3]>,
    /// Si los triángulos salen del centro de la cara, y solo su lado de fuera es una arista.
    abanico: bool,
    normal: V3,
    centro: V3,
    /// Los lados que no se marcan, de cada triángulo. El lado i es el de enfrente de la esquina i.
    lisos: Vec<[bool; 3]>,
}

/// Un trozo convexo de una nave: sus puntos y, por grupos, sus triángulos.
pub type Parte = (Vec<V3>, Vec<Vec<[usize; 3]>>);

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

/// Los triángulos de un polígono, desde su centro.
pub fn abanico(poligono: &[V3]) -> Vec<[V3; 3]> {
    let (centro, n) = (media(poligono), poligono.len());
    (0..n)
        .map(|i| [centro, poligono[i], poligono[(i + 1) % n]])
        .collect()
}

/// Los lados que comparten dos triángulos del mismo plano: no son una arista.
fn lisos(triangulos: &[[V3; 3]]) -> Vec<[bool; 3]> {
    let normal = |t: &[V3; 3]| unitario(vectorial(resta(t[1], t[0]), resta(t[2], t[0])));
    let tiene = |t: &[V3; 3], p: V3| t.iter().any(|v| largo(resta(*v, p)) < 1e-4);
    (triangulos.iter().enumerate())
        .map(|(cual, t)| {
            [0, 1, 2].map(|i| {
                let (a, b) = (t[(i + 1) % 3], t[(i + 2) % 3]);
                triangulos.iter().enumerate().any(|(otro, u)| {
                    let junto = otro != cual && tiene(u, a) && tiene(u, b);
                    junto && escalar(normal(t), normal(u)) > 0.999
                })
            })
        })
        .collect()
}

impl Forma {
    /// Una torre de pie, que ya mide lo suyo: se usa con radio 1. Cada lado tiene unas cuantas caras, una encima
    /// de otra.
    pub fn ortoedro(medio: V3, pisos: usize) -> Self {
        let punto = |signos: V3| [0, 1, 2].map(|i| medio[i] * signos[i]);
        let cara = |borde: [V3; 4], normal: V3| {
            let centro = media(&borde);
            Cara {
                triangulos: (0..4)
                    .map(|i| [centro, borde[i], borde[(i + 1) % 4]])
                    .collect(),
                abanico: true,
                normal,
                centro,
                lisos: Vec::new(),
            }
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
                    triangulos: poligonos.iter().flat_map(|p| abanico(p)).collect(),
                    abanico: true,
                    normal,
                    centro: media(&todos),
                    lisos: Vec::new(),
                }
            })
            .collect();
        Self {
            caras,
            vertices,
            apoyos: vertices_6(),
        }
    }

    /// Una nave que mira hacia -z, hecha de partes convexas. Cada una son sus puntos y sus caras, y las de
    /// un mismo grupo se pierden a la vez.
    pub fn nave(partes: &[Parte]) -> Self {
        let mut caras = Vec::new();
        let mut vertices = Vec::new();
        for (puntos, grupos) in partes {
            let dentro = media(puntos);
            for grupo in grupos {
                let triangulos: Vec<_> = (grupo.iter())
                    .map(|t| {
                        let [a, b, c] = t.map(|i| puntos[i]);
                        let normal = vectorial(resta(b, a), resta(c, a));
                        // Hacia fuera, esté como esté escrito.
                        if escalar(normal, resta(a, dentro)) > 0.0 {
                            [a, b, c]
                        } else {
                            [a, c, b]
                        }
                    })
                    .collect();
                let normal = triangulos.iter().fold([0.0; 3], |n, [a, b, c]| {
                    suma(n, vectorial(resta(*b, *a), resta(*c, *a)))
                });
                caras.push(Cara {
                    centro: media(&triangulos.concat()),
                    lisos: lisos(&triangulos),
                    triangulos,
                    abanico: false,
                    normal: unitario(normal),
                });
            }
            vertices.extend_from_slice(puntos);
        }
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

    /// Hasta dónde llega desde su centro.
    pub fn lejos(&self) -> f32 {
        self.vertices.iter().map(|v| largo(*v)).fold(0.0, f32::max)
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

/// Un triángulo tal como está ahora, alrededor del centro del cuerpo.
pub struct Triangulo {
    pub esquinas: [V3; 3],
    pub abanico: bool,
    pub lisos: [bool; 3],
    /// Si conserva su cara.
    pub viva: bool,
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
    pub fn conserva(&self, cara: usize) -> bool {
        self.vivas.get(cara).is_none_or(|v| *v)
    }

    /// Caras que le quedan.
    pub fn quedan(&self) -> usize {
        self.total() - self.perdidas.len()
    }

    pub fn triangulos(&self) -> impl Iterator<Item = Triangulo> {
        (self.forma.caras.iter().zip(&self.vivas)).flat_map(move |(cara, viva)| {
            cara.triangulos
                .iter()
                .enumerate()
                .map(move |(k, t)| Triangulo {
                    lisos: cara.lisos.get(k).copied().unwrap_or_default(),
                    esquinas: t.map(|v| por(self.giro.girar(v), self.radio)),
                    abanico: cara.abanico,
                    viva: *viva,
                })
        })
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
    use crate::{caza, helicoptero, mecha};

    #[test]
    fn pierde_las_caras_de_una_en_una_empezando_por_la_que_recibe() {
        let cazas = (caza::MODELOS.iter()).map(|m| (caza::forma(*m), 12));
        let mechas = [(mecha::forma(false), 6), (mecha::forma(true), 4)];
        let helicopteros = (helicoptero::MODELOS.iter()).map(|m| (helicoptero::forma(*m), 4));
        let todas = cazas.chain(mechas).chain(helicopteros);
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
            assert!(s.recuperar().is_none() && s.triangulos().all(|t| t.viva));
        }
    }
}
