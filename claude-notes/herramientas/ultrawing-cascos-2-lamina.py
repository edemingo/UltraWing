from PIL import Image, ImageDraw, ImageFont
import sys
F='/tmp/claude-1000/s/079682529310/scratchpad/fotos/'
N=[('1 · Daga (la de ahora)','Actualizada: proa cortada, turbina que gira con fuego rojo dentro, trinchera de luces y cinco motores'),
('2 · Martillo','Cabeza ancha con una ranura roja, cuello estrecho, cuadernas a la vista, hangares pintados y ocho motores ámbar'),
('3 · Tridente','Dos cascos largos y afilados a los lados, unidos por brazos, con aletas; se ven mientras juegas'),
('4 · Manta','Alienígena: un ala viva con venas violetas, dos cuernos por delante y puntas levantadas'),
('5 · Lanza','Un cañón gigante a lo largo de la nave, blindaje por anillos, baterías a los costados y reactor verde')]
W,H,g=620,349,8
f=lambda n,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
im=Image.new('RGB',(4*W+5*g,40+len(N)*(H+50)),(17,18,23)); d=ImageDraw.Draw(im)
for i,t in enumerate(['Por delante','Por detrás','De costado','Volando sobre la cubierta']): d.text((g+i*(W+g),10),t,font=f(18,False),fill=(150,155,170))
for k,(a,b) in enumerate(N):
    y=40+k*(H+50); d.text((g,y+8),a,font=f(24),fill='white'); d.text((g+d.textlength(a,font=f(24))+18,y+13),b,font=f(18,False),fill=(185,190,205))
    for i,v in enumerate('abcd'): im.paste(Image.open(F+f'casco_{k+1}{v}.png').convert('RGB').resize((W,H),Image.LANCZOS),(g+i*(W+g),y+44))
im.save(sys.argv[1])
