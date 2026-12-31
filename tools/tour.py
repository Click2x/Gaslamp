# SPDX-License-Identifier: GPL-3.0-or-later
"""A tour without hands: visits each stop of tools/tour.json, measures, takes pictures, and says what is wrong.

  python tools/tour.py list                 the stops
  python tools/tour.py run [walk menu ...]  all of them, or only those named
      --times 3   the whole round three times
      --window    in a window that does not come to the front (default: none); --window full: over the whole screen, to be watched
      --looks "height=1440 filter=16"   drawn better than the original, as in looks.txt (default: the original)
      --bare      no pictures: saving one holds everything up for a moment, so this alone gives the true speed
      --set BB_FLOW=1   one more setting for the runs, as often as needed
      --check     under the Vulkan checker of the SDK, which is slow: each complaint counts as wrong, speeds mean nothing

Each stop is a run of its own of at most 60 seconds, with its own copy of a save; the save it is copied from is compared
afterwards. Nothing starts beside another game or a run of ours, and the first stop that fails ends the tour.
All of it lands in logs/tour/DATE: sheet and log for each stop, card.csv, tour.json."""
import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import statistics
import struct
import subprocess
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import sheet  # noqa: E402

HOME = pathlib.Path(__file__).resolve().parent.parent
PROGRAM = HOME / 'target/release/bb-port.exe'
BUSY = 25  # percent of the card in use, from which on we take it that somebody else needs it
ENDS = {1: 'did not start', 2: 'a function is not written (GAP)', 3: 'crashed', 5: 'the title ended itself'}


def stops(path=HOME / 'tools/tour.json'):
    all_ = json.loads(pathlib.Path(path).read_text(encoding='utf-8'))['stops']
    mine = HOME / 'logs/stops.json'  # stops of one's own, with one's own saves: they stay on this PC
    if mine.is_file():
        all_ += json.loads(mine.read_text(encoding='utf-8'))['stops']
    for s in all_:
        if not 1 <= s['seconds'] <= 60:
            raise SystemExit(f"STOP  {s['name']}: a run may last 1 to 60 seconds")
    if len({s['name'] for s in all_}) != len(all_):
        raise SystemExit('STOP  two stops have the same name')
    return all_


def in_the_way():
    """Why no run may start now, or None. Not being able to tell counts as a reason."""
    def ask(*c):
        return subprocess.run(c, capture_output=True, text=True, errors='replace', check=True).stdout
    more = HOME / 'busy.txt'  # other programs no run may disturb, one name a line; each PC has its own
    names = more.read_text(encoding='utf-8-sig').lower().split() if more.is_file() else []
    try:
        for name in ('bb-port.exe', *names):
            if name in ask('tasklist', '/fi', f'imagename eq {name}').lower():
                return f'{name} is running'
        load = 0
        for _ in range(3):
            time.sleep(0.5)
            used, clock, full = (int(v) for v in ask('nvidia-smi', '--query-gpu=utilization.gpu,clocks.gr,clocks.max.gr', '--format=csv,noheader,nounits').splitlines()[0].split(','))
            load = max(load, used * clock // full)  # an idle card runs slowly, and a page in a browser then seems to fill half of it
    except (OSError, subprocess.CalledProcessError, ValueError, IndexError) as e:
        return f'could not tell whether the card is free: {e}'
    return f'something else uses {load} % of the card' if load > BUSY else None


def mark(folder):
    """One sum over all files of a save; the files are only read as bytes."""
    h = hashlib.sha256()
    for f in sorted(p for p in pathlib.Path(folder).rglob('*') if p.is_file()):
        h.update(f.relative_to(folder).as_posix().encode() + b'\0' + hashlib.sha256(f.read_bytes()).digest())
    return h.hexdigest()


def moved(data, was, to, area=None):
    """A save in which the hunter stands somewhere else, on another map too: [24, 1] is m24_01, kept backwards in the fifth to eighth byte. The place is three numbers and a 1.0; it has to be there exactly once."""
    one, at, found = struct.pack('<f', 1.0), -1, []
    while (at := data.find(one, at + 1)) >= 0:
        if at >= 12 and all(abs(a - b) < 0.01 for a, b in zip(struct.unpack_from('<3f', data, at - 12), was)):
            found.append(at - 12)
    if len(found) != 1:
        raise SystemExit(f'STOP  the place {was} is {len(found)} times in the save, not once')
    data = data[:found[0]] + struct.pack('<3f', *to) + data[found[0] + 12:]
    return data[:4] + bytes([0, 0, area[1], area[0]]) + data[8:] if area else data


def picture_of(log, moment):
    """The number of the picture at NAME#2+30, read from the log as the program itself counts it."""
    name, _, more = moment.partition('+')
    name, _, nth = name.partition('#')
    seen = [int(m[2]) for m in re.finditer(r'^FILE  opened: (.*) after [\d.]+ s, picture (\d+)$', log, re.M) if name in m[1]]
    n = int(nth or 1)
    return seen[n - 1] + int(more or 0) if len(seen) >= n else None


def speed(log, start):
    """Pictures in each whole second that began after picture `start`."""
    return [int(m[2]) for m in re.finditer(r'^PACE  [\d.]+ s: picture (\d+), (\d+) in a second$', log, re.M) if int(m[1]) - int(m[2]) >= start]


def look(names):
    """(black pictures, whether all are the same)"""
    black, seen = [], set()
    for n in names:
        _, _, rows = sheet.read(n)
        some = b''.join(rows[::27])
        if max(some, default=0) < 12:
            black.append(n.name)
        seen.add(hashlib.sha256(some).digest())
    return black, len(seen) == 1 and len(names) > 1


def checked(log):
    """Whether the loader says that it put the checker in between, and not merely that it found it."""
    return bool(re.search(r'Insert\w* (instance|device) layer "?VK_LAYER_KHRONOS_validation', log))


def rays_missing(log):
    """What of the ray tracing was asked for but not drawn, in a run that had a scene for rays. It went missing once and nobody was told."""
    level = re.search(r'^ +Looks \{.* rays: (\d)', log, re.M)
    if not level or not re.search(r'^ +rays: \d+ triangles', log, re.M):
        return []
    parts = [(1, 'shade'), (3, 'reflections')]
    return [f'no {what} from rays' for least, what in parts if int(level[1]) >= least and f'pictures with {what} from rays' not in log]


def checker():
    all_ = sorted(pathlib.Path('C:/VulkanSDK').glob('*/Bin/VkLayer_khronos_validation.json'))
    if not all_:
        raise SystemExit('STOP  the Vulkan checker is not there: it comes with the Vulkan SDK in C:/VulkanSDK')
    return all_[-1].parent


def visit(stop, out, command, window=False, spare=15, looks='', check=False, bare=False, more=()):
    """One run. Gives back what was found; 'wrong' is empty when all is well."""
    source = HOME / stop['save'] if stop['save'] else None
    if source and not (source.is_dir() and any(source.iterdir())):
        raise SystemExit(f'STOP  no save in {source}')
    if (free := shutil.disk_usage(HOME).free) < 6 << 30:  # a run writes up to half a gigabyte, and others need the disk too
        raise SystemExit(f'STOP  only {free / 2**30:.1f} GB free on the disk: move old folders out of logs/tour and logs/places first')
    out.mkdir(parents=True)
    saves, shots = out / 'saves', out / 'pictures'
    saves.mkdir()
    shots.mkdir()
    before = mark(source) if source else None
    if source:
        shutil.copytree(source, saves, dirs_exist_ok=True)
    if move := stop.get('move'):  # only ever in the copy
        f = saves / move['file']
        f.write_bytes(moved(f.read_bytes(), move['from'], move['to'], move.get('map')))
    # settings left over in the shell must not change a tour
    env = {k: v for k, v in os.environ.items() if not k.startswith(('BB_', 'VK_'))}
    env |= {'BB_SAVES': str(saves), 'BB_SHOT': str(shots), 'BB_SHOTS': stop['pictures'], 'BB_FAST': stop['fast'], 'BB_PACE': '1',
            'BB_KEYS': stop['keys'] or 'p99999999:cross'}  # a plan, even for a time that never comes, keeps controllers out
    if bare:
        env['BB_SHOTS'] = 'p99999999'
    env |= dict(more)
    env['BB_LOOKS'] = looks  # also when empty: a tour does not depend on the player's looks.txt
    if window:
        env['BB_WINDOW'] = 'full' if window == 'full' else '1'
    if check:
        env |= {'VK_LOADER_LAYERS_ENABLE': '*validation', 'VK_LAYER_PATH': str(checker()),
                'VK_LOADER_DEBUG': 'layer'}  # the loader then says what it put in between
    wrong = []
    # beside us while it runs: `logs/tour` may lie on a slow disk, and a line that waits for it holds up the game for as long
    near = HOME / 'logs' / f'tour-{os.getpid()}.txt'
    with open(near, 'wb') as f:
        run = subprocess.Popen([*command, str(stop['seconds'])], cwd=HOME, env=env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT)
        try:
            code = run.wait(stop['seconds'] + spare)
        except subprocess.TimeoutExpired:
            code = None
            wrong.append('did not end by itself')
        finally:  # also when somebody presses Ctrl+C: only ever the run started here
            if run.poll() is None:
                run.kill()
                run.wait()
    shutil.move(near, out / 'log.txt')
    log = (out / 'log.txt').read_text(encoding='utf-8', errors='replace')
    if code not in (4, None):  # 4: its time was over, as it should be
        wrong.append(ENDS.get(code, f'ended with {code}'))
        wrong += [x[:200] for x in log.splitlines() if x.startswith(('CRASH', 'GAP', 'STOP'))][:3]
    if check:
        kinds = sorted(set(re.findall(r'VUID-[\w-]+', log)))
        wrong += [f'the checker: {k}' for k in kinds[:5]] + ([f'and {len(kinds) - 5} more kinds'] if len(kinds) > 5 else [])
        if not checked(log):
            wrong.append('the checker did not start: nothing was checked')
    wrong += rays_missing(log)
    start = picture_of(log, stop['measure'])
    rates = speed(log, start) if start is not None else []
    if start is None:
        wrong.append(f"never got there: {stop['measure']} did not come")
    elif len(rates) < 5:
        wrong.append(f'only {len(rates)} seconds could be measured there')
    names = sorted(shots.glob('*.png'))
    if len(names) < (0 if bare else 1 if check else 3):
        wrong.append(f'only {len(names)} pictures')
    if names:
        black, same = look(names)
        if black:
            wrong.append('black: ' + ', '.join(black))
        if same and stop.get('moves'):
            wrong.append('nothing moved: all pictures are the same')
        sheet.main(str(out / 'sheet.png'), [str(n) for n in names])
    if source and mark(source) != before:
        wrong.append(f'the save it was copied from has changed: {source}')
    return {'stop': stop['name'], 'wrong': wrong, 'code': code, 'pictures': len(names), 'seconds': len(rates),
            'per_second': round(statistics.mean(rates), 1) if rates else None, 'slowest': min(rates, default=None)}


def last_speeds(root, now, bare=False):
    """The newest speed of each stop from earlier tours."""
    found = {}
    for f in sorted(root.glob('*/tour.json')):
        if f.parent == now:
            continue
        t = json.loads(f.read_text(encoding='utf-8'))
        if t.get('check') or t.get('bare', False) != bare:
            continue
        found |= {(r['stop'], t['window'], t.get('looks', '')): r['per_second'] for r in t['results'] if not r['wrong']}
    return found


def tour(chosen, times, command, root, window=False, free=in_the_way, rest=5, looks='', check=False, bare=False, more=()):
    out = root / time.strftime('%Y-%m-%d-%H%M%S')
    out.mkdir(parents=True)
    old, results, ended, card = last_speeds(root, out, bare), [], None, None
    print(f'{len(chosen) * times} runs, about {sum(s["seconds"] + 5 + rest for s in chosen) * times / 60:.0f} minutes; all of it goes to {out}', flush=True)
    try:
        try:
            with open(out / 'card.csv', 'wb') as f:
                card = subprocess.Popen(['nvidia-smi', '--query-gpu=timestamp,utilization.gpu,memory.used,temperature.gpu,power.draw', '--format=csv', '-l', '1'], stdout=f, stderr=subprocess.DEVNULL)
        except OSError:
            print('NOTE  no nvidia-smi: the card is not written down')
        for n, s in [(n, s) for n in range(1, times + 1) for s in chosen]:
            if results:
                time.sleep(rest)
            if why := free():
                ended = f'before {s["name"]}: {why}'
                break
            r = visit(s, out / f'{n}-{s["name"]}', command, window, looks=looks, check=check, bare=bare, more=more)
            results.append(r | {'round': n})
            was = old.get((s['name'], window, looks))
            print(f"{'WRONG' if r['wrong'] else 'fine '}  {n} {s['name']:<9} {r['per_second'] or '-':>5} pictures per second, slowest second {'-' if r['slowest'] is None else r['slowest']}, {r['pictures']} pictures"
                  + (f', last time {was}' if was else '') + ''.join('\n         ' + w for w in r['wrong']), flush=True)
            if r['wrong']:
                ended = f'{s["name"]} went wrong'
                break
    except KeyboardInterrupt:
        ended = 'stopped by hand'
    finally:
        if card:
            card.kill()
            card.wait()
        (out / 'tour.json').write_text(json.dumps({'window': window, 'looks': looks, 'check': check, 'bare': bare, 'times': times, 'ended': ended, 'results': results}, indent=1), encoding='utf-8')
    print(f'STOP  {ended}' if ended else f'PASS  {times} of {times} rounds; now look at the sheets: whether the pictures are right, only a person can tell')
    return not ended


def main():
    sys.stdout.reconfigure(errors='replace')
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('what', choices=['list', 'run'])
    p.add_argument('only', nargs='*')
    p.add_argument('--times', type=int, default=1, choices=range(1, 11), metavar='1..10')
    p.add_argument('--window', nargs='?', const=True, choices=['full'])
    p.add_argument('--looks', default='')
    p.add_argument('--check', action='store_true')
    p.add_argument('--bare', action='store_true')
    p.add_argument('--set', action='append', default=[], metavar='NAME=VALUE')
    a = p.parse_args()
    if odd := [s for s in a.set if not re.match(r'BB_\w+=', s)]:
        raise SystemExit(f'STOP  not a setting: {odd[0]}')
    all_ = stops()
    if a.what == 'list':
        for s in all_:
            print(f"{s['name']:<9} {s['seconds']:>2} s  {s['what']}{'' if s['tried'] else '  (buttons not tried yet)'}")
        return 0
    if unknown := set(a.only) - {s['name'] for s in all_}:
        raise SystemExit(f'STOP  no such stop: {", ".join(sorted(unknown))}')
    where = HOME / 'folder.txt'
    if not PROGRAM.exists() or not where.exists():
        raise SystemExit('STOP  build it first (cargo build --release --offline) and write the folder with eboot.bin into folder.txt')
    folder = where.read_text(encoding='utf-8-sig').strip()
    chosen = [s for s in all_ if not a.only or s['name'] in a.only]
    return 0 if tour(chosen, a.times, [str(PROGRAM), 'run', folder], HOME / 'logs/tour', a.window, looks=a.looks, check=a.check, bare=a.bare, more=[s.split('=', 1) for s in a.set]) else 1


if __name__ == '__main__':
    sys.exit(main())
