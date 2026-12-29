# Capturas del manual en las que salen naves capitales
Al cambiar el diseño de cualquiera, rehacer **todas** (y mirarlas), además de `src/modelos/capital-X.png`:
`capitales`, `flota`, `rumbo` (el Martillo, de cerca), `destruccion`, `cubierta` y `turbina` (la Daga, con las otras de fondo).
Todas a `-resize 960x -strip -interlace Plane -quality 86`. G="2 boton 1;2.1 boton 0;2.9 foto a;3 fin"
- `rumbo` y `destruccion`: `tira.sh rum "7.4 13.0"` (13.0 y 7.4).
- Con QUIETOS=1 PARADA=1 SINMARCA=1 SINNAVE=1 y `foto.sh x "$G"`: `cubierta` CAM=-120,95,-165,34,-14,80,46; `turbina` CAM=-22,2,-88,31,-15,0,46; `flota` NIVEL=4 CAM=30,75,-150,30,42,300,62.
