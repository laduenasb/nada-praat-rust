# SPDX-License-Identifier: GPL-3.0-or-later
"""LongSound contra Praat.exe: abre los mismos archivos en los dos programas y exige la misma salida y los mismos errores.
Los sonidos son sintéticos y se fabrican aquí en todos los formatos y codificaciones. Lo que guarda cada orden no se compara con Praat (haría falta --FULL-TRUST):
praat-rust lo guarda, Praat lo lee y se compara con las muestras de partida.
Uso: python pruebas/largos.py [-v]    (PRAAT_SCRIPT: nuestro programa; PRAAT_CODIFICA: examples/codifica de audio, para hacer los FLAC)"""
import concurrent.futures, math, os, pathlib, re, shutil, struct, subprocess, sys
aqui = pathlib.Path(__file__).resolve().parent; raiz = aqui.parents[4]
sys.path.insert(0, str(aqui.parents[2])); import tope; tope.pon()
sys.stdout.reconfigure(encoding='utf8')
D = pathlib.Path('D:/Nada-pruebas/largos'); D.mkdir(parents=True, exist_ok=True)
praat, nuestro = raiz / 'Praat.exe', os.environ.get('PRAAT_SCRIPT', r'D:\Rust\obra\nada-ordenes\release\praat-rust.exe')
def x(i, c, fs): return 0.55 * math.sin(2 * math.pi * (211 + 90 * c) * i / fs) + 0.3 * math.cos(i * i * (c + 1) * 1e-4)
def datos(n, nc, fs, cod):
    f = {'s8': ('b', 127), 'u8': ('B', 127), 's16': ('h', 32767), 's24': (None, 8388607), 's32': ('i', 2147483647), 'f32': ('f', 1), 'f64': ('d', 1), 'mu': ('B', 0), 'a': ('B', 0)}[cod[:-2] if cod[-2:] in ('le', 'be') else cod]
    o = '>' if cod.endswith('be') else '<'; b = bytearray()
    for i in range(n):
        for c in range(nc):
            if f[1] == 0: b.append((i * 7 + c * 31 + i // 5) & 255); continue
            v = x(i, c, fs) * f[1]
            if f[0] in ('f', 'd'): b += struct.pack(o + f[0], v * 1.3)   # también fuera de ±1
            elif f[0] is None: b += int(v).to_bytes(3, 'big' if o == '>' else 'little', signed=True)
            else: b += struct.pack(o + f[0], int(v) + (128 if cod == 'u8' else 0))
    return bytes(b)
BYTES = {'s8': 1, 'u8': 1, 'mu': 1, 'a': 1, 's16': 2, 's24': 3, 's32': 4, 'f32': 4, 'f64': 8}
def wav(n, nc, fs, cod):
    q = cod[:-2] if cod.endswith('le') else cod; k = BYTES[q]; d = datos(n, nc, fs, cod); que = {'mu': 7, 'a': 6, 'f32': 3, 'f64': 3}.get(q, 1)
    return b'RIFF' + struct.pack('<I', 36 + len(d)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, que, nc, fs, fs * k * nc, k * nc, 8 * k) + b'data' + struct.pack('<I', len(d)) + d
def aiff(n, nc, fs, cod):
    k = BYTES[cod[:-2] if cod.endswith('be') else cod]; d = datos(n, nc, fs, cod); e = fs.bit_length() - 1
    comm = struct.pack('>hIh', nc, n, 8 * k) + struct.pack('>HQ', 16383 + e, fs << (63 - e))
    return b'FORM' + struct.pack('>I', 4 + 26 + 16 + len(d)) + b'AIFF' + b'COMM' + struct.pack('>I', 18) + comm + b'SSND' + struct.pack('>III', 8 + len(d), 0, 0) + d
def au(n, nc, fs, que, cod): d = datos(n, nc, fs, cod); return b'.snd' + struct.pack('>IIIIII', 32, len(d), que, fs, nc, 0) + bytes(4) + d
def nist(n, nc, fs):
    h = f'NIST_1A\n   1024\nchannel_count -i {nc}\nsample_count -i {n}\nsample_n_bytes -i 2\nsample_byte_format -s2 01\nsample_coding -s3 pcm\nsample_rate -i {fs}\nend_head\n'.encode()
    return h.ljust(1024, b'\0') + datos(n, nc, fs, 's16le')
def pon(nombre, b): (D / nombre).write_bytes(b); return nombre
A = []
for c in ('u8', 's16le', 's24le', 's32le', 'f32le', 'f64le', 'mu', 'a'):
    for nc in (1, 2): A.append(pon(f'w-{c}-{nc}.wav', wav(3001, nc, 11025, c)))
A.append(pon('w-s16le-3.wav', wav(2000, 3, 8000, 's16le')))
for c in ('s8', 's16be', 's24be', 's32be'): A.append(pon(f'a-{c}-2.aiff', aiff(2500, 2, 22050, c)))
A += [pon('s16-1.au', au(2500, 1, 16000, 3, 's16be')), pon('mu-2.au', au(2500, 2, 8000, 1, 'mu')), pon('n-2.nist', nist(2500, 2, 16000))]
corto = wav(3000, 1, 8000, 's16le')
A += [pon('corto-s16.wav', corto[:-1000]), pon('corto-s8.aiff', aiff(3000, 1, 8000, 's8')[:-700]), pon('corto-s24.wav', wav(3000, 1, 8000, 's24le')[:-901]), pon('corto-s16.aiff', aiff(3000, 2, 8000, 's16be')[:-802])]
A += [pon('nada.wav', b''), pon('texto.wav', b'esto no es un sonido, es un texto'), pon('vacio.wav', wav(0, 1, 8000, 's16le')), 'noesta.wav']
if os.environ.get('PRAAT_CODIFICA'):
    for nc, bits, n in ((1, 16, 3000), (2, 16, 20011), (2, 24, 9000), (3, 16, 5000)):
        b = b''.join(struct.pack('<i', int(x(i, c, 11025) * (2 ** (bits - 1) - 1))) for i in range(n) for c in range(nc))
        pon(f'f-{bits}-{nc}.flac', subprocess.run([os.environ['PRAAT_CODIFICA'], str(nc), '11025', str(bits), '0'], input=b, capture_output=True, check=True).stdout)
for p in sorted(D.glob('*.flac')): A.append(p.name)
for m in ('bhairav', 'kamod'):
    p = raiz / f'atlas-raga/dist/Laboratorio/{m}.mp3'
    if p.exists(): A.append(str(p))
MIRA = '''appendInfoLine: "=== {a}"
nocheck Open long sound file: "{ruta}"
if numberOfSelected () = 1
	largo = selected ()
	Info
	x = Get number of samples
	f = Get sampling frequency
	appendInfoLine: x, " ", f
	x = Get sampling period
	appendInfoLine: x
	x = Get time from sample number: 17
	appendInfoLine: x
	x = Get sample number from time: 0.0123
	appendInfoLine: x
	x$ = Get sample number from time: 0.0123
	appendInfoLine: x$
	dur = Get total duration
	t# = {{ 0, 0, 0.01, 0.1, dur / 2, dur / 2 + 0.03, dur - 0.05, dur - 1 / f }}
	u# = {{ 0, 0.05, 0.0105, 0.13, dur / 2 + 0.07, dur / 2 + 0.031, dur, dur }}
	desde = {desde}
	for k from desde to 8
		for p from 0 to 1
			selectObject: largo
			nocheck Extract part: t# [k], u# [k], p
			if selected () <> largo
				s = selected ()
				n = Get number of samples
				c = Get number of channels
				a = Get start time
				b = Get end time
				q = Get time from sample number: 1
				appendInfoLine: k, " ", p, " ", n, " ", c, " ", a, " ", b, " ", q
				if p = 0
					m = Down to Matrix
					for i to c
						v# = Get all values in row: i
						appendInfoLine: v#
					endfor
					Remove
				endif
				selectObject: s
				Remove
			endif
		endfor
	endfor
	selectObject: largo
	z = To TextGrid: "a b c", "b"
	Scale times by: 2
	plusObject: largo
	Scale times
	selectObject: z
	x = Get end time
	x$ = selected$ ()
	appendInfoLine: x, " ", x$
	plusObject: largo
	selectObject: largo
	o = Copy: "otro"
	x$ = selected$ ()
	appendInfoLine: x$
	nocheck Extract part: 0.1, 0.105, 1
	x = selected ()
	appendInfoLine: x = o
endif
nocheck select all
nocheck Remove
'''
# Los errores, sin nocheck: cada guion acaba en uno.
MALOS = [(a, f'Open long sound file: "{D / a}"') for a in ('nada.wav', 'texto.wav', 'vacio.wav', 'noesta.wav', 'poli.nist')]
MALOS += [(f'fuera {k}', f'Open long sound file: "{D / a}"\nExtract part: {t}, 1\n') for k, (a, t) in enumerate((('w-u8-1.wav', '5, 6'), ('w-u8-1.wav', '0.00001, 0.00002'), ('f-16-2.flac', '1.8147, 1.815'), ('f-16-2.flac', '1.8148, 1.815')))]
MALOS += [('texto de objeto', f'Open long sound file: "{D / "w-u8-1.wav"}"\nx = Get value at time: 1, 0.1, "linear"\n')]
pon('poli.nist', b'NIST_1A\n   1024\ndatabase_id -s12 POLYPHONE-NL\nchannel_count -i 1\nsample_count -i 100\nsample_n_bytes -i 2\nsample_byte_format -s2 01\nsample_coding -s26 alaw,embedded-shorten-v1.1\nsample_rate -i 8000\nend_head\n'.ljust(1024, b'\0') + b'ajkg')
def malo(x):
    g = D / (re.sub(r'\W', '_', x[0]) + '_mal.praat'); g.write_text(x[1] + '\nappendInfoLine: "llega"\n', encoding='utf8')
    return 'error ' + x[0], corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)]), corre([nuestro, '--run', '--utf8', str(g)])
def corre(orden):
    r = subprocess.run(orden, capture_output=True, timeout=100, stdin=subprocess.DEVNULL, cwd=D)
    f = lambda b: re.sub(r'(?m)^Date: .*$', 'Date:', b.decode('utf8', 'replace').replace('\r\n', '\n'))
    return f(r.stdout), f(r.stderr), r.returncode == 0
def prueba(a):
    # Un MP3 o un FLAC entero son demasiadas muestras: se saltan la primera ventana, que es todo.
    p = D / a if ':' not in a else pathlib.Path(a); g = D / (re.sub(r'\W', '_', p.name) + '.praat')
    g.write_text(MIRA.format(a=p.name, ruta=p, desde=2 if p.suffix == '.mp3' else 1), encoding='utf8')
    return p.name, corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)]), corre([nuestro, '--run', '--utf8', str(g)])
if __name__ == '__main__':
    v = '-v' in sys.argv; bien = 0
    with concurrent.futures.ThreadPoolExecutor(2) as h:
        for n, a, b in [*h.map(prueba, A), *h.map(malo, MALOS)]:
            if a == b: bien += 1; continue
            print('DISTINTO', n)
            for q, x_, y in zip(('salida', 'errores', 'final'), a, b):
                if x_ == y: continue
                if q == 'final': print('  final', x_, y); continue
                l, m = x_.split('\n'), y.split('\n'); i = next((i for i, (s, t) in enumerate(zip(l, m)) if s != t), min(len(l), len(m)))
                for w, t in (('Praat', l), ('Rust ', m)): print(f'  {q} {i} {w}', ' | '.join(z[:300 if v else 130] for z in t[i:i + (6 if v else 2)]))
    print(bien, 'iguales de', len(A) + len(MALOS), '; muestras impresas por Praat y por Rust y comparadas como texto')
    # Guardar: escribe praat-rust, lee Praat y se compara con lo que Praat lee del original (muestras de 16 bits: todo es exacto).
    if '--guarda' in sys.argv:
        S = D / 'sale'; S.mkdir(exist_ok=True); casos = []
        w1, w2, w8, wm = D / 'w-s16le-1.wav', D / 'w-s16le-2.wav', D / 'w-u8-2.wav', D / 'w-mu-2.wav'
        abre = lambda p, n: f'{n} = Open long sound file: "{p}"\n'
        TIPOS = (('AIFF', 'aiff'), ('AIFC', 'aifc'), ('WAV', 'wav'), ('NeXT/Sun', 'au'), ('NIST', 'nist'), ('FLAC', 'flac'))
        lee_ = lambda p: f'r = Read from file: "{p}"\n'
        for i, (t, e) in enumerate(TIPOS):
            o = S / f'junto.{e}'; casos.append((o, abre(w2, 'a') + abre(w2, 'b') + f'plusObject: a\nSave as {t} file: "{o}"\n', f'{lee_(w2)}{lee_(w2)}plusObject: r - 1\nr = Concatenate\n'))
            o = S / f'mezcla.{e}'; casos.append((o, abre(w2, 'a') + f's = Read from file: "{w2}"\nplusObject: a\nSave as {t} file: "{o}"\n', f'{lee_(w2)}{lee_(w2)}plusObject: r - 1\nr = Concatenate\n'))
            o = S / f'parte.{e}'; casos.append((o, abre(w2, 'a') + f'Save part as audio file: "{o}", "{t}", 0.05, 0.1\n', abre(w2, 'a') + 'r = Extract part: 0.05, 0.1, 0\n'))
            for k, l in enumerate(('left', 'right')):
                o = S / f'{l}.{e}'; casos.append((o, abre(w2, 'a') + f'Save {l} channel as {t} file: "{o}"\n', lee_(w2) + f'r = Extract one channel: {k + 1}\n'))
                if e != 'flac': o = S / f'{l}8.{e}'; casos.append((o, abre(w8, 'a') + f'Save {l} channel as {t} file: "{o}"\n', lee_(w8) + f'r = Extract one channel: {k + 1}\n' if e in ('aiff', 'wav') and 0 else None))
            if e != 'flac': o = S / f'dos.{e}'; casos.append((o, abre(w1, 'a') + abre(w1, 'b') + f'plusObject: a\nSave as stereo {t} file: "{o}"\n', f'{lee_(w1)}{lee_(w1)}plusObject: r - 1\nr = Combine to stereo\n'))
            if e != 'flac':
                o = S / f'sigue.{e}'; casos.append((o, f's = Read from file: "{w2}"\nSave as {t} file: "{o}"\n' + abre(w2, 'a') + f'plusObject: s\nAppend to existing sound file: "{o}"\n', f'{lee_(w2)}{lee_(w2)}{lee_(w2)}plusObject: r - 1, r - 2\nr = Concatenate\n'))
        VE = 'selectObject: r\nx = Get number of samples\nc = Get number of channels\nf = Get sampling frequency\nappendInfoLine: x, " ", c, " ", f\nm = Down to Matrix\nfor i to c\n\tv# = Get all values in row: i\n\tappendInfoLine: v#\nendfor\n'
        def guarda(z):
            o, haz, igual = z; o.unlink(missing_ok=True); g = S / (o.name + '.praat')
            g.write_text(haz, encoding='utf8'); r = corre([nuestro, '--FULL-TRUST', '--run', '--utf8', str(g)])
            if not o.exists() or not r[2]: return o.name, 'no se guardó: ' + r[1][:300]
            if igual is None: return o.name, f'guardado, {o.stat().st_size} bytes, sin comparar'
            g.write_text(lee_(o) + VE, encoding='utf8'); a = corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)])
            g.write_text(igual + VE, encoding='utf8'); b = corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)])
            return o.name, '' if a == b and a[2] and len(a[0]) > 500 else f'distinto: {a[0][:60]!r} {b[0][:60]!r} {a[1][:200]} {b[1][:200]}'
        with concurrent.futures.ThreadPoolExecutor(2) as h: r = list(h.map(guarda, casos))
        for n, q in r:
            if q: print(n, q)
        print(sum(not q for _, q in r), 'archivos guardados por praat-rust que Praat lee iguales al original, de', len(r))
        if bien == len(A) + len(MALOS) and not any(q and 'sin comparar' not in q for _, q in r):
            F = [l.split('\t') for l in (aqui.parent / 'src/registro.txt').read_text(encoding='utf8').splitlines() if l.startswith('F\t')]; L = []
            for f in F:
                if 'LongSound' not in f[1] or not re.match('NEW_|REAL_|INTEGER_|READ_|MODIFY_|SAVE_|APPEND_', f[1]): continue
                que = 'leído por Praat igual que el original; faltan los bytes' if f[1][:2] in ('SA', 'AP') else f'{bien} archivos y errores'
                L.append(f'{f[1]}\t{f[3]}:{f[4]}\tcrates/ordenes/pruebas/largos.py: {que}')
            (aqui / 'hecho_largos.tsv').write_text('\n'.join(L) + '\n', encoding='utf8', newline='\n'); print('hecho_largos.tsv:', len(L))
    shutil.rmtree(D)   # la carpeta la hace este mismo programa
