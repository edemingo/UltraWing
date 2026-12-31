---
name: ultrawing-dagger
description: UltraWing 1.37.0 — el caza enemigo Daga es ahora DAGGER, copiado de su referencia, y es el caza de serie; hecho, pendiente de que apruebe commit y publicación
metadata:
  type: project
---

Pedido el 2026-12-31. Solo los cazas, NO las naves capitales (la capital Daga conserva su nombre). Referencia: `RecursosExternos/Modelos_enemigos/Naves/nave_enemiga_003.jpg`, que no se sube.

- De tres pruebas eligió la más fiel, y pidió **copiarla aún más fiel**; aprobada con «la cabina un 75 % más pequeña». Lo apliqué al volumen (`ENCOGE` 0,63 en cada medida): un 75 % en cada medida la dejaba en una ranura. Se le cuenta por si la quiere menor.
- Es el caza de serie (`modelo-cazas = Dagger`); `Daga` en ficheros de antes sigue valiendo. **Su `ultrawing.dat` dice Tenaza**: tiene que elegirlo en SETUP › ENEMIES › Fighters › Model.
- `color-dagger` (FF750D): el blindaje. Doce placas, macizo, sin la luz roja de dentro. De cerca lleva detalles, hasta 18 huecos; la burbuja de cristal, hasta 9.

Código: `src/caza/dagger.rs`; en `escena.rs`, `EstampaDeDagger`. El juego dibuja todos los cazas del mismo modelo. Capturas: `dagger/manual.sh` y `foto_menu.sh`, copiadas en `claude-notes/herramientas/dagger/`.

**Why:** cuando da una referencia la quiere calcada, no interpretada.
**How to apply:** con las próximas naves enemigas, medir la foto y enseñar la comparación al lado desde el principio. Ver [[ultrawing]].
