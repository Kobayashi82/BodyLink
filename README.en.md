<div align="center">

# 🎮 BodyLink

**Your body as the controller.**

Walk, run, ride and fight in video games<br>
with a treadmill, an exercise bike, cameras and sensors.

[Español](README.md) · **English**

</div>

> **In development.** You can already walk: the stick starts and speeds up the treadmill, the character walks with it, and
> the treadmill tilts with the slopes in the game. It works with Kingdom Come: Deliverance II, Red Dead Redemption 2 and both
> Death Stranding games. Fighting with your body and the bike are still to come.

When you walk on the treadmill, the character walks; when you stop, it stops. The camera and the buttons stay on the gamepad, and the scenery is the game world. The first game was **Kingdom Come: Deliverance II**.

## What it will do

- **Treadmill**: the real speed moves the character. [K-Fitness](https://gitea.kobayashi82.net/Kobayashi82/K-Fitness)
  reads it (it holds the treadmill connection) and passes it to BodyLink, so walking while playing also counts there.
- **Exercise bike**: your cadence sets the horse's gait, from walk to gallop.
- **Phones as cameras**: each one detects your pose and sends the PC only the body points, not the video.
- **Fighting with your body**: a Wiimote as the grip of a foam sword gives the timing and strength of each blow, and the
  camera its direction.
- **Pause mode**: one button gives control back to the gamepad for menus and dialogues.
- **Game profiles**: each game is a configuration file, with no changes to the program.

## How it will work

The program reads the sensors and the real gamepad, and creates a virtual Xbox controller, which is the one the game sees. To know where the character is and what it is doing, it uses its own mod in Kingdom Come and Red Dead Redemption 2 (`mods/`); in the Death Stranding games it reads the game's memory, changing nothing, and only with the versions it knows.

## How to use it

It needs Windows with [ViGEmBus](https://github.com/nefarius/ViGEmBus) (the virtual gamepad) and K-Fitness open for the
treadmill. **Mando** (gamepad) shows both gamepads live and has a simulated treadmill to try it without a treadmill
or a game. To play, [HidHide](https://github.com/nefarius/HidHide) is also needed, so the game does not see the real
gamepad: allow `BodyLink.exe` in HidHide's own program, and BodyLink hides the gamepad by itself.

Gamepads: the Stadia one and the 2026 Steam Controller (read directly, without Steam), and Xbox ones. The Steam one is only
hidden while BodyLink is open; if Steam was already using it, unplug its receiver and plug it back in. **Inicio** (home) has one icon
for each thing it needs: green is fine; otherwise its tooltip tells you what to do.

The left stick is the throttle: hold it forward to start the treadmill; then forward speeds it up, and back slows it down
(held back for a second, straight to the minimum). The central button stops the character.

Closing the window leaves BodyLink running in the system tray. To quit, right-click its icon and choose **Salir** (quit): it
stops the treadmill first.

Build with `npm run tauri build` (Rust and Node); the executable ends up in `bin`.

## Safety

- Always wear the treadmill's safety key. Camera detection is a help, not a brake.
- During combat, the treadmill goes to its minimum speed.
- At first, walking only.

## Roadmap

- [x] Treadmill test: read the speed over Bluetooth and see if it accepts commands
- [x] Virtual gamepad that moves forward with the treadmill, with the stick as its throttle
- [x] Kingdom Come: Deliverance II, walking, with the terrain slope on the treadmill
- [x] Treadmill camera (from K-Fitness): if you stop walking, the character stops
- [x] Mod to switch modes automatically
- [x] Red Dead Redemption 2
- [x] Death Stranding and Death Stranding 2
- [ ] Combat with the Wiimote and the front camera
- [ ] Bike as a horse

The full design is in [BodyLink.md](BodyLink.md) (in Spanish).
