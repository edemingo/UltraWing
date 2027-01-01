# theHunt

Seis niveles del estilo de los 6 a 11 [por defecto](../default/README.md), pero más duros.

Se elige en la portada, con LEVELS, o al arrancar:

    cargo run -- --plantilla levels/theHunt

El objetivo es el mismo: los puntos estratégicos, los cuatro de la cubierta y los dos del casco, y el puente de mando de cada uno.

## Características

El tamaño va en huecos. Los edificios y los muros de los mapas solo salen con el laberinto encendido (`laberinto = 1`, o
**Maze on the deck** en SETUP): de serie, la cubierta lleva las construcciones de la nave. Cada edificio tiene un túnel que lo atraviesa.

| Nivel | Nombre | Tamaño | Edificios | Inspirado en el | Cómo es |
|---|---|---|---|---|---|
| 1 | [Azoteas](mapa1.txt) | 59 x 236 | 68 | 6 | Ciudad con edificio en dos de cada tres manzanas: se caza por encima de las azoteas |
| 2 | [La batida](mapa2.txt) | 65 x 260 | 20 | 7 | Avenidas anchas con tres plazas por tramo. Hay pocas esquinas, y te ven venir de lejos |
| 3 | [La madriguera](mapa3.txt) | 75 x 300 | 20 | 8 | Laberinto cerrado de pasillos estrechos, mayor que el original, con dos plazas grandes por tramo |
| 4 | [Coto de caza](mapa4.txt) | 83 x 332 | 96 | 9 | Ciudad enorme, de casi 200 manzanas, la mitad con edificio, que tapan los puntos estratégicos |
| 5 | [Las atalayas](mapa5.txt) | 77 x 308 | 24 | 10 | Avenidas con cinco plazas por tramo fortificadas, cada una con su edificio y sus pilares |
| 6 | [La presa](mapa6.txt) | 83 x 332 | 24 | 11 | Un laberinto enorme con cuatro plazas por tramo. El que más enemigos tiene |

## Enemigos

| Nivel | Aerodeslizadores | Mechas | Mechas ligeros | Tanques bípedos | Bípedos pesados | Cazas | Torres | Torres de cohetes | Total |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 16 | 26 | 6 | 4 | 2 | 14 | 10 | 6 | 84 |
| 2 | 16 | 26 | 6 | 4 | 2 | 18 | 10 | 6 | 88 |
| 3 | 16 | 26 | 6 | 4 | 2 | 22 | 10 | 6 | 92 |
| 4 | 18 | 26 | 6 | 4 | 2 | 26 | 10 | 6 | 98 |
| 5 | 18 | 26 | 6 | 4 | 2 | 32 | 10 | 6 | 104 |
| 6 | 20 | 30 | 6 | 4 | 2 | 38 | 10 | 6 | 116 |

Qué hace cada uno está en la [ficha de los niveles por defecto](../default/README.md#enemigos). Una
prueba comprueba que esta tabla coincide con los mapas: si se cambian los enemigos en ellos, hay que
cambiarla también.
