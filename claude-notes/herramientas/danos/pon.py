S='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/'
p=S+'esc/src/escena.rs'; s=open(p).read()
def c(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
c('#[cfg(test)]\nmod tests {',open(S+'dan/proto.rs').read()+'\n#[cfg(test)]\nmod tests {')
c('    /// Los trozos de la nave que está reventando.\n    rota: Option<Rota>,\n}','    rota: Option<Rota>,\n    copias: [Vec<Malla>; 3],\n}')
c('            turbinas: por_segundo(config.giro_turbinas),\n            rota: None,','            turbinas: por_segundo(config.giro_turbinas),\n            rota: None,\n            copias,')
c('        let mut mechas = Vec::new();\n','        let mut mechas = Vec::new();\n        let mut copias: [Vec<Malla>; 3] = Default::default();\n')
c('mechas.push((malla, detalles));','mechas.push((malla, detalles)); copias[0].push(piezas);')
c('naves.push((malla, detalles));','naves.push((malla, detalles)); copias[1].push(piezas);')
c('            buffer.cargar(gl, &malla);\n        }\n        let pintor','            buffer.cargar(gl, &malla);\n            copias[2].push(malla);\n        }\n        let pintor')
c('        let imagen = Imagen {\n','''        let mut danos = Malla::default();
        let asp = zona.aspect_ratio();
        for (i, m) in estampas(mundo, camara, asp).iter().enumerate() { danos_de_prueba(&mut danos, camara, mundo.reloj, &self.copias[0][m.cual], &m.huesos, i as u32 + 1); }
        for (i, m) in estampas_de_torres(mundo, camara, asp).iter().enumerate() { danos_de_prueba(&mut danos, camara, mundo.reloj, &self.copias[2][m.cohetes.is_some() as usize], &m.huesos, i as u32 + 40); }
        let cascos = estampas_de_corbetas(mundo, &self.corbetas, camara.ojo).into_iter().take(mundo.corbetas.len()).filter(|c| largo(resta([c.postura[12], c.postura[13], c.postura[14]], camara.ojo)) < 60.0);
        for (i, m) in estampas_de_naves(mundo, camara, asp).into_iter().chain(cascos).enumerate() { danos_de_prueba(&mut danos, camara, mundo.reloj, &self.copias[1][m.cual], &m.postura, i as u32 + 80); }
        luz.0.extend(danos.0);
        let imagen = Imagen {
''')
# el humo, deshilachado
c('''        float tapa = min(max(-v_color.a, 0.0) * r * r, 1.0);
''','''        float tapa = min(max(-v_color.a, 0.0) * r * r, 1.0);
        if (v_color.a < -9.0) {
            float ruido = 0.0; float peso = 0.5; vec3 q = v_sitio * (1.1 / v_extra.z);
            for (int i = 0; i < 4; i++) { ruido += peso * vruido(q); q = q * 2.1 + 7.3; peso *= 0.5; }
            tapa = min((-v_color.a - 10.0) * r * smoothstep(0.30, 0.72, ruido + 0.25 * r), 0.8);
        }
''')
c('uniform ivec2 u_suya_desde;\nout vec4 f_color;\n','''uniform ivec2 u_suya_desde;
out vec4 f_color;
float vazar(vec3 c) { return fract(sin(dot(c, vec3(127.1, 311.7, 74.7))) * 43758.5); }
float vruido(vec3 p) {
    vec3 c = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(vazar(c), vazar(c + vec3(1,0,0)), f.x), mix(vazar(c + vec3(0,1,0)), vazar(c + vec3(1,1,0)), f.x), f.y),
               mix(mix(vazar(c + vec3(0,0,1)), vazar(c + vec3(1,0,1)), f.x), mix(vazar(c + vec3(0,1,1)), vazar(c + vec3(1,1,1)), f.x), f.y), f.z);
}
''')
s=s.replace('FRAGMENTOS.replace(','FRAGMENTOS.replace(') 
open(p,'w').write(s)

m=S+'esc/src/mecha.rs'; s=open(m).read()
import re
for f in ('animar','apuntar','girar'):
    i=s.index('    pub fn %s('%f); cab=s[i:s.index('{\n',i)+2]
    da='return false;' if '-> bool' in cab else 'return;'
    s=s.replace(cab,cab+'        if QUIETO_YA.load(std::sync::atomic::Ordering::Relaxed) { '+da+' }\n',1)
s=s.replace('#[derive(Clone)]\npub struct Mecha {','pub static QUIETO_YA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n#[derive(Clone)]\npub struct Mecha {',1)
open(m,'w').write(s)
m=S+'esc/src/mundo.rs'; s=open(m).read(); a='                    e.cuerpo.solido.orientar(q.giro()); e.cuerpo.mecha = Some(q); e }'
assert s.count(a)==1; s=s.replace(a,'                    if std::env::var("POSA").is_ok() { crate::mecha::QUIETO_YA.store(true, std::sync::atomic::Ordering::Relaxed); }\n'+a); 
a='    pub fn avanzar(&mut self, segundos: f32, ordenes: &Ordenes) {\n'
assert s.count(a)==1,s.count(a); s=s.replace(a,a+'        static SITIO: std::sync::Mutex<Option<V3>> = std::sync::Mutex::new(None);\n        if crate::mecha::QUIETO_YA.load(std::sync::atomic::Ordering::Relaxed) { let e = &mut self.enemigos[0]; let p = *SITIO.lock().unwrap().get_or_insert(e.cuerpo.centro()); e.cuerpo.poner(p); }\n')
open(m,'w').write(s)
m=S+'esc/src/juego.rs'; s=open(m).read(); a='(Ok(_), Some(e)) => { let [x, y, z] = e.cuerpo.centro();'
assert s.count(a)==1; s=s.replace(a,'(Ok(_), Some(e)) => { static FIJO: std::sync::Mutex<Option<[f32; 3]>> = std::sync::Mutex::new(None); let [x, y, z] = *FIJO.lock().unwrap().get_or_insert(e.cuerpo.centro());'); open(m,'w').write(s)
m=S+'esc/src/escena.rs'; s=open(m).read(); a='        let pintor = Arc::clone(&self.pintor);\n'
assert s.count(a)==1; s=s.replace(a,'        let mut imagen = imagen;\n        if std::env::var("INVISIBLE").is_ok() { imagen.mechas.clear(); imagen.naves.clear(); imagen.torres.clear(); }\n'+a); open(m,'w').write(s)
