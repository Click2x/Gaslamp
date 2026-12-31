# SPDX-License-Identifier: GPL-3.0-or-later
"""Puts the built program into a folder of its own, dist/Gaslamp: Gaslamp.exe, the licence and a short text.

  cargo build --release --offline
  python tools/pack.py

The folder holds nothing of the game. Gaslamp.exe finds the owner's own unpacked copy, and keeps settings and saves beside itself.
"""
import pathlib, shutil, sys

HOME = pathlib.Path(__file__).resolve().parent.parent
TEXT = """Gaslamp

1. Put this folder where it may stay. Settings and saves are kept in it.
2. Start Gaslamp.exe and press "Find it". It looks through your disks for your own unpacked copy of the game
   (version 1.00) and checks that it is whole. "Choose" lets you show the folder yourself.
3. It offers to copy the game into a folder of Gaslamp's own (about 27 GB), on the disk you pick, or to play from
   where it is. Your copy is only read, never moved or changed. The copying is new: it was tested with small
   made-up folders, not yet with a whole game. Keep your own copy until you have played from the new one.
4. Press Play. "How it looks" in the launcher goes from the console's look to the whole remaster: sharper,
   ray tracing, 30 or a real 60. "Shape" makes it ultra wide.

Not included: the game. We do not provide it or help to get or decrypt one.
Needs Windows 11 and a graphics card with Vulkan 1.3.
Free software, GPL-3.0-or-later (LICENSE.txt). Source: https://github.com/Click2x/Gaslamp
"""

def main():
    exe = HOME / 'target' / 'release' / 'bb-port.exe' if len(sys.argv) < 2 else pathlib.Path(sys.argv[1])
    if not exe.is_file(): raise SystemExit('STOP  build it first: cargo build --release --offline')
    if b'VCRUNTIME140.dll' in exe.read_bytes(): raise SystemExit('STOP  it needs VCRUNTIME140.dll, which not every PC has: build it with .cargo/config.toml')
    to = HOME / 'dist' / 'Gaslamp'
    to.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(exe, to / 'Gaslamp.exe'); shutil.copyfile(HOME / 'LICENSE', to / 'LICENSE.txt')
    (to / 'Read me.txt').write_text(TEXT, encoding='utf-8')
    print(f'PASS  {to}, {sum(f.stat().st_size for f in to.iterdir() if f.is_file()) >> 20} MB')

if __name__ == '__main__': main()
