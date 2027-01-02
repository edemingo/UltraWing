#![allow(dead_code)]
#[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/mates.rs"] pub mod mates;
#[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/solido.rs"] pub mod solido;
pub mod mecha { #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/mecha/piezas.rs"] pub mod piezas; }
pub mod caza { #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/caza/piezas.rs"] pub mod piezas; }
pub mod disenos;
pub mod corbetas { #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/corbetas/astillero.rs"] pub mod astillero; #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/corbetas/torretas.rs"] pub mod torretas; #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/corbetas/modelos.rs"] pub mod modelos; #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/sc/src/corbetas/nuestra.rs"] pub mod nuestra; }
use mates::*;
fn st(a:f32,b:f32,x:f32)->f32{let t=((x-a)/(b-a)).clamp(0.0,1.0);t*t*(3.0-2.0*t)}
fn alturas(){ for d in corbetas::modelos::MODELOS {
 println!("== {} lanz {:?}",d.nombre(),d.lanzaderas()[0]);
 // muestras de las piezas gruesas
 let mut ps:Vec<V3>=vec![]; for p in d.piezas().iter().filter(|p|!p.fina){for (t,..) in &p.triangulos{let (ab,ac)=(resta(t[1],t[0]),resta(t[2],t[0]));let n=((largo(ab).max(largo(ac)))/0.012).ceil() as usize+1;for i in 0..=n{for j in 0..=n-i{ps.push(suma(t[0],suma(por(ab,i as f32/n as f32),por(ac,j as f32/n as f32))))}}}}
 for lado in [1.0f32,-1.0]{ let mut l=String::new(); let mut z=-0.7f32; while z<=0.8 { let cerca:Vec<&V3>=ps.iter().filter(|p|p[0].hypot(p[2]-z)<0.15&&p[1]*lado>0.0).collect();
   // altura mayor en cada sector
   let mut alt=[0.0f32;12]; for p in cerca{let a=((p[0].atan2(p[2]-z)/std::f32::consts::TAU+0.5)*6.0) as usize%6; let k=a+if p[0].hypot(p[2]-z)>0.09{6}else{0}; alt[k]=alt[k].max(p[1]*lado)}
   let (mi,ma)=(alt.iter().cloned().fold(9.0,f32::min),alt.iter().cloned().fold(0.0,f32::max)); l+=&format!("{:.1}:{:.2}-{:.2} ",z,mi,ma); z+=0.1;} println!(" {} {l}",if lado>0.0{"arriba"}else{"abajo "}); }
 for y in [-0.12f32,-0.06,0.0,0.06,0.12]{ let mut l=String::new(); let mut z=-0.8f32; while z<=0.85 { let mut alt=[0.0f32;8]; for p in ps.iter().filter(|p|p[0]>0.0&&(p[1]-y).hypot(p[2]-z)<0.1){let a=(((p[1]-y).atan2(p[2]-z)/std::f32::consts::TAU+0.5)*8.0) as usize%8; alt[a]=alt[a].max(p[0])}
   let (mi,ma)=(alt.iter().cloned().fold(9.0,f32::min),alt.iter().cloned().fold(0.0,f32::max)); l+=&format!("{:.1}:{:.2}-{:.2} ",z,mi,ma); z+=0.1;} println!(" lado y{y:5.2} {l}"); }
}}
// v <nave> <salida.ppm> <w> <h> ojo hacia fov [fondo rrggbb] [detalles 0/1]
fn main(){
 let a:Vec<String>=std::env::args().collect(); if a[1]=="alt"{return alturas()}
 let nos=a[1]=="n"; let sola=a[1].starts_with('t'); let cual:usize=a[1].trim_start_matches('t').parse().unwrap_or(0); let d=corbetas::modelos::MODELOS[if sola{0}else{cual}];
 use corbetas::torretas::{self as to_,Clase,Mueve};
 let ang=std::env::var("ANG").map(|s|{let n:Vec<f32>=s.split(',').map(|n|n.parse::<f32>().unwrap().to_radians()).collect();[n[0],n[1]]}).unwrap_or([0.0;2]);
 let mut todo:Vec<([f32;32],[V3;3],[bool;3],Option<[V3;3]>,usize,bool)>=Vec::new();
 let tc=to_::tonos([0.97,0.98,1.0]);
 if sola { let c=[Clase::Lateral,Clase::Cupula,Clase::Cuadruple,Clase::Tumbada][cual]; let k=1.0/[0.052,0.062,0.0208,0.0208][cual];
  for (i,m) in c.partes(){ let g=match m{Mueve::Nada=>Giro::default(),Mueve::Gira=>Giro::new([0.0,1.0,0.0],-ang[0]),Mueve::Apunta=>Giro::new([1.0,0.0,0.0],ang[1]).luego(Giro::new([0.0,1.0,0.0],-ang[0]))};
   for p in &to_::partes()[*i]{for (t,l,n) in &p.triangulos{todo.push((tc,t.map(|v|por(g.girar(v),k)),*l,n.map(|n|n.map(|n|g.girar(n))),p.tono,p.fina))}}}
 } else { let tn=if nos{corbetas::nuestra::tonos([0.93,0.95,1.0],[0.3,0.92,1.0],[0.72,0.93,1.0])}else{d.tonos([1.0;3],[0.94,0.63,0.19],1.0)}; for p in if nos{corbetas::nuestra::piezas()}else{d.piezas()}{for (t,l,n) in &p.triangulos{todo.push((tn,*t,*l,*n,p.tono,p.fina))}}
  if std::env::var("SIN").is_err(){ for s in if nos{corbetas::nuestra::soportes()}else{d.soportes()}{ for (i,m) in s.clase.partes(){ let g=s.giro(*m,ang); for p in &to_::partes()[*i]{for (t,l,n) in &p.triangulos{todo.push((tc,t.map(|v|suma(s.sitio,g.girar(v))),*l,n.map(|n|n.map(|n|g.girar(n))),p.tono,p.fina))}}}}}
 }
 if let Ok(o)=std::env::var("ESCALA"){let o:Vec<f32>=o.split(',').map(|n|n.parse().unwrap()).collect(); let te=d.tonos([1.0;3],[0.94,0.63,0.19],1.0); for p in d.piezas(){for (t,l,n) in &p.triangulos{todo.push((te,t.map(|v|suma([o[0],o[1],o[2]],por(v,0.25))),*l,*n,p.tono,p.fina))}}}
 let (w,h):(usize,usize)=(a[3].parse().unwrap(),a[4].parse().unwrap());
 let v3=|s:&str|{let n:Vec<f32>=s.split(',').map(|n|n.parse().unwrap()).collect();[n[0],n[1],n[2]]};
 let (ojo,ha,fov)=(v3(&a[5]),v3(&a[6]),a[7].parse::<f32>().unwrap());
 let bg=u32::from_str_radix(a.get(8).map_or("10131a",|s|s),16).unwrap();
 let alto:V3=a.get(9).map_or([0.0,1.0,0.0],|s|v3(s));
 let rgb=|c:u32|[(c>>16&255) as f32/255.0,(c>>8&255) as f32/255.0,(c&255) as f32/255.0];
 const K:usize=3; let (ww,hh)=(w*K,h*K);
 let f=unitario(resta(ha,ojo)); let r=unitario(vectorial(f,alto)); let u=vectorial(r,f);
 let e=1.0/(fov.to_radians()/2.0).tan(); let esc=hh as f32/2.0;
 let mut z=vec![0.0f32;ww*hh]; let mut im=vec![rgb(bg);ww*hh];
 let ar=rgb(0x24272C); let (anc,bri)=(if sola{0.012f32}else{0.0016f32},0.6f32);
 let mut n=0; let mut nf=0; let mut m=[0.0f32;3];
 { for (tonos,t,l,nn,ptono,pfina) in &todo { n+=1; if *pfina{nf+=1}
  for v in t{for i in 0..3{m[i]=m[i].max(v[i].abs())}}
  let nc=unitario(vectorial(resta(t[1],t[0]),resta(t[2],t[0])));
  if escalar(nc,resta(ojo,t[0]))<=0.0 {continue}
  let pr=t.map(|v|{let q=resta(v,ojo);let zz=escalar(q,f);[escalar(q,r)*e/zz*esc+ww as f32/2.0,-escalar(q,u)*e/zz*esc+hh as f32/2.0,1.0/zz]});
  if pr.iter().any(|p|p[2]<=0.0){continue}
  let al=escalar(vectorial(resta(t[1],t[0]),resta(t[2],t[0])),nc);
  let hs:[f32;3]=[0,1,2].map(|i|al/largo(resta(t[(i+1)%3],t[(i+2)%3])).max(1e-6));
  let det=(pr[1][0]-pr[0][0])*(pr[2][1]-pr[0][1])-(pr[2][0]-pr[0][0])*(pr[1][1]-pr[0][1]);
  if det.abs()<1e-6{continue}
  let mn=|k:usize|pr.iter().map(|p|p[k]).fold(1e9,f32::min).max(0.0) as usize; let mx=|k:usize,t:usize|(pr.iter().map(|p|p[k]).fold(-1e9,f32::max).max(0.0) as usize+1).min(t);
  let to=&tonos[4*ptono..4*ptono+4];
  for y in mn(1)..mx(1,hh){for x in mn(0)..mx(0,ww){
   let (px,py)=(x as f32+0.5,y as f32+0.5);
   let b1=((px-pr[0][0])*(pr[2][1]-pr[0][1])-(pr[2][0]-pr[0][0])*(py-pr[0][1]))/det;
   let b2=((pr[1][0]-pr[0][0])*(py-pr[0][1])-(px-pr[0][0])*(pr[1][1]-pr[0][1]))/det;
   let b0=1.0-b1-b2; if b0<0.0||b1<0.0||b2<0.0{continue}
   let iz=b0*pr[0][2]+b1*pr[1][2]+b2*pr[2][2]; if iz<=z[y*ww+x]{continue}
   z[y*ww+x]=iz;
   let b=[b0*pr[0][2]/iz,b1*pr[1][2]/iz,b2*pr[2][2]/iz];
   let no=nn.map_or(nc,|n|unitario(suma(suma(por(n[0],b[0]),por(n[1],b[1])),por(n[2],b[2]))));
   let alt=0.5+0.5*escalar(no,unitario([0.35,1.0,0.55]));
   let br=to[3]; let luz=if br>1.1{1.1}else{(0.28+0.78*alt)*(0.72+0.33*br)};
   let c=[to[0]*luz,to[1]*luz,to[2]*luz];
   let lado=(0..3).map(|i|if l[i]{9.0}else{b[i]*hs[i]}).fold(9.0,f32::min);
   let pix=1.0/(iz*e*esc)*K as f32; // unidades por punto final
   let vis=(1.0-st(anc,anc+pix,lado))*(1.3-0.05*pix/anc.max(1e-4)*4.0).clamp(0.25,1.0)*if br>1.1{0.0}else{1.0};
   let vis=if anc<=0.0{0.0}else{vis};
   let k=vis*0.85*bri.min(1.0);
   let ac=[0,1,2].map(|i|ar[i]*(0.55+0.45*alt+(bri-1.0).max(0.0)));
   im[y*ww+x]=[0,1,2].map(|i|c[i]*(1.0-k)+ac[i]*k);
  }}
 }}
 let mut out=format!("P6 {w} {h} 255\n").into_bytes();
 for y in 0..h{for x in 0..w{for i in 0..3{let mut s=0.0;for j in 0..K{for k in 0..K{s+=im[(y*K+j)*ww+x*K+k][i].min(1.0)}}out.push((s/(K*K) as f32*255.0) as u8)}}}
 std::fs::write(&a[2],out).unwrap(); eprintln!("{n} triangulos, {nf} finos, mide {m:?}");
}
