# SPDX-License-Identifier: GPL-3.0-or-later
"""Como menus_sonido.py (cuyo lector reutiliza), para las tablas praat_*_init de cálculo. Además de título, profundidad,
ocultación, clases y números, exige la misma función y avisa de las órdenes que piden una posición «después de»."""
import pathlib, re

aqui = pathlib.Path(__file__).resolve()
archivos = ['stat/praat_Stat.cpp', 'stat/praat_TableOfReal.cpp', 'LPC/praat_LPC_init.cpp', 'gram/praat_gram.cpp',
            'FFNet/praat_FFNet_init.cpp', 'artsynth/praat_Artsynth.cpp', 'sensors/praat_sensors_init.cpp'] + [
            f'dwtools/praat_{x}.cpp' for x in ('BSS_init', 'DataModeler_init', 'HMM_init', 'KlattGrid_init', 'MDS_init',
                                               'MultiSampledSpectrogram')]

def prepara(t):
    """Expande las macros con parámetros que registran órdenes y las constantes de los botones."""
    for nombre, valor in re.findall(r'(?m)^static [\w ]*?\*? ?(\w+_BUTTON) *= *(U"[^"]*");', t):
        t = re.sub(r'(?m)^static [^\n]*\b%s *=[^\n]*$' % nombre, '', t)
        t = re.sub(r'\b%s\b' % nombre, lambda m: valor, t)
    macros = {}
    def guarda(m):
        if 'praat_add' not in m[3] and not re.search(r'\b[A-Z]\w*_ACTIONS?\b', m[3]): return m[0]
        macros[m[1]] = ([x.strip() for x in m[2].split(',')], m[3].replace('\\\n', '\n'))
        return '\n' * m[0].count('\n')
    t = re.sub(r'(?m)^[ \t]*#define (\w+)\(([^)]*)\)((?:.*\\\n)*.*)', guarda, t)
    for _ in range(4):
        for nombre, (params, cuerpo) in macros.items():
            def expande(m, params=params, cuerpo=cuerpo):
                args = [x.strip() for x in m[1].split(',')]
                c = cuerpo
                for q, a in zip(params, args): c = re.sub(r'\s*##\s*%s\b(\s*##\s*)?' % q, lambda _: a, c)
                for q, a in zip(params, args): c = re.sub(r'\b%s\s*##\s*' % q, lambda _: a, c)
                for q, a in zip(params, args): c = re.sub(r'(?<!#)#%s\b' % q, lambda _: '"%s"' % a, c)
                for q, a in zip(params, args): c = re.sub(r'\b%s\b(?=(?:[^"\n]*"[^"\n]*")*[^"\n]*$)' % q, lambda _: a, c, flags=re.M)
                return c.replace('\n', ' ')
            t = re.sub(r'\b%s *\(([^()]*)\);?' % nombre, expande, t)
    return t

def cambia(s, viejo, nuevo):
    assert s.count(viejo) == 1, viejo
    return s.replace(viejo, nuevo)

s = (aqui.parent / 'menus_sonido.py').read_text(encoding='utf8')
s = cambia(s, "['fon/praat_Sound.cpp', 'dwtools/praat_David_init.cpp']", repr(archivos))
s = cambia(s, "x[:5] == (v, me, p, prof, ocu) for x in menus", "x[:5] == (v, me, p, prof, ocu) and x[5] == funcion(a[-1]) for x in menus")
s = cambia(s, "return x[0] == p and", "return x[3] == funcion(a[-1]) and x[0] == p and")
s = cambia(s, "linea = t.count('\\n', 0, m.start()) + 1", "linea = t.count('\\n', 0, m.start()) + 1\n        despues = a[3] if m[1] == 'MenuCommand' else a[-3]\n        if despues not in ('nullptr', '0'): posiciones.append((arch, linea, despues))")
s = cambia(s, "    # Las órdenes dentro", "    t = prepara(t)\n    # Las órdenes dentro")
s = cambia(s, "for f in faltan[:60]: print(f)", "for f in faltan: print(f)\nfor p in posiciones: print('posición', p)")
exec(compile(s, str(aqui.parent / 'menus_sonido.py'), 'exec'),
     {'__file__': str(aqui), 'posiciones': [], 'prepara': prepara, 'funcion': lambda x: '\\N' if x in ('nullptr', '0') else x})
