"""Writes assets/town/README.md (names, sizes, notes from the docstrings)."""
import inspect
import os
import sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build  # noqa: E402
from kit import glb  # noqa: E402

build.load_all()
L = ["# Town dressing", "", "Same file format, materials and swatches as assets/objects (loader folder name: `town`). Origin: centre of the footprint, base at y = 0, front = +z;",
     "wall things have their back at the smallest z (awning) or smallest x (shop signs: they stick out from a wall at x = -0.4, both faces are painted; the node `sign` can swing about x).",
     "Swatches that fit `paint:body` (cars, bike): white, mint, black, red, blue, coral, cream; awning: sage, rust, navy, cream, charcoal.", "", "| id | size x, y, z (m) | triangles LOD0 / LOD1 | notes |", "|---|---|---|---|"]
for n, r in build.REG.items():
    if r["folder"] != "town":
        continue
    d = glb.read(build.path(n))
    V = np.concatenate([q["pos"] for p in d["parts"].values() for q in p["lods"][0].values()])
    s = V.max(0) - V.min(0)
    t = d["extras"]["tris"]
    doc = " ".join((inspect.getdoc(r["fn"]) or "").split())
    L.append(f"| {n} | {s[0]:.2f}, {s[1]:.2f}, {s[2]:.2f} | {t[0]} / {t[1]} | {doc} |")
L += ["", "Garden crops are items: `assets/items/crop_<carrot|cabbage|tomato|pumpkin>_<1|2|3>.glb` and `crop_weeds.glb` cover a whole garden_bed; put them on its `plant` surface point (rot follows the bed)."]
open(build.ROOT + "/assets/town/README.md", "w").write("\n".join(L) + "\n")
