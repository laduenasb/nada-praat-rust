# SPDX-License-Identifier: GPL-3.0-or-later
"""Las órdenes de guardar el dibujo y el manual. Solo escribe praat-rust, dentro de una carpeta temporal; Praat solo lee la grabación.
Sin --FULL-TRUST tienen que dar error y no dejar ningún archivo. Con él, el archivo pedido y ninguno más."""
import os, struct, subprocess, sys, tempfile
from pathlib import Path
from genera import lee, aqui, praat, nuestro, raiz
sys.stdout.reconfigure(encoding='utf8')
DIBUJA = '''Select outer viewport: 0, 6, 0, 4
Axes: -1, 3, 0, 10
Draw function: 0, 0, 200, ~ x^2
Marks left every: 1, 2, "yes", "yes", "no"
Red
Text top: "yes", "Ñ \\as \\ct %%cursiva%"
Paint circle: "blue", 1, 5, 0.3
Draw inner box
'''
COLA = 'i$ = Picture settings report\nwriteInfoLine: i$\n'
def ejecuta(exe, p, g, *mas):
    if mas and Path(exe).name != 'praat-rust.exe': raise ValueError(exe)
    p.write_text(g, encoding='utf8', newline='\n')
    r = subprocess.run([str(exe), '--run', '--utf8', '--no-pref-files', *mas, str(p)], capture_output=True, timeout=100, stdin=subprocess.DEVNULL)
    return r.returncode, r.stdout.decode('utf8', 'replace').replace('\r\n', '\n').strip(), r.stderr.decode('utf8', 'replace').strip()
def bien(n, b, d, t):
    if 'Eps' in n:
        s = b.decode('latin1'); assert s.startswith('%!PS-Adobe') and '%%EOF' in s[-40:] or s.rstrip().endswith('showpage'), s[-80:]; return f'{len(b)} bytes, EPS'
    if 'Png' in n:
        w, h = struct.unpack('>II', b[16:24]); ppp = 600 if '600' in n else 300
        assert b[:8] == b'\x89PNG\r\n\x1a\n' and (w, h) == (6 * ppp, 4 * ppp), (w, h); return f'{w} × {h} píxeles'
    f = d / 'a.dat'
    for lee_ in ('Read from praat picture file', 'Read from file'):
        a, z = (ejecuta(x, t / 'lee.praat', f'{lee_}: "{f.as_posix()}"\nSelect outer viewport: 0, 6, 0, 4\nAxes: -1, 3, 0, 10\n{COLA}') for x in (praat, nuestro))
        assert a[0] == 0 and a == z, [(x, y) for x, y in zip(a[1].split('\n') + [a[2]], z[1].split('\n') + [z[2]]) if x != y]
    return f'{len(b)} bytes; Praat la lee y queda igual'
F, A, M, E = lee(); lineas = []; malas = 0
with tempfile.TemporaryDirectory(dir='D:/Nada-pruebas/astra-ordenes', prefix='dibujo-') as t:
    t = Path(t); d = t / 'sale'
    for n, f in F.items():
        if len(sys.argv) > 1 and sys.argv[1] not in n: continue
        if n == 'HELP_SaveManualToHtmlFolder': arg = d
        elif f['tipo'] == 'FORM_SAVE' and f['archivo'].endswith('praat_picture.cpp'): arg = d / 'a.dat'
        else: continue
        m = next((m for m in M if m['f'] == n), None)
        if not m: print('sin menú:', n); continue
        g = DIBUJA + m['t'].split(' || ')[0].removesuffix('...') + f': "{arg.as_posix()}"\n'
        d.mkdir(); no = ejecuta(nuestro, t / 'g.praat', g); quedan = [x.name for x in d.iterdir()]
        si = ejecuta(nuestro, t / 'g.praat', g, '--FULL-TRUST'); hay = sorted(d.iterdir())
        try:
            assert no[0] and not quedan, ('sin confianza', no, quedan)
            assert si[0] == 0, si[2][:200]
            if arg is d:
                hechas = {x.name: x.read_bytes() for x in hay}; r = raiz / 'Laboratorio/praat-fuente/docs/manual'
                iguales = sum(1 for x in r.glob('*.html') if x.name in hechas and x.read_bytes().replace(b'\r\n', b'\n') == hechas[x.name].replace(b'\r\n', b'\n'))
                print(n, f'{len(hechas)} archivos, {iguales} páginas idénticas a docs/manual')
            else:
                assert len(hay) == 1, hay
                print(n, bien(n, hay[0].read_bytes(), d, t))
                if 'praat_picture' in f['archivo'] and 'PraatPicture' in n: lineas.append(f'{n}\t{f["archivo"]}:{f["linea"]}\tcrates/ordenes/pruebas/guardar_dibujo.py: 1 caso, leído por Praat (la grabación)')
        except AssertionError as e: malas += 1; print('MAL', n, no[2][:160], '|', e)
        for x in hay: x.unlink()
        d.rmdir()
print(malas, 'mal')
if lineas: (aqui / 'hecho_guardar_dibujo.tsv').write_text('\n'.join(lineas) + '\n', encoding='utf8', newline='\n')
