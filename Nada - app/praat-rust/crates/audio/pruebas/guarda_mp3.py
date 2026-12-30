"""Comprueba los MP3 de examples/guarda_mp3: los abre el Praat real y los compara con el sonido de partida.
Los bytes de LAME no se comparan aquí: para eso Praat tendría que escribir un MP3 con --FULL-TRUST."""
import pathlib, struct, subprocess, sys
import numpy as np
raiz = pathlib.Path(__file__).resolve().parents[5]; sys.path.insert(0, str(raiz / 'Nada - app/praat-rust')); import tope; tope.pon()
d = pathlib.Path(sys.argv[1]); mp3 = sorted(d.glob('*.mp3')); s = d / 'lee.praat'
s.write_text('\n'.join(f'''o = Read from file: "{p.name}"
n = Get number of samples
c = Get number of channels
f = Get sampling frequency
appendInfoLine: "= {p.stem} ", n, " ", c, " ", f
m = Down to Matrix
for k to c
	v# = Get all values in row: k
	appendInfoLine: v#
endfor
removeObject: o, m''' for p in mp3), encoding='utf8')
r = subprocess.run([str(raiz / 'Praat.exe'), '--run', '--utf8', '--no-pref-files', str(s)], capture_output=True, cwd=d); t = r.stdout.decode('utf8').replace('\r', '')
if r.returncode: print('Praat:', r.stderr.decode('utf8')[:600])
malos = 0; tabla = {}
for b in t.split('= ')[1:]:
    c, *f = b.strip().split('\n'); nom, n, ch, fr = c.split(); n, ch = int(n), int(ch)
    y = np.array([[float(x) for x in l.split()] for l in f]); base, modo = nom.rsplit('-', 1)
    h = np.frombuffer((d / f'{base}.f64').read_bytes()); C, N, F = int(h[0]), int(h[1]), h[2]; x = h[3:].reshape(C, N)
    if ch != C or float(fr) != F or y.shape != (C, n): print('MAL', nom, n, ch, fr); malos += 1; continue
    # el retraso del codificador y del decodificador se busca por correlación
    L = 1 << int(np.ceil(np.log2(n + N))); cc = np.fft.irfft(sum(np.fft.rfft(y[k], L) * np.conj(np.fft.rfft(x[k], L)) for k in range(C)), L); ret = int(np.argmax(cc[:4000])) if x.any() else 0
    m = min(n - ret, N); v = y[:, ret:ret + m]; g = (v * x[:, :m]).sum() / (v ** 2).sum() if x.any() else 1   # ABR y CBR llevan el volumen de presets.c (0,95)
    e = g * y[:, ret:ret + m] - x[:, :m]; p = (x[:, :m] ** 2).sum()
    snr = 10 * np.log10(p / (e ** 2).sum()) if p > 0 else (0 if np.abs(y).max() < 1e-4 else -99)
    tabla[nom] = (snr, ret, n - N, 1 / g, (d / f'{nom}.mp3').stat().st_size)
print(len(tabla), 'leídos por Praat de', len(mp3), ';', malos, 'con otra forma')
for k, v in tabla.items(): print(f'{k:24} SNR {v[0]:6.1f} dB  retraso {v[1]}  sobran {v[2]}  volumen {v[3]:.4f}  {v[4]} bytes')
