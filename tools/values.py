# SPDX-License-Identifier: GPL-3.0-or-later
"""How bright saved pictures are, and where: python tools/values.py in1.png in2.png ... . Prints most, mean and a coarse map (0 to 255)."""
import sys
import sheet

for f in sys.argv[1:]:
    w, h, rows = sheet.read(f)
    print(f, f'{w}x{h}', 'most', max(max(r) for r in rows), 'mean', round(sum(sum(r[:w * 3]) for r in rows) / (w * h * 3), 3))
    for y in range(h // 16, h, h // 8):
        print('  ', ' '.join(f'{max(max(rows[v][x * 3:(x + w // 12) * 3]) for v in range(y, y + 9)):3}' for x in range(0, w - w // 12 + 1, w // 12)))
