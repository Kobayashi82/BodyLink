<div align="center">

# 🎮 BodyLink

**Your body as the controller.**

You walk on the treadmill and the character walks with you;<br>
the treadmill tilts with the slopes in the game.

[Español](README.md) · **English**

![BodyLink: the home screen, with the treadmill, the connections and the paces](docs/images/bodylink.png)

</div>

When you walk on the treadmill, the character walks; when you stop, it stops. The camera and the buttons stay on the gamepad, and the scenery is the game world.

## Games

| Game | How BodyLink knows where the character is |
| --- | --- |
| Kingdom Come: Deliverance II | Its own mod (`mods/kcd2`) |
| Red Dead Redemption 2 | Its own plugin (`mods/rdr2`), with Script Hook RDR2 |
| Death Stranding and Death Stranding 2 | Reads the game's memory, changing nothing; only with the versions it knows |

It detects which one is open and applies its settings. With no game open, it leaves the treadmill alone.

## What it does

- **Speed**: the character moves at the treadmill's speed, in proportion: walk, trot and sprint, with no jumps.
- **Slopes**: the treadmill tilts with the game's terrain, up to 15%.
- **Stamina**: if the character runs out of breath sprinting, the treadmill slows to a trot with them.
- **Combat, dialogues, on horseback or in a vehicle**: the gamepad goes back to normal and the treadmill drops to its
  minimum. If combat starts while running, you can keep running to get away.
- **Hands-free**: one button leaves the treadmill at its minimum and the gamepad as normal, to pick things up or walk around
  a house.
- **Treadmill camera**: if it stops seeing you walk, the character stops and the treadmill drops to its minimum.
- **Full-screen panel** on the second monitor, readable from the treadmill: speed, incline, stamina, distance and session
  charts. F11 opens and closes it.
- **Settings per game**: speeds, how to sprint and slopes, each game on its own.

## How it works

The program reads the real gamepad and creates a virtual Xbox controller, which is the one the game sees.
[K-Fitness](https://gitea.kobayashi82.net/Kobayashi82/K-Fitness) holds the connection to the treadmill and the cameras and
passes them to BodyLink, so walking while playing also counts there.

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

Build with `npm run tauri build` (Rust and Node); the executable ends up in `bin`. The mods are installed into the games with
`python scripts/mod_kcd2.py --instalar` and `python scripts/mod_rdr2.py --instalar`; each game's folder is written at the top
of its script.

## Safety

- Always wear the treadmill's safety key. Camera detection is a help, not a brake.
- If the connection to the treadmill is lost, the character stops and the treadmill is asked to stop.
- Closing the game or BodyLink stops the treadmill.

## Ideas not built

- Fighting with your body: a Wiimote as the grip of a foam sword, and the camera for the direction of each blow.
- The exercise bike as a horse, from walk to gallop depending on your cadence.

The full design is in [BodyLink.md](BodyLink.md) (in Spanish).
