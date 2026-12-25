# zorduzd-eran

Force feedback for MOZA flight bases in [Nuclear Option](https://store.steampowered.com/app/2168680/Nuclear_Option/),
with a separate MOZA preset for each aircraft, including many modded ones.

This is an independent fork of [zorduzd](https://github.com/mayyxeng/zorduzd) by Mahyar Emami (mayyxeng), who came up
with the mod and wrote most of it. Please report problems with this version here, not to the original project.

> **Status:** version 1.0.0 is being tested. There is no release to download yet.

## What it does

MOZA Cockpit has no support for Nuclear Option, but it does support DCS World. The mod has two parts:

- **A BepInEx plugin** reads your aircraft's speed, G-force, engines, gear, guns and more while you fly.
- **A small program called `DCS.exe`** passes that to MOZA Cockpit in the form DCS World uses. The name is needed because
  MOZA Cockpit looks for it. It is not DCS World, and you don't need DCS World.

MOZA Cockpit then drives the stick and loads the preset for the aircraft you are in.

## How it differs from the original

- **It tells apart aircraft that share a name.** It uses the game's internal key for each aircraft. For example, the
  FS-85C Bullshark mod also calls itself "FS-12 Revoker".
- **It knows more aircraft.** The built-in list covers 40, vanilla and modded.
- **Your settings survive updates.** They are in their own file, outside the mod folder.
- **Telemetry fixes,** among them: G-force, attitude and rotation rates in the form MOZA expects, helicopter rotor speed,
  and no phantom gun shake when you switch weapons.
- **It has its own plugin ID and version numbers,** so it does not follow the original's releases.

Don't enable both versions. They use the same port, so BepInEx loads only the original and logs that this one is
incompatible with it.

## What you need

- Nuclear Option with [BepInEx 5](https://docs.bepinex.dev/articles/user_guide/installation/index.html) (not 6)
- A MOZA flight base. The mod is developed on an AB6; other bases are untested.
- MOZA Cockpit 2.0

## Install with Eran's Nuclear Manager

1. Close Nuclear Option, MOZA Cockpit and any running `DCS.exe`.
2. If you have the original zorduzd, disable it in the manager.
3. Choose **Add GitHub Mod**, enter `eran100/zorduzd-eran` and install it.
4. Do the first-time setup below.

Without the manager: extract the release zip into the game folder, so that you get
`BepInEx\plugins\zorduzd-eran\zorduzd-eran.dll`.

## First-time setup

The mod folder below is `BepInEx\plugins\zorduzd-eran` in the game folder.

1. **Add the aircraft to MOZA Cockpit.** With MOZA Cockpit closed, copy the files in the mod folder's
   `MOZA files\aircraft_database` to `C:\Program Files (x86)\MOZA Cockpit\bin\aircraft_database`. Windows asks for
   administrator rights.
2. **Start `DCS.exe`** from the mod folder's `DCS World\bin`. If its **setup DCS** button can be clicked, click it. It
   creates a `DCS` folder in `Saved Games`, which MOZA Cockpit needs.
3. **Set up DCS in MOZA Cockpit.** If you have the real DCS World and it already works there, change nothing. Otherwise:
   - Game Installation Path: the mod folder's `DCS World` folder
   - User Data Path: `Saved Games\DCS` in your user folder
   - Telemetry port: `3476`
4. **Get presets.** Each aircraft needs a preset made for it. If the mod folder has `MOZA files\presets`, import those you
   want in MOZA Cockpit. Otherwise create your own for the "(Nuclear Option)" aircraft. Leave **AUTO** on.

Start gently: force feedback bases are strong, and presets made on another setup may feel different on yours.

## Every time you fly

Run `DCS.exe` and MOZA Cockpit together with the game. In the `DCS.exe` window, "server", "moza cockpit" and "nuclear
option" should all say **online**.

## Update

1. Close Nuclear Option and `DCS.exe`. The update can't replace `DCS.exe` while it is running.
2. In Eran's Nuclear Manager, check for updates and update zorduzd-eran.
3. If the release notes list new aircraft, repeat steps 1 and 4 of the first-time setup for them.

## Your own settings

`DCS.exe` creates `BepInEx\config\zorduzd-eran.cfg` the first time it starts. Updates never change this file. Restart
`DCS.exe` after editing it.

```toml
[ports]
moza = 3476
game = 3480

[aircraft_mapping]
"Fighter1" = "NO_FS12_Revoker_F-16C_50"
```

- **Ports:** `moza` must match the port in MOZA Cockpit. `game` must match `port` in
  `BepInEx\config\eran100.zorduzd.cfg`.
- **Aircraft:** the left side is the aircraft's key or name, and the right side is its ID in MOZA Cockpit. Your lines win
  over the built-in list. To find an aircraft's key, fly it once and look in `BepInEx\LogOutput.log` for
  `Aircraft key "...", name "..."`.

Don't edit `aircraft_defaults.cfg` in the mod folder, because every update replaces it.

## Problems

- **No force feedback:** check that all three parts are online in `DCS.exe`, then the DCS settings
  in MOZA Cockpit. The path must lead to an existing folder: this mod's `DCS World`, or the real DCS World.
- **Wrong preset, or none:** look at the messages in the `DCS.exe` window. They say if your settings file has an error,
  such as the same aircraft twice.
- **The plugin doesn't load:** search `BepInEx\LogOutput.log` for `zorduzd-eran`. If it says "incompatible", disable the
  original zorduzd.

## Build it yourself

You need Rust, the .NET SDK and an installed copy of the game with BepInEx. The game's files are only read during the
build. They are not part of this repository or of the package. From Linux or WSL, with the `x86_64-pc-windows-gnu` target
and MinGW:

    scripts/release.sh

The zip is written to `target/dist`. Tests that don't need the game: `cargo test` and
`dotnet run --project tests/plugin -- assets/aircraft_defaults.cfg`.

## License and credits

[MIT](LICENSE.md). The original work is Copyright (c) 2026 Mahyar Emami, and that notice must stay in every copy.

- [zorduzd](https://github.com/mayyxeng/zorduzd) by Mahyar Emami, the original mod.
- [hansman007](https://github.com/hansman007), who added the per-aircraft MOZA definitions to the original.
- The original credits [Falcon BMS to Moza FFB Mapper](https://github.com/Picroc/falcon-bms-to-moza-ffb) for the idea and
  [NOFFB](https://github.com/KopterBuzz/NOFFB) as a learning reference.
- `DCS.exe` includes open source Rust libraries. Their licenses are in `THIRD-PARTY-LICENSES.txt` in the package.

This is a fan project. It is not affiliated with or endorsed by MOZA, Shockfront Studios or Eagle Dynamics.
