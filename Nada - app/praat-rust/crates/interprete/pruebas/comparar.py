# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara praat-script con Praat.exe: salida, éxito y texto del error.

  python comparar.py [oficiales] [propias] [casos] [barrido[:i/n]] [-v] [filtro=texto]

oficiales: guiones de praat-fuente/test que no abren ventanas, no suenan ni escriben archivos.
propias:   pruebas/*.praat.   casos: bloques de pruebas/casos.txt y una expresión por línea de pruebas/expresiones.txt.
barrido:   cada función de la tabla con argumentos de todos los tipos, para comprobar los mensajes de error.
Nunca se usa --FULL-TRUST. Los guiones generados van a una carpeta temporal que se borra."""
import concurrent.futures as cf, os, re, subprocess, sys, tempfile, time
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parents[4]
PRAAT = RAIZ / 'Praat.exe'
NUESTRO = Path(os.environ.get('PRAAT_SCRIPT', r'D:\Rust\obra\nada-interprete\release\praat-script.exe'))
TEST = RAIZ / 'Laboratorio' / 'praat-fuente' / 'test'
CARPETAS = 'script num sys melder fon stat gram kar dwsys dwtools'.split()
FUERA = re.compile(r'_GUI_|100MB|[sS]peed|parallel|SpeechSynth|progress')
# Escriben, suenan, graban o abren ventanas.
PELIGRO = re.compile(r'^[^#;\n]*?(\b(writeFile|appendFile|deleteFile|createFolder|createDirectory|runSystem|runSubprocess|system|filedelete|fileappend|fappendinfo|moveFile|beginPause|pauseScript|demo\w*|chooseReadFile\w*)\b|\b(Save|Write|Append) .*\bfile|\bPlay\b|\bRecord|View|Edit\s*$|>\s*[\w./]+\.\w+\s*$)', re.M)
NO_BARRER = re.compile(r'File|Folder|Directory|system|Subprocess|demo|Demo|ause|choose|Trust|runScript|runNotebook|exitScript|date|random|clock|stopwatch|editor')
ARGS = ['', '1', '-2.5', '"ab"', '{ 3, 1, 2 }', '{{ 1, 2 }, { 3, 4 }}', '{ "b", "a" }', '1, 2', '"ab", "b"', '{ 3, 1 }, 2', '{ 3, 1 }, { 2, 5 }', '{{ 1, 2 }, { 3, 4 }}, {{ 5, 6 }, { 7, 8 }}', '1, 2, 3', '"abcb", "b", "c", 1', '"ab", 5, "x"', '0.3, 4, 5, 6']

def corre(orden, guion, args):
    try:
        r = subprocess.run([str(orden), '--run', '--utf8', '--no-pref-files', str(guion), *args], capture_output=True, timeout=20, stdin=subprocess.DEVNULL, creationflags=0x08000000)
    except subprocess.TimeoutExpired:
        return None
    f = lambda b: b.decode('utf-8', 'replace').lstrip('\ufeff').replace('\r\n', '\n')
    return f(r.stdout), r.returncode == 0, f(r.stderr)

def una(t):
    nombre, guion, args = t
    a = corre(PRAAT, guion, args)
    b = corre(NUESTRO, guion, args)
    if a is None: return nombre, 'sin referencia', ('', False, ''), b
    if a == b: return nombre, 'igual', a, b
    if b is None: return nombre, 'difiere', a, b
    pendiente = re.search(r'Pendiente|not available for current selection|” not recognized\.\n', b[2]) and not ('not available' in a[2] and 'not available' in b[2])
    k = re.sub(r'[\d.e+-]+', '0', a[0]).startswith(re.sub(r'[\d.e+-]+', '0', b[0].rstrip('\n')))
    if pendiente and k: return nombre, 'pendiente', a, b
    otra = corre(PRAAT, guion, args)
    if otra != a: # tiempos o azar: se comparan sin mirar los números
        m = lambda r: (re.sub(r'[\d.e+-]+', '0', r[0]), r[1], r[2])
        return nombre, 'igual salvo tiempos o azar' if m(a) == m(b) else 'difiere', a, b
    return nombre, 'difiere', a, b

def principal():
    quiere = [a for a in sys.argv[1:] if a != '-v' and '=' not in a] or ['oficiales', 'propias', 'casos']
    filtro = next((a.split('=', 1)[1] for a in sys.argv[1:] if a.startswith('filtro=')), '')
    detalle = '-v' in sys.argv
    t0 = time.time()
    with tempfile.TemporaryDirectory(prefix='nada-') as tmp:
        tmp, tareas = Path(tmp), []
        def temporal(nombre, texto):
            f = tmp / f'{len(tareas)}.praat'
            f.write_text(texto + '\n', encoding='utf-8', newline='\n')
            tareas.append((nombre, f, []))
        if 'oficiales' in quiere:
            saltados = []
            for c in CARPETAS:
                for f in sorted((TEST / c).glob('*.praat')):
                    if c == 'sys' and f.name.startswith('graphics'):   # dibujan: una copia sin lo que escribe, y al final el estado de la ventana
                        b = f.read_bytes(); g = b.decode('utf-16' if b[:2] in (b'\xff\xfe', b'\xfe\xff') else 'utf-8-sig')
                        g = re.sub(r'(?m)^Save .*$', '', re.sub(r'\r\n?', '\n', g).split(';exit')[0])
                        (tmp / 'paul.png').write_bytes((f.parent / 'paul.png').read_bytes())
                        temporal(f'{c}/{f.name} (sin guardar)', 'random_initializeWithSeedUnsafelyButPredictably (5489)\n' + g + '\ni$ = Picture settings report\nappendInfoLine: i$'); continue
                    if FUERA.search(f.name) or PELIGRO.search(f.read_bytes().decode('utf-8', 'replace')): saltados.append(f'{c}/{f.name}')
                    else: tareas.append((f'{c}/{f.name}', f, []))
            print(f'oficiales no ejecutados ({len(saltados)}): ' + ' '.join(saltados))
        if 'propias' in quiere:
            for f in sorted(AQUI.glob('*.praat')):
                m = re.match(r'# args: (.*)', f.read_text(encoding='utf-8'))
                tareas.append((f.name, f, re.findall(r'"([^"]*)"', m[1]) if m else []))
        if 'casos' in quiere:
            for i, l in enumerate((AQUI / 'expresiones.txt').read_text(encoding='utf-8').splitlines()):
                if l.strip() and not l.startswith('//'): temporal(f'expresión {i + 1}: {l}', f'writeInfoLine: {l}')
            for i, b in enumerate((AQUI / 'casos.txt').read_text(encoding='utf-8').split('\n---\n')): temporal(f'caso {i + 1}: ' + b.strip().replace('\n', ' | ')[:90], b)
        for q in quiere:
            if q.startswith('barrido'):
                nombres = re.findall(r'"((?:[^"\\]|\\.)*)"', (AQUI.parent / 'src' / 'simbolos.rs').read_text(encoding='utf-8'))
                nombres = [n for n in dict.fromkeys(nombres) if re.fullmatch(r'[A-Za-z][\w.]*[$#]*', n) and not NO_BARRER.search(n) and not n.startswith('_')]
                todo = [(n, a) for n in nombres for a in ARGS]
                if ':' in q: i, n = map(int, q.split(':')[1].split('/')); todo = todo[i::n]
                for n, a in todo: temporal(f'{n} ({a})', f'writeInfoLine: {n} ({a})')
        tareas = [t for t in tareas if filtro in t[0]]
        cuenta, lista = {}, {}
        with cf.ThreadPoolExecutor(int(os.environ.get('HILOS', 2))) as ex:
            for nombre, r, a, b in ex.map(una, tareas):
                cuenta[r] = cuenta.get(r, 0) + 1
                lista.setdefault(r, []).append(nombre)
                if r == 'difiere' or (detalle and r != 'igual'):
                    print(f'--- {r}: {nombre}')
                    if b is None: print('   nuestro: más de 20 s'); continue
                    for que, x, y in (('salida', a[0], b[0]), ('error', a[2], b[2])):
                        if x != y:
                            x, y = x.split('\n'), y.split('\n')
                            k = next((k for k, (p, q) in enumerate(zip(x, y)) if p != q), min(len(x), len(y)))
                            print(f'   {que} línea {k + 1}\n     Praat: {" | ".join(x[k:k + 3])[:300]}\n     aquí:  {" | ".join(y[k:k + 3])[:300]}')
                    if a[1] != b[1]: print(f'   éxito: Praat {a[1]}, aquí {b[1]}')
        for r in ('pendiente', 'igual salvo tiempos o azar', 'sin referencia'):
            if r in lista and len(lista[r]) < 90: print(f'{r}: ' + ' ; '.join(x[:60] for x in lista[r]))
        print(cuenta, f'{time.time() - t0:.0f} s')
sys.stdout.reconfigure(encoding='utf-8')
principal()
