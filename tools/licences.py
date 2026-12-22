#!/usr/bin/env python3
"""Write packaging/THIRD-PARTY.txt: the licences of everything VeloForge is
built from, which its downloads have to carry.

Run it after adding or updating a dependency (`cargo test` says when):

    python3 tools/licences.py

Where a library offers a choice of licences, the shorter one it carries the
text of is used (MIT before Apache 2.0, say). Texts that are the same for
several libraries are written once.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "packaging", "THIRD-PARTY.txt")
# What the downloads are built for (see .github/workflows/release.yml).
TARGETS = [
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
]
NAMES = ("license", "licence", "copying", "notice", "unlicense", "copyright", "ofl", "ufl")
MIT = """MIT License

{who}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""


def shipped():
    """Every library built into the program, on any of the systems."""
    found = {}
    for target in TARGETS:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target],
            cwd=ROOT, check=True, stdout=subprocess.PIPE,
        ).stdout
        meta = json.loads(out)
        packages = {p["id"]: p for p in meta["packages"]}
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        root = meta["resolve"]["root"]
        todo, seen = [root], set()
        while todo:
            at = todo.pop()
            if at in seen:
                continue
            seen.add(at)
            # Not what only builds or tests it.
            todo += [d["pkg"] for d in nodes[at]["deps"]
                     if any(k["kind"] is None for k in d["dep_kinds"])]
        found.update({i: packages[i] for i in seen if i != root})
    return sorted(found.values(), key=lambda p: (p["name"], p["version"]))


def files(folder):
    """The licence texts in a library's folder, {name: text}."""
    out = {}
    for here, _, names in os.walk(folder):
        if os.path.relpath(here, folder).count(os.sep) > 1:
            continue
        for name in names:
            low = name.lower()
            if low.startswith(NAMES) and not low.endswith((".rs", ".toml", ".py", ".html", ".ttf")):
                with open(os.path.join(here, name), encoding="utf-8", errors="replace") as f:
                    text = f.read().replace("\r\n", "\n").strip("\n")
                if len(text) > 200 or "copyright" in text.lower():
                    out[os.path.relpath(os.path.join(here, name), folder)] = text
    return out


def is_apache(text):
    return "Apache License" in text[:400] and "Version 2.0" in text[:400]


def texts(package, apache):
    """The texts to include for one library."""
    licence = package["license"] or ""
    found = files(os.path.dirname(package["manifest_path"]))
    choice = re.split(r"\s+OR\s+|\s*/\s*", licence)
    if len(choice) > 1 and " AND " not in licence:
        # Free to choose: leave out Apache's long text where there is another
        # (but keep a NOTICE).
        short = {n: t for n, t in found.items() if not is_apache(t)}
        kept = {n: t for n, t in short.items()
                if re.search(r"mit|zlib|isc|0bsd|bsd|unlicense|notice|copyright", n.lower())
                or "Permission is hereby granted" in t}
        if kept:
            return sorted(set(kept.values()))
        return [apache] if any("Apache" in c for c in choice) else sorted(set(found.values()))
    if found:
        return sorted(set(found.values()))
    if licence == "MIT":
        who = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"])
        return [MIT.format(who=f"Copyright (c) {who or 'the ' + package['name'] + ' authors'}")]
    if licence == "BSL-1.0":
        with open(os.path.join(ROOT, "tools", "BSL-1.0.txt"), encoding="utf-8") as f:
            return [f.read().strip("\n")]
    sys.exit(f"{package['name']} {package['version']} ({licence}) carries no licence text: "
             "find it and add it to tools/licences.py")


def main():
    packages = shipped()
    apache = next(t for p in packages for t in files(os.path.dirname(p["manifest_path"])).values()
                  if is_apache(t) and "END OF TERMS AND CONDITIONS" in t)
    # Which libraries each text is for (texts are the same if only their
    # spacing differs).
    groups = {}
    for p in packages:
        for text in texts(p, apache):
            key = "apache" if is_apache(text) else re.sub(r"\s+", " ", text)
            groups.setdefault(key, (text, []))[1].append(f"{p['name']} {p['version']}")
    with open(os.path.join(ROOT, "assets", "fonts", "LICENSE.txt"), encoding="utf-8") as f:
        inter = f.read().replace("\r\n", "\n").strip("\n")
    rule = "=" * 78
    out = [
        "VeloForge itself is under the MIT licence (see LICENSE).",
        "It is built from the libraries below, and draws its words in the Inter typeface.",
        "Its rider's body was made with MakeHuman, whose models are in the public domain (CC0).",
        "Some of its bike's sounds are recordings from Freesound, in the public domain too (CC0): 130367 by AngryAdam,",
        "160160 by unfa, 209206 by whirlproductions and 719482 by Rudmer_Rotteveel.",
        "",
        "Made by tools/licences.py; not to be edited by hand.",
        "",
        "LIBRARIES",
        "",
        *(f"{p['name']} {p['version']}: {p['license']}, {p['repository'] or 'https://crates.io/crates/' + p['name']}"
          for p in packages),
        "",
        rule, "Inter (typeface)", rule, "", inter, "",
    ]
    for text, names in groups.values():
        out += [rule, *wrap(names), rule, "", text, ""]
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(line.rstrip() for part in out for line in part.split("\n")) + "\n")
    print(f"{OUT}: {len(packages)} libraries, {len(groups)} texts, {os.path.getsize(OUT) // 1024} KB")


def wrap(names):
    lines = [""]
    for name in names:
        if lines[-1] and len(lines[-1]) + len(name) + 2 > 78:
            lines.append("")
        lines[-1] += (", " if lines[-1] else "") + name
    return lines


if __name__ == "__main__":
    main()
