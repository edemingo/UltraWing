# theHunt

Seis niveles del estilo de los 6 a 11 [por defecto](../default/README.md), pero más duros.

Se elige en la portada, con LEVELS, o al arrancar:

    cargo run -- --plantilla levels/theHunt

Para compensar, se empieza con el Rapid fire (tecla 2) y 2000 disparos, que tienen que durar los seis
niveles. Se cambian en [serie.conf](serie.conf), la configuración propia de esta serie.

El objetivo es el mismo: eliminar a todos los enemigos de cada uno.

## Características

El tamaño va en huecos. Cada edificio tiene un túnel que lo atraviesa.

| Nivel | Nombre | Tamaño | Edificios | Inspirado en el | Cómo es |
|---|---|---|---|---|---|
| 1 | [Azoteas](mapa1.txt) | 59 x 59 | 17 | 6 | Ciudad con edificio en dos de cada tres manzanas: se caza por encima de las azoteas |
| 2 | [La batida](mapa2.txt) | 65 x 65 | 5 | 7 | Avenidas anchas con tres plazas. Hay pocas esquinas, y te ven venir de lejos |
| 3 | [La madriguera](mapa3.txt) | 75 x 75 | 5 | 8 | Laberinto cerrado de pasillos estrechos, mayor que el original, con dos plazas grandes |
| 4 | [Coto de caza](mapa4.txt) | 83 x 83 | 24 | 9 | Ciudad enorme, de 49 manzanas, la mitad con edificio: hay que buscarlos a todos |
| 5 | [Las atalayas](mapa5.txt) | 77 x 77 | 6 | 10 | Avenidas con cinco plazas fortificadas, cada una con su edificio y sus pilares |
| 6 | [La presa](mapa6.txt) | 83 x 83 | 6 | 11 | Un laberinto enorme con cuatro plazas. El que más enemigos tiene |

## Enemigos

| Nivel | Helicópteros | Tanques | Cazas | Torres | Total |
|---|---|---|---|---|---|
| 1 | 8 | 13 | 7 | 4 | 32 |
| 2 | 8 | 13 | 9 | 4 | 34 |
| 3 | 8 | 13 | 11 | 4 | 36 |
| 4 | 9 | 13 | 13 | 4 | 39 |
| 5 | 9 | 13 | 16 | 4 | 42 |
| 6 | 10 | 15 | 19 | 4 | 48 |

Qué hace cada uno está en la [ficha de los niveles por defecto](../default/README.md#enemigos). Una
prueba comprueba que esta tabla coincide con los mapas: si se cambian los enemigos en ellos, hay que
cambiarla también.
