<div align="center">

# 🎮 BodyLink

**Tu cuerpo como mando.**

Andar, correr, cabalgar y pelear en videojuegos<br>
con una cinta de andar, una bici estática, cámaras y sensores.

**Español** · [English](README.en.md)

</div>

> **En desarrollo.** Ya se puede andar: el stick arranca y acelera la cinta, el personaje anda con ella y la cinta se
> inclina con las cuestas del juego. Va con Kingdom Come: Deliverance II, Red Dead Redemption 2 y los dos Death Stranding.
> Faltan el combate con el cuerpo y la bici.

Al andar en la cinta, el personaje anda; al pararse, se para. La cámara y los botones siguen en el mando, y el paisaje es el mundo del juego. El primer juego fue **Kingdom Come: Deliverance II**.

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

El programa lee los sensores y el mando real, y crea un mando virtual de Xbox que es el que ve el juego. Para saber dónde está el personaje y qué hace, en Kingdom Come y en Red Dead Redemption 2 usa un mod propio (`mods/`); en los Death Stranding lee la memoria del juego, sin cambiar nada, y solo con las versiones que conoce.

## Cómo se usa

Hace falta Windows con [ViGEmBus](https://github.com/nefarius/ViGEmBus) (el mando virtual) y K-Fitness abierto para la
cinta. En **Mando** se ven los dos mandos en directo y hay una cinta simulada para probar sin cinta ni juego.
Para jugar hace falta también [HidHide](https://github.com/nefarius/HidHide), para que el juego no vea el mando real: en
su programa se da permiso a `BodyLink.exe`, y BodyLink esconde él solo el mando.

Mandos: el de Stadia y el Steam Controller de 2026 (los lee directamente, sin Steam) y los de Xbox. El de Steam se esconde
solo mientras BodyLink está abierto; si Steam ya lo estaba usando, hay que desenchufar y enchufar su receptor. En **Inicio** hay un icono por cada cosa que
hace falta: en verde, está bien; si no, su tooltip dice qué hacer.

El stick izquierdo es el acelerador: adelante, mantenido, arranca la cinta; después sube la velocidad, y atrás la baja
(un segundo atrás, al mínimo de una vez). Al personaje lo para el botón central.

Al cerrar la ventana, BodyLink sigue junto al reloj. Para cerrarlo, clic derecho en su icono y **Salir**: antes para la cinta.

Se compila con `npm run tauri build` (Rust y Node); el ejecutable queda en `bin`.

## Seguridad

- La llave de seguridad de la cinta, siempre puesta. La detección por cámara es una ayuda, no un freno.
- En combate, la cinta va al mínimo.
- Al principio, solo andar.

## Hoja de ruta

- [x] Prueba de la cinta: leer la velocidad por Bluetooth y ver si acepta órdenes
- [x] Mando virtual con el avance según la cinta, y el stick como acelerador
- [x] Kingdom Come: Deliverance II, andando, con la cuesta del terreno en la cinta
- [x] Cámara de la cinta (de K-Fitness): si dejas de andar, el personaje se para
- [x] Mod para cambiar de modo automáticamente
- [x] Red Dead Redemption 2
- [x] Death Stranding y Death Stranding 2
- [ ] Combate con el Wiimote y la cámara frontal
- [ ] Bici como caballo

El diseño completo está en [BodyLink.md](BodyLink.md).
