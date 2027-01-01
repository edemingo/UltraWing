---
name: ultrawing-cohetes-bolt
description: UltraWing 1.52.0 — los cohetes de torres y corbetas son el diseño Bolt y se derriban de un disparo; qué diseños rechazó y por qué
metadata:
  type: project
---

Los cohetes de antes le parecían «de la época imperial Han». Primera tanda de cinco (Stiletto, Hammerhead, Triad, Specter, Halo): **rechazada entera**, «demasiado grandes, aparatosos e infantiles». Pidió «un tubo estrecho con una cabeza redondeada que no sobresalga de ancho» y la llama como los propulsores de los cazas. De la segunda (Bolt, Dart, Lance) eligió **Bolt**: blanco, liso, un aro fino naranja.

**Why:** prefiere lo fino, sobrio y realista a lo recargado.
**How to apply:** al proponer diseños, empezar por lo sencillo y estrecho; pocas aletas, pocos colores.

- «Un disparo simple acaba con un cohete»: cualquier disparo del jugador, también para los de las corbetas. Código en `src/cohetes.rs` y `derribar_cohetes` de `src/mundo.rs`.
- Decidido por mí y dicho: margen de 0,3 huecos (`derribo-cohetes`, **Shooting them down**; con 0 no se derriban).
- Los misiles de la Gunner siguen con el aspecto antiguo: ofrecido, sin respuesta; no cambiarlos sin que lo pida.
- De paso, en SETUP la lista de corbetas decía «Rampart» por «Anvil»; hay una prueba que mira todas las listas.
- Herramientas: `herramientas/cohetes/` (los modelos y la lámina).

Relacionado: [[ultrawing-lanzacohetes]], [[ultrawing-corbetas]], [[ultrawing-disenos-sin-aprobacion]].
