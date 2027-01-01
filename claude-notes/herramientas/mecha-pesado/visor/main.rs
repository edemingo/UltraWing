#![allow(dead_code)]
pub mod mates;
pub mod solido;
pub mod mecha;
pub mod nave { pub fn direccion(r:f32,a:f32)->[f32;3]{ [r.sin()*a.cos(),a.sin(),-r.cos()*a.cos()] } }
use mates::*;
fn st(a:f32,b:f32,x:f32)->f32{let t=((x-a)/(b-a)).clamp(0.0,1.0);t*t*(3.0-2.0*t)}
// v tanque(1|3) propuesta salida w h ojo hacia fov fondo
fn main(){
 let a:Vec<String>=std::env::args().collect();
 // v hechura postura salida w h ojo hacia fov fondo
 use mecha::*; let cual:usize=a[1].parse().unwrap();
 let talle:&'static Talle=[&PESADO,&LIGERO,&BIPEDO,&ACORAZADO][cual];
 let mut m=Mecha::new(talle,0.0); let dt=1.0/60.0;
 let p:Vec<&str>=a[2].split(',').collect();
 let mut z0=0.0f32; let mut y0=0.0f32; if p[0]=="trepa"{m.cambiar(Modo::Trepa(Pared{punto:[0.0,-A_LA_PARED],normal:[0.0,1.0],alto:9.0}))} let n:usize=p.get(1).map_or(60,|n|n.parse().unwrap());
 for i in 0..n { if p[0]=="anda"{z0-=2.4*dt; m.girar([0.0,-1.0],dt);} let _=i;
  let b=if p[0]=="apunta"{Some([p[2].parse::<f32>().unwrap(),p[3].parse::<f32>().unwrap(),z0+p[4].parse::<f32>().unwrap()])}else{None};
  if p[0]=="sube"{m.levantar_canon(dt)}
  if p[0]=="trepa"{y0+=1.2*dt;m.levantar_canon(dt)}else{m.apuntar(b,dt);} m.animar(dt,[0.0,z0],y0); }
 let hs=m.huesos(); struct Pz{fina:bool,tono:mecha::piezas::Tono,triangulos:Vec<([V3;3],[bool;3])>}
 let piezas:Vec<Pz>=Hechura::PIEZAS[cual]().iter().map(|q|Pz{fina:q.fina,tono:q.tono,triangulos:q.triangulos.iter().map(|(t,l)|(t.map(|v|{let mut w=llevar(&hs[q.hueso],v,talle.tamano);w[2]-=z0;w[1]-=y0;w}),*l)).collect()}).collect();
 let (w,h):(usize,usize)=(a[4].parse().unwrap(),a[5].parse().unwrap());
 let v3=|s:&str|{let n:Vec<f32>=s.split(',').map(|n|n.parse().unwrap()).collect();[n[0],n[1],n[2]]};
 let (ojo,ha,fov)=(v3(&a[6]),v3(&a[7]),a[8].parse::<f32>().unwrap());
 let bg=u32::from_str_radix(a.get(9).map_or("7B7E85",|s|s),16).unwrap();
 let rgb=|c:u32|[(c>>16&255) as f32/255.0,(c>>8&255) as f32/255.0,(c&255) as f32/255.0];
 const K:usize=3; let (ww,hh)=(w*K,h*K);
 let f=unitario(resta(ha,ojo)); let r=unitario(vectorial(f,[0.0,1.0,0.0])); let u=vectorial(r,f);
 let e=1.0/(fov.to_radians()/2.0).tan(); let esc=hh as f32/2.0;
 let mut z=vec![0.0f32;ww*hh]; let mut im=vec![rgb(bg);ww*hh];
 let t=|c:u32,b:f32|{let [r,g,bb]=rgb(c);[r,g,bb,b]};
 let tonos=[t(0xDADCE2,0.9),t(0xE8EAEE,0.9),t(0x4A4248,0.9),t(0x1D1B1F,0.9),t(0x8A8D95,0.9),t(0xFFEDAD,1.4),t(0xB3202C,0.95),t(0xF02820,1.3),t(0xC08A2C,0.9)];
 let ar=rgb(0x24272C); let (anc,bri)=(0.0022f32,0.9f32);
 let (mut n,mut nf)=(0,0); let mut lo=[9.0f32;3]; let mut hi=[-9.0f32;3];
 let suelo=vec![([[-40.0,0.0,-40.0],[-40.0,0.0,40.0],[40.0,0.0,40.0]],[true;3]),([[-40.0,0.0,-40.0],[40.0,0.0,40.0],[40.0,0.0,-40.0]],[true;3])];
 let todo=piezas.iter().map(|p|(Some(p),&p.triangulos)).chain([(None,&suelo)]);
 // sombra en el suelo: desde arriba
 let luz_d=unitario([0.35,1.0,0.3]);
 const Q:usize=900; let mut som=vec![false;Q*Q]; let sc=|p:V3|{let k=p[1]/luz_d[1];[(p[0]-luz_d[0]*k+2.0)*Q as f32/4.0,(p[2]-luz_d[2]*k+2.0)*Q as f32/4.0]};
 for p in &piezas{for (t,_) in &p.triangulos{let q=t.map(sc);let det=(q[1][0]-q[0][0])*(q[2][1]-q[0][1])-(q[2][0]-q[0][0])*(q[1][1]-q[0][1]);if det.abs()<1e-6{continue}
  let b=|k:usize|{let l=q.iter().map(|p|p[k]).fold(1e9,f32::min).max(0.0) as usize;let h=q.iter().map(|p|p[k]).fold(0.0,f32::max) as usize+1;l..h.min(Q)};
  for y in b(1){for x in b(0){let (px,py)=(x as f32+0.5,y as f32+0.5);let b1=((px-q[0][0])*(q[2][1]-q[0][1])-(q[2][0]-q[0][0])*(py-q[0][1]))/det;let b2=((q[1][0]-q[0][0])*(py-q[0][1])-(px-q[0][0])*(q[1][1]-q[0][1]))/det;if b1>=0.0&&b2>=0.0&&b1+b2<=1.0{som[y*Q+x]=true}}}}}
 for (p,tris) in todo { for (t,l) in tris { if let Some(p)=p{n+=1;if p.fina{nf+=1} for v in t{for i in 0..3{lo[i]=lo[i].min(v[i]);hi[i]=hi[i].max(v[i])}}}
  let nc=unitario(vectorial(resta(t[1],t[0]),resta(t[2],t[0])));
  if p.is_some()&&escalar(nc,resta(ojo,t[0]))<=0.0 {continue}
  let pr=t.map(|v|{let q=resta(v,ojo);let zz=escalar(q,f);[escalar(q,r)*e/zz*esc+ww as f32/2.0,-escalar(q,u)*e/zz*esc+hh as f32/2.0,1.0/zz]});
  if p.is_none(){ // suelo por rayos
   for y in 0..hh{for x in 0..ww{let d=suma(f,suma(por(r,(x as f32+0.5-ww as f32/2.0)/(e*esc)),por(u,-(y as f32+0.5-hh as f32/2.0)/(e*esc))));
    if d[1]>=-1e-4{continue} let k=-ojo[1]/d[1]; let pt=suma(ojo,por(d,k)); let iz=1.0/k; if iz<=z[y*ww+x]{continue}
    let q=sc(pt); let dentro=q[0]>=0.0&&q[1]>=0.0&&q[0]<Q as f32&&q[1]<Q as f32&&som[q[1] as usize*Q+q[0] as usize];
    if dentro{z[y*ww+x]=iz;im[y*ww+x]=por(rgb(bg),0.72)} }}
   break }
  if pr.iter().any(|p|p[2]<=0.0){continue}
  let p=p.unwrap();
  let al=escalar(vectorial(resta(t[1],t[0]),resta(t[2],t[0])),nc);
  let hs:[f32;3]=[0,1,2].map(|i|al/largo(resta(t[(i+1)%3],t[(i+2)%3])).max(1e-6));
  let det=(pr[1][0]-pr[0][0])*(pr[2][1]-pr[0][1])-(pr[2][0]-pr[0][0])*(pr[1][1]-pr[0][1]);
  if det.abs()<1e-6{continue}
  let mn=|k:usize|pr.iter().map(|p|p[k]).fold(1e9,f32::min).max(0.0) as usize; let mx=|k:usize,t:usize|(pr.iter().map(|p|p[k]).fold(-1e9,f32::max).max(0.0) as usize+1).min(t);
  let to=tonos[p.tono as usize];
  for y in mn(1)..mx(1,hh){for x in mn(0)..mx(0,ww){
   let (px,py)=(x as f32+0.5,y as f32+0.5);
   let b1=((px-pr[0][0])*(pr[2][1]-pr[0][1])-(pr[2][0]-pr[0][0])*(py-pr[0][1]))/det;
   let b2=((pr[1][0]-pr[0][0])*(py-pr[0][1])-(px-pr[0][0])*(pr[1][1]-pr[0][1]))/det;
   let b0=1.0-b1-b2; if b0<0.0||b1<0.0||b2<0.0{continue}
   let iz=b0*pr[0][2]+b1*pr[1][2]+b2*pr[2][2]; if iz<=z[y*ww+x]{continue}
   z[y*ww+x]=iz;
   let b=[b0*pr[0][2]/iz,b1*pr[1][2]/iz,b2*pr[2][2]/iz];
   let alt=0.5+0.5*escalar(nc,unitario([0.35,1.0,-0.55]));
   let br=to[3]; let luz=if br>1.1{1.1}else{(0.28+0.78*alt)*(0.72+0.33*br)};
   let c=[to[0]*luz,to[1]*luz,to[2]*luz];
   let lado=(0..3).map(|i|if l[i]{9.0}else{b[i]*hs[i]}).fold(9.0,f32::min);
   let pix=1.0/(iz*e*esc)*K as f32;
   let vis=(1.0-st(anc,anc+pix,lado))*if br>1.1{0.0}else{1.0};
   let k=vis*0.85*bri;
   im[y*ww+x]=[0,1,2].map(|i|c[i]*(1.0-k)+ar[i]*k);
  }}
 }}
 let mut out=format!("P6 {w} {h} 255\n").into_bytes();
 for y in 0..h{for x in 0..w{for i in 0..3{let mut s=0.0;for j in 0..K{for k in 0..K{s+=im[(y*K+j)*ww+x*K+k][i].min(1.0)}}out.push((s/(K*K) as f32*255.0) as u8)}}}
 std::fs::write(&a[3],out).unwrap(); eprintln!("{n} triangulos, {nf} finos, de {lo:.2?} a {hi:.2?}");
}
