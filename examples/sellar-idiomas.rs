//! Para `empaquetar.sh`: escribe en una carpeta los idiomas del juego, sellados.

fn main() -> Result<(), String> {
    let carpeta = std::env::args_os().nth(1).ok_or("falta la carpeta")?;
    ultrawing::sellar_idiomas(carpeta.as_ref())
}
