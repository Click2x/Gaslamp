# SPDX-License-Identifier: GPL-3.0-or-later
"""One small overview of the pictures a run saved: python tools/sheet.py out.png in1.png in2.png ... ."""
import struct
import sys
import zlib


def read(path):
    b, p, d = open(path, 'rb').read(), 8, b''
    w, h = struct.unpack('>II', b[16:24])
    while p < len(b):
        n = struct.unpack('>I', b[p:p + 4])[0]
        if b[p + 4:p + 8] == b'IDAT':
            d += b[p + 8:p + 8 + n]
        p += n + 12
    r = zlib.decompress(d)
    return w, h, [r[y * (w * 3 + 1) + 1:(y + 1) * (w * 3 + 1)] for y in range(h)]


def small(path, wide):
    """At most `wide` points a side, by leaving points out."""
    w, h, rows = read(path)
    by = max(1, -(-max(w, h) // wide))
    out = []
    for y in range(0, h, by):
        r = bytearray(-(-w // by) * 3)
        for c in range(3):
            r[c::3] = rows[y][c::3 * by]
        out.append(bytes(r))
    return out


def part(name, d):
    return struct.pack('>I', len(d)) + name + d + struct.pack('>I', zlib.crc32(name + d))


def main(out, names):
    """Two in a row; from seven pictures on four in a row and smaller."""
    side = 2 if len(names) < 7 else 4
    s = [small(n, 640 if side == 2 else 400) for n in names]
    wide = max(len(x[0]) for x in s)
    rows = []
    for k in range(0, len(s), side):
        line = s[k:k + side]
        for y in range(max(map(len, line))):
            rows.append(b''.join((x[y] if y < len(x) else b'').ljust(wide, b'\0') + b'\x50' * 12 for x in line).ljust((wide + 12) * side, b'\0'))
        rows += [b'\x50' * ((wide + 12) * side)] * 4
    head = struct.pack('>IIBBBBB', len(rows[0]) // 3, len(rows), 8, 2, 0, 0, 0)
    open(out, 'wb').write(b'\x89PNG\r\n\x1a\n' + part(b'IHDR', head) + part(b'IDAT', zlib.compress(b''.join(b'\0' + r for r in rows))) + part(b'IEND', b''))


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:])
