# SPDX-License-Identifier: GPL-3.0-or-later
"""Los formularios de Praat 7.0.04 como se ven: etiquetas enteras, títulos, comentarios, líneas y formatos. Escribe ../src/formularios.txt.

El registro de praat-ordenes solo guarda lo que hace falta para ejecutar (nombres sin unidades, sin comentarios). Este
programa usa el mismo preprocesador (ordenes/generar/registro.py), en el mismo orden, y falla ante lo que no conoce.
"""
import pathlib, sys
sys.dont_write_bytecode = True
aqui = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(aqui.parents[1] / 'ordenes/generar'))
import registro as r
from registro import argumentos, cadena, texto, falla, ENUMS
sal, ajustes, dinamicos = [], [], 0
# lee_enums no mira los #if y se queda con la última rama; los sistemas de sonido son los de Windows.
ts, _ = r.preprocesa('melder/melder_enums.h', {})
for i, x in enumerate(ts):
    if x.s in ('enums_begin', 'enums_add', 'enums_alt', 'enums_end') and 'SoundSystem' in ts[i + 2].s:
        a, _ = argumentos(ts, i + 1); e = ENUMS[a[0][0].s]
        if x.s == 'enums_begin': e['v'], e['o'] = {}, []
        elif x.s == 'enums_add': e['v'][a[2][0].s] = int(a[1][0].s); e['o'].append((int(a[1][0].s), cadena(a[3])))
        elif x.s == 'enums_end': e['v'] |= {'MAX': int(a[1][0].s), 'DEFAULT': e['v'][a[2][0].s], 'MIN': e['min']}
esc = lambda s: '\\N' if s is None else str(s).replace('\\', '\\\\').replace('\t', '\\t').replace('\n', '\\n')
fila = lambda *a: sal.append('\t'.join(esc(x) for x in a))
def cad(ts, t):
    """Una cadena constante, o '=' y la expresión."""
    global dinamicos
    if not ts: return None
    try: return cadena(ts, donde=t)
    except SystemExit: dinamicos += 1; return '=' + texto(ts)
def orden(tipo, ts, i, fin):
    a, j = argumentos(ts, i + 1); t = ts[i]; n = a[0][0].s
    if tipo == 'DIRECT': return
    fila('F', n, tipo, cad(a[1], t), cad(a[2], t) if len(a) > 2 else None, cad(a[3], t) if tipo == 'FORM_SAVE' else texto(a[3]) if len(a) > 3 else None)
    if tipo != 'FORM': return
    while True:
        x = ts[j]; m = x.s
        if m in ('{', '}', ';'): j += 1; continue
        if m == 'OK': j += 1; break
        if m in ('static', 'int', 'integer', 'structMelderFile', 'constSTRVEC', 'autoSTRVEC', 'conststring32', 'MelderFolder_getFile', 'static_assert', 'constexpr', 'const', 'LOOP', 'if'):
            while ts[j].s != ';': j += 1
            continue
        if m == 'for':
            _, j = argumentos(ts, j + 1)
            if ts[j].s == '{': j += 1
            b, j2 = argumentos(ts, j + 1); m = ts[j].s; j = j2
            q = next((z for z in b[-1 if m == 'OPTION' else 3] if z.s.endswith('_getText')), None)
            txt = [w for k, w in ENUMS[q.s[:-8]]['o'] if w[0] != '\x01' and int(k) >= 1] if q else None
            if m == 'OPTION':
                if q: [fila('o', w) for w in txt]
                else: fila('ox', texto(b[0]))
            elif q:
                for k, w in enumerate(txt): fila('f', 'REAL', f'muscles[{k + 1}]', w, '0.0')
            else: falla(f'{n}: bucle {m}', x)
            continue
        if m in ('Melder_getHomeDir', 'Melder_sprint', 'NUMfindFirst'): _, j = argumentos(ts, j + 1); continue
        if x.k != 'id' or ts[j + 1].s != '(': falla(f'{n}: campo desconocido {m}', x)
        b, j = argumentos(ts, j + 1)
        if m in r.CAMPOS: fila('f', r.CAMPOS[m], texto(b[0]), cadena(b[1]), cad(b[2], x), texto(b[3]) if m == 'TEXTFIELD' else 3 if m in ('INFILE', 'OUTFILE', 'FOLDER') else 5 if m == 'FORMULA' else 1)
        elif m in r.VECT: fila('f', r.VECT[m], texto(b[0]), cadena(b[1]), cad(b[3], x), 7, texto(b[2]))
        elif m == 'REALMATRIX': fila('f', m, texto(b[0]), cadena(b[1]), '=' + texto(b[2]), 10)
        elif m == 'STRINGARRAY': fila('f', m, texto(b[0]), cadena(b[1]), '=' + ' , '.join(texto(q) for q in b[2:]), 7)
        elif m == 'STRINGARRAY_LINES': fila('f', 'STRINGARRAY', texto(b[1]), cadena(b[2]), '=' + ' , '.join(texto(q) for q in b[3:]), texto(b[0]))
        elif m == 'BOOLEAN': v = texto(b[2]); fila('f', m, texto(b[0]), cadena(b[1]), '0' if v in ('false', '0') else '=' + v if '::' in v else '1')
        elif m in ('CHOICE', 'OPTIONMENU', 'CHOICESTR', 'OPTIONMENUSTR', 'CHOICEx', 'OPTIONMENUx'): fila('f', m[:6] if m[0] == 'C' else 'OPTIONMENU', texto(b[0]), cadena(b[1]), texto(b[2]))
        elif m == 'OPTION': fila('o', cadena(b[0]))
        elif m in ('CHOICE_ENUM', 'OPTIONMENU_ENUM', 'OPTIONMENU_ENUMSTR'):
            e = ENUMS[b[0][0].s]
            # El valor por omisión es el número de la enumeración menos el mínimo más 1 (praatM.h).
            fila('f', m.split('_')[0], texto(b[1]), cadena(b[2]), e['v'][b[3][-1].s] - e['min'] + 1)
            for v, w in e['o']:
                if w[0] != '\x01': fila('o', w)
        elif m in ('LIST', 'LISTSTR'): fila('f', 'LIST', texto(b[0]), cadena(b[1]), texto(b[3]), 1, texto(b[2]))
        elif m == 'LISTNUMSTR': fila('f', 'LIST', texto(b[0]) + ' ' + texto(b[1]), cadena(b[2]), texto(b[4]), 1, texto(b[3]))
        elif m in ('HEADING', 'COMMENT', 'CAPTION'): fila('f', m, '', cad(b[0], x))
        elif m == 'MUTABLE_COMMENT': fila('f', 'COMMENT', texto(b[0]), cad(b[1], x))
        else: falla(f'{n}: macro {m}', x)
    d = j
    while ts[j].s not in ('DO', 'DO_ALTERNATIVE'): j += 1
    if j > d: ajustes.append((n, t.f, ' '.join(x.s for x in ts[d:j]))); fila('s', ' '.join(x.s for x in ts[d:j]))
r.orden = orden
if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8')
    r.lee()
    cab = ['# Generado por generar/formularios.py desde los praat_*.cpp de Praat 7.0.04 (GPL). No editar.',
           '# F función tipo título ayuda extensión/varios · f tipo variable etiqueta valor líneas formato/lista · o opción · ox opción que se calcula · s lo que se cambia antes de enseñarlo']
    (aqui.parent / 'src/formularios.txt').write_text('\n'.join(cab + sal) + '\n', encoding='utf8', newline='\n')
    print(sum(x[:2] == 'F\t' for x in sal), 'formularios,', sum(x[:2] == 'f\t' for x in sal), 'campos,', dinamicos, 'textos que se calculan,', len(ajustes), 'con ajustes')
    if '-v' in sys.argv:
        for a in ajustes: print(*a, sep=' | ')
        for x in sal:
            if x[:2] == 'f\t' and '\t=' in x and 'STRINGARRAY' not in x: print(x)
