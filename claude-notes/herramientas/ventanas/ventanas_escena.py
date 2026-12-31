# ventanas_escena.py: en la copia $S/esc, VENT=A|B|C cambia las ventanas y las luces de las naves capitales (propuestas)
import re
R='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/esc/src/'
def c(p,pares):
    s=open(R+p).read()
    for a,b in pares:
        assert s.count(a)==1,(p,s.count(a),a[:60]); s=s.replace(a,b)
    open(R+p,'w').write(s)
V='std::env::var("VENT").unwrap_or_default()'
c('construcciones.rs',[('        let ([wx, wz], [vx, vz], arriba) = (en(y), en(y + alto), y + alto);\n','''        let Tono::Luz(vivo) = tono else { return };
        let v = %s;
        if !v.is_empty() {
            // Una franja por una pared: de qué parte a qué parte de ella, entre qué alturas y lo que sobresale.
            let mut franja = |casco: &mut Self, lado: usize, [p, q]: [f32; 2], [y, arriba]: [f32; 2], fuera: f32, color: V3| {
                let ([wx, wz], [vx, vz]) = (en(y).map(|m| m + fuera), en(arriba).map(|m| m + fuera));
                let s = |w: f32, t: f32| (2.0 * t - 1.0) * w;
                let cara = match lado {
                    0 => [[s(wx, p), y, -wz], [s(wx, q), y, -wz], [s(vx, q), arriba, -vz], [s(vx, p), arriba, -vz]],
                    2 => [[s(wx, p), y, wz], [s(wx, q), y, wz], [s(vx, q), arriba, vz], [s(vx, p), arriba, vz]],
                    1 => [[wx, y, s(wz, p)], [wx, y, s(wz, q)], [vx, arriba, s(vz, q)], [vx, arriba, s(vz, p)]],
                    _ => [[-wx, y, s(wz, p)], [-wx, y, s(wz, q)], [-vx, arriba, s(vz, q)], [-vx, arriba, s(vz, p)]],
                };
                casco.plana(marco, &cara, Tono::Luz(color), [0.0, y, 0.0], false);
            };
            let m = y + alto / 2.0;
            for lado in 0..4 {
                match v.as_str() {
                    "A" => franja(self, lado, [0.0, 1.0], [m - 0.28 * alto, m + 0.28 * alto], 0.0, vivo),
                    "B" => {
                        franja(self, lado, [0.0, 1.0], [m - 0.95 * alto, m + 0.95 * alto], 0.0, por(vivo, 0.4));
                        franja(self, lado, [0.0, 1.0], [m + 0.6 * alto, m + 0.95 * alto], 0.03, vivo);
                    }
                    _ => {
                        let h = [m - 0.4 * alto, m + 0.4 * alto];
                        let tramos = [[0.0, 0.64], [0.70, 0.80]];
                        for [a, b] in tramos {
                            let t = if lado == 0 || lado == 3 { [1.0 - b, 1.0 - a] } else { [a, b] };
                            let t = if lado == 2 { [a, b] } else { t };
                            franja(self, lado, t, h, 0.0, vivo);
                        }
                    }
                }
            }
            return;
        }
        let ([wx, wz], [vx, vz], arriba) = (en(y), en(y + alto), y + alto);
'''%V)])
c('capitales.rs',[
('impl Obra {\n    /// Una luz plana','''impl Obra {
    /// Una tira de luz a lo largo de los dos costados: por dónde va a lo ancho, según a lo largo, y su altura.
    pub fn tira(&mut self, x: &dyn Fn(f32) -> f32, y: f32, zs: [f32; 2], color: V3) {
        let v = %s;
        let mut trozo = |a: f32, b: f32, [y0, y1]: [f32; 2], fuera: f32, color: V3| {
            let mut cortes = vec![a];
            cortes.extend([0.0, 150.0, 240.0].into_iter().filter(|z| a < *z && *z < b));
            cortes.push(b);
            for par in cortes.windows(2) {
                for signo in [1.0, -1.0] {
                    let en = |z: f32, y: f32| [signo * (x(z) + fuera), y, z];
                    let cara = [en(par[0], y0), en(par[1], y0), en(par[1], y1), en(par[0], y1)];
                    self.pegada(&cara, Tono::Luz(color), [0.0, y, (par[0] + par[1]) / 2.0]);
                }
            }
        };
        let [a, b] = zs;
        let daga = y == -8.0;
        let y = if daga { -8.75 } else { y };
        let k = if daga { 1.45 } else { 1.0 };
        match v.as_str() {
            "A" => trozo(a, b, [y - 0.4 * k, y + 0.4 * k], 0.0, color),
            "B" => {
                trozo(a, b, if daga { [-9.6, -6.4] } else { [y - 1.3, y + 1.3] }, 0.0, por(color, 0.4));
                trozo(a, b, if daga { [-9.6, -8.7] } else { [y + 0.7, y + 1.3] }, 0.08, color);
            }
            _ => {
                let mut z = a;
                while z < b {
                    trozo(z, (z + 34.0).min(b), [y - 0.6 * k, y + 0.6 * k], 0.0, color);
                    if z + 37.0 < b { trozo(z + 37.0, (z + 44.0).min(b), [y - 0.6 * k, y + 0.6 * k], 0.0, color); }
                    z += 47.0;
                }
            }
        }
    }

    /// Una luz plana'''%V),
('            for j in 0..3 {\n','            if !%s.is_empty() {\n                self.tira(&|_| 36.3, -9.0, [z + 7.0, z + if i == 6 { 18.0 } else { 30.0 }], AMBAR);\n                self.tira(&|_| 39.25, -9.0, [z, z + 7.0], AMBAR);\n            } else {\n            for j in 0..3 {\n'%V),
('                self.luz([36.3, -9.0, z + 11.0 + 5.0 * j as f32], [0.9, 1.4], AMBAR);\n            }\n','                self.luz([36.3, -9.0, z + 11.0 + 5.0 * j as f32], [0.9, 1.4], AMBAR);\n            }\n            }\n'),
('        for i in 0..34 {\n','''        if !%s.is_empty() {
            let t = |z: f32| (z - 20.0) / 195.0;
            self.tira(&|z| 78.05 + 1.9 * t(z), -5.0, [20.0, 215.0], AZUL);
            self.tira(&|z| 53.95 - 1.9 * t(z), -5.0, [20.0, 215.0], AZUL);
        }
        for i in 0..if %s.is_empty() { 34 } else { 0 } {
'''%(V,V)),
('        for i in 0..20 {\n','        for i in 0..if %s.is_empty() { 20 } else { 0 } {\n'%V),
('            self.luz([41.5, -11.8, z + 30.0], [2.6, 1.3], VERDE);\n','''            if %s.is_empty() { self.luz([41.5, -11.8, z + 30.0], [2.6, 1.3], VERDE); }
            else { self.tira(&|_| 41.5, -11.8, [z + 27.0, z + 33.0], VERDE); }
'''%V)])
c('casco.rs',[
('        for i in 0..33 {\n','''        let nuevas = !%s.is_empty();
        if nuevas { self.tira(&|z| costado(z) - 3.8, -8.0, [-6.0, 256.0], AZUL); }
        for i in 0..if nuevas { 0 } else { 33 } {
'''%V),
('            [x - 1.45 * k, 23.7 * k, largo + 9.6 * k],\n            [x + 1.45 * k,','            [x - m * k, 23.7 * k, largo + 9.6 * k],\n            [x + m * k,'),
('        let x = medio + (i as f32 - 5.0) * 3.8 * k;\n','        let x = medio + (i as f32 - 5.0) * 3.8 * k;\n        let m = if %s.is_empty() { 1.45 } else { 1.9 };\n'%V)])
