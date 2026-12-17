# Reflected Galaxy

An unofficial mod for **[Starship](#credits) v1.0.0**, the PC port (static recompilation) of
Super Mario Galaxy 2, that makes its path tracer look clearly different from the original game:

- **Traced mirror reflections** on coins, the gray breakable crystals, chrome, metal and star bits,
  and a light gloss on fruit, stone and characters.
- **Water and ice reflect everything**, Mario and characters included, with the sky, stronger
  toward the horizon.
- **Real refraction** through the clear crystal cages, ice and water: what's behind them bends.
- A **Reflections** section in the settings (Settings > Graphics > Lighting, in game with F2 or in
  the launcher): one slider per kind of thing (characters, fruit, water, mud, crystals, glass,
  star bits, metal, coins). 100% is the mod's look, 0% turns that kind's reflections off, 200% is
  full force (a perfect mirror).

It holds **no game files, assets or code**: only Starship's own source files (GPL-3.0), as v1.0.0
has them and as modified. The game is rebuilt on your PC from your own copy, the same way
Starship's setup built it. You need your own copy of the game and a working Starship v1.0.0.

## Install

1. Install Starship v1.0.0 with its setup and make sure it runs. Path tracing needs an RTX-class
   graphics card.
2. Close the game and its launcher.
3. Download `ReflectedGalaxy-v1.0.0.zip` from the Releases page, unzip it, run
   `ReflectedGalaxy.exe` and choose **1 Install**. It finds the Starship folder if the exe is
   inside it or the folder is `%USERPROFILE%\Starship`; otherwise it asks for it. It checks that
   the files are Starship v1.0.0's, backs them up to `reflected-galaxy-backup`, writes the mod and
   rebuilds the game and launcher (a minute or two; Rust came with Starship's setup).
4. Start the game, turn path tracing on (Settings > Graphics > Lighting). The first start takes
   about 30 s longer while the new shaders compile.

To remove it, run the exe again and choose **2 Uninstall**: Starship's own files go back and the
game is rebuilt.

From a terminal: `ReflectedGalaxy.exe install|uninstall|status [Starship folder] [--force] [--no-build]`.
`--force` replaces files that are neither v1.0.0's nor the mod's (they're backed up first).

## Notes

- Only for Starship **v1.0.0**: on another version the installer refuses and changes nothing.
- Updating or reinstalling Starship removes the mod; run the installer again afterwards.
- "Characters" means everything the game's lights light (Mario, Yoshi, enemies, NPCs, some lit
  objects). Mud, and characters without their own reflection map, only start reflecting above
  100%.
- Clear crystals, ice and screen-copy water refract; plain see-through glass and water reflect
  but don't bend what's behind them.

## How it works

`files/original` and `files/patched` are the 13 Starship files the mod swaps (the renderer's
uber and path tracing shaders, the renderer, the texture cache, the settings and their menu);
`reflected-galaxy.patch` is the same change as a diff. `src/main.rs` is the installer. Build it
with `cargo build --release`.

## Credits

- **Starship** (the static recompilation of Super Mario Galaxy 2 that this modifies) is by its
  own authors, licensed GPL-3.0. Reflected Galaxy is not made or endorsed by them; please don't
  report its problems to them.
- Super Mario Galaxy 2 is Nintendo's. This mod is not affiliated with or endorsed by Nintendo
  and contains none of its content.

## License

GPL-3.0, like Starship (see `LICENSE`).
