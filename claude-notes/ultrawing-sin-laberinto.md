---
name: ultrawing-sin-laberinto
description: UltraWing 1.30.0 (2026-12-30) - sin laberinto, construcciones de chapa y enemigos por toda la nave, Torres apoyadas; propuesta 3 aprobada, PUBLICADA, nada a medias
metadata:
  type: project
---

Pidió reducir la ciudad a la mínima expresión, sin laberintos; construcciones con el color y el estilo del casco; enemigos repartidos por toda la nave; Torres apoyadas, no flotando. Aprobó la **propuesta 3**: «sigue con la propuesta 3».

**Estado:** publicada como 1.30.0, manual y capturas al día, 16 tandas de 267 pruebas. Publicada con su permiso («si»): commit `63e413f` = `origin/main` = etiqueta `v1.30.0`; sha256 del paquete `e1f3d4c4…`. `a_esa_distancia_todos_siguen_disparando` fallaba 1 de cada 400 desde antes: ahora mira un minuto.

- `src/construcciones.rs` (grupos y bases de Torres), `src/enemigos/por_el_casco.rs` (mechas por costados y panza), `Marco` en `src/mates.rs`: ejes de un trozo del casco; lo de fuera se simula en local, con y = normal.
- Parámetros nuevos: `laberinto` 0, `construcciones` 10, `construcciones-casco` 40, `helicopteros-fuera` 50, `tanques-fuera` 50; `torres-fuera` 4 → 12 (hasta 20). Vista 14 → 12 y Torres 25 → 20, para dejar los disparos por minuto como en la 1.29.
- `laberinto` vale en `serie.conf`. Random maze lo lleva siempre (decidido por mí). Los mapas no se han tocado: sus muros están, pero no se ven.
- Decidido por mí: los mechas del casco no trepan ni saltan y no salen de su trozo; un helicóptero sin escondite se aleja.
- Su `ultrawing.dat` guarda la vista de antes (14 y 25): para lo nuevo, ponerla a 12 y 20 en SETUP, o le dispararán más.
- Trampas: `todas.sh` se lanza desde la carpeta del juego (si no, 15 fallos por no encontrar `levels`). Las capturas, de dos en dos: con más a la vez se pierden clics. `JUNTO=mecha,0,3,5,-0.5` (con `ESCENA=""` y `TODOS=1`) pone la nave junto a uno de fuera: está en `ultrawing-mundo-junto.rs`.

**Why:** al volar por toda la nave, el laberinto ya no tenía sentido.
**How to apply:** capturas con `herramientas/capt130.sh nombre...`; láminas en `herramientas/ultrawing-sin-laberinto/`. Ver [[ultrawing]] y [[ultrawing-volar-por-toda-la-nave]].
