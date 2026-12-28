//! Solo para la lamina: helicopteros sin helices.
use crate::mates::*;
use std::f32::consts::TAU;
/// Polígonos, y su tono: 0 cuerpo, 1 cristal, 2 metal oscuro.
pub type Pieza = (Vec<Vec<V3>>, u8);
fn unir(a: Vec<V3>, b: Vec<V3>, tapas: bool) -> Vec<Vec<V3>> {
    let n = a.len();
    let mut c: Vec<Vec<V3>> = (0..n).map(|i| vec![a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]]).collect();
    if tapas { c.push(a); c.push(b); }
    c
}
/// Un cuerpo por secciones: [z, altura, medio ancho, medio alto].
fn fuselaje(n: usize, s: &[[f32; 4]], tono: u8) -> Vec<Pieza> {
    let anillo = |[z, y, rx, ry]: [f32; 4]| (0..n).map(|i| { let (a, b) = ((i as f32 + 0.5) / n as f32 * TAU).sin_cos(); [b * rx, y + a * ry, z] }).collect::<Vec<V3>>();
    (0..s.len() - 1).map(|i| { let mut c = unir(anillo(s[i]), anillo(s[i + 1]), false);
        if i == 0 { c.push(anillo(s[0])); } if i + 2 == s.len() { c.push(anillo(s[i + 1])); } (c, tono) }).collect()
}
fn tubo(a: V3, b: V3, ra: f32, rb: f32, tono: u8) -> Pieza {
    let e = unitario(resta(b, a));
    let u = unitario(vectorial(e, if e[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let v = vectorial(e, u);
    let anillo = |c: V3, r: f32| (0..6).map(|i| { let (s, k) = (i as f32 / 6.0 * TAU).sin_cos(); suma(c, suma(por(u, k * r), por(v, s * r))) }).collect::<Vec<V3>>();
    (unir(anillo(a, ra), anillo(b, rb), true), tono)
}
/// Una placa fina: su contorno en (y, z), de un lado a otro.
fn aleta(perfil: &[[f32; 2]], x0: f32, x1: f32, tono: u8) -> Pieza {
    let en = |x: f32| perfil.iter().map(|[y, z]| [x, *y, *z]).collect::<Vec<V3>>();
    (unir(en(x0), en(x1), true), tono)
}
/// Un ala: su contorno en (x, z), con su grueso.
fn ala(perfil: &[[f32; 2]], y: f32, sube: f32, tono: u8) -> Pieza {
    let en = |d: f32| perfil.iter().map(|[x, z]| [*x, y + x.abs() * sube + d, *z]).collect::<Vec<V3>>();
    (unir(en(-0.025), en(0.025), true), tono)
}
/// Un aro tumbado alrededor de un punto, visto desde arriba; girado, de pie.
fn aro(c: V3, r: f32, grueso: f32, alto: f32, de_pie: bool, tono: u8) -> Vec<Pieza> {
    let n = 10;
    let p = |i: usize, r: f32, h: f32| { let (s, k) = (i as f32 / n as f32 * TAU).sin_cos();
        suma(c, if de_pie { [h, k * r, s * r] } else { [k * r, h, s * r] }) };
    (0..n).map(|i| (unir(vec![p(i, r, -alto), p(i + 1, r, -alto), p(i + 1, r, alto), p(i, r, alto)],
        vec![p(i, r + grueso, -alto), p(i + 1, r + grueso, -alto), p(i + 1, r + grueso, alto), p(i, r + grueso, alto)], false), tono)).collect()
}
fn espejo(v: &mut Vec<Pieza>, ps: Vec<Pieza>) {
    for p in ps {
        let otra = (p.0.iter().map(|c| c.iter().map(|[x, y, z]| [-x, *y, *z]).collect()).collect(), p.1);
        v.push(p); v.push(otra);
    }
}
pub fn piezas(cual: &str) -> Vec<Pieza> {
    let mut v = Vec::new();
    match cual {
        // Ligero: burbuja de cristal, cola fina con aro y patines.
        "H1" => {
            v.extend(fuselaje(8, &[[-0.82, -0.04, 0.1, 0.09], [-0.66, 0.0, 0.29, 0.27], [-0.32, 0.03, 0.37, 0.35]], 1));
            v.extend(fuselaje(8, &[[-0.32, 0.03, 0.37, 0.35], [0.05, 0.06, 0.33, 0.3], [0.32, 0.12, 0.14, 0.13]], 0));
            v.extend(fuselaje(6, &[[0.32, 0.12, 0.1, 0.1], [1.0, 0.18, 0.045, 0.045]], 0));
            v.extend(aro([0.0, 0.2, 1.12], 0.15, 0.05, 0.035, true, 0));
            v.push(aleta(&[[0.4, 1.05], [0.62, 1.3], [0.62, 1.4], [0.36, 1.26]], -0.02, 0.02, 0));
            v.push(tubo([0.0, 0.36, -0.05], [0.0, 0.46, -0.05], 0.13, 0.08, 2));
            espejo(&mut v, vec![
                tubo([0.3, -0.47, -0.72], [0.3, -0.47, 0.42], 0.03, 0.03, 2),
                tubo([0.18, -0.2, -0.35], [0.3, -0.47, -0.4], 0.025, 0.025, 2),
                tubo([0.18, -0.15, 0.08], [0.3, -0.47, 0.15], 0.025, 0.025, 2),
                ala(&[[0.05, 0.72], [0.34, 0.8], [0.34, 0.92], [0.05, 0.92]], 0.16, 0.0, 0),
            ]);
        }
        // De ataque: estrecho, dos cabinas en escalón, alas cortas con cohetes y cañón en la barbilla.
        "H2" => {
            v.extend(fuselaje(6, &[[-1.0, -0.08, 0.07, 0.07], [-0.72, -0.04, 0.17, 0.17], [-0.1, 0.02, 0.21, 0.24], [0.4, 0.06, 0.17, 0.19], [1.12, 0.14, 0.06, 0.07]], 0));
            v.push(aleta(&[[0.1, -0.76], [0.3, -0.52], [0.3, -0.36], [0.1, -0.34]], -0.1, 0.1, 1));
            v.push(aleta(&[[0.2, -0.34], [0.44, -0.18], [0.44, 0.02], [0.2, 0.08]], -0.11, 0.11, 1));
            v.push(aleta(&[[0.16, 0.92], [0.6, 1.24], [0.6, 1.38], [0.1, 1.2]], -0.025, 0.025, 0));
            v.push(tubo([0.0, -0.22, -0.66], [0.0, -0.27, -1.12], 0.045, 0.035, 2));
            espejo(&mut v, vec![
                tubo([0.2, 0.2, -0.02], [0.2, 0.2, 0.52], 0.1, 0.08, 0),
                ala(&[[0.15, -0.16], [0.64, -0.02], [0.64, 0.2], [0.15, 0.24]], 0.02, -0.12, 0),
                tubo([0.42, -0.12, -0.28], [0.42, -0.12, 0.26], 0.07, 0.07, 2),
                tubo([0.62, -0.14, -0.22], [0.62, -0.14, 0.22], 0.05, 0.05, 2),
                ala(&[[0.03, 0.96], [0.36, 1.06], [0.36, 1.2], [0.03, 1.16]], 0.15, 0.0, 0),
            ]);
        }
        // Futurista: dos turbinas en aro a los lados, en el sitio de las hélices.
        _ => {
            v.extend(fuselaje(6, &[[-0.88, -0.06, 0.1, 0.07], [-0.55, 0.0, 0.25, 0.2]], 1));
            v.extend(fuselaje(6, &[[-0.55, 0.0, 0.25, 0.2], [0.0, 0.03, 0.29, 0.24], [0.45, 0.06, 0.2, 0.17], [1.0, 0.12, 0.09, 0.06]], 0));
            espejo(&mut v, vec![
                ala(&[[0.22, -0.1], [0.42, -0.08], [0.42, 0.14], [0.22, 0.2]], 0.06, 0.0, 0),
                aleta(&[[0.1, 0.78], [0.46, 1.08], [0.46, 1.2], [0.08, 1.06]], 0.26, 0.3, 0),
                ala(&[[0.05, 0.8], [0.3, 0.86], [0.3, 1.04], [0.05, 0.98]], 0.11, 0.0, 0),
                tubo([0.13, -0.18, -0.4], [0.13, -0.2, -0.86], 0.04, 0.03, 2),
            ]);
            espejo(&mut v, aro([0.72, 0.06, 0.02], 0.27, 0.07, 0.07, false, 0));
            espejo(&mut v, vec![tubo([0.72, 0.0, 0.02], [0.72, 0.13, 0.02], 0.09, 0.05, 2), tubo([0.45, 0.06, 0.02], [0.99, 0.06, 0.02], 0.02, 0.02, 2)]);
        }
    }
    v
}
/// Luces: sitio, radio.
pub fn luces(cual: &str) -> Vec<(V3, f32)> {
    match cual {
        "H1" => vec![([0.0, -0.36, -0.1], 0.3), ([0.0, 0.2, 1.12], 0.16)],
        "H2" => vec![([0.2, 0.2, 0.56], 0.13), ([-0.2, 0.2, 0.56], 0.13), ([0.0, -0.26, 0.05], 0.24)],
        _ => vec![([0.72, -0.04, 0.02], 0.3), ([-0.72, -0.04, 0.02], 0.3)],
    }
}
pub fn poses(juego: bool) -> Vec<(V3, f32, f32, f32)> {
    if juego { vec![([-1.4, 0.55, -1.8], 2.65, 0.12, -0.12), ([1.7, 1.0, -3.6], 3.6, -0.1, -0.1)] }
    else { vec![([-1.95, 0.0, 0.0], 2.45, 0.0, -0.05), ([0.0, 0.0, 0.0], 1.25, 0.0, 0.0), ([1.95, 0.0, 0.0], -0.6, 0.0, -0.08)] }
}
