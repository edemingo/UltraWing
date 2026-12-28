# UltraWing

Juego en 3D para Linux, hecho en Rust con IA. Pilotas una nave que nunca se para por laberintos de muros y
edificios altísimos, con túneles por los que colarse. El objetivo es eliminar a todos los enemigos de cada
nivel. Está empezando: el motor viene de ICO Adventures 1.8.10.

![Un combate: un helicóptero, un caza y un tanque atacan a la nave](capturas/combate.jpg)

    cargo run

Cómo se juega, los enemigos y sus modelos: [MANUAL.md](MANUAL.md). Los niveles: [levels/default](levels/default/README.md) y
[levels/theHunt](levels/theHunt/README.md). La configuración, con cada parámetro explicado, está en
`ultrawing.conf`.

Para preparar un `.AppImage`: `./empaquetar.sh`.

Todos los derechos reservados: [LICENSE](LICENSE).
