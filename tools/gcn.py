# SPDX-License-Identifier: GPL-3.0-or-later
"""Shows a graphics program in readable form: python tools/gcn.py FILE.bin ...
Names and numbers of the operations: AMD, Sea Islands Series Instruction Set Architecture, revision 1.3 (gcn_names.txt)."""
import os, struct, sys
N = {}
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'gcn_names.txt')):
    f, n, name = l.split(); N[f, int(n)] = name.lower()

def scalar(x, lit=0):
    if x < 104: return f's{x}'
    if x in (106, 107): return ('vcc_lo', 'vcc_hi')[x - 106]
    if x == 124: return 'm0'
    if x in (126, 127): return ('exec_lo', 'exec_hi')[x - 126]
    if 128 <= x <= 192: return str(x - 128)
    if 193 <= x <= 208: return str(192 - x)
    if 240 <= x <= 247: return ('0.5', '-0.5', '1.0', '-1.0', '2.0', '-2.0', '4.0', '-4.0')[x - 240]
    if x == 255: return f'{lit:#x}({struct.unpack("<f", struct.pack("<I", lit))[0]:g})'
    return {251: 'vccz', 252: 'execz', 253: 'scc'}.get(x, f'?{x}')
def src(x, lit=0): return f'v{x - 256}' if x >= 256 else scalar(x, lit)

def show(w):
    i = 0
    while i < len(w):
        x = w[i]; y = w[i + 1] if i + 1 < len(w) else 0; k = 1; at = i
        def nm(f, o): return N.get((f, o), f'?{f}_{o:#x}')
        if x >> 23 == 0x17f:
            o = x >> 16 & 127; t = nm('SOPP', o) + (f' {x & 0xffff:#x}' if x & 0xffff else '')
            if 2 <= o <= 9: t += f' -> {(i + 1 + struct.unpack("<h", struct.pack("<H", x & 0xffff))[0]) * 4:#x}'
        elif x >> 23 == 0x17e: k += 255 in (x & 255, x >> 8 & 255); t = f'{nm("SOPC", x >> 16 & 127)} {scalar(x & 255, y)}, {scalar(x >> 8 & 255, y)}'
        elif x >> 23 == 0x17d: k += x & 255 == 255; t = f'{nm("SOP1", x >> 8 & 255)} {scalar(x >> 16 & 127)}, {scalar(x & 255, y)}'
        elif x >> 28 == 0xb: t = f'{nm("SOPK", x >> 23 & 31)} {scalar(x >> 16 & 127)}, {x & 0xffff:#x}'
        elif x >> 30 == 2: k += 255 in (x & 255, x >> 8 & 255); t = f'{nm("SOP2", x >> 23 & 127)} {scalar(x >> 16 & 127)}, {scalar(x & 255, y)}, {scalar(x >> 8 & 255, y)}'
        elif x >> 27 == 0x18:
            lit = not x >> 8 & 1 and x & 255 == 255; k += lit
            t = f'{nm("SMRD", x >> 22 & 31)} {scalar(x >> 15 & 127)}, s{(x >> 9 & 63) * 2}, ' + (f'dw {x & 255:#x}' if x >> 8 & 1 else f'dw {y:#x}' if lit else scalar(x & 255))
        elif x >> 25 == 0x3f: k += x & 511 == 255; t = f'{nm("VOP1", x >> 9 & 255)} v{x >> 17 & 255}, {src(x & 511, y)}'
        elif x >> 25 == 0x3e: k += x & 511 == 255; t = f'{nm("VOPC", x >> 17 & 255)} vcc, {src(x & 511, y)}, v{x >> 9 & 255}'
        elif x >> 31 == 0:
            o = x >> 25 & 63; k += x & 511 == 255 or o in (0x20, 0x21)
            t = f'{nm("VOP2", o)} v{x >> 17 & 255}, {src(x & 511, y)}, v{x >> 9 & 255}' + (f', {scalar(255, y)}' if o in (0x20, 0x21) else '')
        elif x >> 26 == 0x32: t = f'{nm("VINTRP", x >> 16 & 3)} v{x >> 18 & 255}, v{x & 255}, attr{x >> 10 & 63}.{"xyzw"[x >> 8 & 3]}'
        else:
            k = 2; f = x >> 26
            if f == 0x34:
                o = x >> 17 & 511; b = 0x100 > o or 0x125 <= o <= 0x12a or o in (0x16d, 0x16e, 0x176, 0x177)
                name = nm('VOPC', o) if o < 0x100 else nm('VOP2', o - 0x100) if o < 0x140 else nm('VOP1', o - 0x180) if o >= 0x180 else nm('VOP3', o)
                neg, ab = y >> 29, 0 if b and o >= 0x100 else x >> 8 & 7
                s = [src(y >> 9 * j & 511) for j in range(3)]
                s = [('-' if neg >> j & 1 else '') + (f'|{v}|' if ab >> j & 1 else v) for j, v in enumerate(s)]
                t = f'{name} {scalar(x & 255) if o < 0x100 else "v%d" % (x & 255)}' + (f', {scalar(x >> 8 & 127)}' if b and o >= 0x100 else '') + ', ' + ', '.join(s) + (f' omod{y >> 27 & 3}' if y >> 27 & 3 else '') + (' clamp' if x >> 11 & 1 and not b else '')
            elif f in (0x38, 0x3a):
                m = f == 0x3a; o = x >> 16 & 7 if m else x >> 18 & 127
                t = f'{nm("MTBUF" if m else "MUBUF", o)} v{y >> 8 & 255}, v{y & 255}, s{(y >> 16 & 31) * 4}, {scalar(y >> 24)} off {x & 0xfff:#x}' + (' offen' if x >> 12 & 1 else '') + (' idxen' if x >> 13 & 1 else '') + (' glc' if x >> 14 & 1 else '') + (f' dfmt {x >> 19 & 15} nfmt {x >> 23 & 7}' if m else '')
            elif f == 0x3c: t = f'{nm("MIMG", x >> 18 & 127)} v{y >> 8 & 255}, v{y & 255}, t s{(y >> 16 & 31) * 4}, s s{(y >> 21 & 31) * 4} dmask {x >> 8 & 15:x}' + ''.join(' ' + n for b, n in ((12, 'unorm'), (14, 'da'), (15, 'r128'), (13, 'glc')) if x >> b & 1)
            elif f == 0x3e: t = f'exp {x >> 4 & 63} en {x & 15:x} v{y & 255} v{y >> 8 & 255} v{y >> 16 & 255} v{y >> 24}' + (' compr' if x >> 10 & 1 else '') + (' done' if x >> 11 & 1 else '') + (' vm' if x >> 12 & 1 else '')
            elif f == 0x36: t = f'{nm("DS", x >> 18 & 255)} v{y >> 24}, v{y & 255}, v{y >> 8 & 255}, v{y >> 16 & 255} off {x & 0xffff:#x}' + (' gds' if x >> 17 & 1 else '')
            else: t = f'??? {x:#010x}'; k = 1
        yield at * 4, t
        if x == 0xbf810000: return
        i += k

if __name__ == '__main__':
    for f in sys.argv[1:]:
        b = open(f, 'rb').read()
        print('==', os.path.basename(f))
        for at, t in show(struct.unpack(f'<{len(b) // 4}I', b[:len(b) // 4 * 4])): print(f'{at:5x}  {t}')
