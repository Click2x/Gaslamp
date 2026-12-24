# SPDX-License-Identifier: GPL-3.0-or-later
"""How evenly pictures went into the window, at the measured part of each stop: python tools/even.py logs/tour/DATE [...]
Counts from when we gave them to Windows, not from when the screen lit up: what happens after that nobody tells us."""
import collections
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import tour  # noqa: E402


def read(log, start):
    """(seconds, the title's pictures, the counters) added up over the whole seconds that began after picture `start`."""
    n, own, all_, on = 0, 0, collections.Counter(), False
    for line in log.splitlines():
        if m := re.match(r'PACE  [\d.]+ s: picture (\d+), (\d+) in a second$', line):
            on = int(m[1]) - int(m[2]) >= start
            n, own = n + on, own + on * int(m[2])
        elif on and line.startswith('PACE  of it: '):
            for part in line[13:].split(', '):
                name, _, much = part.rpartition(' ')
                if name.startswith(('between', 'window', 'pictures in between')) and much.isdigit():
                    all_[name] += int(much)
            on = False
    return n, own, all_


def main(folders):
    measure = {s['name']: s['measure'] for s in tour.stops()}
    for f in sorted(p for x in folders for p in pathlib.Path(x).glob('*-*/log.txt')):
        log = f.read_text(encoding='utf-8', errors='replace')
        start = tour.picture_of(log, measure[f.parent.name.split('-', 1)[1]])
        n, own, c = read(log, start) if start is not None else (0, 0, {})
        if not n:
            print(f'{f.parent.name}: nothing measured')
            continue
        steps = {k: v for k, v in c.items() if k.startswith('window: next')}
        print(f"{f.parent.name}: {n} seconds, {own / n:.1f} of the title's and {c['window: shown'] / n:.1f} shown per second")
        for k, v in sorted(c.items()):
            print(f'    {v:>6}  {k}' + (f'  ({100 * v / sum(steps.values()):.1f} %)' if k in steps else ''))


if __name__ == '__main__':
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    main(sys.argv[1:])
