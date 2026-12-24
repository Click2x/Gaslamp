# SPDX-License-Identifier: GPL-3.0-or-later
"""Where our own time goes for one picture: python tools/times.py log.txt [log.txt ...]. Needs a run with BB_PACE=1; takes its last seconds."""
import re
import sys


def times(path, seconds=12):
    lines = [x for x in open(path, encoding='utf-8', errors='replace') if x.startswith('PACE  of it: ')][-seconds - 2:-2]
    all_ = {}
    for x in lines:
        for k, v in re.findall(r'([^,]+?) (\d+)(?:, |$)', x[13:].strip()):
            all_[k] = all_.get(k, 0) + int(v)
    n = max(all_.get('pictures', 0), 1)
    return {k: v / n for k, v in all_.items()}


if __name__ == '__main__':
    all_ = [times(p) for p in sys.argv[1:]]
    for k in sorted({k for t in all_ for k in t if k.startswith('us ')}, key=lambda k: -max(t.get(k, 0) for t in all_)):
        print(' '.join(f'{t.get(k, 0) / 1000:8.2f}' for t in all_), 'ms ', k[3:])
    print(' '.join(f'{t.get("drawn", 0):8.0f}' for t in all_), '    draws')
