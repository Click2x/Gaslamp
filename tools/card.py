# SPDX-License-Identifier: GPL-3.0-or-later
"""What the card itself spends its time on, in a run with BB_CARD: python tools/card.py logs/draw5.txt [how many]"""
import collections, re, sys
sums, by, frames = collections.Counter(), collections.defaultdict(lambda: [0, 0.0]), set()
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    m = re.match(r'CARD  ([\d.]+) us: (.*)', l)
    if not m: continue
    us, what = float(m[1]), m[2]
    k = re.match(r'(\d+) (compute \w+|pixel (\w+) vertex \w+ (target \w+ size \w+ depth \w+))', what)
    if k: frames.add(k[1])
    name = 'nothing to do' if not k and 'nothing' in what else what if not k else k[2].split(' vertex')[0]
    sums['idle' if name == 'nothing to do' else 'work'] += us
    for n in {name} | ({k[4]} if k and k[4] else set()): by[n][0] += 1; by[n][1] += us
n = max(len(frames), 1)
print(f"{n} pictures; per picture the card works {sums['work'] / n / 1000:.1f} ms, has nothing to do {sums['idle'] / n / 1000:.1f} ms")
for k, (c, us) in sorted(by.items(), key=lambda x: -x[1][1])[:int(sys.argv[2]) if len(sys.argv) > 2 else 30]: print(f'{us / n / 1000:8.2f} ms {c / n:7.0f} times  {k}')
