# SPDX-License-Identifier: GPL-3.0-or-later
"""Where our drawing thread spends its time: python tools/where.py EXE PDBFOLDER [seconds to wait] [seconds to look] [lines]

Stops the busiest threads of a running build for a moment, a thousand times a second, notes where they are and lets them go on.
Prints for each thread: the functions and the lines of our own code (from the line table beside the build). Changes nothing in it."""
import ctypes as C, sys, time, struct, collections
from ctypes import wintypes as W
k = C.WinDLL('kernel32', use_last_error=True); h = C.WinDLL('dbghelp', use_last_error=True); P = C.c_void_p
class PE(C.Structure): _fields_ = [('size', W.DWORD), ('usage', W.DWORD), ('id', W.DWORD), ('heap', C.c_size_t), ('module', W.DWORD), ('threads', W.DWORD), ('parent', W.DWORD), ('pri', W.LONG), ('flags', W.DWORD), ('name', C.c_char * 260)]
class TE(C.Structure): _fields_ = [('size', W.DWORD), ('usage', W.DWORD), ('id', W.DWORD), ('owner', W.DWORD), ('a', W.LONG), ('b', W.LONG), ('flags', W.DWORD)]
class ME(C.Structure): _fields_ = [('size', W.DWORD), ('mid', W.DWORD), ('pid', W.DWORD), ('g', W.DWORD), ('p', W.DWORD), ('base', P), ('len', W.DWORD), ('mod', P), ('name', C.c_char * 256), ('path', C.c_char * 260)]
class LINE(C.Structure): _fields_ = [('size', W.DWORD), ('key', P), ('number', W.DWORD), ('file', C.c_char_p), ('at', C.c_uint64)]
class SYM(C.Structure): _fields_ = [('size', C.c_ulong), ('type', C.c_ulong), ('res', C.c_uint64 * 2), ('index', C.c_ulong), ('len', C.c_ulong), ('base', C.c_uint64), ('flags', C.c_ulong), ('value', C.c_uint64), ('at', C.c_uint64), ('reg', C.c_ulong), ('scope', C.c_ulong), ('tag', C.c_ulong), ('n', C.c_ulong), ('max', C.c_ulong), ('name', C.c_char * 1024)]
k.CreateToolhelp32Snapshot.restype = P; k.OpenProcess.restype = P; k.OpenThread.restype = P
for f, a in ((k.ReadProcessMemory, [P, P, P, C.c_size_t, P]), (k.SuspendThread, [P]), (k.ResumeThread, [P]), (k.GetThreadContext, [P, P]), (k.GetThreadTimes, [P] * 5), (h.SymInitialize, [P, C.c_char_p, W.BOOL]), (h.SymFromAddr, [P, C.c_uint64, P, P]), (h.SymGetLineFromAddr64, [P, C.c_uint64, P, P]), (h.SymLoadModuleEx, [P, P, C.c_char_p, C.c_char_p, C.c_uint64, W.DWORD, P, W.DWORD]), (k.Process32First, [P, P]), (k.Process32Next, [P, P]), (k.Thread32First, [P, P]), (k.Thread32Next, [P, P]), (k.Module32First, [P, P])): f.argtypes = a
h.SymLoadModuleEx.restype = C.c_uint64
def walk(flag, pid, T, first, nxt):
    s = k.CreateToolhelp32Snapshot(flag, pid); e = T(); e.size = C.sizeof(T); go = first(s, C.byref(e))
    while go: yield e; go = nxt(s, C.byref(e))
exe, pdb = sys.argv[1:3]; wait, look, many = [float(x) for x in (sys.argv[3:6] + ['40', '8', '60'][len(sys.argv) - 3:])]
name = exe.replace('\\', '/').split('/')[-1]; pid = None; began = time.time()
while pid is None:
    pid = next((p.id for p in walk(2, 0, PE, k.Process32First, k.Process32Next) if p.name.decode(errors='replace').lower() == name.lower()), None)
    if pid is None:
        if time.time() - began > 240: sys.exit('not running')
        time.sleep(.5)
time.sleep(wait)
pr = k.OpenProcess(0x410, False, pid)
m = ME(); m.size = C.sizeof(ME); sn = k.CreateToolhelp32Snapshot(0x18, pid); assert k.Module32First(sn, C.byref(m)); base, size = m.base, m.len
ts = {t.id: k.OpenThread(0x4a, False, t.id) for t in walk(4, 0, TE, k.Thread32First, k.Thread32Next) if t.owner == pid}
def used(t):
    a = [C.c_uint64() for _ in range(4)]; k.GetThreadTimes(t, *[C.byref(x) for x in a]); return a[2].value + a[3].value
u = {i: used(t) for i, t in ts.items() if t}; time.sleep(1.5); busy = sorted(((used(ts[i]) - v) / 1.5e7, i) for i, v in u.items())[::-1][:4]
raw = C.create_string_buffer(1232 + 16); ctx = (C.addressof(raw) + 15) & ~15; stack = C.create_string_buffer(6144); got = C.c_size_t(); hits = {i: [] for _, i in busy}
C.WinDLL('winmm').timeBeginPeriod(1); end = time.time() + look
while time.time() < end:
    for _, i in busy:
        C.memset(ctx, 0, 1232); C.cast(ctx + 0x30, C.POINTER(C.c_uint32))[0] = 0x100003
        if k.SuspendThread(ts[i]) == 0xffffffff: continue
        ok = k.GetThreadContext(ts[i], ctx); ip = C.cast(ctx + 0xf8, C.POINTER(C.c_uint64))[0]; sp = C.cast(ctx + 0x98, C.POINTER(C.c_uint64))[0]
        n = k.ReadProcessMemory(pr, sp, stack, 6144, C.byref(got)) if ok else 0
        k.ResumeThread(ts[i])
        if ok: hits[i].append((ip, [x for x in struct.unpack('<768Q', stack.raw) if base < x < base + size] if n else []))
    time.sleep(.001)
me = P(1); h.SymSetOptions(0x12); assert h.SymInitialize(me, pdb.encode(), False), C.get_last_error(); h.SymLoadModuleEx(me, None, exe.encode(), None, base, size, None, 0)
seen = {}
def told(a):
    if a not in seen:
        s = SYM(); s.size = 88; s.max = 1000; d = C.c_uint64(); fn = s.name.decode(errors='replace') if h.SymFromAddr(me, a, C.byref(d), C.byref(s)) else '?'
        l = LINE(); l.size = C.sizeof(LINE); e = W.DWORD(); at = f"{l.file.decode(errors='replace').replace(chr(92), '/').split('/')[-1]}:{l.number}" if h.SymGetLineFromAddr64(me, a, C.byref(e), C.byref(l)) else '?'
        seen[a] = (fn, at)
    return seen[a]
ours = ('draw.rs', 'gpu.rs', 'gfx.rs', 'arena.rs', 'video.rs', 'ahead.rs')
for part, i in busy:
    f, l, o, w = (collections.Counter() for _ in range(4)); n = len(hits[i]) or 1
    for ip, st in hits[i]:
        inside = base <= ip < base + size; a = told(ip) if inside else ('(outside: driver, Windows or the title)', '')
        f[a[0]] += 1; l[a[1]] += inside
        chain = ([a] if inside else []) + [told(x - 1) for x in st]
        for x in {c[0] for c in chain}: w[x] += 1
        d = next((c for c in chain if c[1].startswith('draw.rs')), None)
        if d: o[d[1]] += 1
    print(f'== thread {i}: {part * 100:.0f} % busy, {n} looks')
    for title, c in (('in the function', f), ('in or below (roughly)', w), ('line of draw.rs', o), ('line', l)):
        print(' --', title)
        for x, y in c.most_common(int(many)): print(f'   {y / n * 100:5.1f} %  {x[:110]}')
