# fotos.sh "props" "niveles" : una por sujeto en fotos/g_e{prop}{sujeto}{nivel}
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/dan/capt2; . $S/capf.sh; unset TODOS; export PARADA=1 POSA=1 QUIETOS=1 SINNAVE=1 SINMARCA=1
export X; Q="$P;3.8 foto a;3.9 fin"
u() { [ $2 = 0 ] || export DANO=$2; n=$1_$2
case $3 in
 caza) SIGUE=1 YO=-4,4,30 CAM=-1.15,0.72,-1.5,0.1,0,0,34 ESCENA="${E:-caza:Aguijon 0 2 -6 20}" f ecaza_$n "$Q" --plantilla $M $X;;
 mecha) SIGUE=1 YO=-4,8,34 CAM=-1.3,0.5,-2.35,0,-0.05,0,45 ESCENA="${E:-mecha 0 0 -6 -15 -15}" f emecha_$n "${Q/3.8 foto a;3.9/2.7 foto a;2.8}" --plantilla $M $X;;
 torre) YO=20,8,34 CAM=5.5,4.9,31,-1.0,1.1,24.3,35 ESCENA="orto 0 0 0" f etorre_$n "$Q" --plantilla $M $X;;
 cohetes) YO=20,8,50 CAM=6.3,4.3,33,-1.0,1.0,40,34 ESCENA="lanza 0 0 0" f ecohetes_$n "$Q" --plantilla $M $X;;
 corbeta) YO=0,10,120 CAM=113,10.5,111.5,105,7,119,60 ESCENA=" ;" f ecorbeta_$n "$Q" --plantilla $M $X --modelo-corbeta-derecha Barracuda;;
esac; }
export -f u f; export S M P Q X
for p in $1; do for l in $2; do for s in ${3:-caza mecha torre cohetes corbeta}; do echo "$p $l $s"; done; done; done | xargs -P 4 -L1 bash -c 'u $0 $1 $2'
