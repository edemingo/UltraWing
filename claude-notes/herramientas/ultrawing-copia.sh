# copia.sh: pasa el código a la copia de capturas y la compila
S=/tmp/claude-1000/s/079682529310/scratchpad; N=$(echo $HOME/.claude/projects/*-workspaces-lab/memory)
cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/*.rs $S/esc/src/; cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/modelos/* $S/esc/src/modelos/; cd $S/esc
patch -p1 < $N/herramientas/ultrawing-escenas.patch >/dev/null; rm -f src/*.rej src/*.orig; sed -i '/t0\.elapsed/d' src/escena.rs
rm -f $S/esc/*.dat*; cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/ultrawing.conf $S/esc/; touch src/lib.rs examples/captura.rs; sh $S/c.sh build --example captura 2>&1 | grep -E "^error" -A6; cp $S/tultra/debug/examples/captura $S/cap_v
python3 - <<'P'
s=open('src/juego.rs').read()
a="                .seguir(self.mundo.centro(), &self.mundo.tablero, segundos);\n"
if 'env::var("CAM")' not in s:
    s=s.replace(a,a+'''            if let Ok(c) = std::env::var("CAM") {
                let n: Vec<f32> = c.split(',').map(|n| n.parse().unwrap()).collect();
                let k = self.mundo.tablero.columnas as f32 / 60.0;
                self.camara.enfocar(([n[0] * k, n[1] * k, n[2] * k], [n[3] * k, n[4] * k, n[5] * k]), n[6], 9.0);
            }
''')
    s=s.replace("            self.marcadores(ui, zona);\n",'            if std::env::var("SINMARCA").is_err() { self.marcadores(ui, zona); }\n')
    open('src/juego.rs','w').write(s)
P
touch src/lib.rs; sh $S/c.sh build --example captura 2>&1 | grep -E "^error" -A6; cp $S/tultra/debug/examples/captura $S/cap_v
