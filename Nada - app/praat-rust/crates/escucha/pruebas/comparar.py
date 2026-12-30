# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara praat-escucha con Praat.exe: los mismos intervalos, con los mismos tiempos bit a bit y el mismo texto, y los mismos errores.
Uso: python comparar.py [silero|hablantes|whisper|cuantos|intervalo|rotos|real]  [--hilos N] [--parte k/n]   (antes: cargo build --release --example consulta)"""
import concurrent.futures as cf, os, pathlib, re, shutil, subprocess, sys, time, wave
import numpy as np
from modelos import modelo, FTYPE
aqui = pathlib.Path(__file__).resolve().parent; praat = aqui.parents[4] / 'Praat.exe'
obra = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-escucha')) / 'release/examples/consulta.exe'
D = pathlib.Path('D:/Nada-pruebas/lead-escucha'); A = D / 'audio'; A.mkdir(parents=True, exist_ok=True)

def lee(n):
    with wave.open(str(A / (n + '.wav'))) as w: return np.frombuffer(w.readframes(w.getnframes()), '<i2').astype(float)
def guarda(n, x, fs=16000, canales=1):
    with wave.open(str(A / (n + '.wav')), 'wb') as w: w.setnchannels(canales); w.setsampwidth(2); w.setframerate(fs); w.writeframes(np.clip(np.round(x), -32768, 32767).astype('<i2').tobytes())
def audios():
    if not (A / 'zira3.wav').exists(): subprocess.run(['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', str(aqui / 'voces.ps1')], check=True)
    r = np.random.default_rng(7); z = lambda s: np.zeros(int(16000 * s))
    voz = {n: lee(n) for n in 'david1 david2 david3 zira1 zira2 zira3 sabina1 sabina2 sabina3'.split()}
    j = np.concatenate
    dialogo = j([voz['david1'], z(.5), voz['zira1'], z(.2), voz['david2'], voz['zira2'], z(1.5), voz['david3'], z(.1), voz['zira3']]); guarda('dialogo', dialogo)
    guarda('trio', j([voz['sabina1'], z(.3), voz['david1'], z(.3), voz['sabina2'], z(.4), voz['zira1'], z(.2), voz['sabina3']]) + r.normal(0, 60, 0 + sum(len(voz[k]) for k in ('sabina1', 'david1', 'sabina2', 'zira1', 'sabina3')) + len(z(.3)) * 2 + len(z(.4)) + len(z(.2))))
    n = min(len(voz['david1']), len(voz['zira1'])); guarda('a_la_vez', j([voz['david2'], voz['david1'][:n] * .6 + voz['zira1'][:n] * .6, voz['zira3']]))
    t = np.arange(int(len(dialogo) * 44100 / 16000)) * 16000 / 44100; y = np.interp(t, np.arange(len(dialogo)), dialogo)
    guarda('dialogo44', np.stack([y, y[::-1]], 1).ravel(), 44100, 2)
    guarda('dialogo8', dialogo[::2], 8000)
    guarda('ruido', r.normal(0, 3000, 16000 * 12)); guarda('silencio', z(12)); guarda('corto', voz['david1'][8000:8300]); guarda('uno', voz['david1'][8000:16000])
    s = np.arange(16000 * 15) / 16000; guarda('canto', 8000 * sum(np.sin(2 * np.pi * k * (220 * s + 3 * np.sin(5 * s))) / k for k in range(1, 9)) * (np.sin(1.3 * s) > -.4) * .4)

pide = {'silero': 'To TextGrid (speech activity, Silero)'}
CAB = '''procedure escribe
nt = Get number of tiers
for t to nt
name$ = Get tier name: t
n = Get number of intervals: t
appendInfoLine: name$, " ", n
for i to n
a = Get start time of interval: t, i
b = Get end time of interval: t, i
l$ = Get label of interval: t, i
appendInfoLine: a, " ", b, " ", l$
endfor
endfor
endproc
'''
val = lambda x: x if re.fullmatch(r'-?[\d.]+(e-?\d+)?', x) else '"' + x.replace('"', '""') + '"'
def guion(c):
    """El trabajo en el lenguaje de Praat."""
    s = f'Read from file: "{c[1]}"\n'
    if c[2] != '0': s += f'Shift times by: {c[2]}\n'
    if c[0] == 'silero': return s + f'To TextGrid (speech activity, Silero): {", ".join(map(val, c[3:]))}\n@escribe\n'
    if c[0] == 'hablantes':
        s += f's = selected ("Sound")\nTo TextGrid: "{c[11]}", ""\ng = selected ("TextGrid")\n'
        if c[9] != '0': s += f'Insert boundary: 1, {c[9]}\n'
        return s + f'plusObject: s\nDiarize interval: 1, {c[10]}, {c[3]}, "{c[4]}", {val(c[7])}, {val(c[8])}, {c[5]}, {c[6]}\nselectObject: g\n@escribe\n'
    if c[0] == 'listas': return 'l$# = fileNames$# ("%s/*.bin")\nfor i to size (l$#)\nappendInfoLine: l$# [i]\nendfor\n' % M
    crea = lambda m, l: f'Create SpeechRecognizer: "{m}", "{l}"\n'
    if c[0] == 'whisper': return s + 's = selected ("Sound")\n' + crea(c[3], c[4]) + 'plusObject: s\n' + 'a$ = Transcribe\nappendInfoLine: a$\n' * int(c[6])
    if c[0] == 'gastado': return s + 's = selected ("Sound")\nr = ' + crea(c[3], c[4]) + 'nocheck ' + crea('no-esta-tiny.bin', 'Dutch') + 'appendInfoLine: "falla"\nselectObject: r, s\na$ = Transcribe\nappendInfoLine: a$\n'
    if c[0] == 'intervalo':
        s += f's = selected ("Sound")\nTo TextGrid: "{c[8]}", ""\ng = selected ("TextGrid")\n'
        if c[6] != '0': s += f'Insert boundary: 1, {c[6]}\n'
        si = lambda k: f'"{c[k]}"'
        return s + f'plusObject: s\nTranscribe interval: 1, {c[7]}, "{c[3]}", "{c[4]}", {si(9)}, {si(10)}, {", ".join(c[11:15])}, {si(15)}, {c[16]}, {si(17)}, {c[18]}, {c[19]}\nselectObject: g\n@escribe\n'
    raise SystemExit(c[0])
def praat_(i, c):
    p = D / f'g{os.getpid()}_{i}.praat'; p.write_text(CAB + 'writeInfo: ""\n' + guion(c), encoding='utf8')
    r = subprocess.run([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', '--pref-dir=' + str(D / 'pref'), *(['--debug=2002'] if c[0] in ('whisper', 'intervalo') and c[5] == '2002' else []), str(p)], capture_output=True, stdin=subprocess.DEVNULL, timeout=900); p.unlink()
    err = r.stderr.decode('utf8', 'replace').replace('\r', '')
    # Praat.exe deja escrito en stderr cada símbolo con sus tiempos (TRACE).
    tr = [f'Símbolo: {a}; {b}: "{x}" {d} {t0} {t1}' for a, b, x, d, t0, t1 in re.findall(r'Segment (\d+); original token in it (\d+): text = "((?s:.*?))", t_dtw = (\S+?)", t0 = (\S+?)", t1 = (\S+)', err)]
    err = re.sub(r'(?ms)^\w+\.cpp \d+ .*?(?=^\w+\.cpp \d+ |^Error: |^Warning: |\Z)', '', err) if 'SpeechRecognizer.cpp' in err else err
    e = [l.removeprefix('Error: ') for l in err.split('\n') if l and not re.match(r'Script line \d|Script “|Menu command|Command “|Error: Script|«', l) and 'not performed or completed' not in l and 'not completed' not in l]
    av = [l.replace('Warning', 'Aviso', 1) for l in e if l.startswith('Warning: ')]; e = [l for l in e if not l.startswith('Warning: ')]
    if len(e) > 1 and e[0] == e[1]: e = e[1:]  # ggml_abort lo escribe además de lanzarlo
    if r.returncode and not e: e = ['Praat se cierra']
    return r.stdout.decode('utf8').replace('\r', '').strip('\n').split('\n') + av + tr, e
M = D / 'pref/models/whispercpp'
def rust(cs):
    p = D / f'r{os.getpid()}.txt'; p.write_text('\n'.join('\t'.join(c) for c in cs), encoding='utf8')
    r = subprocess.run([str(obra), str(p), str(D / 'pref').replace('/', '\\')], capture_output=True, timeout=1800); p.unlink()
    if r.returncode: print(r.stderr.decode('utf8', 'replace')[-2000:])
    t = re.split(r'(?m)^#\d+\n', r.stdout.decode('utf8').replace('\r', '') + ('' if r.returncode == 0 else '¡SE PARÓ!'))[1:]
    return [([l for l in x.strip('\n').split('\n') if not l.startswith('Error: ')], [l[7:] for l in x.split('\n') if l.startswith('Error: ')]) for x in t]

def casos_silero():
    a = lambda n: str(A / (n + '.wav')); r = []
    base = ['0.5', '0.1', '0.25', '0.03', '', 'v']
    for n in 'dialogo trio a_la_vez dialogo44 dialogo8 ruido silencio corto uno canto david1 zira2 sabina3'.split():
        r.append(['silero', a(n), '0', *base]); r.append(['silero', a(n), '0', '0.2', '0.02', '0.05', '0.2', 'no', 'sí'])
    for u in '0 0.01 0.1 0.8 0.95 0.999 1 1.01'.split(): r.append(['silero', a('dialogo'), '0', u, *base[1:]])
    for g in '0 0.5 2 100'.split(): r.append(['silero', a('dialogo'), '0', '0.5', g, *base[2:]])
    for g in '0 1 3 130 1000 3000000'.split(): r.append(['silero', a('trio'), '0', '0.5', '0.1', g, *base[3:]])
    for g in '0 0.1 0.5 5'.split(): r.append(['silero', a('trio'), '0', '0.5', '0.1', '0.25', g, '-', '+'])
    for m in '1 -0.25 100'.split(): r.append(['silero', a('dialogo'), m, *base])
    return r

def casos_hablantes():
    a = lambda n: str(A / (n + '.wav'))
    f = lambda n, m='0', mx='2', o='yes', u='0.7', p='0.1', no='', si='s', corte='0', i='1', tier='voz': ['hablantes', a(n), m, mx, o, u, p, no, si, corte, i, tier]
    r = [f(n) for n in 'dialogo trio a_la_vez dialogo44 dialogo8 ruido silencio corto uno canto'.split()]
    r += [f('dialogo', o='no'), f('a_la_vez', o='no', p='0.25'), f('trio', mx='3'), f('trio', mx='10', p='0.05'), f('trio', mx='3', u='0.3', p='0.2'), f('dialogo', u='2', p='0.3'), f('dialogo', u='0.05', mx='4', p='1'), f('dialogo', u='0.001', mx='30', p='0.5')]
    r += [f('dialogo', corte='14.2', i='1', p='0.2', no='-', si='x y'), f('dialogo', corte='14.2', i='2', p='0.2'), f('dialogo', m='1.5', p='0.5'), f('dialogo', corte='0.02', i='1'), f('dialogo', corte='1.5', i='1')]
    r += [f('uno', mx='1'), f('uno', u='2.1'), f('uno', p='1.1'), f('uno', i='2'), f('uno', tier='a/b')]
    return r

def m(n, **k):
    """El modelo inventado de ese nombre, hecho si no está."""
    M.mkdir(parents=True, exist_ok=True)
    if not (M / n).exists(): modelo(M / n, **k)
    return n
def w(aud, mod, idioma='Spanish', voraz='0', veces='1', mueve='0'): return ['whisper', str(A / (aud + '.wav')), mueve, mod, idioma, voraz, veces]
def casos_whisper():
    t = m('ggml-tiny.bin'); f = m('ggml-tiny-f32.bin', tipo='f32', semilla=2); e = m('ggml-tiny.en.bin', n_vocab=51864, semilla=3); b = m('ggml-base-q8_0.bin', tipo='q8_0', capas=6, cabezas=8, semilla=4, estado=128)
    g = m('ggml-large-v3-turbo.bin', n_vocab=51866, n_mels=128, cabezas=16, estado=128, semilla=5); z = m('ggml-tiny-seco.bin', semilla=6, fuerza=1.2)
    r = [w(a, t, veces='2') for a in 'dialogo trio a_la_vez dialogo44 dialogo8 ruido silencio corto uno canto david2 sabina1'.split()]
    r += [w(a, x, l) for x, l in ((f, 'French'), (e, 'English'), (b, 'Autodetect language'), (g, 'Haitian creole'), (z, 'Dutch')) for a in ('dialogo', 'trio', 'sabina3')]
    r += [w(a, x, l, '2002', '2') for x, l in ((t, 'Autodetect language'), (e, 'Autodetect language'), (b, 'Zulu' if 0 else 'Yoruba'), (z, 'Spanish')) for a in ('dialogo', 'a_la_vez')]
    return r + [w('dialogo', t, mueve='1.5'), w('trio', t, mueve='-0.3')]
def casos_cuantos():
    """Un modelo de cada tipo."""
    return [w(a, m(f'ggml-tiny-{t}.bin', tipo=t, semilla=20 + i, estado=256 if t.endswith('_k') else 96, cabezas=8 if t.endswith('_k') else 6), 'Spanish', v) for i, t in enumerate(FTYPE) for a, v in (('david1', '0'), ('sabina3', '2002'))]
def iv(aud, mod, idioma='Spanish', voraz='0', corte='0', i='1', tier='voz', pal='yes', vad='yes', v=('0.5', '0.1', '0.25', '0.03'), dia='no', mx='2', o='yes', u='0.7', p='0.1', mueve='0'):
    return ['intervalo', str(A / (aud + '.wav')), mueve, mod, idioma, voraz, corte, i, tier, pal, vad, *v, dia, mx, o, u, p]
def casos_intervalo():
    t = m('ggml-tiny.bin'); e = m('ggml-tiny.en.bin', n_vocab=51864, semilla=3); z = m('ggml-tiny-seco.bin', semilla=6, fuerza=1.2)
    r = [iv(a, x, pal=q, vad=v) for a in ('dialogo', 'trio', 'sabina2') for x in (t, z) for q, v in (('yes', 'yes'), ('no', 'no'), ('yes', 'no'))]
    r += [iv(a, t) for a in 'corto uno silencio ruido'.split()] + [iv(a, t, vad='no') for a in 'corto uno silencio ruido canto'.split()]
    r += [iv('dialogo', t, corte='14.2', i=i, pal=q) for i in '12' for q in ('yes', 'no')] + [iv('dialogo', t, mueve='1.5'), iv('dialogo', t, corte='0.1', i='1', vad='no'), iv('dialogo', t, corte='0.05', i='1', vad='no')]
    r += [iv('trio', t, v=('0.8', '0.5', '0.05', '0.2')), iv('trio', t, 'Autodetect language', '2002', v=('0.2', '0.02', '1', '0'))]
    r += [iv(a, x, dia='yes', pal=q, p='0.25') for a, x, q in (('dialogo', t, 'yes'), ('dialogo', z, 'no'), ('trio', z, 'yes'), ('trio', t, 'yes'), ('a_la_vez', t, 'yes'), ('silencio', t, 'yes'))] + [iv('trio', t, dia='yes', mx='4', u='0.3', p='0.25', o='no'), iv('dialogo', t, dia='yes', vad='no', p='0.25'), iv('dialogo', t, dia='yes', corte='14.2', i='2', p='0.5')]
    r += [iv('uno', t, tier='a/b'), iv('uno', t, i='3'), iv('uno', t, v=('1.2', '0', '0', '0')), iv('uno', t, mx='1'), iv('uno', t, u='2.5'), iv('uno', t, p='1.5'), iv('uno', e, 'Dutch')]
    return r
def casos_rotos():
    # Un tipo K con un estado que no es múltiplo de 256 abre un diálogo de «assert» en Praat.exe: no se prueba.
    c = dict(estado=32, cabezas=8, capas=4, ctx=1500)
    r = [w('uno', x) for x in (m('ggml-tiny-magia.bin', magia=1, **c), m('raro.bin', **c), m('ggml-base-corto.bin', **c), m('ggml-tiny-4cabezas.bin', estado=32, cabezas=4), m('ggml-tiny-quita.bin', quita=3, **c), m('ggml-tiny-corta.bin', corta=1000, **c), m('ggml-tiny-corta1.bin', corta=1, **c),
        m('ggml-tiny-nombre.bin', cambia=('decoder.ln.bias', 'decoder.ln.otro', None), **c), m('ggml-tiny-forma.bin', cambia=('decoder.ln.bias', 'decoder.ln.bias', [16, 2]), **c), m('ggml-tiny-talla.bin', cambia=('decoder.ln.bias', 'decoder.ln.bias', [16]), **c), m('ggml-tiny-dims.bin', cambia=('decoder.ln.bias', 'decoder.ln.bias', [1, 1, 1, 1, 32]), **c),
        m('ggml-tiny-ftype.bin', ftype=99, **c), m('ggml-tiny-ftype4.bin', ftype=4, **c), m('ggml-tiny-vacio.bin', vacio=True, **c))]
    (M / 'nada-tiny.bin').write_bytes(b''); m('ggml-tiny.en.bin', n_vocab=51864, semilla=3)
    r += [w('uno', 'nada-tiny.bin'), w('uno', 'ggml-tiny.en.bin', 'Spanish'), ['gastado', str(A / 'uno.wav'), '0', m('ggml-tiny.bin'), 'Spanish']]
    return r

REALES = pathlib.Path('D:/Nada-modelos/whisper')   # de huggingface.co/ggerganov/whisper.cpp, con la huella comprobada
def casos_real():
    """Los modelos de verdad, si están en REALES: el normal y el comprimido."""
    M.mkdir(parents=True, exist_ok=True); r = []
    for n in ('ggml-base-q5_1.bin', 'ggml-base.bin'):
        if not (REALES / n).exists(): print(f'falta {n}'); continue
        if not (M / n).exists() or (M / n).stat().st_size != (REALES / n).stat().st_size: shutil.copyfile(REALES / n, M / n)
        r += [w('dialogo', n, 'English'), w('sabina3', n), w('trio', n, 'Autodetect language', '2002'), w('dialogo44', n, 'English'), w('sabina1', n, 'Autodetect language'), w('ruido', n, 'English'), w('silencio', n), w('canto', n)]
        r += [iv('dialogo', n, 'English'), iv('sabina2', n, pal='no', vad='no'), iv('trio', n, 'Autodetect language', dia='yes', mx='3'), iv('dialogo', n, 'English', dia='yes', p='0.25')]
    return r
def compara(cs, hilos):
    t0 = time.time()
    with cf.ThreadPoolExecutor(hilos + 1) as ex:
        fr = ex.submit(rust, cs); fp = [ex.submit(praat_, i, c) for i, c in enumerate(cs)]
        P = [f.result() for f in fp]; R = fr.result()
    bien = mal = ne = eb = cierra = 0
    for i, (c, (pi, pe)) in enumerate(zip(cs, P)):
        ri, re_ = R[i] if i < len(R) else (['(nada)'], [])
        if pe == ['Praat se cierra']: cierra += 1; ok = any('Praat stops here' in x or 'WHISPER_ASSERT' in x or 'Assertion' in x or 'GGML_ASSERT' in x for x in re_)
        elif pe: ne += 1; ok = pe == re_; eb += ok
        else: ok = pi == ri and not re_; bien += ok; mal += not ok
        if not ok or '-v' in sys.argv: print('BIEN' if ok else 'MAL', c, '\n  Praat', pi[:60] if '-v' in sys.argv else [x for x, y in zip(pi, ri + [''] * 999) if x != y][:6], len(pi), pe, '\n  Rust ', ri[:60] if '-v' in sys.argv else [y for x, y in zip(pi + [''] * 999, ri) if x != y][:6], len(ri), re_)
    print(f'{bien} de {bien + mal} idénticos; errores {eb} de {ne}; {cierra} veces se cierra Praat; {time.time() - t0:.0f} s')

if __name__ == '__main__':
    audios()
    hilos = int(sys.argv[sys.argv.index('--hilos') + 1]) if '--hilos' in sys.argv else 1  # procesos a la vez: uno más
    que = [k for k in sys.argv[1:] if 'casos_' + k in globals()] or [k[6:] for k in list(globals()) if k.startswith('casos_')]
    k, de = map(int, sys.argv[sys.argv.index('--parte') + 1].split('/')) if '--parte' in sys.argv else (1, 1)
    for q in que: print(q, end=': ', flush=True); compara(globals()['casos_' + q]()[k - 1::de], hilos)
