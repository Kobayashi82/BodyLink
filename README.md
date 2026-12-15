<div align="center">

# 🎮 BodyLink

**Tu cuerpo como mando.**

Andar, correr, cabalgar y pelear en videojuegos<br>
con una cinta de andar, una bici estática, cámaras y sensores.

**Español** · [English](README.en.md)

</div>

> **En desarrollo.** Ya se puede andar: el stick arranca y acelera la cinta, y el personaje de Kingdom Come: Deliverance II
> anda con ella. Falta la cuesta del terreno, las cámaras y la bici.

Al andar en la cinta, el personaje anda; al pararse, se para. La cámara y los botones siguen en el mando, y el paisaje es el mundo del juego. El primer objetivo es **Kingdom Come: Deliverance II**.

## Qué hará

- **Cinta de andar**: la velocidad real mueve al personaje. La lee [K-Fitness](https://gitea.kobayashi82.net/Kobayashi82/K-Fitness),
  que tiene la conexión con la cinta y se la pasa a BodyLink; así lo andado jugando también cuenta allí.
- **Bici estática**: la cadencia marca el paso del caballo, del paso al galope.
- **Móviles como cámaras**: cada uno detecta la postura y manda al PC solo los puntos del cuerpo, no el vídeo.
- **Combate con el cuerpo**: un Wiimote como empuñadura de una espada de espuma da el momento y la fuerza del golpe, y la
  cámara, su dirección.
- **Modo pausa**: un botón devuelve el control al mando para los menús y los diálogos.
- **Perfiles por juego**: cada juego es un archivo de configuración, sin tocar el programa.

## Cómo funcionará

El programa lee los sensores y el mando real, y crea un mando virtual de Xbox que es el que ve el juego. No hacen falta mods, aunque con ellos podrá cambiar de modo solo.

## Cómo se usa

Hace falta Windows con [ViGEmBus](https://github.com/nefarius/ViGEmBus) (el mando virtual) y K-Fitness abierto para la
cinta. En la pestaña **Probar** se ven los dos mandos en directo y hay una cinta simulada para probar sin cinta ni juego.
Para jugar hace falta también [HidHide](https://github.com/nefarius/HidHide), para que el juego no vea el mando real: se
oculta el mando en su programa y se da permiso a `BodyLink.exe`. La pestaña **Estado** dice si está bien puesto.

El stick izquierdo es el acelerador: adelante, mantenido, arranca la cinta; después sube la velocidad, y atrás la baja
(un segundo atrás, al mínimo de una vez). Al personaje lo para el botón central.

Al cerrar la ventana, BodyLink sigue junto al reloj. Para cerrarlo, clic derecho en su icono y **Salir**: antes para la cinta.

Se compila con `npm run tauri build` (Rust y Node); el ejecutable queda en `bin`.

## Seguridad

- La llave de seguridad de la cinta, siempre puesta. La detección por cámara es una ayuda, no un freno.
- La cinta, parada durante el combate.
- Al principio, solo andar.

## Hoja de ruta

- [x] Prueba de la cinta: leer la velocidad por Bluetooth y ver si acepta órdenes
- [x] Mando virtual con el avance según la cinta, y el stick como acelerador
- [ ] Kingdom Come: Deliverance II, andando, con la cuesta del terreno en la cinta
- [ ] Cámara lateral para detectar el paso
- [ ] Mod para cambiar de modo automáticamente
- [ ] Combate con el Wiimote y la cámara frontal
- [ ] Bici como caballo
- [ ] Perfiles para otros juegos

El diseño completo está en [BodyLink.md](BodyLink.md).
