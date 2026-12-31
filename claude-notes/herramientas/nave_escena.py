# La nave del jugador es maciza desde la 1.43: SINNAVE también la quita a ella.
import sys
p='src/escena.rs'; s=open(p).read()
a='    mundo.vivo().then(|| EstampaDeNave {'
if a not in s: print('FALTA',a)
s=s.replace(a,'    (mundo.vivo() && std::env::var("SINNAVE").is_err()).then(|| EstampaDeNave {')
open(p,'w').write(s)
# HERIDA=n: con las n primeras placas de cada lado perdidas
s=open(p).read(); a='std::array::from_fn(|i| mundo.cuerpo.solido.conserva(i) as u8 as f32)'
if a not in s: print('FALTA',a)
s=s.replace(a,'std::array::from_fn(|i| (mundo.cuerpo.solido.conserva(i) && std::env::var("HERIDA").map_or(0, |n| n.parse().unwrap()) <= i % 10) as u8 as f32)')
open(p,'w').write(s)
