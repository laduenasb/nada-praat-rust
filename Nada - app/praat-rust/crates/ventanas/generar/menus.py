# SPDX-License-Identifier: GPL-3.0-or-later
"""Cómo llena Praat 7.0.04 sus menús: cada praat_addMenuCommand, praat_addAction, praat_addFixedButtonCommand y praat_removeAction, en el orden del programa y con sus banderas. Escribe ../src/menus.txt.

El registro de praat-ordenes guarda el resultado, sin las banderas que solo importan a la ventana (atajos, casillas, colores). Usa el mismo intérprete de C++.
"""
import pathlib, sys
sys.dont_write_bytecode = True
aqui = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(aqui.parents[1] / 'ordenes/generar'))
import registro as r
from registro import cadena, clase, num, cb
sal = []
esc = lambda s: '\\N' if s is None else str(s).replace('\\', '\\\\').replace('\t', '\\t').replace('\n', '\\n')
fila = lambda *a: sal.append('\t'.join(esc(x) for x in a))
_menu, _accion, _simple = r.pon_menu, r.pon_accion, r.simple
def pon_menu(t, a, env):
    fila('M', *(cadena(x, donde=t) for x in a[:4]), num(a[4], env), cb(a[5])); _menu(t, a, env)
def pon_accion(t, a, env):
    k = (len(a) - 4) // 2
    fila('A', cadena(a[-4], donde=t), cadena(a[-3], donde=t), num(a[-2], env), cb(a[-1]), *[y for i in range(k) for y in (clase(a[2 * i], env), num(a[2 * i + 1], env))]); _accion(t, a, env)
def simple(q, env):
    n = q[0].s
    if n in ('praat_addFixedButtonCommand', 'praat_removeAction') and q[1].s == '(':
        a, _ = r.argumentos(q, 1)
        if n[6] == 'a': fila('B', cadena(a[1]), cb(a[2]), num(a[3], env), num(a[4], env))
        else: fila('R', *(clase(x, env) for x in a[:3]), cadena(a[3], donde=q[0]))
    _simple(q, env)
r.pon_menu, r.pon_accion, r.simple = pon_menu, pon_accion, simple
if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8')
    r.lee()
    for f, a in (('praat_addMenus', ['*']), ('praat_addFixedButtons', ['*']), ('praat_picture_init', ['*']), ('praat_uvafon_init', []), ('praat_addMenus2', [])): sal.append('# ' + f); r.ejecuta(f, a)
    sal.append('# praat_run')
    fila('M', 'Objects', 'Praat', '-- quit --', None, 0, None)
    fila('M', 'Objects', 'Praat', 'Quit Praat', None, 0x100000 | ord('Q') | 0x200000, 'DO_Quit')
    fila('M', 'Objects', 'Praat', 'Quit', None, 0x80000 | 0x200000, 'DO_Quit')
    cab = ['# Generado por generar/menus.py desde los praat_*.cpp de Praat 7.0.04 (GPL). No editar.',
           '# M ventana menú título después banderas función · A título después banderas función clase n… · B botón función x y · R clases título']
    (aqui.parent / 'src/menus.txt').write_text('\n'.join(cab + sal) + '\n', encoding='utf8', newline='\n')
    print({k: sum(x[:2] == k + '\t' for x in sal) for k in 'MABR'})
