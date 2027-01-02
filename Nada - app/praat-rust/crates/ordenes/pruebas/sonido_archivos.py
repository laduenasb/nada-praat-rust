# SPDX-License-Identifier: GPL-3.0-or-later
"""Lectura de archivos de sonido sintéticos (también truncados y con cabeceras raras) en Praat.exe y en praat-rust:
misma salida, mismos errores. Uso, con el tope de memoria puesto: python -B pruebas/sonido_archivos.py
(antes: cargo build --release --offline; CARGO_TARGET_DIR dice dónde quedó praat-rust)."""
import os, pathlib, random, struct, subprocess, collections
aqui = pathlib.Path(__file__).resolve()
praat = aqui.parents[5] / 'Praat.exe'
nuestro = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-ordenes')) / 'release/praat-rust.exe'
D = pathlib.Path('D:/Nada-pruebas/audio-funciones/archivos'); D.mkdir(parents=True, exist_ok=True)
R = random.Random(7)
cortos = lambda n, le=True: b''.join(struct.pack('<h' if le else '>h', R.randint(-32768, 32767)) for _ in range(n))
octetos = lambda n: bytes(R.randrange(256) for _ in range(n))

def kayn(nc=2, fs=None, ns=None, size=100, extra=b'', corta=None, sd=(b'SDA_', b'SD_B', b'SD_3', b'SD_4'), tipo=b'NHDR'):
    fs = fs or [11025] * nc + [0] * (8 - nc); ns = ns or [40] * nc + [0] * (8 - nc)
    marcas = [1000 if i < nc else -1 for i in range(8)]
    h = tipo + struct.pack('<I', size) + b'Jan 01 00:00:00 2020' + struct.pack('<8h', *marcas) + struct.pack('<8I', *fs) + struct.pack('<8I', *ns)
    for i in range(nc):
        h += extra + sd[i] + struct.pack('<I', 2 * ns[i]) + cortos(ns[i])
    return (b'FORMDS16' + struct.pack('<I', len(h)) + h)[:corta]

def kay(n=30, attested=None, extra=b'', nc=1):
    h = b'HEDR' + struct.pack('<I', 32) + b'Jan 01 00:00:00 2020' + struct.pack('<IIhh', 8000, n, 5, -1 if nc == 1 else 5)
    for i in range(nc):
        a = 2 * n if attested is None else attested
        h += extra + (b'SDA_', b'SD_B')[i] + struct.pack('<I', a) + cortos(a // 2)
    return b'FORMDS16' + struct.pack('<I', len(h)) + h

def wav(datos=None, canales=1, bits=16, que=1, fs=8000, fmt_extra=b'', tam=None, antes=b'', fmt_detras=False, sub=None, tam_datos=None, corta=None):
    datos = cortos(20 * canales) if datos is None else datos
    f = struct.pack('<HhiiHh', que, canales, fs, (fs * canales * 2) % 2**31, (2 * canales) % 2**16, bits)
    if sub is not None:
        f += struct.pack('<hhiH', 22, bits, 0, sub) + bytes(14)
    f += fmt_extra
    fm = b'fmt ' + struct.pack('<I', len(f) if tam is None else tam) + f
    da = b'data' + struct.pack('<I', len(datos) if tam_datos is None else tam_datos) + datos
    cuerpo = antes + (da + fm if fmt_detras else fm + da)
    return (b'RIFF' + struct.pack('<I', 4 + len(cuerpo)) + b'WAVE' + cuerpo)[:corta]

def r80(x):
    e = int(x).bit_length() - 1
    return struct.pack('>HQ', e + 16383, int(x) << (63 - e))

def aiff(canales=1, n=20, bits=16, fs=8000, tipo=b'AIFF', comp=b'NONE', antes=b'', datos=None, corta=None, ssnd_delante=False):
    datos = cortos(n * canales, False) if datos is None else datos
    c = struct.pack('>hih', canales, n, bits) + r80(fs)
    if tipo == b'AIFC':
        c += comp + b'\x00\x00'
    com = b'COMM' + struct.pack('>i', len(c)) + c
    ss = b'SSND' + struct.pack('>iii', 8 + len(datos), 0, 0) + datos
    cuerpo = antes + (ss + com if ssnd_delante else com + ss)
    return (b'FORM' + struct.pack('>i', 4 + len(cuerpo)) + tipo + cuerpo)[:corta]

def sun(enc=3, canales=1, fs=8000, inicio=24, tam=None, datos=None, corta=None):
    datos = cortos(20 * canales, False) if datos is None else datos
    return (b'.snd' + struct.pack('>iiiii', inicio, len(datos) if tam is None else tam, enc, fs, canales) + bytes(max(0, inicio - 24)) + datos)[:corta]

def nist(campos=None, cab=b'\n   1024\n', datos=None, corta=None, **cambia):
    c = {'channel_count': '-i 1', 'sample_count': '-i 20', 'sample_n_bytes': '-i 2', 'sample_byte_format': '-s2 01', 'sample_coding': '-s3 pcm', 'sample_rate': '-i 8000'}
    c.update(cambia)
    h = b'NIST_1A' + cab + ''.join(f'{k} {v}\n' for k, v in c.items() if v is not None).encode() + b'end_head\n'
    return (h.ljust(1024, b' ') + (cortos(20) if datos is None else datos))[:corta]

def cmu(cab=6, canales=1, fs=16000, n=20, datos=None, corta=None):
    return (struct.pack('<hhhhi', cab, 0, canales, fs, n) + (cortos(20) if datos is None else datos))[:corta]

F = {}
for i, x in enumerate([kayn(2), kayn(3), kayn(3, ns=[40, 40, 7, 0, 0, 0, 0, 0], fs=[11025, 11025, 250, 0, 0, 0, 0, 0]), kayn(1), kayn(4), kayn(2, size=99),
        kayn(2, fs=[11025, 8000, 0, 0, 0, 0, 0, 0]), kayn(2, fs=[11025, 11025, 5, 0, 0, 0, 0, 0]), kayn(2, ns=[40, 41, 0, 0, 0, 0, 0, 0]), kayn(2, ns=[40, 40, 0, 9, 0, 0, 0, 0]),
        kayn(2, extra=b'NOTE' + struct.pack('<I', 3) + b'abc\x00'), kayn(2, corta=100), kayn(2, corta=118), kayn(2, corta=30), kayn(2, tipo=b'XHDR'),
        kay(), kay(attested=62), kay(attested=58), kay(attested=70), kay(nc=2), kay(extra=b'NOTE' + struct.pack('<I', 4) + b'abcd'), kay()[:50], kay()[:14]]):
    F[f'kay{i}.nsp'] = x
for i, x in enumerate([wav(), wav(canales=2), wav(bits=8, datos=octetos(20)), wav(bits=24, datos=octetos(60)), wav(bits=32, datos=octetos(80)), wav(bits=12), wav(bits=0),
        wav(bits=3), wav(bits=65), wav(que=3, bits=32, datos=struct.pack('<4f', 0.5, -2, 0, 1)), wav(que=3, bits=64, datos=struct.pack('<3d', 0.25, -1, 3)),
        wav(que=6, bits=8, datos=octetos(20)), wav(que=7, bits=8, datos=octetos(20)), wav(que=0x11), wav(que=2), wav(que=0xfffe, sub=1), wav(que=0xfffe, sub=3, bits=32, datos=octetos(40)),
        wav(que=0xfffe, sub=6, bits=8, datos=octetos(9)), wav(que=0xfffe, sub=9), wav(que=0xfffe, sub=0x11), wav(que=0xfffe), wav(canales=0), wav(canales=-1), wav(fs=0), wav(fs=-5),
        wav(fmt_extra=b'ab'), wav(fmt_extra=b'abc', tam=19), wav(tam=30), wav(antes=b'LIST' + struct.pack('<I', 5) + b'abcde\x00'), wav(antes=b'LIST' + struct.pack('<I', 500)),
        wav(fmt_detras=True), wav(tam_datos=0xffffffff), wav(tam_datos=0xfffffffb), wav(tam_datos=1000), wav(tam_datos=0), wav(corta=50), wav(corta=30), wav(corta=16), wav(corta=22), wav(corta=46),
        wav(canales=2, corta=51), wav(bits=24, datos=octetos(60), corta=51), wav(datos=b'')]):
    F[f'w{i}.wav'] = x
F['cdda.wav'] = wav().replace(b'WAVE', b'CDDA')
for i, x in enumerate([aiff(), aiff(canales=2), aiff(bits=8, datos=octetos(20)), aiff(bits=24, datos=octetos(60)), aiff(bits=32, datos=octetos(80)), aiff(bits=33), aiff(canales=0), aiff(n=0),
        aiff(n=-3), aiff(fs=0), aiff(tipo=b'AIFC'), aiff(tipo=b'AIFC', comp=b'sowt'), aiff(tipo=b'AIFC', comp=b'ima4'), aiff(tipo=b'AIFC', corta=40), aiff(antes=b'ANNO' + struct.pack('>i', 3) + b'abc\x00'),
        aiff(antes=b'ANNO' + struct.pack('>i', 300)), aiff(ssnd_delante=True), aiff(corta=30), aiff(corta=38), aiff(corta=60), aiff(n=25), aiff(antes=b'NONE\x0enot' + bytes(12))]):
    F[f'a{i}.aif'] = x
for i, x in enumerate([sun(), sun(enc=1, datos=octetos(20)), sun(enc=2, datos=octetos(20)), sun(enc=27, datos=octetos(20)), sun(enc=4), sun(canales=0), sun(fs=0), sun(inicio=23), sun(inicio=321),
        sun(inicio=100), sun(tam=0), sun(tam=-1), sun(tam=1000), sun(corta=20), sun(canales=2, corta=50)]):
    F[f's{i}.au'] = x
for i, x in enumerate([nist(), nist(sample_byte_format='-s2 10'), nist(sample_byte_format=None), nist(sample_n_bytes='-i 1', datos=octetos(20)), nist(sample_n_bytes='-i 3'), nist(sample_n_bytes=None),
        nist(sample_n_bytes='-s1 2'), nist(channel_count='-s1 7'), nist(channel_count='-i 0'), nist(channel_count='-r 2.0', datos=cortos(40)), nist(sample_count='-s2 20'), nist(sample_count='-i 0'),
        nist(sample_count=None), nist(sample_rate=None), nist(sample_rate='-x 5'), nist(sample_coding='-s4 ulaw', sample_n_bytes='-i 1', datos=octetos(20)),
        nist(sample_coding='-s4 alaw', sample_n_bytes='-i 1', datos=octetos(20)), nist(sample_coding='-s26 pcm,embedded-shorten-v1.09'), nist(cab=b'\n   1023\n'), nist(cab=b'\n   2048\n'),
        nist(corta=1000), nist(corta=1030), nist(sample_count='-i 50')]):
    F[f'n{i}.sph'] = x
for i, x in enumerate([cmu(), cmu(cab=6, canales=2), cmu(fs=0), cmu(fs=-1), cmu(n=0), cmu(n=-5), cmu(n=21), cmu(n=5), cmu(corta=12), cmu(corta=13)]):
    F[f'c{i}.cmu'] = x
for i, x in enumerate([cortos(20), cortos(20) + b'x', b'', b'x', b'ab']):
    F[f'crudo{i}.raw'] = x
sesam = [0] * 128; sesam[125] = 8000; sesam[126] = 40
F['ses.sdf'] = struct.pack('<128i', *sesam) + cortos(40)
F['SES2.SDF'] = F['ses.sdf']

COLA = '''n = numberOfSelected ()
ids# = selected# ()
for k to n
selectObject: ids# [k]
t$ = selected$ ()
appendInfoLine: t$
nc = Get number of channels
nx = Get number of samples
fs = Get sampling frequency
xmin = Get start time
appendInfoLine: nc, " ", nx, " ", fs, " ", xmin
for c to nc
for i to min (nx, 100)
v = Get value at sample number: c, i
appendInfoLine: v
endfor
endfor
endfor
'''
casos = []
for nombre, b in F.items():
    (D / nombre).write_bytes(b)
    ruta = (D / nombre).as_posix()
    if nombre.startswith('crudo'):
        for orden in ['Read Sound from raw 16-bit Little Endian file', 'Read Sound from raw 16-bit Big Endian file', 'Read Sound from raw Alaw file']:
            casos.append((nombre + ' ' + orden.split()[-2], f'writeInfo: ""\n{orden}: "{ruta}"\n' + COLA))
    else:
        casos.append((nombre, f'writeInfo: ""\nRead from file: "{ruta}"\n' + COLA))
    if nombre[0] in 'wasn' and nombre != 'SES2.SDF' and not nombre.startswith('ses'):
        casos.append((nombre + ' largo', f'writeInfo: ""\nOpen long sound file: "{ruta}"\ninfo$ = Info\nappendInfoLine: extractLine$ (info$, "Number of channels: "), " ", extractLine$ (info$, "Encoding: "), " ", extractLine$ (info$, "Size: "), " ", extractLine$ (info$, "Start of sample data: ")\nn = Get number of samples\nif n < 2000\nExtract part: 0, 0, "yes"\n' + COLA + 'endif\n'))

def corre(exe, g):
    o = [str(exe), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)]
    try:
        p = subprocess.run(o, capture_output=True, timeout=60, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        return 'tiempo', '', ''
    d = lambda x: x.decode('utf8', 'replace').replace('\r', '')
    return p.returncode, d(p.stdout), d(p.stderr)

def mensaje(e):
    # El mensaje sin el contexto que añade el intérprete.
    r = []
    for l in e.split('\n'):
        if not l or l.startswith('Script line') or l.startswith('Praat script') or l.startswith('Script “') or 'not performed or completed' in l or l.startswith('Menu command'):
            continue
        r.append(l)
    return r

C = collections.Counter(); malos = []
for k, (nombre, guion) in enumerate(casos):
    g = D / f'g{k}.praat'; g.write_text(guion, encoding='utf8')
    a, b = corre(praat, g), corre(nuestro, g)
    if a[0] == 0 and b[0] == 0:
        ok = a[1] == b[1]; clave = 'iguales'
    elif a[0] != 0 and not mensaje(a[2]):
        ok = b[0] != 0; clave = 'cierres de Praat'
    else:
        ok = a[0] != 0 and b[0] != 0 and mensaje(a[2]) == mensaje(b[2]); clave = 'errores iguales'
    C[clave if ok else 'DISTINTOS'] += 1
    if not ok:
        malos.append((nombre, a, b))
for n, a, b in malos[:25]:
    print('==', n, '\n Praat', a[0], a[1][:200], a[2][:400], '\n Rust ', b[0], b[1][:200], b[2][:400])
print([m[0] for m in malos])
print(len(casos), dict(C))

# SpeechSynthesizer leído de un archivo: al leer, Praat comprueba y arregla los nombres.
for campo, lengua, voz, fonemas in [('bien', 'English (Great Britain)', 'Female1', 'English (Great Britain)'), ('lengua', 'Nada', 'Female1', 'English (Great Britain)'),
        ('voz', 'English (Great Britain)', 'Nada', 'English (Great Britain)'), ('fonemas', 'English (Great Britain)', 'Female1', 'Nada'), ('alias', 'Default', 'f2', 'en-gb')]:
    f = D / f'ss_{campo}.SpeechSynthesizer'
    f.write_text('File type = "ooTextFile"\nObject class = "SpeechSynthesizer 1"\n\n' + f'languageName = "{lengua}"\nvoiceName = "{voz}"\nphonemeSetName = "{fonemas}"\n'
        'wordsPerMinute = 175\ninputTextFormat = 1\ninputPhonemeCoding = 1\nsamplingFrequency = 44100\nwordGap = 0.01\npitchAdjustment = 1\npitchRange = 1\noutputPhonemeCoding = 2\nestimateSpeechRate = <true>\n', encoding='utf8')
    g = D / f'ss_{campo}.praat'
    g.write_text(f'writeInfo: ""\nRead from file: "{f.as_posix()}"\nInfo\nsnd = To Sound: "a", "no"\nn = Get number of samples\nappendInfoLine: n\n', encoding='utf8')
    a, b = corre(praat, g), corre(nuestro, g)
    ok = a[1] == b[1] if a[0] == 0 and b[0] == 0 else a[0] != 0 and b[0] != 0 and mensaje(a[2]) == mensaje(b[2])
    print('SpeechSynthesizer', campo, 'igual' if ok else ('DISTINTO', a, b))
