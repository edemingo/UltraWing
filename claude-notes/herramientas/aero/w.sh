S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; eval "$(sed -n '2,4p' $S/aero/v.sh)"
(HERIDO=1 v wa 0.95,0.7,-1.35,0,0,0,40 Libelula; HERIDO=2 v wb 0.95,0.7,-1.35,0,0,0,40 Libelula; HERIDO=3 v wc 0.95,0.7,-1.35,0,0,0,40 Libelula) &
(HERIDO=1 v wd 0.95,0.7,-1.35,0,0,0,40 Cobra; HERIDO=2 v we 0.95,0.7,-1.35,0,0,0,40 Cobra; HERIDO=3 v wf 0.95,0.7,-1.35,0,0,0,40 Cobra) & wait
cd fotos; montage g_w{a,b,c,d,e,f}/a.png -tile 3x -geometry 640x360+2+2 $S/aero/w.png
