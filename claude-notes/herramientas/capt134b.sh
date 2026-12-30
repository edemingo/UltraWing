cd $S; . ./capf.sh; export BIN=$S/torres/cap2 SINMARCA=1 QUIETOS=1; unset TODOS
E1="heli:Cobra 2.2 2.3 4.5 20;mecha 0.95 0 3.6 20 -20 FF4628;ligero -0.95 0 3.4 -20 20 FF4628;caza:Tenaza -2.4 2.5 4.5 200"
ESCENA="$E1" CAM=30.0,1.3,3.0,30.0,1.15,6.7,50 f enem "$P;2.6 foto a;2.9 fin" --plantilla $M &
ESCENA="ligero 1.5 0 3.3 215 215 - ;ligero 0 0 3.6 95 95 - ;ligero -1.6 0 3.3 -5 5 FF4628" CAM=30.0,1.3,2.8,30.0,1.0,6.7,46 f ligs "$P;2.6 foto a;2.9 fin" --plantilla $M & wait
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
g() { timeout 50 bash foto.sh g_$1 "$2" --idioma Inglés 2>&1 | grep -i "panic\|error"; }
I="c:794:576 c:148:448 c:148:285"
(g s1 "$(clics $I c:170:389 m:450:80 f:a c:170:424 m:450:80 f:b c:605:76 m:1000:600 f:c)"; g s2 "$(clics $I c:170:349 c:605:76 m:1000:600 f:a c:170:549 c:605:76 m:1000:600 f:b)") &
(g s3 "$(clics $I c:148:637 m:1000:640 f:a)"; g s4 "$(clics c:794:576 c:148:398 m:450:80 f:a)") & wait
