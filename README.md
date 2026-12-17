<div align="center">

# 🎮 BodyLink

**Tu cuerpo como mando.**

Andas en la cinta y el personaje anda contigo;<br>
la cinta se inclina con las cuestas del juego.

**Español** · [English](README.en.md)

![BodyLink: el inicio, con la cinta, las conexiones y los ritmos](docs/images/bodylink.png)

</div>

Al andar en la cinta, el personaje anda; al pararse, se para. La cámara y los botones siguen en el mando, y el paisaje es el mundo del juego.

## Juegos

| Juego | Cómo sabe BodyLink dónde está el personaje |
| --- | --- |
| Kingdom Come: Deliverance II | Mod propio (`mods/kcd2`) |
| Red Dead Redemption 2 | Plugin propio (`mods/rdr2`), con Script Hook RDR2 |
| Death Stranding y Death Stranding 2 | Lee la memoria del juego, sin cambiar nada; solo con las versiones que conoce |

Detecta cuál está abierto y pone sus ajustes. Sin un juego abierto, no toca la cinta.

## Qué hace

- **Velocidad**: el personaje va a la velocidad de la cinta, en proporción: andar, trotar y esprintar, sin saltos.
- **Cuestas**: la cinta se inclina con el terreno del juego, hasta el 15 %.
- **Aguante**: si el personaje se agota esprintando, la cinta baja a trotar con él.
- **Combate, diálogos, a caballo o en un vehículo**: el mando vuelve a ser normal y la cinta va al mínimo. Si el combate
  empieza corriendo, se puede seguir corriendo para huir.
- **Manos libres**: un botón deja la cinta al mínimo y el mando normal, para coger cosas o andar por una casa.
- **Cámara de la cinta**: si deja de verte andar, el personaje se para y la cinta va al mínimo.
- **Panel** a pantalla completa en el segundo monitor, para verlo desde la cinta: velocidad, inclinación, aguante, recorrido y
  gráficas de la sesión. Se abre y se cierra con F11.
- **Ajustes por juego**: velocidades, forma de esprintar y cuestas, cada juego por su cuenta.

## Cómo funciona

El programa lee el mando real y crea un mando virtual de Xbox, que es el que ve el juego. La conexión con la cinta y las
cámaras la tiene [K-Fitness](https://gitea.kobayashi82.net/Kobayashi82/K-Fitness), que se las pasa a BodyLink; así lo andado
jugando también cuenta allí.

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

Se compila con `npm run tauri build` (Rust y Node); el ejecutable queda en `bin`. Los mods se ponen en los juegos con
`python scripts/mod_kcd2.py --instalar` y `python scripts/mod_rdr2.py --instalar`; la carpeta de cada juego está escrita al
principio de cada script.

## Seguridad

- La llave de seguridad de la cinta, siempre puesta. La detección por cámara es una ayuda, no un freno.
- Si se pierde la conexión con la cinta, el personaje se para y se pide parar la cinta.
- Al cerrar el juego o BodyLink, la cinta se para.

## Ideas sin hacer

- Combate con el cuerpo: un Wiimote como empuñadura de una espada de espuma, y la cámara para la dirección del golpe.
- La bici estática como caballo, del paso al galope según la cadencia.

El diseño completo está en [BodyLink.md](BodyLink.md).
