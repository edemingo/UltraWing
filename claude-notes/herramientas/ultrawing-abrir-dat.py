import sys
M=(1<<64)-1
d=open(sys.argv[1],'rb').read(); k=int(sys.argv[2])
n=int.from_bytes(d[k:k+8],'little'); o=bytearray()
for b in d[k+8:]:
    n=(n+0x9E3779B97F4A7C15)&M; o.append(b^((((n^(n>>30))*0xBF58476D1CE4E5B9)&M)>>56))
sys.stdout.write(o.decode())
