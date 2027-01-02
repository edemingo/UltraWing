# UltraWing

Juego en 3D para Linux, hecho en Rust con IA. Pilotas una nave que nunca se para por encima de
un destructor espacial, alrededor de él y por debajo, entre sus construcciones y las Torres que lo vigilan por todos
los lados. El objetivo es destruir
la nave: sus seis puntos estratégicos y, después, el puente de mando. Hay siete naves para elegir, cada una con sus
armas, su vida y su velocidad, y cuatro mechas que andan por la cubierta y por el casco. Y una Super Corbeta que da vueltas
sola alrededor de la nave capital, contigo de artillero. Está empezando: el motor viene de ICO Adventures 1.8.10.

![Un combate: un aerodeslizador, un caza y un mecha atacan a la nave](capturas/combate.jpg)

Para jugar sin compilarlo, descarga el `.tar.gz` de la
[última versión](https://github.com/edemingo/UltraWing/releases/latest), descomprímelo y abre
`UltraWing.AppImage`. Necesita Ubuntu 26.04 o un Linux de 64 bits igual de reciente (glibc 2.43).

Desde el código:

    cargo run

Cómo se juega, las naves, los enemigos y sus modelos: [MANUAL.md](MANUAL.md). Los niveles: [levels/default](levels/default/README.md) y
[levels/theHunt](levels/theHunt/README.md). Los idiomas, y cómo añadir otro: [languages](languages/README.md). La configuración se cambia dentro del juego, con el botón
SETUP, y se guarda sellada en `ultrawing.dat`. Cada parámetro está explicado en `ultrawing.conf`, la de fábrica.

Para preparar un `.AppImage`: `./empaquetar.sh`.

Todos los derechos reservados: [LICENSE](LICENSE).
