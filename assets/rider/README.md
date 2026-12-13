# The rider's body

`body.bin` is the rider's body and face: MakeHuman's base mesh, shaped as
a lean young man, with its skeleton's skin weights gathered onto the 17
bones VeloForge poses, the landmarks (hips, knees, shoulders, eyes...)
it is posed by, and the muscle detail of a skin's normal map at each
triangle corner. `src/gfx/body.rs` reads it, bends it into the riding pose
and paints the kit on; the shoes, gloves, helmet and sunglasses are
VeloForge's own.

Made by `tools/rider-body/make_rider.py` from the MakeHuman project's data
at commit `a8bc2d54ff0ac92e78ff71431b1023eda42bf482` of
https://github.com/makehumancommunity/makehuman (the base mesh
`3dobjs/base.obj`, the `macrodetails` and `proportions` targets, the
default skeleton and its weights). The muscle detail is sampled from
`skins/mindfront_aksel_skin/Aksel_Skin_NRM.png` in MakeHuman's "Skins 02"
asset pack (`skins02_cc0.zip`,
https://static.makehumancommunity.org/assets/assetpacks/skins02.html),
averaged down to 256 x 256; the script checks the zip's SHA-256.

## Licence

MakeHuman's assets (the base mesh, targets, skeleton and weights among
them) were released under CC0 1.0 Universal by the MakeHuman project in
September 2020: the project's `LICENSE.md`, section C, "The license for
the bundled assets" (full text in its `LICENSE.ASSETS.md`), and the note
at the top of each file. No attribution is required; this note records
where the body comes from. The Skins 02 pack is CC0 as well: its page
lists it as CC0, and the texture's notes mark it "PUBLIC DOMAIN
MAKEHUMAN.ORG".

## Format (little-endian)

    "VFRB", u32 version (2), u32 vertices n, u32 triangles t, u32 marks m
    n x f32[3]   positions, metres, standing on the ground (x forward, y up, z right)
    n x u8[4]    bones (body.rs numbering)
    n x u8[4]    weights, out of 255, summing to 255
    n x u8       part: 0 body, 1 right eyeball, 2 left eyeball
    t x u16[3]   triangles
    m x f32[3]   landmarks (see the M_* constants in body.rs)
    t x 3 x      for each triangle corner, in triangle order:
      u16[2]       texture u, v, out of 65535
      i8[2]        normal map x, y (tangent space, hundredths; z = sqrt(1 - x^2 - y^2))
