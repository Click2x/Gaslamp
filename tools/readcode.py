# SPDX-License-Identifier: GPL-3.0-or-later
"""Reads the title's own code from the owner's dump, with the names of the system functions it calls. Prints to the screen only.
python tools/readcode.py <program file> FROM-TO ...      (hexadecimal addresses)
python tools/readcode.py <program file> calls NAME ...   (where a system function is called; a hexadecimal address works too)
Needs capstone (python -m pip show capstone)."""
import base64, bisect, hashlib, os, re, struct, sys
import capstone
f = open(sys.argv[1], 'rb'); h = f.read(0x4000)
n = struct.unpack_from('<H', h, 0x18)[0]; e = 0x20 + n * 0x20
ph = [struct.unpack_from('<IIQQQQQQ', h, e + 0x40 + i * 56) for i in range(struct.unpack_from('<H', h, e + 56)[0])]
seg = {}
for i in range(n):
    flags, off = struct.unpack_from('<QQ', h, 0x20 + i * 32)
    if flags & 0x800: seg[flags >> 20 & 0xfff] = off
def part(i): f.seek(seg[i]); return f.read(ph[i][5])
def outer(i):  # a part that lies inside another one of the file
    if i in seg: return part(i)
    for k in seg:
        if ph[k][2] <= ph[i][2] and ph[i][2] + ph[i][5] <= ph[k][2] + ph[k][5]: return part(k)[ph[i][2] - ph[k][2]:][:ph[i][5]]
loads = [(ph[i][3], part(i), ph[i][1]) for i in range(len(ph)) if ph[i][0] in (1, 0x61000010) and i in seg]
def read(a, k):
    for b, d, _ in loads:
        if b <= a < b + len(d): return d[a - b:a - b + k]
    return b''
dyn = outer(next(i for i in range(len(ph)) if ph[i][0] == 2)); lib = outer(next(i for i in range(len(ph)) if ph[i][0] == 0x61000000))
tags = dict(struct.iter_unpack('<QQ', dyn[:len(dyn) // 16 * 16]))
end = bytes.fromhex('518D64A635DED8C1E6B039B1C3E55230')
known = {}
for w in open(os.path.join(os.path.dirname(__file__), '..', 'src', 'names.txt'), encoding='utf-8').read().split():
    known[base64.b64encode(hashlib.sha1(w.encode() + end).digest()[:8][::-1], b'+-')[:11].decode()] = w
slots = {}
for off, info, add in struct.iter_unpack('<QQq', lib[tags[0x61000029]:][:tags[0x6100002d]]):
    at = struct.unpack_from('<I', lib, tags[0x61000039] + (info >> 32) * 24)[0] + tags[0x61000035]
    name = lib[at:lib.index(b'\0', at)].decode()[:11]
    slots[off] = known.get(name, name)
def called(a):
    b = read(a, 6)
    return slots.get(a + 6 + struct.unpack('<i', b[2:])[0]) if b[:2] == b'\xff\x25' else None
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64); md.detail = True
if sys.argv[2] == 'calls':
    want = set(sys.argv[3:]); own = {int(w, 16): w for w in want if re.fullmatch('[0-9a-f]{5,8}', w)}
    b, d, _ = next(x for x in loads if x[2] & 1)
    stubs = {b + m.start(): called(b + m.start()) for m in re.finditer(rb'\xff\x25', d)}
    stubs = {a: s for a, s in stubs.items() if s in want} | own
    for m in re.finditer(rb'[\xe8\xe9]', d):
        i = m.start()
        if i + 5 <= len(d) and (s := stubs.get(b + i + 5 + struct.unpack_from('<i', d, i + 1)[0])): print(f'{b + i:x} {s}')
else:
    for arg in sys.argv[2:]:
        a, z = (int(x, 16) for x in arg.split('-')); print('---', arg)
        for i in md.disasm(read(a, z - a), a):
            x = ''
            if i.mnemonic in ('call', 'jmp') and i.op_str.startswith('0x'): x = '  ; ' + s if (s := called(int(i.op_str, 16))) else ''
            elif 'rip' in i.op_str:
                t = i.address + i.size + i.disp; s = read(t, 90).split(b'\0')[0]
                x = f'  ; {t:x}' + (f' "{s.decode()}"' if len(s) > 3 and all(31 < c < 127 for c in s) else '')
            print(f'{i.address:x} {i.mnemonic} {i.op_str}{x}')
