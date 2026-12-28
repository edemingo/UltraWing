# Manual de UltraWing

## Controles

| Qué | Con qué |
|---|---|
| Dirigir la nave y apuntar | Ratón |
| Disparar | Botón izquierdo |
| Acelerar y frenar | W y S, o flechas arriba y abajo |
| Deslizarse a los lados | A y D, o flechas a los lados |
| Cambiar de arma | Tabulador, o 1 a 4 |
| Abrir o cerrar la vista | Rueda |
| Pausa | Escape |

## La nave

- Hay tres modelos, que solo cambian de aspecto: `Flecha`, `Ala` y `XWing`. Se elige con `nave` en
  `ultrawing.conf`, o al arrancar: `cargo run -- --nave XWing`.
- Avanza siempre hacia donde apuntas. Frenando va a la mitad, pero no se para nunca.
- No puede subir más que lo alto de las Torres: 16,56 huecos. Los muros miden 7,2 y los edificios, 12,8, así
  que se puede volar por encima de todo, a la vista de las Torres.
- Tiene 20 placas. Darse de frente contra una pared, el suelo o un enemigo quita una y la hace rebotar;
  de refilón, resbala. Sin placas, el siguiente golpe la elimina.
- Tras 5 segundos sin recibir daño recupera una placa cada 2.
- Al aparecer lleva un escudo de 3 segundos: ni la ven ni la dañan.

## Los escenarios

Cada edificio tiene un túnel de 3 huecos de ancho y 3 de alto que lo atraviesa. Si al otro lado está el borde
del tablero, el túnel dobla y sale por un lado. Los enemigos de tierra y los disparos también pasan por ellos.

## Los enemigos

Están en la [ficha de los niveles](levels/default/README.md#enemigos). Apuntan a donde estará la nave si sigue
recta: para esquivarlos hay que cambiar de rumbo o de velocidad.

Los helicópteros, los tanques y los cazas tienen varios modelos, que se comportan igual. Se eligen en `ultrawing.conf`,
o en un mapa para que ese nivel lleve los suyos:

| Parámetro | Modelos |
|---|---|
| `modelo-helicopteros` | `Cobra` o `Libelula` |
| `modelo-tanques` | `Clasico`, `Cuña` o `Antiaereo` |
| `modelo-cazas` | `Daga`, `Tenaza` o `Aguijon` |

## Hacer un mapa

`levels/default/mapa1.txt` explica el formato. `b10-16,10-15` es un edificio, y `v12-14,4-9`, el acceso a su
túnel: un tramo libre pegado a él, con la flecha de hacia dónde entra (`>`, `<`, `^` o `v`).
