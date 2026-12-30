# UltraWing

Juego en 3D para Linux, hecho en Rust con IA. Pilotas una nave que nunca se para sobre la
cubierta de un destructor espacial, entre laberintos de muros y edificios altísimos con túneles por los que colarse, y
también alrededor de él y por debajo. El objetivo es destruir
la nave: sus seis puntos estratégicos y, después, el puente de mando. Hay siete naves para elegir, cada una con sus
armas, su vida y su velocidad. Está empezando: el motor viene de ICO Adventures 1.8.10.

![Un combate: un helicóptero, un caza y un mecha atacan a la nave](capturas/combate.jpg)

Para jugar sin compilarlo, descarga el `.tar.gz` de la
[última versión](https://github.com/edemingo/UltraWing/releases/latest), descomprímelo y abre
`UltraWing.AppImage`. Necesita Ubuntu 26.04 o un Linux de 64 bits igual de reciente (glibc 2.43).

Desde el código:

    cargo run

Cómo se juega, las naves, los enemigos y sus modelos: [MANUAL.md](MANUAL.md). Los niveles: [levels/default](levels/default/README.md) y
[levels/theHunt](levels/theHunt/README.md). La configuración se cambia dentro del juego, con el botón
SETUP, y se guarda sellada en `ultrawing.dat`. Cada parámetro está explicado en `ultrawing.conf`, la de fábrica.

Para preparar un `.AppImage`: `./empaquetar.sh`.

Todos los derechos reservados: [LICENSE](LICENSE).
