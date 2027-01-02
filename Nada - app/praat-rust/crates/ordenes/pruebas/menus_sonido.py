# SPDX-License-Identifier: GPL-3.0-or-later
"""Cada orden que registran praat_Sound_init y praat_David_init (y sus ayudantes) está en src/registro.txt con el mismo
título, profundidad, ocultación y clases. Lector propio del C++, aparte de generar/registro.py."""
import pathlib, re, sys
aqui = pathlib.Path(__file__).resolve()
fuente = aqui.parents[5] / 'Laboratorio/praat-fuente'
menus, acciones = [], []
for l in (aqui.parents[1] / 'src/registro.txt').read_text(encoding='utf8').split('\n'):
    c = l.split('\t')
    if c[0] == 'M': menus.append((c[1], c[2], c[3], int(c[4]), c[5] == '1', c[6], c[7]))
    if c[0] == 'A': acciones.append((c[1], int(c[2]), c[3] == '1', c[4], c[5], c[6:]))

def argumentos(t, i):
    nivel, a, q = 0, '', []
    while True:
        x = t[i]
        if x in '"\'' and not (x == "'" and t[i - 1].isalnum()):
            j = i + 1
            while t[j] != x: j += 2 if t[j] == '\\' else 1
            a += t[i:j + 1]; i = j + 1; continue
        if x in '([{': nivel += 1
        if x in ')]}':
            nivel -= 1
            if nivel == 0: q.append(a[1:].strip()); return q, i
        if x == ',' and nivel == 1: q.append(a[1:].strip()); a = ' '; i += 1; continue
        a += x; i += 1

def cadena(s):
    if s in ('nullptr', '0'): return None
    m = re.findall(r'U?"((?:[^"\\]|\\.)*)"', s)
    return ''.join(m).encode().decode('unicode_escape').encode('latin1').decode('utf8') if m else '?' + s

def banderas(s):
    v = 0
    for p in re.split(r'[|+]', s.replace(' ', '')):
        m = re.fullmatch(r'GuiMenu_DEPTH_(\d)', p)
        if m: v |= int(m[1]) << 16
        elif p == 'GuiMenu_HIDDEN': v |= 0x80000
        elif p == 'GuiMenu_UNHIDABLE': v |= 0x100000
        elif p.startswith('GuiMenu_DEPRECATED'): v |= 0x880000
        elif p.startswith('GuiMenu_'): pass
        elif re.fullmatch(r"[0-9']+", p): v |= int(p.replace("'", ''))
        elif re.fullmatch(r"U?'.'", p): pass
        elif p.startswith('0x'): v |= int(p.replace("'", ''), 16)
    return v

def repartir(titulo, fl):
    partes = titulo.split(' || ')
    if len(partes) > 1 and fl < 8: fl *= 0x10000
    for k, p in enumerate(partes):
        f = fl | (0x80000 if k else 0)
        if f > 7: yield p, (f & 0x70000) >> 16, bool(f & 0x80000) and not f & 0x100000
        else: yield p, f, False

total, faltan = 0, []
for arch in ['fon/praat_Sound.cpp', 'dwtools/praat_David_init.cpp']:
    t = (fuente / arch).read_text(encoding='utf8')
    t = re.sub(r'("(?:[^"\\\n]|\\.)*")|//[^\n]*|/\*.*?\*/', lambda m: m[1] or '\n' * m[0].count('\n'), t, flags=re.S)
    t = re.sub(r'(?ms)^[ \t]*#if(?: 0|def HAVE_PULSEAUDIO)\b.*?^[ \t]*#(endif|elif 0)\b', lambda m: '\n' * m[0].count('\n'), t)
    # Las órdenes dentro de una función auxiliar con parámetro de clase se comprueban con cada clase con que se llama.
    ayudantes = {}
    defs = {m[1]: (re.findall(r'ClassInfo (\w+)', m[2]), m.end(), t.index('\n}', m.end()))
            for m in re.finditer(r'(?m)^(?:static )?void (\w+) \((ClassInfo \w+(?:, ClassInfo \w+)*)\) \{', t)}
    def entornos_de(nombre):
        params = defs[nombre][0]; r = []
        for m in re.finditer(r'(?m)^[ \t]+%s \(([\w ,]*)\);' % nombre, t):
            args = [x.strip() for x in m[1].split(',')]
            fuera = [n for n, (_, i, f) in defs.items() if i <= m.start() < f]
            for e in (entornos_de(fuera[0]) if fuera else [{}]):
                r.append({p: e.get(x, x) for p, x in zip(params, args)})
        return r
    for nombre, (_, i, f) in defs.items():
        ayudantes[(i, f)] = entornos_de(nombre)
    for m in re.finditer(r'praat_add(Action[1234]|MenuCommand) \(', t):
        if t[m.start() - 5:m.start()] == 'void ': continue
        a, _ = argumentos(t, m.end() - 1)
        linea = t.count('\n', 0, m.start()) + 1
        entornos = [{}]
        for (i, f), llamadas in ayudantes.items():
            if i <= m.start() < f: entornos = llamadas
        for env in entornos:
            if m[1] == 'MenuCommand':
                v, me, tit, fl = cadena(a[0]), cadena(a[1]), cadena(a[2]), banderas(a[4])
                if tit is None or tit.startswith('?'): faltan.append((arch, linea, 'título no literal', a[2])); continue
                for p, prof, ocu in repartir(tit, fl):
                    total += 1
                    if not any(x[:5] == (v, me, p, prof, ocu) for x in menus):
                        faltan.append((arch, linea, v, me, p, prof, ocu, [x[:5] for x in menus if x[:3] == (v, me, p)]))
            else:
                k = (len(a) - 4) // 2
                cl = sorted((env.get(a[2*i], a[2*i])[5:], banderas(a[2*i+1]) if a[2*i+1] != '0' else 0) for i in range(k) if a[2*i] != 'nullptr')
                tit, fl = cadena(a[-4]), banderas(a[-2])
                if tit is None or tit.startswith('?'): faltan.append((arch, linea, 'título no literal', a[-4])); continue
                for p, prof, ocu in repartir(tit, fl):
                    total += 1
                    def igual(x):
                        c = x[5]
                        return x[0] == p and x[1] == prof and x[2] == ocu and sorted((c[i], int(c[i+1])) for i in range(0, len(c), 2) if c[i]) == cl
                    if not any(igual(x) for x in acciones):
                        faltan.append((arch, linea, p, prof, ocu, cl, [x[:3] + (x[5],) for x in acciones if x[0] == p and cl and cl[0][0] in x[5]][:3]))
for f in faltan[:60]: print(f)
print(total, 'registros comprobados,', len(faltan), 'sin pareja')
