from PIL import Image, ImageDraw, ImageFont
import sys
F='/tmp/claude-1000/s/079682529310/scratchpad/fotos/casco_'
f=lambda n,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
W,H,g=1000,563,10; w,h=(2*W+g-2*g)//3,366
alto=54+H+g+h+24
im=Image.new('RGB',(2*W+3*g,2*alto),(17,18,23)); d=ImageDraw.Draw(im)
def pon(v,x,y,w,h,t):
    im.paste(Image.open(F+v+'.png').convert('RGB').resize((w,h),Image.LANCZOS),(x,y)); d.text((x+10,y+h-28),t,font=f(16,False),fill=(190,195,210))
for k,(n,a,b) in enumerate([(6,'A · Una turbina','central y enorme, con dos tomas de aire con lamas a los lados'),(7,'B · Tres turbinas','cada una alineada con uno de los tres motores grandes de popa')]):
    y=k*alto; d.text((g,y+12),a,font=f(26),fill='white'); d.text((g+d.textlength(a,font=f(26))+18,y+18),b,font=f(19,False),fill=(185,190,205))
    pon(f'{n}c',g,y+54,W,H,'La admisión, de cerca'); pon(f'{n}a',2*g+W,y+54,W,H,'Por delante')
    for i,(v,t) in enumerate([('b','Por detrás'),('e','De costado'),('d','Volando sobre la cubierta')]): pon(f'{n}{v}',g+i*(w+g),y+54+H+g,w,h,t)
im.save(sys.argv[1])
