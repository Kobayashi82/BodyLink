# BodyLink

> Tu cuerpo como mando: andar, correr, cabalgar, pelear y cargar en videojuegos usando una cinta de correr, una bici estática, cámaras y sensores.

Proyecto separado de **K-Fitness**. Primer objetivo: **Kingdom Come: Deliverance II** (decidido el 15-12-2026; antes era el primero). Después se amplía a otros juegos.

---

## 1. Idea general

- Al andar en la cinta, el personaje anda. Si me paro, se para.
- Con un botón, el personaje corre y la cinta sube la velocidad.
- Con un mando normal giro la cámara y el personaje, pero el avance y el retroceso los marca mi cuerpo.
- El paisaje es el mundo del juego.
- A futuro: combate con los brazos, la bici estática como caballo y cargas físicas en Death Stranding.

---

## 2. Hardware

### Cinta: MERACH T12 (versión con inclinación automática del 15%, T12B2)

- Velocidad: 0,8–12 km/h. Inclinación automática de hasta el 15%.
- **Comprobado el 14-12-2026** desde el PC (código en K-Fitness, `devices/examples/cinta_ordenes.rs`; detalles en su plan, apartado 5):
  - **Lectura**: por Bluetooth FTMS, velocidad, inclinación, distancia, tiempo y calorías, cerca de una vez por segundo.
  - **Control**: funciona (arrancar, velocidad, inclinación y parar), pero por el protocolo **FitShow**; por FTMS lo rechaza.
  - **No sabe si hay alguien encima** ni envía los pasos: para eso hace falta la cámara.
  - **Sensores de pulso de los agarres**: no valen como mando. Dan un solo número para las dos manos, sin distinguir izquierda y derecha.
- **Sin marcha atrás** (ninguna cinta doméstica la tiene).

### Cámaras

**Ya existen, en K-Fitness (15-12-2026).** La app de los móviles es K-Cámara (`camara/` del repo de K-Fitness) y las lleva
K-Fitness: las busca en la red, las enciende y saca los puntos del cuerpo en el PC. Por el enlace ya manda si se anda en la
cinta; falta que reparta los puntos.
Lo medido cambia parte de lo que se pensaba:

- Mandar la imagen al PC y calcular allí **no** es más lento: 115 ms frente a 122 calculando el móvil (POCO F2 Pro bloqueado,
  30 por segundo, por wifi), y valen móviles flojos.
- Lo más rápido, para jugar: el móvil calculando, a 60 por segundo y con la pantalla encendida, **50 ms** hasta el PC (POCO).
  K-Cámara ya sabe mandar solo los puntos por UDP a quien se los pida (`"fps":60`).
- Casi todo el retraso es la propia cámara; calcular son 10-15 ms y la wifi, 2.

Lo que se pensó antes de medir:

- **No** mandar vídeo al PC (DroidCam, Iriun, IP Webcam): la compresión y la red suman 100–250 ms.
- **Sí**: app Android propia que haga la detección de pose en el móvil y mande solo los puntos por **UDP**:
  1. CameraX a la resolución mínima útil.
  2. ML Kit Pose Detection (modo *fast*) o MediaPipe Pose Landmarker *lite*.
  3. Puntos clave (muñecas, codos, hombros, caderas, rodillas, tobillos) + marca de tiempo → UDP al PC.
- Rendimiento esperado: cámara a 30 fps, Helio G80 a ~20–30 fps de inferencia, **~60–90 ms** de latencia total.
- Reparto inicial:
  - **Móvil lateral**: piernas → anda / parado + freno de seguridad (la latencia no es crítica).
  - **Móvil frontal**: brazos → dirección del ataque y bloqueo.

### Espada: Wiimote (sin MotionPlus) + Nunchuk

- **Wiimote**: acelerómetro de 3 ejes (~100 Hz por Bluetooth, latencia muy baja), vibración y altavoz. Sin giroscopio.
  - Detecta muy bien **cuándo** se golpea y con **qué fuerza**.
  - La orientación solo es fiable cuando está quieto (por la gravedad).
- **Montaje**: Wiimote como **empuñadura** de una espada de espuma, **no en la punta**:
  - El acelerómetro (±3 g) se satura en la punta.
  - Con peso en la punta cansa la muñeca.
  - En la empuñadura los botones quedan a mano.
  - Más seguro si se golpea algo sin querer.
- **Nunchuk** (mano izquierda): stick para girar la cámara y el personaje; C y Z para correr y saltar. Así no hace falta el mando de Xbox mientras se juega.
- **Conexión**: Bluetooth HID (en Windows puede dar guerra; ver la guía de emparejado de Dolphin o usar una DolphinBar). Lectura con `hidapi` (Python) o `wiiuse` (C).
- **Mejora barata opcional**: adaptador MotionPlus de segunda mano → giroscopio y orientación real.

### Extras opcionales

- **Pulseras IMU**: ESP32 + MPU6050 en cada muñeca, por ESP-NOW (2–5 ms). La cámara da la dirección y la pulsera el momento del golpe.
- **Sensor de cadencia** para la bici: Bluetooth CSC (20–30 €) o imán + reed switch + ESP32.
- **Células de carga** (HX711 + ESP32) y/o **lectores NFC** (RC522) para Death Stranding.

---

## 3. Arquitectura de software

- **Lenguaje** (decidido el 15-12-2026): **Rust** para el programa del PC, como K-Fitness (puede compartir su código de
  dispositivos); **Kotlin** para la app de los móviles. Python, solo para scripts sueltos (calibración).

### Mando virtual (sin mods)

- **ViGEmBus** crea un mando de Xbox virtual.
- **HidHide** oculta el mando real al juego.
- El programa lee el mando real y reenvía al virtual:
  - Stick derecho y botones → tal cual.
  - **Eje Y del stick izquierdo** → generado a partir de la velocidad de la cinta y la detección de paso.
- ViGEm también devuelve al programa la **vibración** que manda el juego (útil en Death Stranding).

### El programa

Rust con Tauri, como K-Fitness: una ventana y un icono en la bandeja. Cerrar la ventana la esconde; se sale desde el
icono, que antes para la cinta. Al pasar el ratón dice si está parada, en marcha o en manos
libres. Por dentro, cinco piezas:

1. **Enlace con K-Fitness**: recibe la cinta y le manda las órdenes; si se corta, se vuelve a conectar solo.
2. **Mando real**: lo lee BodyLink; HidHide se lo oculta al juego. El de Stadia y el Steam Controller de 2026, directamente
   (`app/src/stadia.rs` y `steam.rs`); los de Xbox, por XInput. Con varios encendidos, vale el último que se toca.
3. **Mando virtual** (ViGEm): el único que ve el juego.
4. **Motor**: unas 100 veces por segundo junta el mando real y la cinta y decide qué hace el virtual.
5. **Perfiles por juego**: un archivo por juego con qué hace cada botón.

Pantallas:

Con el estilo y los dos temas de K-Fitness (Piscina y Pabellón) desde el 17-12-2026: cabecera de iconos, bloques de color y
tooltips. El muñeco 3D es el suyo (`ui/src/figura`, copiado sin cambios: se retoca en K-Fitness y se vuelve a copiar).
**Pausa** sale en la cabecera cuando hay juego y la cinta está conectada.

- **Inicio**: un bloque grande con lo que pasa ahora, con el color de cada situación (los mismos que el panel) y el muñeco
  andando a la velocidad y con la cuesta de la cinta; las conexiones (K-Fitness, cinta, cámara, mando, mando virtual y
  HidHide), un icono cada una, verde, naranja (hace falta para jugar), rojo (hace falta ya) o apagado (ahora no cuenta), con
  su tooltip; a qué velocidad anda, trota y esprinta el personaje; la sesión, y lo que cuenta el juego.
- **Juegos**: lo que cambia de uno a otro: las velocidades, cómo se esprinta y las cuestas (intensidad, metros de terreno que
  se miran, cuánto tienen que durar, tiempo entre cambios y cambio mínimo). Cada juego va por su cuenta. Se pueden restaurar
  sus predeterminados, convertir los ajustes de ahora en predeterminados y volver a los de fábrica.
- **Mando**: el real y el virtual dibujados en directo, con la velocidad de la cinta encima, y una cinta **simulada** que
  tarda lo mismo que la de verdad, para probar desde la silla sin juego.
- **Ajustes**: Aspecto (el tema), Cinta (los límites propios y cómo responde; K-Fitness solo recorta a lo que da la cinta),
  Botones, Panel y Programa.

- **Panel**, a pantalla completa en la otra pantalla, para verlo desde la cinta: lo que pasa ahora, muy grande, con su color y
  el muñeco andando; la inclinación, el personaje y su aguante, la sesión y sus dos gráficas. F11 lo abre y lo cierra, con el
  juego o BodyLink delante. Uno solo para todos los juegos. La sesión empieza al abrir un juego; cerrarlo y volver a abrirlo
  en menos de 10 minutos no la corta. No le quita el foco al juego.

### Andar y correr: el stick izquierdo es el acelerador de la cinta, y el juego la sigue

El mando pide y la cinta decide cuándo: el personaje va a la velocidad de las piernas, no a la del stick.

- **Arrancar**: con la cinta parada, mantener el stick adelante casi un segundo. No con la llave quitada (dos vibraciones)
  ni en modo pausa. La cuenta atrás de la cinta sale siempre (unos 3 segundos; probado de cuatro formas el 15-12-2026):
  el mando vibra cada segundo y otra vez al moverse. Tirar hacia atrás en la cuenta atrás la cancela. Sale a 0,8 km/h y
  se queda al mínimo. El mando de Stadia por Bluetooth no vibra en Windows; por cable, sí.
- **La vibración del juego** llega al mando virtual, y BodyLink la pasa al real.
- **La cinta no se para sola** (decidido el 15-12-2026, por la cuenta atrás): con el personaje quieto va al mínimo, y al
  empujar el stick anda al momento.
- **Acelerar y frenar**: cada toque del stick sube o baja un escalón (0,5 km/h); mantenido, sigue cambiando poco a poco; al
  soltar, se queda. Atrás mantenido un segundo, al mínimo de una vez. Atrás nunca para al personaje (decisión del usuario):
  en el mínimo sigue andando despacio; se para con el botón central, y quieto, atrás es andar hacia atrás.
- **El botón central de Stadia**: un toque, el personaje quieto y la cinta al mínimo; mantenido, la cinta se para y el
  mando pasa tal cual. Otro toque sale de ahí.
- **Manos libres** (el Asistente): el mando pasa tal cual y la cinta va al mínimo, para coger flores o andar por una casa.
  Otro toque, o el botón central, vuelve a la cinta con el personaje quieto. Pita agudo al entrar y grave al salir. Con la
  cinta parada por el botón central, el Asistente también vale: sale de la pausa a manos libres, sin arrancarla.
- **Combate, diálogo, a caballo o en un vehículo** (lo cuenta el mod, o la memoria del juego): el mando pasa tal cual y la cinta va al mínimo. Segundo y medio
  después de acabar, vuelve el modo cinta. Si el combate empieza **corriendo**, se sigue corriendo, para poder huir, hasta
  que acabe o se toque el botón.
- **La velocidad del personaje**: va con la de la cinta, escalada (decidido el 15-12-2026), para que el sprint de Henry no
  sea correr a tope: la cinta a 0,8 km/h es Henry a 2; a 2,5, a 6,6 (andando); a 4,5, a 12 (trotando); y a 6, a 22 (su
  sprint máximo). Entre medias, en proporción y sin saltos. Se ajusta en Ajustes, Cinta.
  - El juego solo tiene tres marchas (stick de 0,35 a 0,68, desde 0,8, y sprint). BodyLink pone la que toca y el mod la
    frena con `p_max_player_velocity` (m/s), que es exacto de 1,4 a 22 km/h (medido). `pl_movement.speedScale` no hace nada.
  - BodyLink se lo dice al mod con un archivo, `Mods/bodylink/orden.lua`, que el mod lee con `loadfile` diez veces por
    segundo. El Lua del juego solo guarda unas 7 cifras por número.
  - El tope se quita quieto, en combate, en diálogos, en el aire y si BodyLink se cierra.
- **Correr**: el juego esprinta solo cuando la cinta, de verdad, pasa de la velocidad de esprintar; el mando vibra. Al
  pedir menos, el sprint se suelta al momento. Pulsar el stick (L3) salta a la velocidad de correr, y otra vez vuelve.
- **Órdenes a la cinta**: tras cada una calla 1,5 segundos, y con órdenes seguidas no manda ni un dato (medido). Se espera
  a que conteste antes de mandar otra, y los cambios con el stick van a saltos de 0,5 km/h.
- **El aguante**: al agotarse esprintando, BodyLink suelta el sprint y la cinta baja a trotar, con tres notas. No sube sola;
  después, el stick sube la cinta pero trotando: el sprint hay que pedirlo con L3 (o haber bajado antes a andar). Y
  hasta que el personaje lo recupera del todo, tampoco deja subir al stick ni a L3. Medido en Kingdom Come II: 47 segundos de
  sprint (3,7 por segundo de 177). Con el botón de esprintar aún pulsado se queda a cero; al soltarlo se recupera trotando:
  un tercio en 1 segundo y lleno en 6. Por eso se suelta en cuanto se agota.
- **Sin juego, BodyLink no toca la cinta** (decidido el 15-12-2026): el mando no la arranca ni la mueve, y el panel no se
  abre. Al cerrar el juego, la para si la estaba llevando, y cierra el panel. Para juegos que no conoce hay una opción en
  Ajustes. La cinta simulada de Mando sí funciona sin juego.
- **Los botones de la propia cinta** también valen: la velocidad que pongan pasa a ser la pedida.
- **La regla**: el personaje va con la cinta, al acelerar y al frenar. La cinta marca la velocidad pedida al instante, así
  que la de verdad se calcula: acelera y frena 0,8 km/h por segundo (medido por el usuario: del mínimo a 5 y al revés, unos 5 segundos); se ajusta en
  Ajustes, Cinta.
- **Seguridad**: si se pierde K-Fitness o la cinta deja de mandar datos 4 segundos, stick a cero y se pide parar.

### Conexión con K-Fitness

- **K-Fitness tiene la única conexión** con la cinta y con las cámaras (y, cuando lo haya, con el ESP32 de la bici). BodyLink
  no se conecta a la cinta por Bluetooth: habla con K-Fitness.
- Enlace local en `127.0.0.1:7111`, una línea de JSON por mensaje. K-Fitness manda `hello` y los datos de la cinta (fase,
  velocidad, inclinación, metros, segundos, unas dos veces por segundo). BodyLink pide `start`, `set` (velocidad o inclinación) y
  `stop`. **Los límites (velocidades máximas, inclinación)
  los pone BodyLink**: K-Fitness solo recorta a lo que da la cinta.
- Protocolo completo: `docs/enlace.md` del repo de K-Fitness. BodyLink avisa de cuándo se está jugando (`playing`): lo
  andado cuenta en K-Fitness en el plan, las calorías y el historial, y en la ruta solo si se marca en sus Ajustes → Cinta.
- Las cámaras: K-Fitness manda por el enlace si alguien anda en la cinta (`steps`, desde el 15-12-2026). Decisión del
  usuario: la velocidad y la marcha las pone la cinta; la cámara solo dice si anda en ella o está quieto en los laterales o
  fuera. Si deja de verle andar, el personaje se para y la cinta va al mínimo, como un toque del botón central; luego manda
  el stick (ajuste «Usar la cámara de la cinta», encendido). Tarda unos 2,5 s, y solo cuenta por encima de 1 km/h y
  después de haberle visto andar (al principio no veía pasos por debajo de 2 km/h y paraba al personaje al bajar;
  K-Fitness lo arregló con una grabación: desde 1 km/h los ve siempre). Falta repartir los puntos (`pose`), con el
  nombre, el sitio y la vista de cada cámara.

### Modos

- **Modo pausa**: botón para combate, diálogos e inventario. Para la cinta y devuelve el control total al mando.
- Con mod o lectura de memoria: detectar automáticamente combate, diálogo, menú o montado y cambiar de modo solo.

### Perfiles por juego (como plugins)

Cada juego es un archivo de configuración:
- Qué eje o botón mueve cada dispositivo (cinta, bici, brazos…).
- Botones de correr, atacar, bloquear, recoger…
- De dónde sale el estado del juego (mod, memoria, OCR o nada).

Así añadir un juego nuevo no exige reescribir el programa.

---

## 4. Detección corporal

### Andar vs. parado

- MediaPipe Pose: tobillos y rodillas alternando = paso.
- Cinta en marcha **sin paso** → parar la cinta (seguridad).

### Combate (KCD): el ataque se hace físicamente

El combate de KCD es direccional, así que se traduce bien. **Todo el combate es físico**; los botones solo para lo que no tiene gesto natural.

**Con el cuerpo y la espada (Wiimote + cámara)**

| Gesto | Acción |
|---|---|
| Blandir la espada | Atacar (lo detecta el acelerómetro) |
| Fuerza del golpe | Golpe fuerte o flojo |
| Hacia dónde se mueve la espada | Dirección del ataque |
| Espada en horizontal delante del cuerpo | Bloqueo |
| Empuje hacia delante | Estocada |
| Empezar el golpe y frenarlo en seco | Finta |
| Inclinarse, echarse atrás, agacharse | Esquivar / agacharse (cámara) |

**Dirección sin MotionPlus**
- Justo antes del golpe el mando está casi quieto → la gravedad da su inclinación.
- Al empezar el golpe, el pico de aceleración indica hacia dónde se mueve.
- Combinado → arriba, abajo, izquierda, derecha aproximados. La cámara (muñeca respecto al hombro) confirma o corrige.

**Con botones (solo lo no gestual)**
- **A**: interactuar o recoger.
- **Cruceta**: objetos rápidos (antorcha, poción…).
- **Nunchuk**: stick para la cámara; C y Z para correr y saltar.
- Inventario, mapa y menús → modo pausa con el mando normal.

**Notas**
- Reparto: la cámara da la **dirección** y el Wiimote el **momento** del golpe (justo donde la cámara es lenta).
- Bloqueos perfectos y contraataques maestros tienen ventanas muy cortas → la latencia importa.
- **Durante el combate la cinta debe estar parada** (nada de espadazos sobre una cinta en marcha).
- Referencia para probar sensaciones: *Zelda: Skyward Sword* de Wii en Dolphin (requiere MotionPlus).

### Reducir latencia (por orden de impacto)

1. **Cámara**: más fps y menos resolución; exposición manual y corta con buena luz; buffer a 1 (`cv2.CAP_PROP_BUFFERSIZE = 1`) y un hilo que se quede solo con el último frame. (Si se usa cámara USB, la PS3 Eye llega a 187 fps a 320×240.)
2. **Modelo**: versiones ligeras (MediaPipe lite, MoveNet Lightning, RTMPose + TensorRT); recortar la zona de interés; **One Euro Filter** para suavizar sin añadir retraso.
3. **Detectar la intención**: disparar el ataque cuando la aceleración de la muñeca pasa un umbral, al **inicio** del gesto. Se ganan 100–200 ms.
4. **Medir**: grabar a 240 fps con el móvil el brazo y la pantalla juntos y contar frames.
5. Si no basta: **pulseras IMU**.

### Varias cámaras sobre las mismas partes del cuerpo

**Ventajas**:
- **Profundidad 3D** (las estocadas hacia delante casi no se ven con una sola cámara).
- **Oclusiones** (un brazo cruzado delante del cuerpo).
- **Más fiabilidad** (te quedas con la vista más segura).
- **Menos latencia**: dos cámaras a 30 fps desfasadas ≈ una muestra cada ~16 ms.

**Costes**: sincronizar relojes (ping UDP tipo NTP), calibrar y fusionar las vistas.

**Dos niveles**:
1. **Sin triangular**: cada cámara en 2D y el PC elige el punto más fiable o el primero que detecta el golpe.
2. **3D completo**: triangulación. Herramientas: **Pose2Sim**, **FreeMoCap**.

Plan: empezar con 1 móvil para piernas y 1 para brazos. Añadir un segundo móvil para brazos solo si hay problemas de oclusión o profundidad.

### Calibración con tablero

- OpenCV detecta las esquinas interiores del tablero y calcula:
  - **Intrínsecos** de cada cámara (focal, distorsión). Una vez por móvil.
  - **Extrínsecos**: posición relativa entre cámaras (15–30 capturas con el tablero visible en las dos a la vez).
- **Tablero de ajedrez real**: vale para probar, pero no es lo ideal:
  - Es simétrico (7×7 esquinas) → ambigüedad de 180° en estéreo.
  - Contraste bajo y brillo de la madera.
  - Marcos y coordenadas pintadas pueden confundir la detección.
- **Mejor**:
  - Patrón impreso de **10×7 cuadros (9×6 esquinas)**, mate, pegado a algo rígido. Medir el tamaño real del cuadro.
  - **ChArUco** (lo mejor): funciona aunque se vea parcialmente y sin ambigüedad. Lo genera OpenCV y lo soporta Pose2Sim.
  - Truco: mostrar el patrón en una tablet o móvil (vigilar reflejos).

---

## 5. Seguridad

- Si me paro, la cinta **sigue moviéndose** → la cámara lateral debe detectarlo y parar la cinta.
- Usar **siempre la llave de seguridad** de la cinta.
- Cinta **parada en combate**.
- Ojo al **mareo** al girar la cámara mientras se anda recto (giros lentos).
- Con peso a la espalda, empezar con poco.
- Botellas bien cerradas cerca de la cinta y del ordenador.

---

## 6. Juegos

### Kingdom Come: Deliverance II (primer objetivo)

- Andar y correr con la cinta, combate con los brazos, caballo con la bici.
- Instalado en `G:\Games\Steam\steamapps\common\KingdomComeDeliverance2`. Las partidas, en la nube de Steam
  (`Steam\userdata\<cuenta>\1771300`); los ajustes y los controles, en `Saved Games\kingdomcome2\profiles`. Copia de todo
  antes de empezar: `Saved Games\kingdomcome2 - copia antes de BodyLink 2026-12-15`.
- **El mod de BodyLink** (`mods/kcd2/bodylink`; se empaqueta e instala con `python scripts/mod_kcd2.py --instalar`):
  - Los mods Lua funcionan sin cargador: `Mods/<nombre>/mod.manifest` y `Data/<nombre>.pak` (un zip sin comprimir) con
    el script en `Scripts/Mods/<id del mod>.lua`, que el juego ejecuta al final. En `Scripts/Startup/` corre demasiado
    pronto: ni los temporizadores ni los avisos llegan nunca.
  - Cada cuarto de segundo escribe en `kcd.log` la posición del personaje y si está en combate, en diálogo o a caballo
    (`[BodyLink] pos x y z c= d= m=`). BodyLink lee el final del log.
  - **La cuesta**: de cuánto sube la altura frente a lo que avanza en horizontal, suavizado sobre unos metros. Cuesta
    arriba, la cinta se inclina (hasta el máximo de BodyLink); cuesta abajo, a cero, porque la cinta no baja. Hecho: mira
    los últimos 10 metros (con ellos calcula el plano del terreno) y hacia dónde va Henry, o hacia dónde mira si está quieto:
    al darse la vuelta, la subida pasa a bajada. Para no desgastar el motor que la levanta, como mucho un cambio cada 20 segundos, de 2
    puntos o más, si la cuesta se mantiene 4 segundos, y nunca quieto. Se inclina un tercio de lo del juego
    (ajustable), porque sus cuestas son del 8 al 24 % a menudo. Lo que se cambie en la cinta se deshace: manda el juego.
    También en combate, en diálogos y a caballo.
  - **Los modos solos**: en combate o diálogo, pausa (cinta parada); a caballo, manda la bici.
  - Funciones del juego que usa (de la lista de ScriptBind de KCD2): `Script.SetTimerForFunction`, `System.LogAlways`, `GetPos`,
    `soul:IsInCombatDanger()`, `human:IsInDialog()`, `human:IsMounted()`. Al cargar partida se pierden los
    temporizadores: se empieza con el aviso `OnGameplayStarted`. **Probado en el juego el 15-12-2026**: la posición sale al
    momento, cuatro veces por segundo. Falta ver cambiar combate, diálogo y a caballo.

### Death Stranding 1 y 2 (hechos el 15-12-2026)

- **Director's Cut** (`ds.exe`): el mod cooperativo `openstrand-mod/openstrand` (MIT, activo) tiene mapeado el juego para
  la compilación 13300582 de Steam: `mod/localplayer.h` y `mod/gamelayout.h`. El jugador sale del gestor en
  `imagen+0x7bc7568` (lista en +0x40, cuenta en +0x38, el de número 0), y de él su entidad, con la posición. También
  vehículos, escenas, MULEs (fase de alerta de su campamento) y BTs. Se puede leer desde fuera con `ReadProcessMemory`, sin
  meter nada en el juego. Si una actualización cambia la compilación, hay que rehacer las direcciones.
- **Hecho (2026-12-15), como los otros dos, pero sin mod:** BodyLink lee de la memoria del juego dónde está Sam, hacia dónde
  mira y si va en un vehículo (`app/src/ds.rs`, solo con la compilación 13300582; registro en
  `%APPDATA%\com.kobayashi82.bodylink\ds.log`). Con eso, la cuesta y su velocidad. No hay forma segura de frenarle, pero su
  stick es progresivo (medido con la cinta simulada): por debajo de 0,27 se para; de 0,27 a 0,35 anda a su paso, 5,3 km/h,
  y no hay otro más lento (agarrado a las correas tampoco); a fondo, 13; L3 (una pulsación) esprinta a 22,7. Decisión del
  usuario, para pasear con Sam: andando en la cinta, Sam a su paso (5,3 a 6 km/h); trotando, sube hasta 13; desde la
  velocidad de esprintar, esprinta. BodyLink inclina el stick para eso y lo corrige mirando a cuánto va Sam (lo aprendido se
  borra al parar la cinta). El juego no hace caso al mando sin el foco: en las pruebas, ponerlo delante antes. También lee su aguante (como
  en los otros: agotado esprintando, la cinta baja a trotar). Sin leer aún: carga, escenas y combate. Se le podría hacer un
  mod de verdad (meter código en el juego, como openstrand), pero nadie ha encontrado cómo cambiar la velocidad de Sam: con el
  stick basta (decidido el 15-12-2026).
- **On the Beach, hecho (2026-12-15) igual que el primero, sin mod:** BodyLink lee a Sam de la memoria (`ds::DS2`, solo la
  compilación 23923251 / 1.10.89.0; registro `ds2.log`) con las direcciones del mod «Sam Overhaul» de gutzufuss1477
  (gestor en ejecutable+0x0623DF40 → +0x40 → [0] → +0x48, comprobado por su tabla virtual; posición en +0xE8, giro en +0x100).
  Medido con y sin exoesqueleto (andando y trotando, igual): el stick se para por debajo de 0,3; de 0,3 a fondo, de 6 a
  14,5 km/h; L3 esprinta a 21 sin exoesqueleto y a 32 con él (el sprint no se corrige: es todo o nada).
  El modo andar del teclado (Control, y su «sensibilidad», que es lo que cambia el mod 84 en un byte: base+0x6281F68 → +0xA0
  → +0x1F) va de 5 a 13 km/h: no baja de 5, así que no se usa (decidido con el usuario). Ese modo, si se queda activado,
  limita a Sam a 6: hay que quitarlo. En un vehículo: su padre en +0x90 (encontrado comparando a Sam subido y bajado). El
  aguante: pieza en +0x56E8, f32 en +0x13C de 1000 en +0x130 (encontrado grabando a Sam al cansarse y al recuperarse).
  Necesita el PlayStation PC SDK Runtime instalado.
- **On the Beach** (`DS2.exe`): sin Denuvo y con cargador de ASI. Código publicado en `gutzufuss1477/DS2-Mods` (versión
  1.10.89.0), pero la posición de Sam no aparece ahí. Hay tablas de Cheat Engine con coordenadas y velocidad en FearLess.
  El mod 84 de Nexus pone la velocidad de andar de 1 a 100, así que el juego admite velocidades intermedias.
- Los «trainers» sueltos de GitHub, sin código, ni bajarlos: muchos parecen trampas.

### Bici estática como caballo (también KCD)

Marchas del caballo según la cadencia:

| Cadencia | Marcha |
|---|---|
| < 40 rpm | Al paso |
| 40–70 rpm | Trote |
| 70–90 rpm | Medio galope |
| > 90 rpm | Galope |

- Lectura: FTMS si la bici lo tiene; si no, sensor CSC o imán + reed switch + ESP32.
- Montado → manda la bici; a pie → manda la cinta.
- Si la bici tiene resistencia controlable: más dura en cuestas o campo a través.

### Red Dead Redemption 2

- El mejor para pasear y cabalgar, con primera persona y paisajes brutales.
- Combate con armas de fuego → la espada y los golpes no aplican.
- **Hecho (2026-12-15), como en Kingdom Come:** un plugin de **Script Hook RDR2** (`mods/rdr2`, en Rust; se instala con
  `python scripts/mod_rdr2.py --instalar`, la primera vez como administrador). Cada cuarto de segundo manda a BodyLink, por
  UDP en `127.0.0.1:7113`, dónde está Arthur, hacia dónde mira, su aguante y si está en combate (apuntando, disparando o a
  golpes), sin control (escenas, sentado) o a caballo; las líneas son como las de Kingdom Come. BodyLink le contesta con la
  velocidad, y el plugin le pone ese tope (su «move blend ratio»). Más rápido de lo que piden los mandos no se le puede
  hacer ir: la marcha la da BodyLink con el mando virtual y el tope la recorta. Medido en llano: con el stick a medias anda
  a 4,8 km/h, a fondo a 7,4, con A mantenido corre a 14,5 y pulsándolo seguido esprinta a 24,4 (estilo `tap`). Cuesta arriba
  el juego le frena. La tabla de velocidades que da el propio juego no vale (con ella iba un 25-30 % más lento de lo pedido,
  visto en la cinta): el plugin usa la medida y corrige sobre la marcha mirando a cuánto va de verdad (`a=` en el registro).
  Si BodyLink calla 1,5 s, Arthur vuelve a ser normal. Lo que pasa queda en `%APPDATA%\com.kobayashi82.bodylink\rdr2.log`.
- Script Hook RDR2 (dev-c.com) no se puede redistribuir: el zip va en `mods/rdr2/terceros`, fuera del repo. Cierra el juego
  al entrar en Red Dead Online: para jugar en línea, `--quitar`.

### Death Stranding (Director's Cut)

- Literalmente un juego de andar.
- **Equilibrio con el cuerpo** (MediaPipe, inclinación de hombros respecto a la cadera):
  - Inclinarse a la izquierda → L2 (proporcional).
  - Inclinarse a la derecha → R2.
  - Manos al pecho (agarrar correas) → L2 + R2.
- **Vibración** del mando virtual (ViGEm) = Sam pierde el equilibrio → aviso, bajar algo la cinta, o reenviar la vibración a un mando real.
- **Mods**: pocos y sin herramientas oficiales. Lo útil es la **Cheat Table de Cheat Engine** (Nexus):
  - Abrir el `.CT` (XML), copiar los punteros y leerlos desde Python con `pymem`.
  - Datos: peso de la carga, estamina, en vehículo…
  - Es de enero de 2023 → puede que haya que volver a buscar punteros con Cheat Engine.
  - Solo para la Director's Cut.
- **Peso de la carga** (si no se lee de memoria): perfil manual (ligero, medio, pesado), OCR del menú de carga, o peso físico real.
- **Cuestas**: no se leen directamente → aproximar por la diferencia de velocidad o fijar por zona.

#### Paquetes físicos: botellas de agua

- **Recoger un paquete** = coger una botella de un soporte.
- **Entregar** = dejar la botella en otro soporte.
- **Mochila** = llevar las botellas encima (peso real; con botellas de 1,5 L, 5 paquetes = 7,5 kg).
- **Soportes en el manillar o la consola de la cinta**: uno de recogida a un lado y otro de entrega al otro. Se usan parado (Sam también se para), sin bajarse.
- **Detección en los soportes**:
  - Célula de carga (HX711) con umbral (p. ej. > 500 g de diferencia durante 0,5 s). La vibración de la cinta no afecta a algo tan grande.
  - O NFC (RC522) con una pegatina en cada botella.
  - O cámara (MediaPipe Hands + YOLO), menos fiable.
- **Mochila**: **no** usar peso (bota al andar). Opciones:
  - NFC dentro de la mochila (ESP32 + RC522 con batería).
  - O simplemente: botellas en la mochila = recogidas − entregadas (solo dos sensores, ambos en el manillar).
- Equivalencia configurable, p. ej. 1 botella = 10 kg en el juego. Con lectura de memoria: "Sam lleva 40 kg, tú llevas 3 botellas → coge otra".

### Otros candidatos

- **Kingdom Come: Deliverance**: la misma base que el II.
- **Skyrim**: probablemente el mejor técnicamente (primera persona, caballo, espadas, SKSE para leer el estado, mods de survival).
- **Mount & Blade II: Bannerlord**: combate direccional como KCD; andar solo en batallas y ciudades.
- **Assassin's Creed Odyssey / Valhalla**: mundos enormes, caballo y melé, en tercera persona y más arcade.

**Andar y explorar**
- **Oblivion Remastered**: primera persona, caballo y espadas, mucho modding.
- **Dragon's Dogma 2**: casi sin viaje rápido; andar es el núcleo.
- **Firewatch**: paseo corto por el bosque; buena primera prueba tranquila.
- **Ghost of Tsushima**: caballo y katana, ritmo contemplativo (tercera persona).

**Carga y peso (botellas en la mochila)**
- **S.T.A.L.K.E.R. 2**: primera persona, mucho andar, el peso te ralentiza. El mejor candidato después de KCD.
- **The Long Dark**: supervivencia a pie en la nieve, peso de mochila.
- **Fallout 4**: peso de inventario, modding fácil (F4SE).

**Bici**
- **Lonely Mountains: Downhill**: bici de montaña; la cadencia marca la velocidad.

**Brazos y gestos**
- **Minecraft**: picar y pegar con el brazo; mods (Fabric) para leer y hacer de todo. Ideal para prototipar.
- **Mirror's Edge Catalyst**: correr en primera persona; saltos y agacharse detectados por cámara.
- **Zelda: Skyward Sword HD (emulado)**: espada por movimiento; los emuladores aceptan movimiento por el protocolo **DSU (cemuhook)**. También trepar o planear en *Breath of the Wild*.

**Descartado por ahora**: GTA V.

---

## 7. Hoja de ruta

1. **Cinta** (comprobado, 14-12-2026): se lee por FTMS y se controla por FitShow.
2. **Mando virtual y Probar**: enlace con K-Fitness, ViGEmBus + HidHide (reenviar el mando real y generar el eje Y desde
   la velocidad de la cinta) y la pantalla Probar con la cinta simulada. Se prueba sin cinta ni juego.
3. **KCD2 andando** (hecho): andar y correr con la cinta; modo pausa manual; HidHide, para que el juego solo vea el mando
   virtual.
4. **Cámara lateral** (hecho): K-Fitness ve si se anda en la cinta y lo manda por el enlace; si no, el personaje se para.
5. **Mod de KCD2** (hecho): posición → cuesta de la cinta; estado del juego → modos automáticos.
6. **Combate**: Wiimote como espada (momento y fuerza) + móvil frontal (dirección) + Nunchuk (cámara y botones); medir latencia; MotionPlus o pulseras IMU si hace falta.
7. **Bici como caballo**.
8. **Otros juegos**: RDR2 y los dos Death Stranding, hechos. De Death Stranding quedan las ideas del equilibrio, la vibración y las botellas.
9. **Multicámara y calibración** (ChArUco, Pose2Sim) si hace falta 3D.

---

## 8. Nombre

**BodyLink**. Se descartó *BodySync* porque ya lo usan varias apps de fitness y salud. Alternativa con más personalidad: *Somalink* (libre).

---

## 9. Notas de revisión (2026-12-14)

Son avisos para tener en cuenta antes de programar.

- **La cinta vale.** Se lee y se controla desde el PC (ver apartado 2). Al ritmo de un dato por segundo, el personaje tardará hasta un segundo en enterarse de un cambio.
- **Una sola conexión.** Lo normal es que la cinta solo admita un programa por Bluetooth a la vez. Mejor que se conecte uno y le pase los datos al otro; así, lo que se ande jugando cuenta en K-Fitness.
- **El freno por cámara es una ayuda, no la seguridad.** Puede fallar: la llave de la cinta, siempre enganchada a la ropa.
- **Al principio, solo andar.** Correr mirando una pantalla y con un mando en la mano es lo más arriesgado.
- **ViGEmBus ya no se mantiene.** Debería seguir funcionando, pero hay que mirar alternativas antes de depender de él.
- **La bici no tiene Bluetooth:** necesita el sensor de cadencia (CSC, o imán + reed switch + ESP32).
- **El combate, lo último:** es la parte más difícil. Con los pasos 1 a 3 de la hoja de ruta ya hay algo jugable.

**Primer prototipo:** leer la velocidad de la cinta (del enlace de K-Fitness) y mover el stick del mando virtual en KCD2. Nada más.
