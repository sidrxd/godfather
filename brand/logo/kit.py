"""GODFATHER logo kit: the Seal symbol, its small-size cut, the 45-degree wordmark and every lockup/colour file.

Usage: python kit.py <out-dir> [chamfer-ratio]
"""
import math
import sys
from pathlib import Path

OUT = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)
RATIO = float(sys.argv[2]) if len(sys.argv) > 2 else 2 - math.sqrt(2)   # regular octagon

GRAPHITE = "#1C1E21"   # launcher faceplate (--g3)
YELLOW = "#F2C94C"     # launcher PLAY key (--accent)
KEY_INK = "#1B1607"    # legend on the yellow key (--accent-ink)
INK = "#ECE9E2"        # launcher print (--ink)
WHITE = "#FFFFFF"


def f(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def area(p):
    return sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p))) / 2


def oriented(p, solid=True):
    """Solids clockwise on screen (positive area with y down), holes the other way."""
    return p if (area(p) > 0) == solid else p[::-1]


def poly(p):
    return "M" + " L".join(f"{f(x)} {f(y)}" for x, y in p) + " Z"


def meet(p, d, q, e):
    den = d[0] * e[1] - d[1] * e[0]
    if abs(den) < 1e-9:
        return p
    t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / den
    return (p[0] + d[0] * t, p[1] + d[1] * t)


def _segs(pts, closed):
    pairs = list(zip(pts, pts[1:] + ([pts[0]] if closed else [])))
    out = []
    for a, b in pairs:
        dx, dy = b[0] - a[0], b[1] - a[1]
        L = math.hypot(dx, dy)
        out.append((a, b, (dx / L, dy / L), (-dy / L, dx / L)))
    return out


def half_for(d, halves):
    """Stroke half-width by direction: thinner horizontals (optical correction)."""
    if abs(d[1]) < 1e-9:
        return halves[0]
    if abs(d[0]) < 1e-9:
        return halves[1]
    return halves[2]


def stroke_open(pts, halves):
    segs = _segs(pts, False)

    def side(sign):
        out = []
        for i, (a, b, d, n) in enumerate(segs):
            h = half_for(d, halves)
            pa = (a[0] + sign * h * n[0], a[1] + sign * h * n[1])
            if i == 0:
                out.append(pa)
            if i + 1 < len(segs):
                a2, _, d2, n2 = segs[i + 1]
                h2 = half_for(d2, halves)
                out.append(meet(pa, d, (a2[0] + sign * h2 * n2[0], a2[1] + sign * h2 * n2[1]), d2))
            else:
                out.append((b[0] + sign * h * n[0], b[1] + sign * h * n[1]))
        return out

    return oriented(side(1) + side(-1)[::-1])


def stroke_closed(pts, halves):
    segs = _segs(pts, True)

    def side(sign):
        lines = []
        for a, b, d, n in segs:
            h = half_for(d, halves)
            lines.append(((a[0] + sign * h * n[0], a[1] + sign * h * n[1]), d))
        return [meet(lines[i - 1][0], lines[i - 1][1], lines[i][0], lines[i][1]) for i in range(len(lines))]

    a, b = side(1), side(-1)
    outer, inner = (a, b) if abs(area(a)) > abs(area(b)) else (b, a)
    return [oriented(outer), oriented(inner, solid=False)]


def chamfered(cx, cy, half, cut):
    """Clockwise chamfered square (a regular octagon when cut = half * (2 - sqrt 2))."""
    h, c = half, cut
    return [(cx - h + c, cy - h), (cx + h - c, cy - h), (cx + h, cy - h + c), (cx + h, cy + h - c),
            (cx + h - c, cy + h), (cx - h + c, cy + h), (cx - h, cy + h - c), (cx - h, cy - h + c)]


def g_centerline(cx, cy, hx, hy, cut, bar_y, bar_end):
    """The G: starts mid-way along the upper-right chamfer, runs anticlockwise, ends in the bar."""
    return [(cx + hx - cut / 2, cy - hy + cut / 2), (cx + hx - cut, cy - hy), (cx - hx + cut, cy - hy),
            (cx - hx, cy - hy + cut), (cx - hx, cy + hy - cut), (cx - hx + cut, cy + hy),
            (cx + hx - cut, cy + hy), (cx + hx, cy + hy - cut), (cx + hx, cy + bar_y), (cx + bar_end, cy + bar_y)]


# ---------------------------------------------------------------------------
# The Seal
# ---------------------------------------------------------------------------
def seal(small=False, cx=128.0, cy=128.0, outer=108.0):
    g, w, bar_end = (56.0, 36.0, 8.0) if small else (58.0, 28.0, -2.0)
    frame = oriented(chamfered(cx, cy, outer, outer * RATIO))
    gpoly = stroke_open(g_centerline(cx, cy, g, g, g * RATIO, 0.0, bar_end), (w / 2, w / 2, w / 2))
    return frame, oriented(gpoly, solid=False)


# ---------------------------------------------------------------------------
# Wordmark: cap height 100; verticals 20, horizontals 18, diagonals 19.
# Every corner of a round letter is a 45-degree chamfer, like the seal.
# ---------------------------------------------------------------------------
HV = (9.0, 10.0, 9.5)
CC = 24.0   # chamfer on the centre line of O, G, D


def glyph(ch):
    T, B, M = 9.0, 91.0, 50.0
    if ch == "O":
        W = 116.0
        return W, stroke_closed([(10 + CC, T), (W - 10 - CC, T), (W - 10, T + CC), (W - 10, B - CC),
                                 (W - 10 - CC, B), (10 + CC, B), (10, B - CC), (10, T + CC)], HV)
    if ch == "G":
        W = 116.0
        hx, hy = (W - 20) / 2, (B - T) / 2
        return W, [stroke_open(g_centerline(W / 2, M, hx, hy, CC, 0.0, 6.0), HV)]
    if ch == "D":
        W = 108.0
        return W, stroke_closed([(10, T), (W - 10 - CC, T), (W - 10, T + CC), (W - 10, B - CC),
                                 (W - 10 - CC, B), (10, B)], HV)
    if ch == "F":
        W = 84.0
        return W, [stroke_open([(W, T), (10, T), (10, 100)], HV), stroke_open([(10, M), (W - 8, M)], HV)]
    if ch == "E":
        W = 86.0
        return W, [stroke_open([(W, T), (10, T), (10, B), (W, B)], HV), stroke_open([(10, M), (W - 6, M)], HV)]
    if ch == "T":
        W = 96.0
        return W, [stroke_open([(0, T), (W, T)], HV), stroke_open([(W / 2, T), (W / 2, 100)], HV)]
    if ch == "H":
        W = 104.0
        return W, [stroke_open([(10, 0), (10, 100)], HV), stroke_open([(W - 10, 0), (W - 10, 100)], HV),
                   stroke_open([(10, M), (W - 10, M)], HV)]
    if ch == "A":
        k = math.tan(math.radians(30))          # legs at 60 degrees
        th = 2 * HV[2] / math.sin(math.radians(60))
        xr0 = 100 * k + th
        W = xr0 + 100 * k
        xl = lambda y: k * (100 - y)
        xr = lambda y: xr0 + k * y
        y_apex = (100 * k + 2 * th - xr0) / (2 * k)   # where the inner edges meet
        b0, b1 = 59.0, 77.0
        outer = [(xl(0), 0), (xr0, 0), (W, 100), (W - th, 100), (xr(b1) - th, b1), (xl(b1) + th, b1),
                 (th, 100), (0, 100)]
        hole = [(xl(b0) + th, b0), (xl(y_apex) + th, y_apex), (xr(b0) - th, b0)]
        return W, [oriented(outer), oriented(hole, solid=False)]
    if ch == "R":
        W, Wb, cr, BB = 112.0, 102.0, 16.0, 55.0
        bowl = stroke_closed([(10, T), (Wb - 10 - cr, T), (Wb - 10, T + cr), (Wb - 10, BB - cr),
                              (Wb - 10 - cr, BB), (10, BB)], HV)
        stem = stroke_open([(10, T), (10, 100)], HV)
        th = 2 * HV[2] / math.sin(math.radians(45))
        leg = oriented([(W - 50 - th, 50), (W - 50, 50), (W, 100), (W - th, 100)])
        return W, bowl + [stem, leg]
    raise KeyError(ch)


GAPS = {"GO": 12, "OD": 14, "DF": 18, "FA": -16, "AT": -24, "TH": 6, "HE": 18, "ER": 18}


def wordmark(scale=1.0, ox=0.0, oy=0.0, word="GODFATHER"):
    x, polys = 0.0, []
    for i, ch in enumerate(word):
        W, ps = glyph(ch)
        polys += [[((px + x) * scale + ox, py * scale + oy) for px, py in p] for p in ps]
        if i + 1 < len(word):
            x += W + GAPS[ch + word[i + 1]]
    return polys, (x + glyph(word[-1])[0]) * scale


def path(polys, fill, rule="nonzero", ident=None):
    i = f' id="{ident}"' if ident else ""
    return f'  <path{i} fill="{fill}" fill-rule="{rule}" d="{" ".join(poly(p) for p in polys)}"/>'


def svg(w, h, title, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {f(w)} {f(h)}" width="{f(w)}" '
            f'height="{f(h)}" role="img" aria-labelledby="title">\n  <title id="title">{title}</title>\n'
            + "\n".join(body) + "\n</svg>\n")


def write(name, text):
    (OUT / name).write_text(text, encoding="utf-8")


def symbol_layers(style, small=False, s=1.0, ox=0.0, oy=0.0):
    frame, gp = seal(small)
    tr = lambda p: [(x * s + ox, y * s + oy) for x, y in p]
    frame, gp = tr(frame), tr(gp)
    if style == "key":        # yellow seal, dark G: the launcher's PLAY key
        return [path([frame, gp], YELLOW, ident="seal"), path([oriented(gp)], KEY_INK, ident="g")]
    color = {"graphite": GRAPHITE, "yellow": YELLOW, "white": WHITE, "black": "#000000"}[style]
    return [path([frame, gp], color, ident="seal")]


# symbols
for small in (False, True):
    sfx = "-small" if small else ""
    for style in ("key", "graphite", "yellow", "white"):
        name = f"godfather-symbol{sfx}-{style}.svg" if style != "graphite" else f"godfather-symbol{sfx}.svg"
        write(name, svg(256, 256, "GODFATHER logo", symbol_layers(style, small)))

# wordmark alone
wpolys, ww = wordmark(1.0, 0, 0)
for style, color in (("graphite", GRAPHITE), ("ink", INK), ("white", WHITE)):
    nm = "godfather-wordmark.svg" if style == "graphite" else f"godfather-wordmark-{style}.svg"
    write(nm, svg(math.ceil(ww), 100, "GODFATHER", [path(wpolys, color, ident="wordmark")]))

# horizontal lockup: seal 216 tall (in a 256 box), cap height 96, gap = 0.5 cap
CAP_H, GAP_H = 96.0, 48.0
x0 = 236 + GAP_H
wp, wwid = wordmark(CAP_H / 100, x0, 128 - CAP_H / 2)
HW = math.ceil(x0 + wwid + 20)
# stacked lockup: seal 216, gap 44, cap 64, all centred
CAP_S, GAP_S = 64.0, 44.0
_, sw = wordmark(CAP_S / 100)
SW = math.ceil(max(sw, 216) + 40)
SH = math.ceil(20 + 216 + GAP_S + CAP_S + 20)
sx = (SW - 256) / 2
sp, _ = wordmark(CAP_S / 100, (SW - sw) / 2, 20 + 216 + GAP_S)

for style, sym, wcol in (("", "graphite", GRAPHITE), ("-key", "key", GRAPHITE), ("-dark", "key", INK),
                         ("-white", "white", WHITE), ("-yellow", "yellow", INK)):
    write(f"godfather-horizontal{style}.svg",
          svg(HW, 256, "GODFATHER logo", ['  <g id="symbol">', *symbol_layers(sym), "  </g>",
                                          path(wp, wcol, ident="wordmark")]))
    write(f"godfather-stacked{style}.svg",
          svg(SW, SH, "GODFATHER logo", ['  <g id="symbol">', *symbol_layers(sym, False, 1.0, sx, 0), "  </g>",
                                         path(sp, wcol, ident="wordmark")]))

print(f"ratio {RATIO:.3f}; wrote {len(list(OUT.glob('*.svg')))} svg files; horizontal {HW}x256, stacked {SW}x{SH}")
