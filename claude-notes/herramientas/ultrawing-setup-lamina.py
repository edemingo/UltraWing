V='#35E07A'
css='''@font-face{font-family:L;src:url(letra.ttf)}*{box-sizing:border-box}body{margin:0;width:1280px;background:#000;font-family:Ubuntu,sans-serif;color:#fff}
.s{position:relative;width:1280px;height:720px;overflow:hidden;background:#07090b}.s:before{content:"";position:absolute;inset:0;background:url(p.jpg);opacity:.07}
.l{height:46px;font-size:24px;padding:8px 22px;background:#222;color:#fff;font-weight:bold}
.t{font-family:L;transform:skewX(-11deg);text-transform:uppercase}.a{position:absolute}
.b{font-family:L;border:2px solid #35E07A;background:rgba(0,0,0,.78);display:flex;align-items:center;justify-content:center;transform:skewX(-11deg);font-size:19px;clip-path:polygon(0 0,100% 0,100% 74%,calc(100% - 11px) 100%,0 100%)}
.on{background:#35E07A;color:#000}.r{display:flex;align-items:center;height:42px;font-size:16px;border-bottom:1px solid #1d2622}
.n{flex:1}.d{color:#8b9691;font-size:12.5px;margin-left:9px}.v{width:62px;text-align:right;font-weight:bold}.v.m{color:#FDD835}
.k{width:190px;height:6px;background:#26302b;border-radius:3px;position:relative}.k i{position:absolute;left:0;top:0;bottom:0;background:#35E07A;border-radius:3px}.k b{position:absolute;top:-6px;width:9px;height:18px;margin-left:-4px;background:#fff;transform:skewX(-11deg)}
.st{display:flex;align-items:center;gap:8px}.st span{width:30px;height:28px;border:1.5px solid #35E07A;display:flex;align-items:center;justify-content:center;font-size:20px;transform:skewX(-11deg)}.st em{width:62px;text-align:center;font-style:normal;font-weight:bold}
.f{font-size:14px;color:#aab5b0}.f b{color:#fff}.f u{color:#FDD835;text-decoration:none}'''
rows=[("How many","0 – 50",12,.24,"12"),("Damage per shot","plates",1,.05,"1"),("Toughness","plates",6,.2,"6"),("Speed","% of your ship",48,.48,"48 %"),("Patrol area","cells",6,.28,"6"),("Sight","cells",14,.27,"14"),("Time between shots","seconds",3,.12,"3 s"),("Shooting at once","with the fighters",2,.1,"2")]
def sl(p): return f'<div class=k><i style="width:{p*100}%"></i><b style="left:{p*100}%"></b></div>'
def row(r,i): return f'<div class=r><div class=n>{r[0]}<span class=d>{r[1]}</span></div>{sl(r[3])}<div class="v {"m" if i==0 else ""}">{r[4]}</div></div>'
def b(t,x,y,w,h=40,on=0,fs=19): return f'<div class="b a {"on" if on else ""}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;font-size:{fs}px">{t}</div>'
def bar(y,x=60): return ''.join(b(t,x+i*160,y,146) for i,t in enumerate(["OPEN","SAVE","SAVE AS","DEFAULTS"]))+b("BACK",1074,y,146)
def fich(x,y): return f'<div class="f a" style="left:{x}px;top:{y}px">File: <b>hard.conf</b> &nbsp;·&nbsp; <u>1 change not saved</u></div>'
SEC=["GENERAL","CHEATS","SHIP","ENEMIES"]; EN=["HELICOPTERS","TANKS","FIGHTERS","TOWERS"]
def img(f,x,y,w,h,on=0,t=''): return f'<div class=a style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;border:2px solid {V if on else "#33403a"};background:url({f}) center/cover;opacity:{1 if on else .6}"><div style="position:absolute;bottom:3px;width:100%;text-align:center;font-size:13px;text-shadow:0 0 4px #000">{t}</div></div>'
A='<div class=l>A · Pestañas arriba: todo a la vista y el modelo a la derecha</div><div class=s>'
A+='<div class="t a" style="left:60px;top:26px;font-size:34px">Setup</div>'+fich(230,42)
A+=''.join(b(t,60+i*206,84,192,42,i==3) for i,t in enumerate(SEC))
A+=''.join(b(t,60+i*176,142,164,32,i==1,14) for i,t in enumerate(EN))
A+='<div class=a style="left:60px;top:192px;width:700px">'+''.join(row(r,i) for i,r in enumerate(rows))+'</div>'
A+=img('t2.jpg',810,192,410,290,1,'')+f'<div class=a style="left:810px;top:492px;width:410px;text-align:center;font-size:15px">Model: <b>Cuña</b></div>'
A+=''.join(img(f,810+i*140,522,130,84,i==1,n) for i,(f,n) in enumerate([('t1.jpg','Clasico'),('t2.jpg','Cuña'),('t3.jpg','Antiaereo')]))+bar(650)+'</div>'
B='<div class=l>B · Menú a la izquierda: cabe más y se ve siempre dónde estás, con la explicación de cada valor</div><div class=s>'
B+='<div class="t a" style="left:44px;top:26px;font-size:34px">Setup</div>'
y=88
for i,t in enumerate(SEC):
    B+=b(t,44,y,210,42,i==3); y+=52
for i,(t,f) in enumerate(zip(EN,['h.jpg','t2.jpg','c.jpg','o.jpg'])):
    B+=f'<div class=a style="left:70px;top:{y}px;width:184px;height:44px;border-left:3px solid {V if i==1 else "#33403a"};padding:0 0 0 10px;display:flex;align-items:center;gap:10px;background:{"rgba(53,224,122,.16)" if i==1 else "none"}"><div style="width:48px;height:36px;background:url({f}) center/cover"></div><span style="font-size:15px">{t.title()}</span></div>'; y+=50
B+='<div class=a style="left:290px;top:30px;width:600px"><div class=t style="font-size:22px;margin-bottom:10px">Tanks</div>'+''.join(row(r,i) for i,r in enumerate(rows))+'</div>'
B+=''.join(img(f,290+i*204,430,190,130,i==1,n) for i,(f,n) in enumerate([('t1.jpg','Clasico'),('t2.jpg','Cuña'),('t3.jpg','Antiaereo')]))
B+=img('t2.jpg',930,78,306,220,1)+'<div class=a style="left:930px;top:312px;width:306px;font-size:15px;line-height:1.5"><b>How many</b><br><span style="color:#b9c4bf">Tanks in each level. From 0 to 50; default 12.<br><br>They patrol their own area on the ground and turn the turret towards you.</span></div>'
B+=fich(290,604)+bar(650,290).replace('left:1074px','left:1090px').replace('width:146px','width:140px')+'</div>'
CC='<div class=l>C · Tarjetas: los cuatro enemigos a la vez, con botones − y +</div><div class=s>'
CC+='<div class="t a" style="left:60px;top:26px;font-size:34px">Setup</div>'+fich(230,42)+''.join(b(t,60+i*206,84,192,42,i==3) for i,t in enumerate(SEC))
data=[("Helicopters","h.jpg","Cobra",["7","30 %","4","45 %","14"]),("Tanks","t2.jpg","Cuña",["12","1","6","48 %","14"]),("Fighters","c.jpg","Tenaza",["3","2","12","48 %","14"]),("Towers","o.jpg","—",["4","2","42","70 %","25"])]
for i,(n,f,m,v) in enumerate(data):
    x=60+i*294
    CC+=f'<div class=a style="left:{x}px;top:144px;width:278px;height:484px;border:1.5px solid #33403a;background:rgba(0,0,0,.55)"><div style="height:140px;background:url({f}) center/cover"></div><div class=t style="font-size:19px;padding:10px 14px 4px">{n}</div>'
    CC+=f'<div style="padding:0 14px">'+''.join(f'<div class=r style="height:47px;font-size:14.5px"><div class=n>{a}</div><div class=st><span>{"‹" if a=="Model" else "−"}</span><em>{b_}</em><span>{"›" if a=="Model" else "+"}</span></div></div>' for a,b_ in zip(["Model","How many","Slowdown" if i==0 else "Damage","Toughness","Speed","Sight"],[m]+v))+'</div></div>'
CC+=bar(650)+'</div>'
D='<div class=l>El inicio, con el botón nuevo</div><div class=s style="height:300px"><div class=a style="inset:0;background:url(p.jpg) 0 -420px"></div><div class=a style="left:0;top:112px;width:1280px;height:60px;background:#1b1e26"></div>'
D+=''.join(b(t,256+i*154,120,140,42,i==3) for i,t in enumerate(["START","LEVELS","LOAD","SETUP","EXIT"]))+'</div>'
open('l.html','w').write(f'<meta charset=utf8><style>{css}</style><body>{A}{B}{CC}{D}')
