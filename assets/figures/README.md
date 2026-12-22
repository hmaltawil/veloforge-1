# The rider and the race bike

What `src/gfx/figure.rs` reads and draws. Made by the scripts in
`tools/figures` (nothing here is edited by hand):

- `bike.*` by `tools/figures/bike.py`: our own design, modelled and painted
  from nothing.
- `rider.*` by `tools/figures/rider.py`: MakeHuman's body, face, hands and
  skin (see below), shaped as a lean racer and bent into the riding pose;
  the suit, helmet, glasses, shoes, socks and gloves are our own.

Each is five files:

- `.bin`: the vertices and three index lists (near, middle, far), deflated;
  the format is `export` in `tools/figures/atlas.py` and `read_mesh` in
  `figure.rs`.
- `-colour.jpg`: colour, for what isn't painted in a chosen colour, and how
  dark the chosen ones are.
- `-normal.jpg`: the fine relief (x and y, as signed square roots).
- `-surface.jpg`: roughness, metalness, and the shade in folds and corners.
- `-mask.png`: how much of each of four chosen colours shows at a point.

## Making them again

See `tools/figures/README.md`.

## Licence

The bike and the clothes are VeloForge's own, with the rest of its code.

The body, its skeleton and skin weights are MakeHuman's, from commit
`a8bc2d54ff0ac92e78ff71431b1023eda42bf482` of
https://github.com/makehumancommunity/makehuman, released under CC0 1.0
Universal by the project in September 2020 (`LICENSE.md`, section C, and
`LICENSE.ASSETS.md`). The skin, brows and fine relief come from MakeHuman's
"Skins 02" pack (`skins02_cc0.zip`,
https://static.makehumancommunity.org/assets/assetpacks/skins02.html), CC0
as well; `human.py` checks the zip's SHA-256. No attribution is required;
this note records where they come from.
