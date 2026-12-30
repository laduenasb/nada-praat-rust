# SPDX-License-Identifier: GPL-3.0-or-later
"""Genera src/lapack/gen.rs y src/fft/gen.rs: python genera_c.py <carpeta praat-fuente>"""
import os, re, sys
from c_a_rust import funciones, sin_comentarios, traduce
F = sys.argv[1]; AQUI = os.path.dirname(os.path.abspath(__file__))
def lee(x): return open(os.path.join(F, x), encoding='utf8', errors='replace').read()
def escribe(x, cab, t):
    os.makedirs(os.path.dirname(os.path.join(AQUI, x)), exist_ok=True)
    open(os.path.join(AQUI, x), 'w', encoding='utf8', newline='\n').write(cab + 'modulo! {\n' + t + '\n}\n')
c = {}
for f in 'blas lapack lapack_dg lapack_dlaq lapack_dlar lapack_ds lapack_dt'.split(): c.update(funciones(sin_comentarios(lee(f'external/clapack/{f}.cpp'))))
P, I, B, D = '*mut u8', '*mut i64', '*mut bool', '*mut f64'
MANO = {'ilaenv_': ([I, P, P, I, I, I, I], 'i64'), 'dlamch_': ([P], 'f64'), 'lsame_': ([P, P], 'bool'), 'xerbla_': ([P, I], 'i64'),
        's_cat': ([P, '*mut *mut u8', I, I, 'i64'], '()'), 's_copy': ([P, P, 'i64', 'i64'], '()'), 's_cmp': ([P, P, 'i64', 'i64'], 'i64'),
        'd_sign': ([D, D], 'f64'), 'd_lg10': ([D], 'f64'), 'pow_dd': ([D, D], 'f64'), 'pow_di': ([D, I], 'f64')}
RAICES = ['dgesvd_', 'dpotf2_', 'dtrtri_', 'dtrti2_', 'dsytrf_', 'dsytri_', 'dstevr_', 'dggsvd_', 'dsyev_', 'dgeev_', 'dhseqr_']
orden, pend = [], list(RAICES)
while pend:
    x = pend.pop()
    if x in orden or x in MANO or x not in c: continue
    orden.append(x); pend += re.findall(r'\b(\w+)\s*\(', c[x])
escribe('src/lapack/gen.rs', '''// SPDX-License-Identifier: GPL-3.0-or-later
// Generado por genera_c.py a partir de external/clapack de Praat (LAPACK 3.1.1 y BLAS: Univ. of Tennessee, Univ. of California Berkeley,
// NAG Ltd.; adaptado por David Weenink). LAPACK y BLAS se distribuyen con la licencia BSD modificada. No se edita a mano.
''', traduce(c, sorted(orden), MANO))
c = funciones(sin_comentarios(lee('dwsys/NUMfft_core.h')))
escribe('src/fft/gen.rs', '''// SPDX-License-Identifier: GPL-3.0-or-later
// Generado por genera_c.py a partir de dwsys/NUMfft_core.h de Praat (FFTPACK, de Paul N. Swarztrauber; en C por Monty, de Ogg Vorbis;
// adaptado por David Weenink). No se edita a mano.
''', traduce(c, list(c), {}))
print(len(orden), 'funciones de LAPACK y BLAS;', len(c), 'de FFTPACK')
