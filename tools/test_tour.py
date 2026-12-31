# SPDX-License-Identifier: GPL-3.0-or-later
"""python tools/test_tour.py: the tour against a made-up program. No title, no graphics card."""
import contextlib
import io
import json
import os
import pathlib
import struct
import sys
import tempfile
import unittest

import tour

FAKE = r'''
import os, sys, time, pathlib, struct, zlib
sys.path.insert(0, sys.argv[1]); import sheet
how = sys.argv[2]
shots, saves = pathlib.Path(os.environ['BB_SHOT']), pathlib.Path(os.environ['BB_SAVES'])
assert 'VK_LOADER_DEBUG' not in os.environ and 'BB_STEPS' not in os.environ
(saves / 'S/a').write_bytes(b'played')
if how == 'spoil': pathlib.Path(sys.argv[3], 'S/a').write_bytes(b'spoilt')
if how == 'hang': time.sleep(60)
if how != 'lost': print('FILE  opened: /app0/there.x after 1.0 s, picture 100')
for n in range(12): print(f'PACE  {n}.0 s: picture {90 + 30 * n}, 30 in a second')
for n in range(4):
    v = 0 if how == 'black' else 90 if how == 'still' else 90 + n
    rows = (b'\0' + bytes([v]) * 96) * 54
    (shots / f'{n:05}.png').write_bytes(b'\x89PNG\r\n\x1a\n' + sheet.part(b'IHDR', struct.pack('>IIBBBBB', 32, 54, 8, 2, 0, 0, 0)) + sheet.part(b'IDAT', zlib.compress(rows)) + sheet.part(b'IEND', b''))
if how == 'crash': print('CRASH at a made-up place'); sys.exit(3)
sys.exit(4)
'''


class Tour(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.dir = pathlib.Path(t.name)
        (self.dir / 'fake.py').write_text(FAKE, encoding='utf-8')
        (self.dir / 'save/S').mkdir(parents=True)
        (self.dir / 'save/S/a').write_bytes(b'first')
        self.stop = {'name': 'one', 'save': str(self.dir / 'save'), 'seconds': 5, 'moves': True, 'fast': '', 'keys': '', 'pictures': '', 'measure': 'there.x+20'}

    def command(self, how):
        return [sys.executable, str(self.dir / 'fake.py'), str(pathlib.Path(tour.__file__).parent), how, str(self.dir / 'save')]

    def visit(self, how, **more):
        return tour.visit(self.stop, self.dir / how, self.command(how), **more)

    def test_a_good_stop(self):
        os.environ.update(VK_LOADER_DEBUG='all', BB_STEPS='x')
        self.addCleanup(lambda: [os.environ.pop(k) for k in ('VK_LOADER_DEBUG', 'BB_STEPS')])
        r = self.visit('fine')
        self.assertEqual((r['wrong'], r['per_second'], r['slowest'], r['pictures']), ([], 30, 30, 4))
        self.assertTrue((self.dir / 'fine/sheet.png').exists())
        self.assertEqual((self.dir / 'fine/saves/S/a').read_bytes(), b'played')
        self.assertEqual((self.dir / 'save/S/a').read_bytes(), b'first')

    def test_the_hunter_is_moved(self):
        place = struct.pack('<4f', -195.6, -40.5304, 220.33, 1)
        far = tour.moved(b'0123\0\0\1\x18' + place + b'xyz', [-195.6, -40.53, 220.33], [1, 2, 3], [28, 0])
        self.assertEqual(far, b'0123\0\0\0\x1c' + struct.pack('<4f', 1, 2, 3, 1) + b'xyz')
        new = tour.moved(b'abc' + place + b'xyz', [-195.6, -40.53, 220.33], [1, 2, 3])
        self.assertEqual(new, b'abc' + struct.pack('<4f', 1, 2, 3, 1) + b'xyz')
        for bad in (b'abc', place * 2):
            with self.assertRaises(SystemExit):
                tour.moved(bad, [-195.6, -40.53, 220.33], [1, 2, 3])

    def test_what_is_found_wrong(self):
        for how, says in [('crash', 'crashed'), ('lost', 'never got there'), ('black', 'black'), ('still', 'nothing moved'), ('spoil', 'has changed')]:
            with self.subTest(how):
                self.assertIn(says, ' '.join(self.visit(how)['wrong']))

    def test_ray_tracing_that_is_left_out_is_found(self):
        log = '      Looks { height: 1440, rays: %d, frames: 30 }\n%s'
        scene, shade, seen = '      rays: 12 triangles in 2 objects\n', 'pictures with shade from rays 30, ', 'pictures with reflections from rays 30, '
        for level, rest, wrong in [(3, scene, 2), (3, scene + shade, 1), (3, scene + shade + seen, 0), (2, scene + shade, 0), (0, '', 0), (3, '', 0)]:
            self.assertEqual(len(tour.rays_missing(log % (level, rest))), wrong, (level, rest))

    def test_a_run_that_hangs_is_ended(self):
        self.stop['seconds'] = 1
        self.assertIn('did not end by itself', self.visit('hang', spare=0)['wrong'])

    def round(self, how, free=lambda: None):
        root = self.dir / 'tours'
        with contextlib.redirect_stdout(io.StringIO()) as said:
            ok = tour.tour([self.stop], 2, self.command(how), root, free=free, rest=0)
        return ok, json.loads(max(root.glob('*/tour.json')).read_text(encoding='utf-8')), said.getvalue()

    def test_rounds(self):
        ok, t, said = self.round('fine')
        self.assertEqual((ok, len(t['results']), t['ended']), (True, 2, None))
        self.assertIn('PASS', said)

    def test_the_first_failure_ends_it(self):
        ok, t, _ = self.round('crash')
        self.assertEqual((ok, len(t['results'])), (False, 1))

    def test_nothing_starts_beside_another_game(self):
        ok, t, said = self.round('fine', lambda: 'a game is running')
        self.assertEqual((ok, t['results']), (False, []))
        self.assertIn('a game is running', said)

    def test_moments_and_the_list(self):
        log = 'FILE  opened: /a/one.x after 1.0 s, picture 100\nFILE  opened: /a/two.x after 2.0 s, picture 150\nFILE  opened: /a/one.x after 3.0 s, picture 200\n'
        self.assertEqual([tour.picture_of(log, m) for m in ('one.x', 'one.x#2+30', 'one.x#3', 'no')], [100, 230, None, None])
        self.assertEqual(tour.speed('PACE  1.0 s: picture 130, 30 in a second\nPACE  2.0 s: picture 155, 25 in a second\n', 120), [25])
        self.assertEqual(sum(s in tour.stops() for s in tour.json.loads((tour.HOME / 'tools/tour.json').read_text(encoding='utf-8'))['stops']), 20)  # and one's own


if __name__ == '__main__':
    unittest.main()
