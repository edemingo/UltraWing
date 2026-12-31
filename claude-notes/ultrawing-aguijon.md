---
name: ultrawing-aguijon
description: UltraWing v1.39.0 publicada (commit 6b2c9a1) — el caza Aguijón nuevo, amarillo, copiado de name_enemiga_new_sting.jpg; diseño aprobado a la primera
metadata:
  type: project
---

Pedido y aprobado el 2026-12-31; el nombre se queda. Referencia: `RecursosExternos/Modelos_enemigos/Naves/name_enemiga_new_sting.jpg`; ni ella ni la lámina se suben. El aguijón largo es el morro.

- `src/caza/aguijon.rs`; color propio `color-aguijon` (FFB317), fila **Aguijon hull** en SETUP. La «A» de los motores es de su autor: lleva flechas.
- Con él los tres cazas ([[ultrawing-dagger]], [[ultrawing-red-scorpion]]) son macizos: ya no queda código de cazas de cristal. `Modelo::piezas/tonos/toberas` en `src/caza.rs`.
- Capturas: `claude-notes/herramientas/aguijon/`. Si el ritmo da picos, mirar si está jugando él; no empaquetar con su juego abierto. Ver [[ventanas-de-prueba]].

**How to apply:** si pide más naves, mismo proceso: medir la foto, lámina con la comparación al lado, aprobar, integrar.
