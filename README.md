<div align="center">

# 🎮 BodyLink

**Tu cuerpo como mando.**

Andar, correr, cabalgar y pelear en videojuegos<br>
con una cinta de andar, una bici estática, cámaras y sensores.

**Español** · [English](README.en.md)

</div>

> **En fase de idea.** De momento solo está el documento de diseño: todavía no hay programa.

Al andar en la cinta, el personaje anda; al pararse, se para. La cámara y los botones siguen en el mando, y el paisaje es el mundo del juego. El primer objetivo es **Kingdom Come: Deliverance**.

## Qué hará

- **Cinta de andar**: la velocidad real, leída por Bluetooth, mueve al personaje.
- **Bici estática**: la cadencia marca el paso del caballo, del paso al galope.
- **Móviles como cámaras**: cada uno detecta la postura y manda al PC solo los puntos del cuerpo, no el vídeo.
- **Combate con el cuerpo**: un Wiimote como empuñadura de una espada de espuma da el momento y la fuerza del golpe, y la
  cámara, su dirección.
- **Modo pausa**: un botón devuelve el control al mando para los menús y los diálogos.
- **Perfiles por juego**: cada juego es un archivo de configuración, sin tocar el programa.

## Cómo funcionará

El programa lee los sensores y el mando real, y crea un mando virtual de Xbox que es el que ve el juego. No hacen falta mods, aunque con ellos podrá cambiar de modo solo.

## Seguridad

- La llave de seguridad de la cinta, siempre puesta. La detección por cámara es una ayuda, no un freno.
- La cinta, parada durante el combate.
- Al principio, solo andar.

## Hoja de ruta

- [x] Prueba de la cinta: leer la velocidad por Bluetooth y ver si acepta órdenes
- [ ] Mando virtual con el avance según la cinta
- [ ] Kingdom Come: Deliverance, andando
- [ ] Cámara lateral para detectar el paso
- [ ] Mod para cambiar de modo automáticamente
- [ ] Combate con el Wiimote y la cámara frontal
- [ ] Bici como caballo
- [ ] Perfiles para otros juegos

El diseño completo está en [BodyLink.md](BodyLink.md).
