---
name: ultrawing-mechas-del-jugador
description: "UltraWing v1.50.0 publicada (2027-01-01), tarea cerrada - cuatro mechas que maneja el jugador (Bullhorn, Bruiser, Rampart, Warden), con repulsores, página propia y cuatro escenas de salida"
metadata:
  type: project
---

Cuatro mechas para el jugador, calcados de `RecursosExternos/modelos/mechas/mecha_001..004` (Bullhorn, Bruiser, Rampart, Warden, en ese orden). Diseños aprobados en lámina el 2027-01-01. Publicado en la v1.50.0.

**Lo que pidió:** andar por las naves capitales; repulsores tipo Iron Man, discretos (andando, más rápido; parado, despegue vertical; vuelo corto, para subir a un edificio); cuatro escenas de salida propias con los repulsores a más potencia; menú «Mechas» detrás de «Naves» con ficha de cada uno (armas, defensa, vida, color con botón por defecto, velocidad y salto).

**Decisiones mías, sin confirmar:** la ametralladora del Bullhorn va en su brazo izquierdo, como en el boceto (él dijo «derecho», y aprobó la lámina así); Blaster y Rapid fire salen por los brazos, Cannon y Bombs por los hombros, triGun por los dos; los repulsores gastan la barra BOOST; andan también por el casco, boca abajo; no les duele caer ni chocar; el 3 se llama Rampart porque «Anvil» ya es una corbeta. En SETUP, la escena final pasó de GENERAL › Space a una página nueva, Ending.

**Dónde:** `src/mecha/pilotables/` (modelos y animación), `src/nave/andar.rs` (andar, repulsores, no atascarse), `src/viaje.rs` (Despegue, Onda, Barrena, Borda), `escena-final-mechas`, `salto-NOMBRE`.

**How to apply:** en los textos, «Mechas», nunca «Mechs». Capturas del manual: `claude-notes/herramientas/mechas-jugador/` (menus, escenas, casco y guarda); como SETUP tiene una sección más, las coordenadas de los clics de guiones anteriores ya no valen. Ver [[juego-herramientas]].

**Trampa:** las pruebas al azar fallan pocas veces; para cazar una rareza, `rep.sh` y `pa.sh` (misma carpeta) repiten una sola prueba decenas de veces. Junto a brazos finos del casco «abajo» no apunta a la chapa más cercana: por eso, tras 1,5 s cayendo fuera de la cubierta, `andar.rs` busca el casco con `casco_cerca`.
