# SPDX-License-Identifier: GPL-3.0-or-later
"""One whole picture draw by draw, at a stop of the tour: python tools/steps.py STOP MOMENT OUT [LOOKS] [NAME=VALUE ...]
For example: walk sprj_sm24_eng.fsb+600 logs/steps1 "height=1440". The targets of each step and log.txt land in OUT, which must be
new. At most 60 seconds, with its own copy of the save, and never beside another game."""
import os
import pathlib
import shutil
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import tour  # noqa: E402


def main(stop, moment, out, looks='', *more):
    s = next(x for x in tour.stops() if x['name'] == stop)
    why = tour.in_the_way()
    if why:
        raise SystemExit(f'STOP  {why}')
    out = (tour.HOME / out).resolve()
    out.mkdir(parents=True)
    if s['save']:
        shutil.copytree(tour.HOME / s['save'], out / 'saves')
    if move := s.get('move'):
        save = out / 'saves' / move['file']
        save.write_bytes(tour.moved(save.read_bytes(), move['from'], move['to'], move.get('map')))
    env = {k: v for k, v in os.environ.items() if not k.startswith(('BB_', 'VK_'))}
    env |= {'BB_SAVES': str(out / 'saves'), 'BB_SHOT': str(out), 'BB_STEPS': moment, 'BB_FAST': s['fast'], 'BB_KEYS': s['keys'] or 'p99999999:cross', 'BB_LOOKS': looks}
    env |= dict(m.split('=', 1) for m in more)
    folder = (tour.HOME / 'folder.txt').read_text(encoding='utf-8').strip()
    with open(out / 'log.txt', 'wb') as f:
        subprocess.run([str(tour.PROGRAM), 'run', folder, str(s['seconds'])], cwd=tour.HOME, env=env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT, timeout=s['seconds'] + 15)
    print(len(list(out.glob('step*.png'))), 'pictures in', out)


if __name__ == '__main__':
    if len(sys.argv) < 4:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
