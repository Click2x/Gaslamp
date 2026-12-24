# SPDX-License-Identifier: GPL-3.0-or-later
"""The same part of several pictures beside each other, however many points each has, to compare looks:
python tools/beside.py out.png LEFT TOP WIDTH HEIGHT in1.png in2.png ...   (the part in fractions of the picture, 0 to 1).
All are brought to the size of the part in the picture with the most points, by repeating points: nothing is made smoother."""
import pathlib
import struct
import sys
import zlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import sheet  # noqa: E402


def part(path, left, top, width, height):
    w, h, rows = sheet.read(path)
    x0, x1, y0, y1 = round(left * w), round((left + width) * w), round(top * h), round((top + height) * h)
    return [rows[y][3 * x0:3 * x1] for y in range(y0, y1)]


def fit(rows, w, h):
    n = len(rows[0]) // 3
    pick = [x * n // w for x in range(w)]
    out = []
    for y in range(h):
        r, to = rows[y * len(rows) // h], bytearray(3 * w)
        for c in range(3):
            line = r[c::3]
            to[c::3] = bytes(line[x] for x in pick)
        out.append(bytes(to))
    return out


def beside(paths, place):
    parts = [part(p, *place) for p in paths]
    w, h = max(len(p[0]) // 3 for p in parts), max(len(p) for p in parts)
    parts = [fit(p, w, h) for p in parts]
    gap = b'\x50' * 12
    return len(parts) * w + 4 * (len(parts) - 1), h, [gap.join(p[y] for p in parts) for y in range(h)]


def write(path, w, h, rows):
    def chunk(k, d):
        return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d))
    raw = b''.join(b'\0' + r for r in rows)
    pathlib.Path(path).write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw, 6)) + chunk(b'IEND', b''))


if __name__ == '__main__':
    if len(sys.argv) < 7:
        raise SystemExit(__doc__)
    write(sys.argv[1], *beside(sys.argv[6:], [float(v) for v in sys.argv[2:6]]))
