# Vis Anima Animation Studio

Paints, animates and exports pixel art characters. Tauri 2, a Rust engine, and a window in React with plain CSS.

Read `docs/start.md` for which guide is for what, and `docs/lunaris.md` before anything of Lunaris's. Then `docs/workflow.md`: how art gets made, animated and into an app. `docs/characters.md` is for everybody else, and `docs/code.md` has the commands, the file map and what's worth knowing.

## Rules

- **Lunaris is the baseline.** Her scripts in `characters/Lunaris/tools` and what they make never change for somebody else's sake: that goes in `tools/general.py` or the character's own `script.py`
- Never change somebody's finished art. Frames are only read
- Anything that costs money shows its price and waits for a yes. Keys are typed in Settings, by the person: never ask for one, print one or save one
- `kit` is copied from Nocturne. Never change it here
- The Draw page only moves whole dots, never resizes or smooths, and never writes to the pictures it was given
- How somebody moves goes in `docs/moving.md`, and what a script found out about somebody's art goes in a recipe or `docs/workflow.md`
- No sexual content
- The window: text at least 15 px, short plain labels, no browser-default controls or tooltips, nothing drawn while idle, American spelling

## Before you're done

`npm run check`, and `cargo test` in `src-tauri`. Tests that are marked as ignored need Nocturne's art. After changing how Lunaris's paintings are finished, also `python -B characters/Lunaris/tools/try_colors.py`.
