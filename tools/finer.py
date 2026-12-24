# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes finer pictures of the title's own, for the experiment in src/finer.rs.
python tools/finer.py list FOLDER                     what BB_TEXTURES_OUT=FOLDER kept
python tools/finer.py png FOLDER TO [HOW-MANY]        the colours of the largest ones as PNG, for a program that makes them finer
python tools/finer.py back FOLDER FINER TO [TIMES]    those, TIMES as wide as the title's (2), as BB_TEXTURES=TO takes them
Everything stays on this computer: these are the title's pictures. Needs numpy and Pillow."""
import io, pathlib, re, struct, sys
import numpy as np
from PIL import Image

# Vulkan's number of a form: its number in a DDS file (without the curve: the bytes are wanted as they are), whether it holds colours by the curve of sRGB, bytes for 4 x 4 points
FORMS = {131: (71, 0, 8), 132: (71, 1, 8), 133: (71, 0, 8), 134: (71, 1, 8), 135: (74, 0, 16), 136: (74, 1, 16), 137: (77, 0, 16), 138: (77, 1, 16), 139: (80, 0, 8), 141: (83, 0, 16), 145: (98, 0, 16), 146: (98, 1, 16)}

def named(f):
    s, w, h, form = re.fullmatch(r'([0-9a-f]{16})_(\d+)x(\d+)_(\d+)\.raw', f.name).groups()
    return s, int(w), int(h), int(form)
def dds(w, h, form, data):
    head = struct.pack('<4s7I44x', b'DDS ', 124, 0x81007, h, w, len(data), 1, 1) + struct.pack('<2I4s5I', 32, 4, b'DX10', 0, 0, 0, 0, 0) + struct.pack('<5I', 0x1000, 0, 0, 0, 0)
    return head + struct.pack('<5I', form, 3, 0, 1, 0) + data
def picture(f):
    s, w, h, form = named(f)
    return Image.open(io.BytesIO(dds(w, h, FORMS[form][0], f.read_bytes()))).convert('RGBA')
def all_of(folder): return sorted((f for f in pathlib.Path(folder).glob('*.raw')), key=lambda f: (-named(f)[1] * named(f)[2], f.name))
def light(a): return np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
def stored(a): return np.where(a <= 0.0031308, a * 12.92, 1.055 * np.maximum(a, 0) ** (1 / 2.4) - 0.055)
def levels(p):
    """All levels down to one point, each the mean of four of the one before, taken as light."""
    a = np.asarray(p, np.float32) / 255
    a = np.concatenate([light(a[..., :3]), a[..., 3:]], -1)
    out = []
    while True:
        b = np.concatenate([stored(a[..., :3]), a[..., 3:]], -1)
        out.append((np.clip(b, 0, 1) * 255 + 0.5).astype(np.uint8).tobytes())
        h, w = a.shape[:2]
        if w == h == 1: return out
        if h > 1: a = (a[0::2] + a[1::2]) / 2
        if w > 1: a = (a[:, 0::2] + a[:, 1::2]) / 2
def back(own, finer, times):
    """The finer colours, corrected until they become the title's own picture again when made as small as it (twice: back-projection,
    Irani and Peleg 1991). So its grain and its colours stay, and only what is finer than a point of it is new. Its own alpha, only made larger."""
    size = (own.width * times, own.height * times)
    plain = lambda v: Image.fromarray(np.clip(v, 0, 255).astype(np.uint8))
    was = np.asarray(own.convert('RGB'), np.float32)
    rgb = np.asarray(finer.convert('RGB').resize(size, Image.LANCZOS), np.float32)
    for _ in range(2):
        off = was - np.asarray(plain(rgb).resize(own.size, Image.BOX), np.float32)
        # what is missing, with a sign, made larger one colour after the other
        rgb = np.clip(rgb + np.dstack([np.asarray(Image.fromarray(off[..., k], 'F').resize(size, Image.BICUBIC)) for k in range(3)]), 0, 255)
    return Image.fromarray(np.dstack([rgb.astype(np.uint8), np.asarray(own.getchannel('A').resize(size, Image.BICUBIC))]), 'RGBA')

def main(a):
    if a[0] == 'list':
        import collections
        n = collections.Counter(named(f)[1:] for f in all_of(a[1]))
        for (w, h, form), k in sorted(n.items(), key=lambda x: -x[0][0] * x[0][1]): print(f'{k:4} of {w}x{h} form {form}{" colours" if FORMS.get(form, (0, 0))[1] else ""}')
    elif a[0] == 'png':
        to = pathlib.Path(a[2]); to.mkdir(parents=True, exist_ok=True)
        l = [f for f in all_of(a[1]) if FORMS.get(named(f)[3], (0, 0))[1]][:int(a[3]) if len(a) > 3 else None]
        for f in l: picture(f).convert('RGB').save(to / (named(f)[0] + '.png'))
        print(len(l), 'pictures')
    elif a[0] == 'back':
        to = pathlib.Path(a[3]); to.mkdir(parents=True, exist_ok=True); n = 0
        for f in all_of(a[1]):
            s = named(f)[0]; g = pathlib.Path(a[2]) / (s + '.png')
            if not g.exists(): continue
            p = back(picture(f), Image.open(g), int(a[4]) if len(a) > 4 else 2); l = levels(p)
            (to / (s + '.fine')).write_bytes(struct.pack('<3I', p.width, p.height, len(l)) + b''.join(l)); n += 1
        print(n, 'pictures')
if __name__ == '__main__': main(sys.argv[1:]) if len(sys.argv) > 2 else print(__doc__)
