"""El mismo TextGrid en 9 codificaciones y finales de línea: Praat y Rust deben leer lo mismo. Uso: codificaciones.py CARPETA_TEMPORAL"""
import gzip, os, pathlib, subprocess, sys
p = pathlib.Path(__file__).resolve().parents[1]; root = p.parents[3]; tmp = pathlib.Path(sys.argv[1]) / 'codificaciones'; tmp.mkdir(parents=True, exist_ok=True)
exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', p / 'target')) / 'release/examples/identicos.exe'
def grid(a, b): return f'File type = "ooTextFile"\nObject class = "TextGrid"\n\n0\n2\n<exists>\n1\n"IntervalTier"\n"t"\n0\n2\n2\n0\n1\n"{a}"\n1\n2\n"{b}"\n'
u, l = grid('राग ñ', '𝄞 «x»'), grid('ñandú', '€ «x»')
crlf = lambda s: s.replace('\n', '\r\n')
v = {'utf8': u.encode(), 'utf8-bom': '\ufeff'.encode() + u.encode(), 'utf8-crlf': crlf(u).encode(), 'utf8-cr': u.replace('\n', '\r').encode(), 'utf16be': b'\xfe\xff' + u.encode('utf-16-be'), 'utf16le-crlf': b'\xff\xfe' + crlf(u).encode('utf-16-le'),
     'latin1': l.encode('cp1252'), 'latin1-gz': gzip.compress(l.encode('cp1252')), 'utf8-gz': gzip.compress(u.encode() * 1 + b'\n' * 3000)}
files = []
for k, b in v.items(): f = tmp / f'{k}.TextGrid'; f.write_bytes(b); files.append(f)
def both(fs):
    lst = tmp / 'lista'; lst.write_text('\n'.join(map(str, fs)) + '\n', encoding='utf8')
    a = subprocess.run([exe, *fs], capture_output=True, encoding='utf8').stdout.split()
    b = subprocess.run([root / 'Praat.exe', '--run', '--utf8', '--no-pref-files', p / 'pruebas/identicos.praat', lst], capture_output=True, encoding='utf8').stdout.lstrip('\ufeff').split()
    return a, b
bad = 0
for g in (files, files[6:]):
    a, b = both(g); print([f.stem for f in g], '\n  Rust ', a[1::2], '\n  Praat', b[1::2]); bad += a != b
# Control: lo que Rust escribe tras leer cada uno debe ser idéntico, para Praat, al archivo original.
subprocess.run([exe.with_name('ida_vuelta.exe'), '--salida', tmp, *files], capture_output=True)
for f in files:
    a, b = both([f, tmp / f'{f.name}.text', tmp / f'{f.name}.binary'])
    if a != b or b[1::2] != ['1'] * 3: bad += 1; print('  difiere', f.name, a, b)
print('Codificaciones:', 'DIFIEREN' if bad else f'{len(files)} de {len(files)} iguales'); raise SystemExit(bool(bad))
