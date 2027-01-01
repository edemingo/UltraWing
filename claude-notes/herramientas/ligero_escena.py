# los demas mechas en ESCENA: "ligero|bipedo|acorazado dx pies dz rumbo ..." como "mecha"
p='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/esc/src/mundo.rs'
s=open(p).read()
for a,b in [('"mecha" => { let mut e = Enemigo::new(Tipo::Mecha, sitio(), &c);','"mecha" | "ligero" | "bipedo" | "acorazado" => { let cual = match que { "ligero" => Tipo::Ligero, "bipedo" => Tipo::Bipedo, "acorazado" => Tipo::Acorazado, _ => Tipo::Mecha }; let lig = que == "ligero"; let mut e = Enemigo::new(cual, sitio(), &c);'),
 ('crate::mecha::Mecha::new(a);','crate::mecha::Mecha::new(e.cuerpo.mecha.as_ref().unwrap().talle, a);'),
 ('Some(&"anda") { 2.4 }','Some(&"anda") { if lig { 4.5 } else if que == "mecha" { 2.4 } else { 1.8 } }')]:
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
open(p,'w').write(s)
