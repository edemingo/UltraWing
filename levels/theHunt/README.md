# theHunt

Seis niveles del estilo de los 6 a 11 [por defecto](../default/README.md), pero más duros.

Se elige en la portada, con LEVELS, o al arrancar:

    cargo run -- --plantilla levels/theHunt

Para compensar, se empieza con el Rapid fire (tecla 2) y 2000 disparos, que tienen que durar los seis
niveles. Se cambian en [serie.conf](serie.conf), la configuración propia de esta serie.
Solo los reciben las naves con Rapid fire en un hueco: de serie, la Flecha, la Garra y la Kross.

El objetivo es el mismo: los cuatro puntos estratégicos y el puente de mando de cada uno.

## Características

El tamaño va en huecos. Cada edificio tiene un túnel que lo atraviesa.

| Nivel | Nombre | Tamaño | Edificios | Inspirado en el | Cómo es |
|---|---|---|---|---|---|
| 1 | [Azoteas](mapa1.txt) | 59 x 236 | 68 | 6 | Ciudad con edificio en dos de cada tres manzanas: se caza por encima de las azoteas |
| 2 | [La batida](mapa2.txt) | 65 x 260 | 20 | 7 | Avenidas anchas con tres plazas por tramo. Hay pocas esquinas, y te ven venir de lejos |
| 3 | [La madriguera](mapa3.txt) | 75 x 300 | 20 | 8 | Laberinto cerrado de pasillos estrechos, mayor que el original, con dos plazas grandes por tramo |
| 4 | [Coto de caza](mapa4.txt) | 83 x 332 | 96 | 9 | Ciudad enorme, de casi 200 manzanas, la mitad con edificio, que tapan los puntos estratégicos |
| 5 | [Las atalayas](mapa5.txt) | 77 x 308 | 24 | 10 | Avenidas con cinco plazas por tramo fortificadas, cada una con su edificio y sus pilares |
| 6 | [La presa](mapa6.txt) | 83 x 332 | 24 | 11 | Un laberinto enorme con cuatro plazas por tramo. El que más enemigos tiene |

## Enemigos

| Nivel | Helicópteros | Tanques | Cazas | Torres | Total |
|---|---|---|---|---|---|
| 1 | 16 | 26 | 14 | 10 | 66 |
| 2 | 16 | 26 | 18 | 10 | 70 |
| 3 | 16 | 26 | 22 | 10 | 74 |
| 4 | 18 | 26 | 26 | 10 | 80 |
| 5 | 18 | 26 | 32 | 10 | 86 |
| 6 | 20 | 30 | 38 | 10 | 98 |

Qué hace cada uno está en la [ficha de los niveles por defecto](../default/README.md#enemigos). Una
prueba comprueba que esta tabla coincide con los mapas: si se cambian los enemigos en ellos, hay que
cambiarla también.
