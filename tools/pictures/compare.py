#!/usr/bin/env python3
"""Compare two folders of pictures taken with `veloforge --pictures` and
write one page showing what looks different, the most changed first.

    python3 tools/pictures/compare.py before/ after/ report.html

Needs Pillow. Prints a summary, and with --markdown FILE adds it to that
file (GitHub's summary of a run). Finishes with 0 whatever it finds: a
picture that looks different is for a person to judge.
"""
import argparse
import base64
import html
import io
import os
import sys

from PIL import Image, ImageChops, ImageFilter

# A pixel this far off (of 255, in its most changed colour) can be seen.
SEEN = 24
# One this far off or less is a graphics card's rounding, not a change.
ROUNDING = 2
# A picture looks different when this share of it can be seen to have
# changed, or this share of any one block (a small thing in one place).
SHARE = 0.003
BLOCK = 16
BLOCK_SHARE = 0.5

DIFFERENT, SLIGHT, SAME, NEW, GONE = "different", "slight", "same", "new", "gone"


class Compared:
    """One picture before and after: what kind of change, and how much."""

    def __init__(self, name, before, after):
        self.name = name
        self.before = before
        self.after = after
        self.share = 0.0
        self.where = None
        if before is None or after is None:
            self.kind = NEW if before is None else GONE
            return
        if before.size != after.size:
            self.kind, self.share = DIFFERENT, 1.0
            return
        r, g, b = ImageChops.difference(before, after).split()
        most = ImageChops.lighter(ImageChops.lighter(r, g), b)
        if most.getextrema()[1] <= ROUNDING:
            self.kind = SAME
            return
        seen = most.point(lambda v: 255 if v > SEEN else 0)
        self.share = seen.histogram()[255] / (seen.width * seen.height)
        in_a_block = seen.reduce(BLOCK).getextrema()[1] / 255
        big = self.share >= SHARE or in_a_block >= BLOCK_SHARE
        self.kind = DIFFERENT if big else SLIGHT
        # The picture dimmed, with what changed lit up.
        lit = most.point(lambda v: 0 if v <= ROUNDING else min(255, 70 + v * 4))
        lit = lit.filter(ImageFilter.MaxFilter(3))
        dim = after.convert("L").point(lambda v: v // 4).convert("RGB")
        self.where = Image.composite(Image.new("RGB", after.size, (255, 70, 40)), dim, lit)


def load(folder):
    """The pictures in `folder`, by name."""
    if not os.path.isdir(folder):
        return {}
    out = {}
    for f in sorted(os.listdir(folder)):
        if f.endswith(".png"):
            with Image.open(os.path.join(folder, f)) as im:
                out[f[:-4]] = im.convert("RGB")
    return out


def compare(before, after):
    """Every picture compared, the most changed first."""
    names = sorted(set(before) | set(after))
    all_ = [Compared(n, before.get(n), after.get(n)) for n in names]
    order = [DIFFERENT, NEW, GONE, SLIGHT, SAME]
    return sorted(all_, key=lambda c: (order.index(c.kind), -c.share, c.name))


def title(name):
    """`sakura-lake-03.2km-day` as people would write it."""
    route, km, what = name.rsplit("-", 2)
    return f"{route.replace('-', ' ').capitalize()}, {float(km[:-2]):g} km, {what}"


def percent(share):
    return "under 0.1%" if share < 0.001 else f"{share * 100:.1f}%"


def summary(found, had_before):
    """What was found, in a line or two, and a line for each that changed."""
    count = {k: sum(c.kind == k for c in found) for k in (DIFFERENT, SLIGHT, SAME, NEW, GONE)}
    if not had_before:
        return f"{len(found)} pictures taken. There are none from before to compare them with.", []
    if count[SAME] == len(found):
        return f"All {len(found)} pictures are the same as before.", []
    words = {
        DIFFERENT: ("looks different", "look different"),
        SLIGHT: ("changed slightly", "changed slightly"),
        NEW: ("is new", "are new"),
        GONE: ("is gone", "are gone"),
        SAME: ("is the same", "are the same"),
    }
    parts = [f"{n} {words[k][n > 1]}" for k, n in count.items() if n]
    lines = []
    for c in found:
        if c.kind == DIFFERENT:
            lines.append(f"{title(c.name)}: {percent(c.share)} of the picture")
        elif c.kind in (NEW, GONE):
            lines.append(f"{title(c.name)}: {c.kind}")
    return f"Of {len(found)} pictures, " + ", ".join(parts) + ".", lines


def data(im, width=None, quality=88):
    """`im` as an address a page can hold in itself."""
    if width:
        im = im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)
    raw = io.BytesIO()
    im.save(raw, "JPEG", quality=quality)
    return "data:image/jpeg;base64," + base64.b64encode(raw.getvalue()).decode()


STYLE = """
:root{color-scheme:light dark;--line:#8883;--dim:#888}
body{font:16px/1.5 system-ui,sans-serif;margin:0 auto;max-width:1500px;padding:24px}
h1{font-size:26px;margin:0 0 4px}h2{font-size:20px;margin:36px 0 8px}
p{margin:4px 0;max-width:70ch}.dim{color:var(--dim)}
article{border-top:1px solid var(--line);padding:16px 0}
h3{font-size:16px;margin:0 0 8px}h3 span{font-weight:400;color:var(--dim)}
.pair{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,440px),1fr));gap:12px}
figure{margin:0}figure img{display:block;width:100%;border-radius:6px}
figcaption{color:var(--dim);font-size:14px;margin-top:4px}
.flip{position:relative;cursor:pointer;outline-offset:3px}
.flip .was{position:absolute;inset:0;opacity:0}
.flip:hover .was,.flip:focus .was{opacity:1}
.all{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:12px}
"""


def shown(c):
    """One changed picture on the page."""
    e = html.escape
    note = {NEW: "new", GONE: "gone"}.get(c.kind) or f"{percent(c.share)} changed"
    out = [f"<article><h3>{e(title(c.name))} <span>{note}</span></h3><div class=pair>"]
    if c.before and c.after:
        out.append(
            f"<figure><div class=flip tabindex=0><img alt='After' src='{data(c.after)}'>"
            f"<img class=was alt='Before' src='{data(c.before)}'></div>"
            "<figcaption>After. Point at it or tap it to see before.</figcaption></figure>"
        )
    else:
        out.append(f"<figure><img alt='' src='{data(c.after or c.before)}'></figure>")
    if c.where:
        out.append(
            f"<figure><img alt='What changed' src='{data(c.where, quality=75)}'>"
            "<figcaption>What changed, in red.</figcaption></figure>"
        )
    return "".join(out) + "</div></article>"


def page(found, had_before, about):
    line, _ = summary(found, had_before)
    out = [
        "<!DOCTYPE html><html lang=en><meta charset=utf-8>"
        "<meta name=viewport content='width=device-width,initial-scale=1'>"
        f"<title>VeloForge scenery pictures</title><style>{STYLE}</style>"
        f"<h1>VeloForge scenery pictures</h1><p>{html.escape(line)}</p>"
    ]
    if about:
        out.append(f"<p class=dim>{html.escape(about)}</p>")
    if had_before:
        for kinds, head in [
            ((DIFFERENT,), "Looks different"),
            ((NEW, GONE), "New and gone"),
            ((SLIGHT,), "Changed slightly"),
        ]:
            some = [c for c in found if c.kind in kinds]
            if some:
                out.append(f"<h2>{head}</h2>" + "".join(map(shown, some)))
    rest = [c for c in found if c.after and (c.kind == SAME or not had_before)]
    if rest:
        out.append(f"<h2>{'The same' if had_before else 'All of them'}</h2><div class=all>")
        for c in sorted(rest, key=lambda c: c.name):
            out.append(
                f"<figure><img alt='' loading=lazy src='{data(c.after, 460, 80)}'>"
                f"<figcaption>{html.escape(title(c.name))}</figcaption></figure>"
            )
        out.append("</div>")
    return "".join(out)


def main():
    p = argparse.ArgumentParser(description="Compare two folders of scenery pictures.")
    p.add_argument("before")
    p.add_argument("after")
    p.add_argument("report")
    p.add_argument("--about", default="", help="a line for the page, e.g. the two versions")
    p.add_argument("--markdown", help="add the summary to this file")
    a = p.parse_args()
    before, after = load(a.before), load(a.after)
    if not after:
        sys.exit(f"No pictures in {a.after}")
    found = compare(before, after)
    with open(a.report, "w", encoding="utf-8") as f:
        f.write(page(found, bool(before), a.about))
    line, lines = summary(found, bool(before))
    print(line)
    for s in lines:
        print(f"  {s}")
    if a.markdown:
        with open(a.markdown, "a", encoding="utf-8") as f:
            f.write(f"### Scenery pictures\n\n{line}\n\n")
            f.writelines(f"- {s}\n" for s in lines)
            f.write("\n")


if __name__ == "__main__":
    main()
