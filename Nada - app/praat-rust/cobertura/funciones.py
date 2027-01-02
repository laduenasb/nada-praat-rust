"""Recuento por función: qué funciones de los .cpp propios de Praat están en el Rust.

    python -B -X utf8 cobertura/funciones.py [-v paquete]     (desde praat-rust)

Estados, por nombre y sin mirar si el código es correcto:
  definida  hay una `fn` (o macro, tipo o constante) con ese nombre en algún crate
  usada     el nombre sale en el código, pero no como definición
  citada    solo sale en un comentario o un texto
  ausente   no sale
Las revisiones a mano de funciones/<paquete>.tsv mandan sobre lo anterior. Columnas:
  archivo <tab> función <tab> estado <tab> dónde está en Rust <tab> nota
con estado traducida | equivale (con otro nombre o dentro de otra) | plataforma (solo macOS o Linux) | pendiente.
No cuenta las páginas del manual (manual_*.cpp), que tienen su propio crate, ni external/.
"""
import re, pathlib, collections, sys
AQUI = pathlib.Path(__file__).resolve().parent
RUST = AQUI.parent / 'crates'
CPP = AQUI.parents[2] / 'Laboratorio' / 'praat-fuente'
CARPETAS = 'melder sys dwsys stat fon foned dwtools LPC EEG gram FFNet artsynth sensors kar main'.split()
PAQUETES = {
    'base': r'melder/(?!melder_audio|melder_play)|sys/(Thing|Data|Collection|Simple|Strings|Formula|Interpreter|praat_script|Script|Notebook)\w*\.cpp',
    'audio': r'melder/melder_(audio|play)|fon/(Sound_files|Sound_audio|LongSound|SpeechRecognizer|praat_Sound)|foned/SoundRecorder|dwtools/(Sound_extensions|SpeechSynth|praat_David)',
    'ventanas': r'sys/|foned/|main/|dwtools/\w*Editor|fon/(Photo|Movie|praat_)|EEG/|gram/\w*Editor|kar/',
    'calculo': r'',
}
clave = lambda s: s.lower().replace('_', '')

def sin_comentarios(t):
    t = re.sub(r'/\*.*?\*/', lambda m: '\n' * m[0].count('\n'), t, flags=re.S)
    return re.sub(r'//[^\n]*', '', t)

def rust():
    definida, usada, citada = set(), set(), set()
    for f in RUST.rglob('*.rs'):
        if 'target' in f.parts: continue
        t = f.read_text(encoding='utf8', errors='replace')
        citada |= {clave(x) for x in re.findall(r'\w+', t)}
        c = re.sub(r'"(?:\\.|[^"\\])*"', '""', sin_comentarios(t), flags=re.S)
        usada |= {clave(x) for x in re.findall(r'\w+', c)}
        definida |= {clave(x) for x in re.findall(r'\b(?:fn|macro_rules!|struct|enum|trait|const|static|type)\s+(\w+)', c)}
    return definida, usada, citada

def cierre(t, i, a, b):
    n = 0
    for m in re.compile('[' + re.escape(a + b) + ']').finditer(t, i):
        n += 1 if m[0] == a else -1
        if n == 0: return m.start()
    return len(t) - 1

NO = re.compile(r'(FORM|DIRECT|Thing_implement|MODIFY|static_assert|EDITOR|if|for|while|switch|return)')
def funciones(f):
    t = sin_comentarios(f.read_text(encoding='utf8', errors='replace'))
    t = re.sub(r"'(\\.|[^'\\])'", lambda m: ' ' * len(m[0]), re.sub(r'"(?:\\.|[^"\\\n])*"', lambda m: ' ' * len(m[0]), t))
    for m in re.finditer(r'(?m)^(?!\s|#|\}|return|else|if|for|while|switch|typedef|using)([\w:<>,\*& \[\]]*?)[\s\*&]((?:struct\w+ *:: *)?~?\w+) *\(', t):
        if NO.match(m[2]): continue
        j = cierre(t, m.end() - 1, '(', ')')
        k = re.match(r'\s*(noexcept|const|override|\s)*\{', t[j + 1:j + 200])
        if not k: continue
        s = j + k.end(); e = cierre(t, s, '{', '}')
        yield re.sub(r'\s', '', m[2]), t.count('\n', 0, m.start()) + 1, t.count('\n', s, e) + 1

def main():
    definida, usada, citada = rust()
    mano = {}
    for f in (AQUI / 'funciones').glob('*.tsv'):
        for l in f.read_text(encoding='utf8').splitlines():
            c = l.split('\t')
            if len(c) >= 3 and c[0] != 'archivo': mano[c[0], re.sub(r'\s', '', c[1])] = c[2]
    cuenta = collections.defaultdict(collections.Counter); lineas = collections.Counter(); filas = []; vistos = set()
    for d in CARPETAS:
        for f in sorted((CPP / d).rglob('*.cpp')):
            a = f.relative_to(CPP).as_posix()
            if '/manual_' in a: continue
            paq = next(p for p, r in PAQUETES.items() if re.match(r, a))
            for n, l, k in funciones(f):
                b = clave(n.split('::')[-1])
                e = mano.get((a, n)) or ('definida' if b in definida else 'usada' if b in usada else 'citada' if b in citada else 'ausente')
                vistos.add((a, n)); cuenta[paq][e] += 1; cuenta['total'][e] += 1; lineas[e] += k; filas.append((paq, a, n, l, k, e))
    for m in mano.keys() - vistos: print('sin función en el C++:', *m)
    hechas = ('definida', 'traducida', 'equivale')
    for p, c in cuenta.items():
        t = sum(c.values()) - c['plataforma']; h = sum(c[x] for x in hechas)
        print(f'{p:9} {h}/{t} = {100 * h / t:.1f} %  ', dict(c))
    print('líneas del C++ por estado', dict(lineas))
    if '-v' in sys.argv:
        p = sys.argv[sys.argv.index('-v') + 1]
        for q, a, n, l, k, e in filas:
            if q == p and e not in hechas + ('plataforma',): print(f'{a}:{l}\t{n}\t{k}\t{e}')
main()
