# SPDX-License-Identifier: GPL-3.0-or-later
"""Counters for one picture in the room, from a run with BB_PACE: python tools/room.py logs/draw5.txt"""
import collections, re, sys
s, n, on = collections.Counter(), 0, False
rows = []
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    if 'sm24_eng' in l: on = True
    m = re.match(r'PACE  [\d.]+ s: picture \d+, (\d+) in a second', l)
    if m: k = int(m[1])
    if on and l.startswith('PACE  of it: '): rows.append((k, l[13:].strip()))
for k, l in rows[6:]:
    n += k
    for x in l.split(', '):
        a, _, b = x.rpartition(' '); s[a] += int(b)
for a, b in sorted(s.items(), key=lambda x: (x[0][:3] == 'us ', -x[1])): print(f'{b / n / (1000 if a[:3] == "us " else 1):9.2f} {"ms " + a[3:] if a[:3] == "us " else a}')
