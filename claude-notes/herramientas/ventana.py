# En la copia esc: la ventana de las capturas sale encima de la terminal (monitor derecho), nunca toma el foco y no
# captura ni esconde el ratón. Va con X11 (foto.sh quita WAYLAND_DISPLAY): en Wayland no se puede elegir el sitio.
p='/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/esc/src/juego.rs'
s=open(p).read()
if 'with_override_redirect' not in s:
    a='            .with_maximized(guion.is_none())\n'; assert s.count(a)==1
    s=s.replace(a,'''            .with_maximized(false)
            .with_override_redirect(true)
            .with_active(false)
            .with_position([1920.0 + ((1920.0 - config.ancho) / 2.0).max(0.0), ((1080.0 - config.alto) / 2.0).max(0.0)])
''')
    s=s.replace('ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::Confined));','let _ = CursorGrab::Confined;').replace('ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::Locked));','').replace('ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::None));','').replace('ctx.send_viewport_cmd(ViewportCommand::CursorVisible(!jugando));','let _ = jugando;')
    open(p,'w').write(s)
