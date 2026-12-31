---
name: ultrawing-cazas-por-separado
description: UltraWing v1.41.0 — cada caza enemigo con su propia configuración, salen mezclados, y botón «Color por defecto»; aprobado, dónde está cada cosa
metadata:
  type: project
---

Pedido y aprobado el 2026-12-31: Dagger, Red Scorpion y Aguijón, cada uno con su color, defensa, vida, tipo de ataque y armas, «al mismo modo que nuestros cazas», y un botón «color por defecto» que vuelva a los colores originales.

- **Configuración:** `Config::cazas: [DeCaza; 3]`, y los parámetros llevan detrás `-dagger`, `-red-scorpion` o `-aguijon`. `proporcion-*` dice cuántos salen de cada uno (0 = ninguno). Comunes a los tres: `cazas`, `multiplicador-cazas`, alerta y separación.
- **De serie:** Dagger como antes; Red Scorpion lento, duro y con Cannon; Aguijón rápido, frágil y con Rapid fire. `espera-*` es el tiempo real entre disparos, sin el ×1/3 ni el ×2 de los demás enemigos.
- **Ficheros de antes:** los `-cazas` y `modelo-cazas` siguen valiendo. Al poner al día un `.dat` (`cazas_al_dia`), lo cambiado pasa a los tres y lo que era de fábrica toma lo nuevo. En el suyo: vista 30 y lentitud 40 en los tres.
- **SETUP:** página propia para cada uno; las pestañas de todos los enemigos se llaman ahora «Behaviour and colour» y «Defence and weapons». «Default colours» está en todas las páginas con colores.
- «Tipo de ataque» se entendió como arma, cadencia y velocidad al perseguir; se le ofrecieron maniobras distintas y no las pidió.
- **Capturas:** `herramientas/cazas3/` (`manual.sh` las de SETUP, `ver.sh`, `juego.sh`); los enemigos del menú van cada 32 puntos desde y=332.

Ver [[ultrawing]], [[ultrawing-manual-al-dia]].
