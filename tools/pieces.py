# SPDX-License-Identifier: GPL-3.0-or-later
"""Which programs cost most in a run with BB_SLOW: python tools/pieces.py logs/draw5.txt [how many]"""
import collections, re, sys
f = collections.defaultdict(lambda: [0, 0.0, 0.0]); n = set()
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    m = re.match(r'SLOW  (\d+) made ([\d.]+) ms, with the card ([\d.]+) ms: (\w+) (.*) pixel (\w+) vertex (\w+) compute (\w+)', l)
    if not m: continue
    n.add(m[1]); e = f[f'compute {m[8]}' if m[4] == 'Dispatch' else f'pixel {m[6]}']
    e[0] += 1; e[1] += float(m[2]); e[2] += float(m[3]) - float(m[2])
print(len(n), 'pictures; made', round(sum(e[1] for e in f.values())), 'ms, card', round(sum(e[2] for e in f.values())), 'ms')
for k, e in sorted(f.items(), key=lambda x: -x[1][1] - x[1][2])[:int(sys.argv[2]) if len(sys.argv) > 2 else 20]: print(f'{k:22} {e[0]:6} times, made {e[1]:7.1f} ms, card {e[2]:7.1f} ms')
