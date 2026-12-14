<div align="center">

# 🎮 BodyLink

**Your body as the controller.**

Walk, run, ride and fight in video games<br>
with a treadmill, an exercise bike, cameras and sensors.

[Español](README.md) · **English**

</div>

> **Idea stage.** For now there is only the design document: there is no program yet.

When you walk on the treadmill, the character walks; when you stop, it stops. The camera and the buttons stay on the gamepad, and the scenery is the game world. The first target is **Kingdom Come: Deliverance**.

## What it will do

- **Treadmill**: the real speed, read over Bluetooth, moves the character.
- **Exercise bike**: your cadence sets the horse's gait, from walk to gallop.
- **Phones as cameras**: each one detects your pose and sends the PC only the body points, not the video.
- **Fighting with your body**: a Wiimote as the grip of a foam sword gives the timing and strength of each blow, and the
  camera its direction.
- **Pause mode**: one button gives control back to the gamepad for menus and dialogues.
- **Game profiles**: each game is a configuration file, with no changes to the program.

## How it will work

The program reads the sensors and the real gamepad, and creates a virtual Xbox controller, which is the one the game sees. No mods are needed, although with them it will be able to switch modes by itself.

## Safety

- Always wear the treadmill's safety key. Camera detection is a help, not a brake.
- The treadmill stays stopped during combat.
- At first, walking only.

## Roadmap

- [ ] Treadmill test: read the speed over Bluetooth and see if it accepts commands
- [ ] Virtual gamepad that moves forward with the treadmill
- [ ] Kingdom Come: Deliverance, walking
- [ ] Side camera to detect steps
- [ ] Mod to switch modes automatically
- [ ] Combat with the Wiimote and the front camera
- [ ] Bike as a horse
- [ ] Profiles for other games

The full design is in [BodyLink.md](BodyLink.md) (in Spanish).
