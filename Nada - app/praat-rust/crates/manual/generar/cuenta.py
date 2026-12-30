# SPDX-License-Identifier: GPL-3.0-or-later
"""Comprueba, por un camino distinto del de genera.py, que en paginas/ no falta nada de los manual_*.cpp:
los títulos, y todas las letras de las cadenas de C++ que están dentro de una página."""
import collections, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from genera import *
tit = collections.Counter(); malo = 0; letras = 0
for n in ORDEN:
    c, m = n.split('/'); t = (fuente / c / f'manual_{m}.cpp').read_text(encoding='utf-8')
    p = (aqui / f'paginas/{c}_{m}.txt').read_text(encoding='utf-8')
    t = re.sub(r'\n#if 0\n.*?\n#else\n(.*?)\n#endif', r'\n\1', t, flags=re.S)
    t = re.sub(r'(?:^|(?<=\n))[ \t]*/\*.*?\*/', '', t, flags=re.S)   # páginas y párrafos comentados
    # Cada línea de una cadena cruda tiene que estar igual, en el mismo orden, en la página.
    tt = [x for x in re.findall(r'MAN_BEGIN\s*\(\s*(?:U|UR)?"(?:~~~\()?((?:[^"\\]|\\.)*?)(?:\)~~~)?"\s*,', re.sub(r'"\s*\n\s*"', '', t))]
    pp = re.findall(r'^P\t(.*?)\t', p, re.M)
    if tt != pp and [x.replace('\\"', '"') for x in tt] != [x.replace('\\\\', '\\') for x in pp]: malo += 1; print(n, 'títulos', len(tt), len(pp), [x for x in zip(tt, pp) if x[0] != x[1]][:3])
    lp = p.split('\n'); i = 0
    for b in re.findall(r'MAN_PAGES_BEGIN(.*?)MAN_PAGES_END', t, re.S):
        for l in b.split('\n'):
            if ')~~~"' in l or 'R"~~~(' in l or not l.strip() or re.match(r'\s*(Manual_|//|")', l): continue
            try: j = lp.index(l, i)
            except ValueError: malo += 1; print(n, 'falta', repr(l[:100])); continue
            i = j + 1; letras += len(l)
    # Las cadenas normales de C++, enteras, dentro de los párrafos (tras quitar comentarios y macros).
    ps = '\n'.join(x for x in lp if x[:2] in ('P\t', 'p\t'))
    for b in re.findall(r'^MAN_BEGIN(.*?)^MAN_END', t, re.S | re.M):
        for x in piezas(b + '\n', {}):
            if x.c == 'cad':
                if esc(x.v) not in ps: malo += 1; print(n, 'falta', x.v[:100])
                letras += len(x.v)
    tit.update(pp); tit.update(re.findall(r'\n#{20,}\n"(.*)"\n', p))
print(f'{sum(tit.values())} títulos ({len(tit)} distintos), {letras} letras comprobadas, {malo} faltas; repetidos:', [k for k, v in tit.items() if v > 1])
