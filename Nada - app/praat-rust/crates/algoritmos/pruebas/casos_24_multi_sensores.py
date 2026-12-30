# SPDX-License-Identifier: GPL-3.0-or-later
# dwtools/: AnalyticSound, MultiSampledSpectrogram, ConstantQLog2FSpectrogram, GaborSpectrogram, Vector_extensions; sensors/.
import math as _m, struct as _st, wave as _wave
sm = [s1, s2, s3, s4, *wavs[:5]]
for x in sm:
    a = caso(C1 + 'Sound_to_AnalyticSound', 'Sound_to_AnalyticSound', x, 'To AnalyticSound')
    caso(C1 + 'AnalyticSound_toSound', 'AnalyticSound_to_Sound', a, 'To Sound'); caso(C1 + 'AnalyticSound_toIntensity', 'AnalyticSound_to_Intensity', a, 'To Intensity')
    for t in (0.0, 0.0001, 0.05, 0.1, 0.2003, 0.4, 99.0):
        for u in (0.0, 0.1, -0.05, 0.3, 5.0):
            for h in ('left', 'right', 'nearest'): valor(Q1 + 'Sound_getNearestLevelCrossing', 'Vector_getNearestLevelCrossing', x, 'Get nearest level crossing...', (1, t, u, h), (t, u, h))
FORMAS = ('rectangular', 'triangular', 'parabolic', 'Hanning', 'Hamming', 'Gaussian1', 'Gaussian2', 'Gaussian3', 'Gaussian4', 'Gaussian5', 'Kaiser1', 'Kaiser2')
multis = []
for k, x in enumerate(sm):
    for a in ((110.0, 0.0, 24, 1.0, 1.0, FORMAS[k % 12]), (200.0, 3000.0, 12, 2.0, 2.5, FORMAS[(k + 3) % 12]), (55.0, 4100.0, 6, 0.75, 0.3, FORMAS[(k + 7) % 12]), (100.0, 1e6, 3, 1.5, 4.0, 'Hanning')):
        multis.append(caso(C1 + 'Sound_to_ConstantQLog2FSpectrogram', 'Sound_to_ConstantQLog2FSpectrogram', x, 'To ConstantQLog2FSpectrogram', a))
    for a in ((0.0, 400.0, 200.0, 1.0, FORMAS[(k + 1) % 12]), (3000.0, 150.0, 60.0, 2.0, FORMAS[(k + 5) % 12]), (4000.0, 500.0, 600.0, 0.5, 'Hanning')):
        multis.append(caso(C1 + 'Sound_to_GaborSpectrogram', 'Sound_to_GaborSpectrogram', x, 'To GaborSpectrogram', a))
for a in ((9000.0, 0.0, 24, 1.0, 1.0, 'Hanning'), (110.0, 120.0, 3, 1.0, 1.0, 'Hanning'), (1.0, 0.0, 48, 0.1, 1.0, 'Hanning')): caso(C1 + 'Sound_to_ConstantQLog2FSpectrogram', 'Sound_to_ConstantQLog2FSpectrogram', s1, 'To ConstantQLog2FSpectrogram', a)
caso(C1 + 'Sound_to_GaborSpectrogram', 'Sound_to_GaborSpectrogram', s1, 'To GaborSpectrogram', (3000.0, 4000.0, 20.0, 1.0, 'Hanning'))
for k, x in enumerate(multis):
    caso(C1 + 'MultiSampledSpectrogram_to_Spectrum', 'MultiSampledSpectrogram_to_Spectrum', x, 'To Spectrum'); caso(C1 + 'MultiSampledSpectrogram_to_Sound', 'MultiSampledSpectrogram_to_Sound', x, 'To Sound')
    for b in (1, 5, 1000): caso(C1 + 'MultiSampledSpectrogram_to_Sound_frequencyBin', 'MultiSampledSpectrogram_to_Sound_frequencyBin', x, 'To Sound (frequencyBin)', (b,))
    if k % 3 == 0:
        fs = [cambia('MODIFY_EACH_WEAK__MultiSampledSpectrogram_formula', 'MultiSampledSpectrogram_formula', x, 'Formula', (q,)) for q in ('2 * self', 'if col > 1 then self [row, col - 1] else self * 0.5 fi', 'self * sin (x) + row', 'noExiste')[:4 if k < 12 else 2]]
        fs += [cambia('MODIFY_EACH_WEAK__MultiSampledSpectrogram_formula_part', 'MultiSampledSpectrogram_formula_part', x, 'Formula (part)', q) for q in ((0.0, 0.0, 300.0, 700.0, '2 * self'), (0.1, 0.2, 0.0, 0.0, '0'), (0.05, 0.3, 500.0, 90000.0, 'self * 0.1'), (0.0, 0.0, 700.0, 300.0, 'self'))]
        for z in fs[1:6:4]: caso(C1 + 'MultiSampledSpectrogram_to_Sound', 'MultiSampledSpectrogram_to_Sound', z, 'To Sound')
    if k % 7 < 4 and k < 28:
        for q in ((0.0, 0.0, 200.0, 5.0), (0.1, 0.2, 0.0, 2.7), (0.0, 0.0, 300.0, 0.0), (0.0, 0.3, 300.0, -3.0), (0.0, 0.0, 1000.0, 500.0), (0.05, 0.0, 400.0, 1.0)): caso(C1 + 'ConstantQLog2FSpectrogram_translateSpectrum', 'ConstantQLog2FSpectrogram_translateSpectrum', x, 'Translate spectrum', q)
# --- Electroglottogram. Los tiempos de los picos salen de Praat (Sound_to_PointProcess_periodic_peaks no está en este módulo).
def _picos(ruta_, invierte, a, b):
    p = dir / 'picos.praat'
    p.write_text(f'''s = Read from file: "{ruta_}"\neg = Extract Electroglottogram: 1, {a_praat(invierte)}\nRename: "x"\nnocheck To AmplitudeTier (levels): {a}, {b}, 0.3, "yes", "yes"
for k to 2\nselectObject: "AmplitudeTier x_" + if k = 1 then "peaks" else "valleys" fi\nn = Get number of points\nfor i to n\nt = Get time from index: i\nappendInfo: string$ (t), " "\nendfor\nappendInfoLine: ""\nendfor\n''', encoding='utf-8', newline='\n')
    r = subprocess.run([str(praat), '--run', '--utf8', '--no-pref-files', str(p)], capture_output=True, timeout=60)
    assert r.returncode == 0, r.stderr
    return [l.strip() for l in r.stdout.decode('utf-8').lstrip('\ufeff').splitlines()[:2]]
if any(re.search(filtro, f'{archivo} {C1}Electroglottogram_to_{o_}') for o_ in ('AmplitudeTier_levels Electroglottogram_and_AmplitudeTiers_getLevels', 'TextGrid_closedGlottis Electroglottogram_AmplitudeTiers_to_TextGrid_closedGlottis')):
    for nom in ('habla1', 'habla2', 'habla3'):
        w_ = (audios / f'{nom}.wav').as_posix(); n_ = _wave.open(w_).getnframes(); q = dato('egg' + nom, 'wav', w_, 0, n_)
        for inv in (False, True):
            g = caso(C1 + 'Sound_extractElectroglottogram', 'Sound_extractElectroglottogram', q, 'Extract Electroglottogram', (1, inv))
            for a, b in ((75.0, 500.0), (100.0, 300.0)):
                pi, va = _picos(w_, inv, a, b)
                for u in (0.3, 0.05, 0.9): caso(C1 + 'Electroglottogram_to_AmplitudeTier_levels', 'Electroglottogram_and_AmplitudeTiers_getLevels', g, 'To AmplitudeTier (levels)', (a, b, u, False, False), (u, '-', pi, va))
                for u, v in ((0.3, 0.05), (0.5, 0.2), (0.1, 0.0001), (0.95, 0.5)): caso(C1 + 'Electroglottogram_to_TextGrid_closedGlottis', 'Electroglottogram_AmplitudeTiers_to_TextGrid_closedGlottis', g, 'To TextGrid (closed glottis)', (a, b, u, v), (u, v, pi, va))
for x in sm:
    for c in (1, 2, 3, 4): caso(C1 + 'Sound_extractElectroglottogram', 'Sound_extractElectroglottogram', x, 'Extract Electroglottogram', (c, c == 2))
    g = caso(C1 + 'Sound_extractElectroglottogram', 'Sound_extractElectroglottogram', x, 'Extract Electroglottogram', (1, True))
    caso(C1 + 'Electroglottogram_to_Sound', 'Electroglottogram_to_Sound', g, 'To Sound')
    for p in (0.0, 0.99): caso(C1 + 'Electroglottogram_firstCentralDifference', 'Electroglottogram_firstCentralDifference', g, 'First central difference', (p,))
    for a in ((100.0, 100.0), (20.0, 5.0), (3000.0, 700.0), (0.0, 50.0)): caso(C1 + 'Electroglottogram_highPassFilter', 'Electroglottogram_highPassFilter', g, 'High-pass filter', a)
    for a in ((5000.0, 100.0, 0.0), (1000.0, 300.0, 0.9), (90000.0, 1.0, 0.5)): caso(C1 + 'Electroglottogram_derivative', 'Electroglottogram_derivative', g, 'Derivative', a)
# --- archivos de Carstens hechos aquí
_ema = dir / 'praat-algoritmos-ema'; _ema.mkdir(exist_ok=True)
def _archivo(nom, ns, fs, nf, por_sensor, calibra=b'', version=3, l3=b'NumberOfChannels='):
    lin = b'AG50xDATA_V00' + str(version).encode() + b'\n%08d\n' + l3 + str(ns).encode() + b'\nSamplingFrequencyHz=' + str(fs).encode() + b'\n' + calibra
    cab = lin.replace(b'%08d', b'00000000'); tam = len(cab) + 40; cab = lin.replace(b'%08d', b'%08d' % tam).ljust(tam, b'\0')
    q = _ema / nom; q.write_bytes(cab + b''.join(_st.pack('<f', _m.sin(0.37 * i) * 10 ** (i % 5 - 2)) for i in range(ns * por_sensor * nf))); return q.as_posix()
for ns, fs, nf in ((1, 200, 5), (12, 250, 40), (24, 1250, 9), (25, 250, 3)):
    # Con un archivo válido Praat lee el EMA pero se detiene al copiarlo, guardarlo o compararlo (sensorNames sin crear): solo se comparan los errores.
    if ns > 24: caso('EMA_readFromCarstensEMA50xPosFile', 'EMA_readFromCarstensEMA50xPosFile', [], 'Read from file', (_archivo(f'a{ns}.pos', ns, fs, nf, 7),))
    cal = b''.join(b'Calf_Channel_%02d=[ ' % i + b''.join(b'%.7g ' % (1.1 + _m.cos(i + 0.3 * t)) for t in range(9)) + b']\n' for i in range(ns))
    caso('EMArawData_readFromCarstensEMA50xAmpFile', 'EMArawData_readFromCarstensEMA50xAmpFile', [], 'Read from file', (_archivo(f'a{ns}.amp', ns, fs, nf, 9, cal),))
caso('EMA_readFromCarstensEMA50xPosFile', 'EMA_readFromCarstensEMA50xPosFile', [], 'Read from file', (_archivo('v7.pos', 2, 200, 4, 7, version=7),))
caso('EMArawData_readFromCarstensEMA50xAmpFile', 'EMArawData_readFromCarstensEMA50xAmpFile', [], 'Read from file', (_archivo('malo.amp', 2, 200, 4, 9, cal.replace(b'_01=', b'_07=')),))
