# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara con Praat.exe la lectura de páginas de manual: «Read from file:» de archivos ManPages que enlazan otras páginas.
Los enlaces a sonidos y guiones que no existen salen en los avisos, así que se comprueba qué enlaces saca Praat de cada párrafo,
qué páginas lee y en qué orden, y los errores. Uso: leer.py <carpeta de trabajo> <semilla> <casos>"""
import concurrent.futures as cf, pathlib, random, shutil, subprocess, sys
o = pathlib.Path(sys.argv[1]); s0, n = int(sys.argv[2]), int(sys.argv[3]); raiz = pathlib.Path(__file__).resolve().parents[5]
leer = pathlib.Path('D:/Rust/obra/nada-manual/release/examples/leer.exe'); d = o / f'leer-{s0}'; d.mkdir()
def sopa(r, n):
    cuenta = lambda: r.choice(['a', 'b.wav', 'c d', 'é', 'x/y.wav', 'n1', 'z:', 'm#', 'q_', 'w+'])
    p = ['@@\\FI', '@@\\SC', '@@\\FI', '@@', '@', '|', '||', '`', '``', '@`', '@`\\FI', '\\@{\\FI', '\\#@{\\FI', '\\`{\\FI', '\\#`{\\FI', '\\@{', '\\bu', '\\@}', '\\', '}', '{', ':', '#', '%', ' ', '\t', '"', '"', ' ', '@', '@@Pag2@', '@Pag1', '@@pag 3|x@', '@@Pag#4@', '@@pag$5@', '@`Pag6`', '@pag7']
    return ''.join(r.choice(p) if r.random() < .65 else cuenta() for _ in range(n)) + r.choice(['', '@', '}', '`'])
def linea(r):
    return r.choice(['', '', '', '', '- ', '* ', '• ', ', ', ',', '| ', ': ', ':', '> ', '~ ', '//', '===', '---', '1. ', '(12) ', '1.2. ', '1.', '    ', '\t', '\t- ', '\t\t: ', '        | ', '  > ', '`', '   ']) + sopa(r, r.randint(0, 9))
def cuaderno(r, t):
    if r.random() < .01: return r.choice(['"', '"a', '""\nyo\n', f'"{t}"', f'"{t}" x\nyo'])
    l = [f'"{t}"', 'Autor 2020'] + r.choice([[], ['Recording time: 3'], ['Otra cosa: 1', 'Rec: 2']]) + ['']
    for _ in range(r.randint(1, 9)):
        k = r.random()
        if k < .12: l += ['`'] + [linea(r) for _ in range(r.randint(0, 3))] + ['`']
        elif k < .3: l += [r.choice(['{', '{- 4x3', '{;', '{5x', '{ 3.5x2.5 ;'])] + [r.choice(['\t', '', 'procedure ', '\tDraw: ', '\\#{Paint} ', 'endproc']) + sopa(r, 4) for _ in range(r.randint(0, 3))] + (['}'] if r.random() < .97 else [])
        else: l += [linea(r)] * r.randint(1, 2) + ([''] if r.random() < .3 else [])
    return '\n'.join(l) + r.choice(['', '\n'])
TIPOS = 'intro entry normal list_item term tag definition code prototype formula picture script list_item1 tag2 definition3 code1 code5 caption quote3 subheader Intro'.split()
def pagina(r):
    q = lambda s: '"' + s.replace('"', '""') + '"'
    s = 'ManPagesTextFile\n' + q('Principal') + ' "Yo" ' + (r.choice(['5000000000', '-3', 'x 12', '"a"', '']) if r.random() < .06 else '20200101') + ' ' + r.choice(['0', '1.5', '0']) + '\n'
    for _ in range(r.randint(1, 6)):
        t = r.choice(TIPOS) if r.random() < .99 else 'nada'
        s += f'<{t}> ' + ('4 3 ' if t.lower() == 'script' else '') + (q(sopa(r, r.randint(1, 12))) if r.random() < .995 else r.choice(['3', '"abc', '"a"b"'])) + '\n'
    if r.random() < .02: s += '<intro> "@@\\FI' + 'l' * 510 + '@"\n'
    return s
nombres = [('Pag1', 'Pag1.man'), ('Pag2', 'Pag2.praatnb'), ('Pag 3', 'Pag_3.praatnb'), ('pag 3', 'pag_3.man'), ('Pag 3', 'Pag 3.man'), ('Pag#4', 'Pag-H4.praatnb'), ('pag$5', 'pag-S5.praatnb'), ('Pag$5', 'Pag-S5.praatnb'), ('`Pag6`', '_Pag6_.praatnb'), ('Pag7', 'Pag7.praatnb')]
for i in range(n):
    r = random.Random(s0 * 100003 + i); c = d / str(i); c.mkdir()
    (c / 'a.ManPages').write_text(pagina(r), encoding='utf-8', newline='\n')
    for t, f in nombres:
        if r.random() < .5: (c / f).write_text(cuaderno(r, t), encoding='utf-8', newline='\n')
    (c / 'g.praat').write_text('Read from file: "a.ManPages"\nappendInfoLine: "§"\n', encoding='utf-8')
def praat(i):
    try: r = subprocess.run([str(raiz / 'Praat.exe'), '--run', '--utf8', '--no-pref-files', str(d / str(i) / 'g.praat')], capture_output=True, timeout=10)
    except subprocess.TimeoutExpired: return 'COLGADO'
    s = r.stderr.decode('utf-8', 'replace').replace('\r\n', '\n')
    if r.returncode not in (0, 255, 4294967295): s += f'<código {r.returncode}>'
    return s.split('ManPages not read.')[0].strip() + ('' if 'Error: ' in s else '' if '§' in r.stdout.decode('utf-8', 'replace') else ' SIN ACABAR')
with cf.ThreadPoolExecutor(2) as e: p = list(e.map(praat, range(n)))
q = subprocess.run([str(leer), str(d)], capture_output=True, timeout=60).stdout.decode('utf-8')
q = [x.split('\n', 1)[1].strip() if '\n' in x else '' for x in ('\n' + q).split('\n#')[1:]]
mal = [i for i in range(n) if i >= len(q) or p[i] != q[i]]
print(f'semilla {s0}: {n - len(mal)} de {n} iguales; avisos {sum(x.count("Warning: ") for x in p)}, errores {sum("Error: " in x for x in p)}')
for i in mal[:6]: print('---', i, '\nPraat:', p[i][:1500], '\nRust: ', (q[i] if i < len(q) else 'FALTA')[:1500])
if not mal: shutil.rmtree(d)   # solo la carpeta que se acaba de crear
