import re
S='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/'
p=S+'esc/src/torre.rs'; s=open(p).read()
s=s.replace("ALTO: f32 = 11.16","ALTO: f32 = 4.55").replace("HOLGURA + ALTO + 2.0 * CABEZA[1]","HOLGURA + 12.56").replace("CANON: f32 = 2.7","CANON: f32 = 3.0")
open(p,'w').write(s)
p=S+'esc/src/escena.rs'; s=open(p).read()
s=s.replace("    let cabeza = cuerpo.cabeza_suya();\n","    let cabeza = cuerpo.cabeza_suya();\n    propuesta(malla, suma(cuerpo.centro_suyo(), [0.0, -torre.medios()[1], 0.0]), torre.canon, color);\n    if false {\n",1)
a=s.index("fn poner_torre("); b=s.index("    let Some(marco) = cuerpo.marco else { return };",a)
s=s[:b]+"    }\n"+s[b:]
s=s.replace("/// El cañón de una torre.\n",r'''fn propuesta(malla: &mut Malla, pie: V3, canon: V3, color: V3) {
    static P: std::sync::OnceLock<Vec<Vec<f32>>> = std::sync::OnceLock::new();
    let p = P.get_or_init(|| std::fs::read_to_string(std::env::var("TORRE3").unwrap()).unwrap().lines().map(|l| l.split(' ').map(|n| n.parse().unwrap()).collect()).collect());
    let gu = canon[0].atan2(canon[2]);
    let al = canon[1].asin();
    let ((sg, cg), (sa, ca)) = (gu.sin_cos(), al.sin_cos());
    for t in p {
        let grupo = t[10] as usize;
        let c = [0, 1, 2].map(|i| {
            let [mut x, mut y, mut z] = [t[i * 3], t[i * 3 + 1], t[i * 3 + 2]];
            if grupo == 2 { (y, z) = (y * ca + z * sa + t[14], -y * sa + z * ca + t[15]); }
            if grupo > 0 { (x, z) = (x * cg + z * sg, -x * sg + z * cg); }
            suma(pie, [x, y, z])
        });
        let tono = t[9] as usize;
        let k = |f: f32| por(color, f);
        let color = [k(0.80), k(1.12), k(0.52), k(0.2), [0.80, 0.55, 0.16], [1.0, 0.25, 0.18], [0.95; 3], [0.35, 0.8, 1.0]][tono];
        let mut bordes = ESQUINAS;
        for i in 0..3 { if t[11 + i] > 0.5 { bordes.iter_mut().for_each(|b| b[i] = 1.0); } }
        malla.triangulo(c, color, if tono == 5 || tono == 7 { FILOS } else { 2.25 }, bordes);
    }
}

/// El cañón de una torre.
''',1)
v="        if (v_color.a > 1.5) {\n            f_color = vec4(v_color.rgb * (v_color.a > 2.5"
assert v in s
s=s.replace(v,'''        if (v_color.a > 2.1 && v_color.a < 2.4) {
            vec3 color = v_color.rgb * (0.25 + 0.72 * claro);
            float lado = min(v_extra.x, min(v_extra.y, v_extra.z));
            vec3 d = v_extra / max(fwidth(v_extra), vec3(1e-6));
            float px = min(d.x, min(d.y, d.z));
            float arista = (1.0 - smoothstep(0.6, 1.6, px)) * clamp(1.4 - 6.0 * fwidth(lado), 0.0, 1.0);
            f_color = vec4(mix(color, vec3(0.48, 0.51, 0.6), 0.75 * arista), 1.0);
            return;
        }
'''+v)
open(p,'w').write(s)
p=S+'esc/src/escena.rs'; s=open(p).read()
s=s.replace("suma(cuerpo.centro_suyo(), [0.0, -torre.medios()[1], 0.0])","suma(cuerpo.centro_suyo(), [0.0, -torre.medios()[1], 0.0])")
s=s.replace("malla.halo(camara, boca, 2.4, COLOR_CANON, 0.9 * brillo)","malla.halo(camara, boca, 0.9, COLOR_CANON, 0.6 * brillo)")
open(p,'w').write(s)
p=S+'esc/src/torre.rs'; s=open(p).read(); s=s.replace("ALTO: f32 = 4.55","ALTO: f32 = 4.55"); open(p,'w').write(s)
p=S+'esc/src/construcciones.rs'; s=open(p).read()
s=s.replace("([2.0, 2.1], BASE)","([2.6, 2.6], 0.01 - HUNDIDA)"); open(p,'w').write(s)
p=S+'esc/src/construcciones.rs'; s=open(p).read()
s=s.replace("BASE: f32 = 1.4","BASE: f32 = 0.0").replace("([1.6, 1.8], 0.5)","([2.1, 2.4], -0.49)"); open(p,'w').write(s)
