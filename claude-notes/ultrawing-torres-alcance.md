---
name: ultrawing-torres-alcance
description: UltraWing 1.33.0, Torres que ven y disparan más lejos y medio segundo de margen al dejarlas atrás; lista, pendiente de permiso para commit y publicar
metadata:
  type: project
---

Pedido el 2026-12-30, tras publicar la 1.32.0: «los cañones son demasiado estáticos, te ven cuando ya los tienes encima»: 50 % más de detección y 40 % más de ataque; y que al dejarlos atrás aún puedan disparar 0,5 segundos.

**Estado (2026-12-30):** 1.33.0 lista en la copia de trabajo, 15 de 15. SIN commit: pendiente de su permiso para commit, push y publicar.

- `vision-ortoedros` 20 → 30, `alcance-ortoedros` 28 (nuevo; antes disparaban a todo lo que veían), `atras-ortoedros` 0.5 (nuevo).
- **Ojo:** su `dist/UltraWing/ultrawing.dat` guarda valores de fábrica antiguos (la vista de las Torres, a 25) y manda sobre los nuevos. Cambiar solo lo de fábrica no le cambia nada a él.
- Por eso `torres_al_dia` (`src/config.rs`) sube los ajustes guardados sobre lo que tuvieran: 25 → 38 y 35.
- `todas.sh` cogía el ejecutable más nuevo, y si se compilaba el binario salían 0 pruebas: mirar siempre que ponga 281 o más.

**How to apply:** al cambiar un valor de fábrica, mirar si el suyo guardado lo tapa. Relacionado: [[ultrawing-torres-nuevas]], [[ultrawing]].

**Estado:** PUBLICADA en la v1.33.0 (commit dee62ec, 2026-12-30), tarea cerrada. Lo que diga más arriba de pendiente ya no vale.
