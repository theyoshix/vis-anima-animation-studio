# How it's built

Tauri 2, a Rust engine, and a window in React with plain CSS.

- `npm ci` once, then `npm run app:build` makes `src-tauri/target/release/vis-anima-animation-studio.exe`
- `npm run check` checks the types and whether Nocturne has newer guides (`npm run kit` brings them here), and `cargo test` in `src-tauri` runs everything against a pretend provider, for free
- `npm run installer` makes the installer, in `src-tauri/target/release/bundle/nsis`. `scripts/pack.mjs` puts together what comes along, Python included, and `.github/workflows/release.yml` says how a release is made
- `npm run dev` in a browser shows the window with pretend data (`src/pretend.ts`)

## How it fits together

| File in `src-tauri/src` | What it does |
|---|---|
| `jobs.rs` | The list of jobs, saved before anything's sent. Asks how they're doing, and saves what comes back |
| `google.rs` | Google AI Studio: the reference, the frame and the prompt go in each request |
| `openrouter.rs` | OpenRouter: prompts only, because its batches don't take pictures |
| `comfy.rs` | ComfyUI on this PC, one picture at a time. `characters/Lunaris/tools/local.py` gets the frames ready for it |
| `pictures.rs` | Enlarges small frames to 2048 with nearest neighbor and puts them on #00FF00 |
| `keys.rs` | Keys, in Windows' credential store. They never go back to the window |
| `net.rs` | The only place that goes online |
| `animate.rs` | Animations made by hand: opening finished frames, saving, exporting |
| `characters.rs` | Who there is, where everything of theirs goes, and which way their paintings are finished: [docs/characters.md](characters.md) |
| `tools/general.py` | Paintings into dots for everybody but small Lunaris |
| `finish.rs`, `characters/Lunaris/tools/finish.py` | Paintings into dots: runs an app's own scripts on a copy, and puts the painting, the old way and the new way next to each other |
| `poses`, `scripts/poses.py` | The plain bodies somebody new can start from, and what draws them |
| `pack.rs` | Somebody in one file, with or without a password: [docs/characters.md](characters.md#packs) |
| `recipes.rs` | Copies finished frames out of an app, by the recipes in `recipes` |

| File in `src` | What it does |
|---|---|
| `App.tsx` | The pages, and everything that goes from one to another: painting, into dots, new frames, changing by hand |
| `Guides.tsx` | The guides in `docs` and `kit/docs`, to read and search. They're built into the app. A new one goes in its list |
| `outfits.ts` | What the Board knows: puts finished runs together into outfits, with the versions of every frame. No window code in it |
| `Board.tsx`, `Glass.tsx`, `Motion.tsx` | Board, Glass and Timeline |
| `Animate.tsx`, `dots.ts` | Draw, and everything that's done to dots. Neither uses the rest of the app |
| `Characters.tsx`, `Pack.tsx` | Everybody there is, adding somebody, and packs |
| `Table.tsx`, `Results.tsx`, `Finish.tsx` | Light table, Batches, and the windows for turning paintings into dots |

## Worth knowing

- **Sending the same batch twice is paid for twice.** If the answer to sending gets lost, the job says "Unsure" and the app looks for it at the provider. It never sends anything again by itself.
- Prices are in `src/Table.tsx` (the estimate) and `google.rs` (what it really cost). They're from December 2026.
- Results are saved as they came. Cutting out, scaling to 200 dots and matching the colors is Nocturne's method (`Nocturne/docs/lunaris.md`), done after this.
- The original frames are only ever read.
- An installed studio reads what came with it, and puts what you make in `Pictures\Vis Anima Animation Studio`. Next to its code, it's `Results`.
- Nocturne is looked for where `NOCTURNE` says, next to the studio's folder, and then in `kit`, which has what the recipes need.
- `kit` is copied from Nocturne: its mascot guides, their scripts, Pip, and the pictures Lunaris's recipes are made from. Change them there, never here. `scripts/kit.mjs` has the list, and nothing outside it comes along.
- `mockups/icons` has the icon ideas for this app and Vis Anima, and `draw.py`, which draws them.
