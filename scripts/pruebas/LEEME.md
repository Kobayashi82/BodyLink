# Herramientas para probar BodyLink

## La ventana, con datos inventados

`node scripts/pruebas/pantallas.mjs <carpeta>` (antes, en `ui`, `npm run build`): captura Inicio, Juegos, Probar, Ajustes y el
panel en muchas situaciones y en los dos temas, sin abrir BodyLink ni tocar sus ajustes; avisa de textos que no se leen o no
caben, y comprueba qué orden manda cada botón. Pasarlo después de tocar `ui`.

## Con un juego

Para probar sin la cinta de verdad y para buscar datos en la memoria de Death Stranding 2. Solo leen el juego.

- `bl.mjs <orden> '<json>'`: llama a una orden de BodyLink. Hay que abrirlo antes con
  `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9334'`, y al acabar, abrirlo sin ello. Órdenes:
  `estado`, `simula {on:true}` (la cinta simulada: la de verdad no se mueve), `boton_sim {cual:"arrancar"|"parar"|"mas"|"menos"}`
  y `fija_stick {valor:0.3}` (solo con la simulada).
- `foco.ps1 <proceso>`: pone el juego delante y comprueba que lo está. Death Stranding no hace caso al mando sin el foco.
- `tecla.ps1 -t w -ms 3000`: pulsa teclas por código de escaneo. `foto.ps1 <archivo.jpg>`: captura del monitor principal.
- `foto_sam.py <nombre>`: guarda el objeto de Sam (DS2); `foto_sam.py comparar a b c d` busca lo que cambia entre a, c y b, d
  (así salió lo del vehículo).
- `graba_sam.py <segundos>`: lo guarda cada 2 segundos, con las piezas a las que apunta, en `sam_serie.pkl`, para buscar lo que
  sube o baja poco a poco (así salió el aguante).

Antes de abrir o cerrar un juego, mirar si ya está abierto y preguntar.
