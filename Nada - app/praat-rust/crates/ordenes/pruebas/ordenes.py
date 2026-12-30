# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara las órdenes traducidas con Praat.exe: ejecuta cada pruebas/guiones/*.praat en los dos programas y exige la misma salida, el mismo error y el mismo final.
Los guiones no escriben archivos: imprimen lo que cambia cada orden. Con --hecho, escribe hecho.tsv con las órdenes usadas en los guiones idénticos.
Uso: python pruebas/ordenes.py [-v] [--hecho] [filtro…]    (PRAAT_SCRIPT: nuestro programa)"""
import concurrent.futures, os, pathlib, re, subprocess, sys, tempfile
aqui = pathlib.Path(__file__).resolve().parent
raiz = aqui.parents[4]
praat = raiz / 'Praat.exe'
nuestro = os.environ.get('PRAAT_SCRIPT', r'D:\Rust\obra\nada-ordenes\release\praat-rust.exe')
def corre(orden, entorno=None):
    try: r = subprocess.run(orden, capture_output=True, timeout=100, env={**os.environ, **(entorno or {})}, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired: return '', 'tardó demasiado', -1
    f = lambda b: re.sub(r'(?m)^Date: .*$', 'Date:', b.decode('utf8', 'replace').replace('\r\n', '\n'))
    return f(r.stdout), f(r.stderr), r.returncode == 0
def prueba(g):
    a = corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)])
    t = tempfile.NamedTemporaryFile(delete=False, suffix='.ordenes'); t.close()
    b = corre([nuestro, '--run', '--utf8', str(g)], {'PRAAT_ORDENES': t.name})
    usadas = pathlib.Path(t.name).read_text(encoding='utf8').split(); os.unlink(t.name)
    return g, a, b, usadas
def registro():
    """Función → (visibles, todas) de sus títulos con sus clases."""
    d = {}
    for l in (aqui.parent / 'src/registro.txt').read_text(encoding='utf8').splitlines():
        c = l.split('\t')
        if c[0] == 'A' and c[4] != r'\N': d.setdefault(c[4], []).append((' & '.join(c[6::2]), c[1]))
        if c[0] == 'M' and c[6] != r'\N': d.setdefault(c[6], []).append((f'{c[1]} {c[2]}'.strip(), c[3]))
    return d
if __name__ == '__main__':
    args = sys.argv[1:]; v = '-v' in args; hecho = '--hecho' in args
    filtros = [a for a in args if not a.startswith('-')]
    guiones = [g for g in sorted((aqui / 'guiones').glob('*.praat')) if not filtros or any(f in g.name for f in filtros)]
    # Una orden cuenta si aparece en un guion idéntico y en ninguno distinto.
    bien, mal, n = {}, set(), 0
    with concurrent.futures.ThreadPoolExecutor(3) as h:
        for g, a, b, usadas in h.map(prueba, guiones):
            if a == b:
                n += 1
                for u in usadas: bien.setdefault(u, g.name)
            else:
                mal |= set(usadas)
                print('DIFIERE', g.name)
                for que, x, y in zip(('salida', 'error', 'final'), a, b):
                    if x == y: continue
                    if que == 'final': print('  final:', x, y); continue
                    x, y = x.split('\n'), y.split('\n'); k = 0
                    for i in range(max(len(x), len(y))):
                        p, q = (z[i] if i < len(z) else '(fin)' for z in (x, y))
                        if p != q:
                            print(f'  {que} {i + 1}:\n    Praat:   {p[:300]}\n    nuestro: {q[:300]}'); k += 1
                            if k >= (40 if v else 4): break
    print(f'{n} de {len(guiones)} guiones idénticos; {len(set(bien) - mal)} órdenes comparadas')
    if hecho and not filtros:
        reg = registro(); filas = []
        for f in sorted(set(bien) - mal):
            # Las de dibujo no cuentan, tampoco las que solo cambian su estado.
            if f.startswith('GRAPHICS_') and 'MmToWorld' not in f and 'CoordinatesToMm' not in f and 'report' not in f: continue
            for clases, titulo in reg.get(f, []): filas.append('\t'.join((clases, titulo, f, 'crates/ordenes/src', f'crates/ordenes/pruebas/guiones/{bien[f]}')))
        (aqui.parent / 'hecho.tsv').write_text('clases\torden\tfunción de Praat\tRust\tprueba\n' + '\n'.join(filas) + '\n', encoding='utf8', newline='\n')
        print(f'hecho.tsv: {len(set(l.split(chr(9))[2] for l in filas))} funciones, {len(filas)} filas')
    sys.exit(n != len(guiones))
