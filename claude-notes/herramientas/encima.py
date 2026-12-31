"""Abre algo encima de la terminal (monitor derecho) sin tomar el foco.
  encima.py ver SEGUNDOS imagen...      las enseña; clic: la siguiente, y tras la última se cierra
  encima.py correr SEGUNDOS programa... lo ejecuta dentro de una ventana propia y dice cómo acabó"""
import os, subprocess, sys, tempfile, tkinter as tk
modo, segundos, resto = sys.argv[1], float(sys.argv[2]), sys.argv[3:]
r = tk.Tk(); r.overrideredirect(True); r.withdraw()
def poner(w, h, x, y): r.geometry(f'{w}x{h}+{x}+{y}'); r.deiconify()
if modo == 'ver':
    fotos = []
    for f in resto:
        t = tempfile.mktemp(suffix='.png'); subprocess.run(['convert', f, '-resize', '1100x860>', t], check=True)
        fotos.append(tk.PhotoImage(file=t)); os.remove(t)
    pie = tk.Label(r, bg='#202226', fg='white'); pie.pack(side='bottom', fill='x'); foto = tk.Label(r, bd=0); foto.pack()
    def pon(i):
        if i >= len(fotos): return r.destroy()
        foto.config(image=fotos[i]); pie.config(text=f'{i + 1} de {len(fotos)}  ·  clic: siguiente o cerrar')
        w = fotos[i].width(); poner(w, fotos[i].height() + 24, 3840 - w - 20, 40)
        for x in (r, foto, pie): x.bind('<Button-1>', lambda e: pon(i + 1))
    pon(0); r.after(int(segundos * 1000), r.destroy); r.mainloop()
else:
    m = tk.Frame(r, width=1280, height=720, bg='black'); m.pack(); poner(1280, 720, 2240, 180); r.update()
    x = subprocess.Popen(['Xephyr', ':77', '-parent', str(m.winfo_id()), '-screen', '1280x720', '-nolisten', 'tcp', '-no-host-grab'], stderr=subprocess.DEVNULL)
    e = dict(os.environ, DISPLAY=':77'); e.pop('WAYLAND_DISPLAY', None)
    for _ in range(40):
        r.update(); r.after(50)
        if os.path.exists('/tmp/.X11-unix/X77'): break
    p = subprocess.Popen(resto, env=e, start_new_session=True)
    def fin():
        salida = p.poll()
        print('seguía en marcha' if salida is None else f'salió con {salida}')
        if salida is None: os.killpg(p.pid, 15)
        r.after(400, lambda: (x.terminate(), r.destroy()))
    r.after(int(segundos * 1000), fin); r.mainloop(); x.wait()
