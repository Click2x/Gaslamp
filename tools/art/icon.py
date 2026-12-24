# SPDX-License-Identifier: GPL-3.0-or-later
"""Draws Gaslamp's icon, a street lamp in the fog: icon.py FOLDER -> gaslamp.png (1024) and gaslamp.ico. Needs Pillow; only for drawing, not for building."""
import sys, pathlib
from PIL import Image, ImageDraw, ImageFilter, ImageChops

S, N = 2, 1024  # drawn at twice the size
def at(*p): return [(x * S, y * S) for x, y in p]

def glow(x, y, r, color, power):
    """A round light that falls off softly."""
    g = Image.radial_gradient('L').resize((r * 2 * S,) * 2)
    g = g.point([int(255 * max(0, 1 - v / 181) ** power) for v in range(256)])
    out = Image.new('RGB', (N * S,) * 2)
    out.paste(Image.new('RGB', g.size, color), ((x - r) * S, (y - r) * S), g)
    return out

def draw(small=False):
    k = N * S
    # night: blue above, nearly black below
    back = Image.new('RGB', (1, 256)); back.putdata([(int(30 - 20 * t / 255), int(42 - 28 * t / 255), int(66 - 40 * t / 255)) for t in range(256)])
    pic = back.resize((k, k))
    for g in (glow(512, 430, 760, (190, 96, 28), 1.5), glow(512, 430, 380, (255, 168, 66), 1.6)): pic = ImageChops.add(pic, g)
    d = ImageDraw.Draw(pic); iron, rim = (13, 15, 21), (92, 62, 38)
    w = 1.35 if small else 1
    # post and foot of the lamp
    d.polygon(at((512 - 26 * w, 690), (512 + 26 * w, 690), (512 + 34 * w, 1024), (512 - 34 * w, 1024)), iron)
    d.rounded_rectangle(at((428, 704), (596, 736)), 14 * S, iron)
    # glass: wide above, narrow below
    glass = at((322, 292), (702, 292), (618, 660), (406, 660))
    lit = Image.new('RGB', (k, k), (214, 120, 34)); lit = ImageChops.add(lit, glow(512, 520, 300, (120, 118, 90), 1.0))
    m = Image.new('L', (k, k)); ImageDraw.Draw(m).polygon(glass, 255); pic.paste(lit, (0, 0), m)
    # the flame
    f = Image.new('L', (k, k)); fd = ImageDraw.Draw(f)
    fd.ellipse(at((452, 460), (572, 622)), 255); fd.polygon(at((512, 338), (566, 500), (458, 500)), 255)
    f = f.filter(ImageFilter.GaussianBlur(9 * S)).point(lambda v: min(255, max(0, (v - 90) * 4)))
    pic.paste((255, 244, 206), (0, 0), f)
    d = ImageDraw.Draw(pic)
    # irons of the frame
    t = int(26 * w) * S
    for a, b in (((322, 292), (406, 660)), ((702, 292), (618, 660))): d.line(at(a, b), iron, t)
    if not small:
        for a, b in (((448, 292), (470, 660)), ((576, 292), (554, 660))): d.line(at(a, b), iron, 11 * S)
    d.rounded_rectangle(at((376, 648), (648, 692)), 12 * S, iron)
    # roof, chimney, tip
    d.polygon(at((262, 300), (762, 300), (640, 176), (384, 176)), iron)
    d.rounded_rectangle(at((246, 284), (778, 322)), 14 * S, iron)
    d.polygon(at((432, 180), (592, 180), (560, 112), (464, 112)), iron)
    d.ellipse(at((486, 60), (538, 112)), iron); d.rectangle(at((502, 100), (522, 120)), iron)
    d.line(at((262, 322), (762, 322)), rim, 5 * S)
    # rounded corners
    m = Image.new('L', (k, k)); ImageDraw.Draw(m).rounded_rectangle((0, 0, k - 1, k - 1), 210 * S, 255); pic.putalpha(m)
    return pic.resize((N, N), Image.LANCZOS)

if __name__ == '__main__':
    to = pathlib.Path(sys.argv[1]); big, small = draw(), draw(True)
    big.save(to / 'gaslamp.png')
    sizes = [16, 24, 32, 48, 64, 128, 256]
    all_ = [(small if s < 64 else big).resize((s, s), Image.LANCZOS) for s in sizes]
    all_[-1].save(to / 'gaslamp.ico', append_images=all_[:-1], sizes=[(s, s) for s in sizes])
