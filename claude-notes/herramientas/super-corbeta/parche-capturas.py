# Para las capturas: GANA=s y ROTA=s en el mundo, y los pasos «en x y pulsado» y «mueve x y» del guion (en 1280x720).
# Se aplica sobre el repositorio, se compila el ejemplo «captura», se copia el ejecutable y se DESHACE (guardar antes los dos ficheros).
def r(p,*ab):
    s=open(p).read()
    for a,b in ab:
        assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
    open(p,'w').write(s)
a="        s.avanzar(segundos);\n        s.elegir_blanco(&mut self.azar);\n"
r('src/mundo.rs',(a,a+"""        let en = |n: &str| std::env::var(n).ok().and_then(|n| n.parse::<f32>().ok()).is_some_and(|n| self.reloj > n);
        if en("GANA") { self.objetivos.iter_mut().for_each(|o| o.vida = 0); }
        if en("ROTA") { s.torretas[3].vida = 0.0; s.torretas[0].escudo = 40.0; s.torretas[2].vida = 90.0; s.torretas[2].escudo = 0.0; }
"""))
r('examples/captura.rs',('        "foto" =>','''        "en" => Paso::En(numero(2), numero(3), Some(numero(4) > 0.0)),
        "mueve" => Paso::En(numero(2), numero(3), None),
        "foto" =>'''),("    Raton(f32, f32),","    Raton(f32, f32),\n    En(f32, f32, Option<bool>),"),("                Raton(x, y) =>","""                En(x, y, pulsa) => {
                    let z = ctx.viewport_rect();
                    let e = (z.width() / 1280.0).min(z.height() / 720.0);
                    let pos = z.center() + vec2(x - 640.0, y - 360.0) * e;
                    entrada.events.push(Event::PointerMoved(pos));
                    if let Some(pressed) = pulsa {
                        entrada.events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
                    }
                }
                Raton(x, y) =>"""))
