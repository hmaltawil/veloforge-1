# Pictures of every scenery, before and after

Tests can't see. The Coast's paving once turned up under Japan's cherry
trees with every test passing, and only a picture showed it. This takes the
same pictures of every scenery with two versions of the app and makes a page
of what looks different.

```bash
tools/pictures/check.sh                  # your changes against where the branch left main
tools/pictures/check.sh --route sakura   # only along one route: a minute or two
tools/pictures/check.sh v1.22.0          # against another version (one that can take pictures)
```

It builds both versions, takes their pictures and writes
`target/pictures/report.html`: what looks different first, the most changed
at the top, with each picture before and after and what changed in red.
It needs Python's Pillow, and Xvfb where there is no screen. While it
runs, leave the app's window open; it closes by itself.

On GitHub it runs for every pull request that changes the 3D world ("Scenery
pictures", on Linux only, beside the tests), the sceneries shared out over
six machines (`--share 2/6` takes the second share of six). The run's
summary lists what looks different and links to the page. It fails only when
the detailed 3D view does, for riders would then get the simple one. A
picture that changed is not a failure: look at the page, and see whether it
is what the change was meant to do.

## What is pictured

`veloforge --pictures <folder>` takes them (`src/app/pictures.rs`): one
built-in route of each scenery, every 1.5 km by day, every fourth spot at
sunset and at night too, and one in the rain, on High, as the usual rider.
A new scenery is pictured as soon as it has a built-in route.

Two runs of one version on one computer give the same pictures to the last
pixel, so anything on the page was changed by the code: the 3D world's clock
stands still, the rider holds one pose, each spot starts afresh, and a
picture is kept only once the land, trees and rider built in the background
are there and three frames in a row are the same. Different graphics cards
draw slightly differently: compare pictures from one computer.

What moves is therefore not checked: flicker, z-fighting that comes and goes
as you ride, and things appearing late. Neither are the settings below High,
nor the numbers and panels over the view.
