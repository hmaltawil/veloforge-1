# The rider and race bike: how they are made

Python scripts that model the rider and the race bike, paint them, and
write `assets/figures` (see its README for the files and licences). The app
doesn't need any of this to build.

```bash
python3 -m venv /opt/figures && /opt/figures/bin/pip install -r tools/figures/requirements.txt
/opt/figures/bin/python tools/figures/bike.py  [--fast] [OUT_DIR]
/opt/figures/bin/python tools/figures/rider.py [--fast] [OUT_DIR]
/opt/figures/bin/python tools/figures/preview.py DIR OUT-%.png --view ride,ride3 --size 1100x740
```

`--fast` paints at a lower resolution, for looking. The rider takes a few
minutes at full quality; the first run fetches MakeHuman's files (CC0) into
`.cache`. `preview.py` renders a finished pair in Blender, in any of the
poses (`--pose steady|low|stand|sprint`), kit (`--kit`) and level of detail
(`--lod`).

- `shapes.py`: solids, tubes and sheets, as distance fields made into
  meshes, or swept.
- `brushes.py`: noise, edges and lettering (in the app's own font).
- `atlas.py`: unwraps the parts onto one texture, paints them, works out
  the shade in folds and corners, thins the far models, writes the files.
- `bike.py`: the race bike.
- `human.py`: MakeHuman's body as a lean racer, bent into the riding pose
  with its hands closed on the hoods.
- `rider.py`: the rider: skin, suit, helmet, glasses, shoes, socks, gloves.
- `grips.py`: how the hands hold the bars: lays the hand on the bar for each
  hold and closes its fingers round it, into `grips.json` (read by `rider.py`)
  and `src/gfx/hands.rs` (read by the app). Run it after changing the bars or
  the arms, then write `poses.json` and make the rider again.
- `poses.json`: the app's bones at rest and in a few poses, so that the
  models fit them. After changing the rest pose or the skeleton in
  `src/gfx/mesh.rs` or `body.rs`, write it again and make the rider again:
  `VELOFORGE_POSES=$PWD/tools/figures/poses.json cargo test --release write_poses -- --ignored`

Colours a rider chooses (jersey, helmet, frame...) are not in the textures:
a mask says how much of each of four slots shows at a point, and
`rider_slots` and `bike_slots` in `src/gfx/figure.rs` fill the slots.
