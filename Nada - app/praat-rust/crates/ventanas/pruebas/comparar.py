# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara las ventanas de Praat.exe con las de Rust: menús, controles, botones dinámicos y formularios. Uso: python comparar.py [cuántos formularios]"""
import re, sys
from ventanas import *
NO = re.compile(r'^(Open|Read|Save|Append|Write|Record|Print|Run|New|Search|Edit|Page setup|Copy to|Go to|View|Extract visible|Create Corpus|Create SpeechR|Playback|Play|Speech recogn|SpeechR)|script|LongSound|folder|file', re.I)
MAX = int(sys.argv[1]) if sys.argv[1:] and sys.argv[1].isdigit() else 10000
def limpia(a): return [x[:5] for x in a]
def formulario(p, h, abre, titulo):
    print('  ', titulo, end='', file=sys.stderr, flush=True)
    antes = {x for _, x in p.tapa()}
    abre()
    for _ in range(100):
        n = [(a, x) for a, x in p.tapa() if x not in antes]
        if n: break
        time.sleep(.03)
    else: return ['no se abre nada']
    a, d = n[0]
    p.calma(h)
    r = [(a, clase(d), sitio(d))]
    if clase(d) == '#32770': r += [x[1:3] for x in arbol(d)]; envia(d, WM_CLOSE)
    else:
        r += limpia(arbol(d))
        b = [x[5] for x in arbol(d) if x[1] == 'Button' and x[2] == 'Cancel']
        if b: u.PostMessageW(u.GetParent(b[0]), WM_COMMAND, u.GetDlgCtrlID(b[0]) & 0xFFFF, b[0])
        else: u.PostMessageW(d, WM_CLOSE, 0, 0)
    for _ in range(100):
        if d not in {x for _, x in p.tapa()}: break
        time.sleep(.03)
    else: r.append('no se cierra')
    return r
def selecciona(p, h, cuales):
    l = next(x[5] for x in arbol(h) if x[1] == 'ListBox')
    n = envia(l, 0x18B)
    for i in range(n): envia(l, 0x185, int(i + 1 in cuales), i)
    u.PostMessageW(u.GetParent(l), WM_COMMAND, u.GetDlgCtrlID(l) & 0xFFFF | 1 << 16, l); time.sleep(.2); p.calma(h)
def lista(h):
    l = next(x[5] for x in arbol(h) if x[1] == 'ListBox'); r = []
    for i in range(envia(l, 0x18B)): b = C.create_unicode_buffer(500); q = C.c_size_t(); r.append((envia(l, 0x18A, i), envia(l, 0x187, i)))
    return r
def dinamicos(p, h):
    r = {}
    for x in arbol(h):
        if x[1] == 'Button' and x[2].startswith('\u202f'): r[x[2].strip('\u202f ').rstrip('> ')] = abre_menu(p, x[5])
    return r
def mira(f):
    r = {}
    with f() as p:
        h, d = p.ventana('Praat Objects'), p.ventana('Praat Picture'); time.sleep(1); p.calma(h)
        r['fuera'] = sorted((a, sitio(x)) for a, x in p.tapa() if a.startswith('Praat'))
        for n, v in (('objetos', h), ('dibujo', d)):
            r['menús ' + n], r['controles ' + n] = menus(v), limpia(arbol(v))
        def crea(titulo, abre, menu=h):
            abre(); f = p.ventana(titulo); p.calma(f); pulsa(p, f, 'OK'); p.calma(h)
        for _ in range(2): crea('Create Sound as pure tone', lambda: elige(p, h, 'New', 'Create Sound as pure tone...'))
        crea('Sound: To TextGrid', lambda: elige_boton(p, h, 'Annotate', 'To TextGrid...'))
        crea('Create Table with column names', lambda: elige(p, h, 'New', 'Create Table with column names...'))
        r['lista'] = lista(h)
        hechos = 0
        for n, s in (('Sound', [1]), ('2 Sound', [1, 2]), ('Sound+TextGrid', [2, 3]), ('TextGrid', [3]), ('Table', [4]), ('nada', []), ('todo', [1, 2, 3, 4])):
            selecciona(p, h, s)
            print('\n', n, file=sys.stderr, flush=True)
            r['botones ' + n], r['submenús ' + n] = limpia(arbol(h)), dinamicos(p, h)
            r['Save ' + n] = [x for x in menus(h) if x[0] == ('Save',)]
            if n in ('Sound', 'TextGrid', 'Table', '2 Sound', 'Sound+TextGrid'):
                for b, m in r['submenús ' + n].items():
                    for c, t, e, i in m:
                        if t.endswith('...') and 'apagado' not in e and not NO.search(t) and hechos < MAX: r[f'formulario {n} > {b} > {t}'] = formulario(p, h, lambda: u.PostMessageW(u.GetParent(boton(h, b)), WM_COMMAND, i, 0), t); hechos += 1
        selecciona(p, h, [1])
        for n, v in (('Objects', h), ('Picture', d)):
            for c, t, e, i in menus(v):
                t = t.split('\t')[0]
                if t.endswith('...') and 'apagado' not in e and not NO.search(t) and i and c[0] != 'Save' and hechos < MAX: r[f'formulario {n} > {" > ".join(c)} > {t}'] = formulario(p, v, lambda: u.PostMessageW(v, WM_COMMAND, i, 0), t); hechos += 1
        r['quedan'] = sorted(a for a, x in p.tapa() if a and not a.startswith('UAC'))
    return r
if __name__ == '__main__':
    a, b = mira(praat), mira(rust)
    iguales = n = 0
    for c in dict.fromkeys(list(a) + list(b)):
        x, y = a.get(c), b.get(c); n += 1
        if x == y: iguales += 1; continue
        print('DISTINTO', c)
        if x is None or y is None: print('   solo en', 'Rust' if x is None else 'Praat'); continue
        if isinstance(x, dict): x, y = [(k, q) for k, v in x.items() for q in v], [(k, q) for k, v in y.items() for q in v]
        import difflib
        for l in list(q for q in difflib.unified_diff([str(q) for q in x], [str(q) for q in y], lineterm='', n=0) if not q.startswith(('---', '+++', '@@')))[:12]: print('  ', l[:260])
    f = [c for c in a if c.startswith('formulario')]
    print(f'{iguales} de {n} apartados iguales; formularios {sum(a[c] == b.get(c) for c in f)} de {len(f)}; líneas de menú {sum(len(a[c]) for c in a if c.startswith("menús"))}')
