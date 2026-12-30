# SPDX-License-Identifier: GPL-3.0-or-later
"""Ejecuta con Praat.exe los trozos de guion de las páginas del manual que escriben texto y guarda lo que escriben, para examples/html.rs.
Uso: trozos.py <carpeta de trabajo>; lee de ella trozos.txt (examples/vuelca trozos) y h.txt (examples/html sin salidas). Un Praat a la vez."""
import pathlib, re, subprocess, sys
o = pathlib.Path(sys.argv[1]); raiz = pathlib.Path(__file__).resolve().parents[5]
def des(s): return re.sub(r'\\(.)', lambda m: {'n': '\n', 't': '\t'}.get(m[1], m[1]), s)
pag = {}
for l in (o / 'trozos.txt').read_text(encoding='utf-8').splitlines():
    t, i, h, p = l.split('\t'); pag.setdefault(t, []).append((i, des(p)))
def nombre(t): return ''.join(c if c.isalnum() or c in '_-+' else {'#': '-H', '$': '-S', '@': '-C'}.get(c, '_') for c in t)[:55] + '.html'
faltan = set(re.findall(r'"([^"]*\.html)"', (o / 'h.txt').read_text(encoding='utf-8').splitlines()[-1].split(';')[0]))
sal = []; ejecutadas = 0
for t, tr in pag.items():
    if nombre(t) not in faltan: continue
    g = ''
    for i, p in tr:
        # writeInfo borra lo escrito antes en la ventana Info.
        p = re.sub(r'^(\s*)(writeInfo|clearinfo)', r'\1appendInfoLine: "§C"\n\1\2', p, flags=re.M)
        g += f'appendInfoLine: "§T{i}"\n{p}appendInfo: "§F"\n'
    f = o / 'trozo.praat'; f.write_text(g, encoding='utf-8', newline='\n')
    r = subprocess.run([str(raiz / 'Praat.exe'), '--run', '--utf8', '--no-pref-files', str(f)], capture_output=True, timeout=60)
    s = r.stdout.decode('utf-8').replace('\r\n', '\n'); ejecutadas += 1
    if r.returncode or r.stderr: print(t, r.returncode, r.stderr.decode('utf-8')[:300])
    for i, x in re.findall(r'§T(\d+)\n(.*?)(?:§F|\Z)', s, re.S):
        x = x.split('§C\n')[-1]
        sal.append(f'{t}\t{i}\t' + x.replace('\\', '\\\\').replace('\n', '\\n'))
(o / 'salidas.txt').write_text('\n'.join(sal) + '\n', encoding='utf-8', newline='\n')
print(len(faltan), 'páginas pedidas,', ejecutadas, 'ejecutadas,', len(sal), 'salidas')
