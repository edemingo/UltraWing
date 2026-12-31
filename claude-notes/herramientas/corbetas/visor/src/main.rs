#![allow(dead_code)]
#[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/mates.rs"] pub mod mates;
#[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/solido.rs"] pub mod solido;
pub mod mecha { #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/mecha/piezas.rs"] pub mod piezas; }
pub mod caza { #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/caza/piezas.rs"] pub mod piezas; }
pub mod disenos;
pub mod corbetas { #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/corbetas/astillero.rs"] pub mod astillero; #[path="/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/corbetas/modelos.rs"] pub mod modelos; }
use mates::*;
fn st(a:f32,b:f32,x:f32)->f32{let t=((x-a)/(b-a)).clamp(0.0,1.0);t*t*(3.0-2.0*t)}
// v <nave> <salida.ppm> <w> <h> ojo hacia fov [fondo rrggbb] [detalles 0/1]
fn main(){
 let a:Vec<String>=std::env::args().collect();
 let cual:usize=a[1].parse().unwrap(); let d=corbetas::modelos::MODELOS[cual];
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
 let tonos=d.tonos(rgb(0xFFFFFF),rgb(0xF0A030),1.0);
 let ar=rgb(0x24272C); let (anc,bri)=(0.0016f32,0.6f32);
 let mut n=0; let mut nf=0; let mut m=[0.0f32;3];
 for p in d.piezas(){ for (t,l,nn) in &p.triangulos { n+=1; if p.fina{nf+=1}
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
  let to=&tonos[4*p.tono..4*p.tono+4];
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
