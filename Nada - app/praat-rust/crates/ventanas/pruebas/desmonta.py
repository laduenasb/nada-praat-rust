# SPDX-License-Identifier: GPL-3.0-or-later
"""Mira en el código máquina de Praat.exe si una cuenta usa FMA. Busca un trozo donde se usen cerca unas constantes de doble precisión.
Uso: python desmonta.py 0.06 0.09 0.4 [líneas]. Solo lee el archivo; el desensamblador es la DLL de LLVM que trae rustc."""
import ctypes as C, glob, os, struct, sys
from ventanas import RAIZ
class Exe:
    def __init__(self, f=os.path.join(RAIZ, 'Praat.exe')):
        d = self.d = open(f, 'rb').read(); pe, = struct.unpack_from('<I', d, 60); n, = struct.unpack_from('<H', d, pe + 6); o, = struct.unpack_from('<H', d, pe + 20)
        self.s = [(d[q:q + 8].strip(b'\0').decode(), *struct.unpack_from('<IIII', d, q + 8)) for q in (pe + 24 + o + 40 * i for i in range(n))]
        self.cod = next(x for x in self.s if x[0] == '.text')
        L = C.CDLL(glob.glob('D:/Rust/rustup/toolchains/*llvm/bin/libLLVM*.dll')[0]); self.L = L
        for x in ('TargetInfo', 'TargetMC', 'Disassembler'): getattr(L, 'LLVMInitializeX86' + x)()
        L.LLVMCreateDisasmCPUFeatures.restype = C.c_void_p; L.LLVMCreateDisasmCPUFeatures.argtypes = [C.c_char_p] * 3 + [C.c_void_p, C.c_int, C.c_void_p, C.c_void_p]
        L.LLVMDisasmInstruction.restype = C.c_size_t; L.LLVMDisasmInstruction.argtypes = [C.c_void_p, C.c_char_p, C.c_uint64, C.c_uint64, C.c_char_p, C.c_size_t]
        L.LLVMSetDisasmOptions.argtypes = [C.c_void_p, C.c_uint64]
        self.m = L.LLVMCreateDisasmCPUFeatures(b'x86_64-w64-windows-gnu', b'x86-64-v4', b'', None, 0, None, None); L.LLVMSetDisasmOptions(self.m, 4)
    def rva(self, o): return next(v + o - p for _, t, v, r, p in self.s if p <= o < p + r)
    def pos(self, a): return next((p + a - v for _, t, v, r, p in self.s if v <= a < v + r), None)
    def donde(self, x):
        """RVA de cada copia alineada de un doble en las secciones de datos."""
        b, r = struct.pack('<d', x), []
        for n, t, v, s, p in self.s:
            if n == '.text' or not s: continue
            i = self.d.find(b, p, p + s)
            while i >= 0:
                if (i - p) % 8 == 0: r.append(v + i - p)
                i = self.d.find(b, i + 1, p + s)
        return r
    def usos(self, xs):
        """Dónde el código lee cada constante: todos los desplazamientos de 32 bits relativos a RIP."""
        import array
        _, t, v, s, p = self.cod; q = {a: x for x in xs for a in self.donde(x)}; r = {x: [] for x in xs}
        for k in range(4):
            a = array.array('i', self.d[p + k:p + k + (s - k) // 4 * 4])
            for i, w in enumerate(a):
                if (z := q.get(v + k + 4 * i + 4 + w)) is not None: r[z].append(v + k + 4 * i)
        return {x: sorted(l) for x, l in r.items()}
    def lista(self, a, n):
        o = self.pos(a); r = []
        for _ in range(n):
            b = C.create_string_buffer(200); k = self.L.LLVMDisasmInstruction(self.m, self.d[o:o + 16], 16, a, b, 200)
            r.append((a, b.value.decode().strip().replace('\t', ' ') if k else '??')); k = k or 1; a += k; o += k
        return r
    def principio(self, a):
        """El principio de la función: la tabla .pdata."""
        n, t, v, s, p = next(x for x in self.s if x[0] == '.pdata')
        for i in range(p, p + t, 12):
            x, y, _ = struct.unpack_from('<III', self.d, i)
            if x <= a < y: return x, y
if __name__ == '__main__':
    e = Exe(); xs = [float(x) for x in sys.argv[1:]]; u = e.usos(xs); vistas = set()
    for a in u[xs[0]]:
        f = e.principio(a)
        if f and f not in vistas and all(any(f[0] <= b < f[1] for b in u[x]) for x in xs[1:]):
            vistas.add(f); print('función', hex(f[0]), 'de', f[1] - f[0], 'bytes')
