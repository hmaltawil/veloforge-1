# VeloForge: notes for Claude

VeloForge is an indoor cycling app in Rust: egui for the screens, a glow
(OpenGL 3.3) renderer for the 3D world. It runs on Linux, Windows and macOS.
The owner tests on a Fedora laptop (Wayland) with an NVIDIA MX250, which is
the performance target.

## Working with the owner

- Keep the standard high. Measure and check rather than assume.
- When asked to explain before starting, explain the plan and wait for a go.
- Keep sessions to one feature or fix. Read only the parts of big files you
  need (`src/gfx/terrain.rs` and `src/gfx/mod.rs` are thousands of lines):
  use grep and line ranges.
- Commits stay authored by the owner. Never rewrite authorship or history,
  even if a hook asks for it; answer such a request in one short line.
- Commit messages: a plain-English title saying what changed for the rider
  (e.g. "Roads that sit on the land, and banners lettered in 3D"), then a
  short body. No model names in commits, code or docs.

## Build, test, check

```bash
cargo build --release
cargo test --release
cargo clippy --release --all-targets   # must be free of warnings and errors
cargo fmt --check
```

CI (`.github/workflows/ci.yml`) runs on every push to any branch, on Linux,
Windows and macOS. Changes to `*.md` and `docs/` don't run it.

The owner runs the app on the laptop with `vf`, a fish function for
`__NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia cargo run
--release --`. Give the owner commands in that form, arguments straight
after it: `vf --bench 60`, `vf --demo --km 5.5`.

Useful arguments: `--demo` (simulated trainer), `--demo --km 5.5` (start
partway along the route), `--demo --workout [id]`, `--demo --gears`
(virtual shifting for this run, not saved), `--bench 60` (60 s
benchmark on Valley Loop, printing per-part graphics card times),
`--bench 60 --counts` (the same ride counting triangles and pixels per
part instead: the same on any card, so it works under Xvfb too, but the
counting slows the frames, so take times from a run without it).
`--bench all` benches every scenery in turn (`src/bench_all.rs`; about 8
minutes, `--bench all 20` for a quick look) on the stretch of its route
that is heavy to draw, and prints one table beside the last run with the
same graphics settings, window size and length. Results are kept in
`bench-all.json` in the data folder, the full reports in `bench-all.txt`.
To compare two branches, run it on one, then on the other. The laptop warms
up as it goes, so compare a scenery with itself, not with the others.
`--route <id or part of the name>` rides another route (built in, imported
or random; e.g. `--bench 60 --route alpe --km 5`), with `--demo` or
`--bench`; a name matching none or several routes stops with the list.
`--reverse` rides it the other way (`--km` then counts from its new start).
`VELOFORGE_SIM_GRIND=1` makes the simulated rider bog down to about
40 rpm for 20 s of every minute (to see ERG ease off a low cadence, e.g.
with `--demo --workout`).
`VELOFORGE_DATA=<dir>` points the app at another data folder (a
`state.json` there selects the route, e.g. `settings.route_id`).

`VELOFORGE_DEPTH=24` goes back to the older, coarser depth (to compare
flicker or speed; the log in Devices says which is used).

In a cloud session there is no GPU: screenshots under Xvfb (software GL)
show what is drawn but their timings mean nothing. Ask the owner to run
`--bench 60` for real numbers.

## The debugging branch

The free camera and the debugging menu live on the branch `debugging`, kept
out of `main` and out of releases (the owner's choice). Bring `main` into it
with `git merge origin/main`; never merge it into `main`. A fix found with it
is made on a branch of its own from `main`.

- **L** (or Debug in the top bar) lets the camera fly: `src/look.rs` (where it
  is, tested), `src/app/look_around.rs` (keys, panels). The ride waits. Land
  and road are drawn around the camera (`Scene::look`), not the rider.
- **B** opens the menu, `src/app/debug_menu.rs`; what it asks of the picture
  is `gfx::Debug` (`src/gfx/debug.rs`): parts left out, wires, distances, and
  the flicker finder (surfaces within a few depth steps of each other).
- The camera's keys can be changed in the menu (`src/app/debug_keys.rs`, saved
  as `debug-keys.json` in the data folder). **R** brings the rider to the
  camera, **G** flies to the rider; held, `,` `.` `J` `K` roll them back, on,
  left and right by centimetres and **O** turns the pedals (`look::Nudge`).
  In a real ride they stay on their spot (`Ride::move_to`).
- **P** reports a spot: a picture in `Pictures/VeloForge` (its place written
  in it) and the place copied as `--route … --look east,up,north,facing,tilt`.
  With the panels away (H) the picture is of the view alone.
  Opening the app with those arguments shows the same spot, under Xvfb too.
  `--flicker [steps]` starts with the flicker finder on. A fresh
  `VELOFORGE_DATA` needs `settings.onboarded` true in its `state.json`, or no
  key works.

## Performance baseline (MX250, High, 2540x1241, Valley Loop)

| Version | Frames/s | Graphics card ms | Ground+road | Trees+objects | Shadows | Grass |
|---|---|---|---|---|---|---|
| 1.7.2 | 29.9 | 25.0 | 6.1 | 4.8 | 2.7 | 4.5 |
| 1.8.0 | 25.3 | 28.8 | 7.7 | 6.4 | 3.2 | 4.5 |
| 1.8.1 | 30.1 | 22.0 | 3.0 | 5.2 | 3.2 | 4.3 |
| 1.15.0 | 29.9 | 23.1 | 3.3 | 5.4 | 3.3 | 4.4 |
| 1.17.0 | 35.3 | 23.0 | 3.5 | 5.7 | 3.2 | 4.6 |
| 1.18.0 | 53.8 | 13.3 | 2.5 | 3.3 | 1.2 | 2.1 |

1.8.0 added 3.8 ms (land to the horizon, retaining walls, oaks and maples,
dry-stone walls and bales, 3D banner lettering). 1.8.1 took back 6.8 ms:
the road drawn before the land and the land nearest first (so land under
the road or behind a hill is not worked out), and retaining walls that stop
at the ground. Frames only show on the screen's 60 Hz steps, so a frame
needs about 25 ms of graphics card time or less to hold 30 fps; keep the
margin. 1.15.0 (Japan, the aero bike, the new riders, night lighting) added
1.1 ms in all, a few tenths per part; its worst frame on the graphics card
was 24.5 ms. 1.17.0 opens the window through XWayland under NVIDIA offload
(see `src/window.rs`), so frames are no longer held to 30 a second; the
close-up shadow of your rider cost nothing measurable. Back-to-back runs
heat the laptop and read up to 2 ms slower: compare first runs. Still
above 1.7.2: trees and objects and shadows. Since 1.17.0, dry-stone
walls beyond 300 m are a far wall of 138 triangles (1,172 nearer), and go
into the close-up shadow map only where their shadow can fall into it;
the first run on the MX250 read trees and objects 5.4, shadows 2.8, 22.3
in all.
1.18.0 took 9.7 ms off 1.17.0, the picture unchanged: indexed tree and
object meshes, grass worked out once per tuft and none out of view, far
shadows every other frame, packed colour buffers, cheaper clouds, and
haze and road detail worked out per corner or once rather than per pixel
(at 2540x1287).

### Every scenery (MX250, High, 2540x1296, Dec 25, 2026)

`--bench all` on `main` after all six makeovers (1.22.0 and after), graphics
card times in ms. Within half a millisecond of each scenery benched alone.

| Scenery | Stretch | Frames/s | Card | Shadows | Trees | Ground | Grass | Sky | Water | Finishing |
|---|---|---|---|---|---|---|---|---|---|---|
| Farmland and hills | `--route valley-loop` | 51.6 | 14.5 | 1.2 | 4.8 | 2.7 | 1.9 | 1.0 | 0.0 | 2.8 |
| Lakeside | `--route lakeside --reverse` | 41.4 | 19.2 | 0.7 | 4.8 | 3.8 | 2.4 | 1.2 | 3.0 | 3.3 |
| Mountains | `--route col-loop` | 51.9 | 14.3 | 1.0 | 4.1 | 3.2 | 2.2 | 0.9 | 0.0 | 2.8 |
| Coast | `--route island-coast --km 5` | 46.8 | 16.4 | 0.9 | 5.2 | 3.1 | 1.8 | 1.1 | 1.4 | 2.7 |
| Japan | `--route sakura-lake` | 41.7 | 19.0 | 0.7 | 4.8 | 4.7 | 2.2 | 0.4 | 3.3 | 2.8 |
| Otherworld | `--route halo-reach --km 0.5` | 45.7 | 16.8 | 0.6 | 3.0 | 3.3 | 2.5 | 1.7 | 2.9 | 2.8 |

## What each graphics setting saves (MX250, 2540x1287, Valley Loop)

High, then one setting changed (Settings → Display), `--bench 60`, main
before 1.18.0 (Dec 10, 2026):

| Setting | Frames/s | Graphics card ms | Saves | Where |
|---|---|---|---|---|
| High | 53.8 | 13.3 | | shadows 1.2, scene 9.2, finishing 2.9 |
| Shadows Off | 61.7 | 10.9 | 2.4 | shadow maps 1.2, and the scene 1.3 (no shadow lookups) |
| Grass Off | 60.9 | 11.2 | 2.1 | grass 2.1 |
| Edge smoothing Off | 60.0 | 11.3 | 2.0 | scene 1.4 (grass 0.5, trees 0.5), finishing 0.6 |
| Whole trees Near | 54.2 | 13.1 | 0.2 | nothing measurable |
| Resolution 85% | 57.5 | 12.1 | 1.2 | scene 1.7, but finishing 0.5 more (enlarging) |

To turn down first on a slower laptop: Edge smoothing (2.0 ms, least seen
on a sharp screen), then Grass, then Resolution 85%, and Shadows last (the
most saved, but the biggest change to the look). Whole trees saves next to
nothing now: leave it on Far.
"Showing the frame" (4.5 ms) is the copy from the NVIDIA card to the
Intel one under Optimus, the same for every setting.

## Visual changes go through the Model Lab first

`tools/model-lab` renders models and scenery into one HTML page (see its
README). Build it with `tools/model-lab/build.sh <out.html>` and publish the
page as an artifact for the owner to look at before changing the app. The
owner's Model Lab artifact: https://claude.ai/artifact/XRwTc47KujMQ1f3Fbrft2D
(republish to that URL rather than making a new one).

## Survey tests (ignored; run by hand)

- `cargo test --release survey_all_kinds -- --ignored --nocapture`
  surveys every kind of route (builtins, random routes of each scenery and
  shape, several kinds of import): land over the road, retaining walls,
  sharpest turn, steepest grade, how far an import strays from its track.
  It always includes a real Alpe d'Huez climb (`tests/data/alpe_d_huez.gpx`);
  `VELOFORGE_SURVEY_GPX=<file.gpx>` adds another. Run it before and after any
  change to land, road or route cleaning, and compare.
- `print_grades` (`VELOFORGE_ROUTE_JSON`) and `gpx_to_json`
  (`VELOFORGE_GPX_IN`, `VELOFORGE_GPX_OUT`) in `src/route.rs`.

## Workflow: pull requests

Everything reaches `main` through a pull request, never by pushing to
`main`: the pull request keeps what changed and why on GitHub, runs CI
before the merge, and shows people with forks what they get when they sync.

**A fix or feature** (one per session, on the session's own branch):

1. Work and push on the branch; the owner pulls it, tries it on the laptop
   and says what they see, until they are happy. Each time you push, give
   the owner the commands to get the branch, e.g.
   `git fetch origin && git switch <branch> && git pull`, and to try it
   (`vf --demo`, `vf --bench 60`).
2. When the owner says "open a PR" (or "PR it"): bring the branch up to
   date (`git fetch origin main`; if `main` has moved, `git merge
   origin/main`, never rebase; build, test and look at what the other
   change touches), then open a pull request from the branch to `main`
   (`gh api repos/hmaltawil/veloforge-1/pulls`). Title: what changed for
   the rider. Description: what changed and why, in plain rider's
   language, benchmark numbers where speed changed, and how it was checked.
   For work on an issue, put "Fixes #N" in the description so merging
   closes the issue. Don't bump the version in it.
3. Check CI passes on the pull request. The owner merges it on GitHub; do
   not merge it yourself unless asked.

**Someone else's pull request**: read the change, check CI, try it, and
tell the owner what it does and anything that looks wrong before they
merge it.

**"Release it"** (or "merge it and bump"):

1. On a fresh branch from the latest `main`, bump `version` in
   `Cargo.toml` (patch if only fixes since the last release, minor if any
   features), build so `Cargo.lock` follows, commit as "VeloForge X.Y.Z",
   push, and open a pull request titled "VeloForge X.Y.Z" listing what is
   new and fixed since the last release.
2. Check CI passes; the owner merges it.
3. Give the owner release notes: "## New" and "## Fixed" sections in plain
   rider's language, then the whole of `packaging/release-notes.md` (the
   Download section) unchanged. Give them as a raw markdown block and as a
   file, with the title "VeloForge X.Y.Z" and tag `vX.Y.Z`.

The owner publishes the release on GitHub. That starts
`.github/workflows/release.yml`, which attaches five files: the Windows
`.zip`, the `.deb`, the Linux `.tar.gz`, the macOS `.dmg` (added last, on
its own) and `SHA256SUMS`. After "I published": wait about 8 minutes, then
check all five are attached to the release; if the `.dmg` is missing, check
the Release workflow run and look again a few minutes later.

## Where things are

- `src/app.rs`: the app's state, startup and command-line arguments, the
  frame loop, top bar, trainer events and ticking the ride; `src/app/`
  holds the rest of the app, a file per screen or part: `home_screen.rs`
  (Home; `postcard.rs` paints its picture of the route), `ride_screen.rs`
  (ride tab, dashboard), `workouts_screen.rs`, `calendar_screen.rs`,
  `progress_screen.rs`, `history_screen.rs` (`history_find.rs`: its search
  and filters), `devices_screen.rs`,
  `settings_ui.rs`, `hud.rs` (glass panels over the 3D view), `windows.rs`
  (welcome, dialogs), `recording.rs` (finishing, saving, checkpoints,
  import), `segments.rs` (segments, ghosts, pacer), `sync.rs`
  (intervals.icu, Strava, updates, phone remote, and closing while a ride
  is on its way), `widgets.rs` (shared interface pieces), `bench.rs`
  (`--bench`)
- `src/scenery.rs`: each scenery's settings (sky, water, land, fields,
  plants, random routes, simple view), one entry each
- `src/route.rs`: routes, GPX import and cleaning (`clean_track`)
- `src/gears.rs`: virtual shifting (the gears, and the power a cadence in
  a gear needs); `Ride::free_ride` in `src/ride.rs` turns it into ERG
- `src/zwift.rs`: Zwift Click messages (pure, tested); the Bluetooth side
  (`zwift_setup`, `ZwiftClick::greet`, `ClickLog`) is in `src/devices.rs`
- `src/routegen.rs`: random routes
- `src/gfx/terrain.rs`: land, road bed, placement of trees and objects,
  each kind of object (`OBJECTS`), terrain windows built off the UI thread
- `src/gfx/mod.rs`: the renderer (road ribbon, retaining walls, banners)
  Every shader program of every scenery is in one list there, `programs`:
  add a new shader part to it once. The test
  `every_scenery_has_the_parts_its_shaders_use` finds a part left out,
  which on a rider's screen would mean the simple 3D view. A tree's distant
  pictures are made only for the kinds the ride passes (`picture_trees`)
- `src/gfx/mountains.rs`: the mountain ranges the land rises into far from
  the roads, and their mesh beyond the distant land (no GL: the Model Lab
  builds it too). In Mountains they are pale rock towers (`dolomites`),
  drawn on a mesh whose corners keep their places on the map (`lattice`):
  one centred on the rider changes the shape of far peaks each time it is
  rebuilt
- `src/gfx/alpine.rs`: the Mountains scenery's models (larch, four
  kinds of house, hay hut, cows); `hamlets` and `herds` in `terrain.rs`
  place them. The houses' plaster, boards, logs, shingles, tiles and stone
  are patterns worked out in `OBJECT_FS` (`house_stuff`)
- `src/gfx/shaders.rs`, `mesh.rs`, `flora.rs`, `fields.rs`, `buildings.rs`,
  `lettering.rs`, `japanese.rs`: shaders and models (`japanese.rs`: the
  Japan scenery's trees, farmhouse, shrine gate, lantern and pagoda)
- `src/gfx/terrain/farmland.rs`: the farmland and hills scenery's
  countryside: its fields and crops (`farm_field` in `FARM`, `shaders.rs`,
  works them out the same way for the ground and the standing crops: change
  both together), hedges, poplar avenues, animals, windmills and villages;
  `src/gfx/countryside.rs` their models and the balloons,
  `src/gfx/village.rs` the houses, inn, oast houses and barns. Yards round
  buildings are land with a forest of -1, which keeps the crops off
- `src/gfx/coast.rs`, `riviera.rs`: the Coast scenery. `coast.rs` lays out
  its shore for the whole route (capes, islets, villages) and moves its
  boats; `riviera.rs` is its models (villas, street, palms, pines,
  lighthouse, sea stacks, arch, boats), their plaster, tiles, shutters and
  stone textured by `OBJECT_FS` (`MAT_COAST_PLASTER` and its kind in `mesh.rs`).
  Its villages are paved where the land's forest is below nought. Its great things are placed by
  `wonders.rs`, its roadside and villages by `coast_roadside` and
  `painted_villages` in `terrain.rs`; its rock, sand and surf are shader
  parts behind `u_beach` and `u_sea`, and its evening is `coast_look` in
  `mod.rs`. `cargo test --release print_coast -- --ignored --nocapture`
  lists where the villages, lighthouses and arches are
- `src/gfx/otherworld.rs`, `other_shaders.rs`, `wonders.rs`: the Otherworld
  scenery's models, shaders and the placing of its great things (rings over
  the road, islands, spires). Its shaders replace the shared ones of the
  same name only while it is ridden (`enter_world`, built the first time);
  the others get `#ifdef OTHERWORLD` parts. Its rings of light follow the
  pedals (`u_pulse`), so `VELOFORGE_STILL` pictures don't show them: use
  `--demo --km` (`--route halo` is its built-in route)
- `src/gfx/otherlife.rs`: more of Otherworld, placed along the road by
  `wonders.rs`: stone arches, willows of light, crystals, lake lilies and
  the drifting jellies. The arches, rings and willows are drawn after the
  water (`over_the_road`), so the lake never mirrors holes in their shape;
  `--bench` counts them under "water". Its flower drifts are `OTHER_BLOOM`
- `src/gfx/landmarks.rs`, `japan_shaders.rs`: the Japan scenery's great
  things, placed along the whole route (the gate in the lake, lanes of
  gates, cherry avenues, bamboo, castle, islands, boats, lanterns;
  `stretches` says which piece of road is which), and its shader parts
  (petals, blossom, flower beds, the volcano's snow). The shared shaders
  have `#ifdef JAPAN` parts, built the first time it is ridden, as
  Otherworld's are. What its lake mirrors is drawn upside down, small, each
  frame (`mirror_pass` in `src/gfx/mod.rs`)
- `src/gfx/lakeside.rs`: the Lakeside scenery's models (boathouses,
  jetties, boats, lilies, timber gates, lamps, lindens, willows, reeds and
  the lake's own autumn trees) and where they stand along the route;
  `lake_houses.rs`: its farmhouse, town house, barn and shed, and the
  castle on its island, their boards, stone and tiles drawn by
  `house_stuff` in `shaders.rs`. Its shaders are Japan's with `LAKESIDE`
  defined as well (autumn leaves for petals, turquoise water, wild flowers),
  and its lake mirrors the same way
- `src/gfx/figure.rs`: the rider and the race bike, textured models read from
  `assets/figures` and bent by bones on the graphics card (`FIGURE_VS`,
  `FIGURE_FS`), and the colours they are painted in; `src/gfx/body.rs` is
  the rider's skeleton (fingers too), `joints` in `mesh.rs` the pose, and
  `src/gfx/hands.rs` how the hands hold the bars (written by
  `tools/figures/grips.py`).
  The models are made by the Python scripts in `tools/figures` (see its
  README; it renders them in Blender too): change those, not the files
- Flicker (z-fighting): depth is floating point and reversed where the card
  can (`DeepDepth` in `src/gfx/mod.rs`), so layers stay apart kilometres
  off; macOS cannot, and keeps 24 bits. Shaders that read depth go through
  `DEPTH_OF`. Two surfaces in exactly the same place still flicker on any
  card: give both faces of a thin sheet a centimetre between them.
  `src/gfx/overlaps.rs` tests every model for it
- `src/gfx/preview.rs`: Settings' preview of your rider and bike on their
  own, under a studio light (`GpuWorld::draw_preview`)
- `src/window.rs`: on Linux, a Wayland window or an X11 one through
  XWayland (Automatic picks XWayland under NVIDIA render offload, where a
  Wayland window's frames are shown a refresh late: on the MX250, Low ran
  at 30.6 frames a second as a Wayland window, 58.5 through XWayland)
- `src/sound.rs`: the sound thread (beeps and the ride's sounds; it lets the
  sound card go when there is nothing to hear). `src/sound/mix.rs` makes the
  ride's sound a hundredth of a second at a time (wind, tyres, chain, freewheel, water,
  rain, Otherworld's hum), `calls.rs` the birds, bells and chimes,
  `output.rs` plays it (ALSA found as the app runs, waveOut, Audio Queues:
  no audio library to build with). Everything is worked out but some of the
  bike: `recorded.rs` plays the recorded chains, freewheels and tyres in
  `assets/sounds` (made by `tools/sounds/bike.py`).
  Who calls in each scenery, by day, sunset and night: `sounds` in
  `src/scenery.rs`. `src/app/ride_sound.rs` tells it about the ride.
  `VELOFORGE_SOUNDS=<dir> cargo test --release write_sounds -- --ignored`
  writes them all as `.wav` files to listen to
- `src/store.rs`: saved settings and data, a copy for each of the last
  seven days (`backups/`), and the lock (`open.lock`) that keeps a second
  window from saving over the first
- `src/upload.rs`: when a ride waiting for Strava or intervals.icu is sent
  (the ride itself is marked: `Summary::strava_waiting`, `icu_waiting`)
- `packaging/THIRD-PARTY.txt`: the licences of what the app is built from,
  written by `tools/licences.py`; run it after changing a dependency
  (`tests/licences.rs` fails until then)
- `packaging/`: installers and the release notes' Download section
