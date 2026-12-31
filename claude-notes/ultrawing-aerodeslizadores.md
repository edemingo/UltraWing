---
name: ultrawing-aerodeslizadores
description: UltraWing v1.40.0 publicada (commit f2e89dd), tarea cerrada — los helicópteros pasan a llamarse aerodeslizadores (Hovercraft), con Cobra amarilla y Libélula roja nuevas; diseño aprobado
metadata:
  type: project
---

Pedido y aprobado el 2026-12-31 (lámina 5). Referencia: SOLO `RecursosExternos/Modelos_enemigos/Naves/nave_enemiga_helicoptero_001.jpg`; dijo «no uses la imagen nave_enemiga_helicoptero_002.jpg». Ni ella ni las láminas se suben. Retoques que pidió por el camino: dos cañones a los lados, pegados al casco, un 20 % más cortos y la mitad de gruesos; y un alerón horizontal en la cola de la Libélula como el de la Cobra.

- **Nombre:** aerodeslizadores, **Hovercraft** en inglés (también en plural). En el código, `Tipo::Aerodeslizador` y `src/aerodeslizador.rs`. **Los parámetros de los ficheros siguen siendo `helicopteros`**, como los mechas siguen siendo `tanques`: así valen sus mapas y su `ultrawing.dat`.
- **Modelos:** `src/aerodeslizador/{cobra,libelula}.rs`, macizos, con las cuatro placas de siempre. `lamina.rs` levanta un casco redondeado (`Casco`) a partir de los píxeles de un dibujo de costado: sirve para la próxima nave que venga así.
- Colores propios `color-cobra` (FFE63D) y `color-libelula` (F75C3D). El fuego es el de `color-motores-rojos`, azul, como en la lámina que aprobó.
- Disparan por turnos con los dos cañones (`cambiar_de_canon`); el daño es el de antes.
- **Capturas:** `claude-notes/herramientas/aero/` (`fotos.sh`, `senales.sh`). El parche de escenas bueno es el de la memoria (`herramientas/ultrawing-escenas.patch`): no pisarlo con uno viejo.

**How to apply:** ya no queda ningún enemigo de cristal; el cristal es solo de la nave del jugador y de la burbuja del Dagger. Ver [[ultrawing-dagger]] y [[ventanas-de-prueba]].
