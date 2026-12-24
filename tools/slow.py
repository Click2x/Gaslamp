# SPDX-License-Identifier: GPL-3.0-or-later
"""Sums up the SLOW lines of a run (BB_SLOW=N): python tools/slow.py logs/draw5.txt [how many draws to list]"""
import collections, re, sys
f = collections.defaultdict(list)
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    m = re.match(r'SLOW  (\d+) made ([\d.]+) ms, with the card ([\d.]+) ms: (.*)', l)
    if m: f[int(m[1])].append((float(m[3]) - float(m[2]), float(m[2]), m[4]))
for k in sorted(f)[:6]: print(f'picture {k}: {len(f[k])} pieces, card {sum(x[0] for x in f[k]):.0f} ms, made {sum(x[1] for x in f[k]):.0f} ms')
if len(f) > 2:
    for x in sorted(f[sorted(f)[-2]], key=lambda x: -x[0] - x[1])[:int(sys.argv[2]) if len(sys.argv) > 2 else 10]: print(f'{x[0]:7.2f} {x[1]:7.2f}  {x[2]}')
