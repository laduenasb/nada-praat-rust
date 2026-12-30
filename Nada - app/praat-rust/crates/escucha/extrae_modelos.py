# SPDX-License-Identifier: GPL-3.0-or-later
"""Saca los tres modelos que Praat lleva dentro (external/whispercpp) a datos/*.bin. Uso: python extrae_modelos.py"""
import pathlib, re
aqui = pathlib.Path(__file__).resolve().parent
f = aqui.parents[3] / 'Laboratorio/praat-fuente'; w = f / 'external/whispercpp'
def cadena(n):
    t = (w / n).read_text(encoding='latin-1'); largo = int(re.search(r'\[(\d+)\]', t)[1])
    r = bytearray(); esc = {'n': 10, 't': 9, 'r': 13, 'a': 7, 'b': 8, 'f': 12, 'v': 11, '"': 34, '\\': 92, "'": 39, '?': 63}
    for l in t.split('\n'):
        l = l.rstrip('\r'); m = re.match(r'^\s*"(.*)";?.*$', l)
        if not m: continue
        s = l[l.index('"') + 1:l.rindex('"')]
        for x in re.finditer(r'\\([0-7]{1,3})|\\(.)|([^\\])', s):
            r.append(int(x[1], 8) if x[1] else esc[x[2]] if x[2] else ord(x[3]))
    assert len(r) == largo - 1, (n, len(r), largo)
    return bytes(r)
(aqui / 'datos').mkdir(exist_ok=True)
for n, s in (('model-ggml-segmentation.cpp', 'segmentacion.bin'), ('model-ggml-embedding.cpp', 'embedding.bin')):
    b = cadena(n); (aqui / 'datos' / s).write_bytes(b); print(s, len(b))
t = (w / 'ggml-silero-vad-model-data.h').read_text(encoding='latin-1'); b = bytes(int(x, 16) for x in re.findall(r'0x([0-9a-fA-F]{2})\b', t[t.index('{'):]))
assert b == (f / 'generate/silero/ggml-silero-v6.2.0.bin').read_bytes(); (aqui / 'datos/silero.bin').write_bytes(b); print('silero.bin', len(b))
