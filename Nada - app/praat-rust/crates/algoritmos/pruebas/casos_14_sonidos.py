# dwtools/Sound_extensions, Sound_and_Spectrum_dft, Spectrum_extensions y Matrix_extensions
import struct as _st
CS = 'CREATE_ONE__Sound_createAs'
for a in ((0.0, 0.1, 44100.0, 4, 1000.0, 150.0, 0.0, 0.0, True), (0.5, 0.7, 16000.0, 1, 300.0, 50.0, 0.3, 20.0, False), (-0.1, 0.05, 11025.0, 0, 2000.0, 500.0, -1.0, -5.0, True), (0.0, 0.1, 8000.0, 4, 5000.0, 150.0, 0.0, 0.0, True)):
    if a[4] < 4000: caso(CS + 'GammaTone', 'Sound_createGammaTone', [], 'Create Sound as gammatone', ('x', *a), a)
for a in ((0.0, 0.3, 44100.0, 4.863, 10, 4.0, 30.0, 0.0), (0.1, 1.2, 16000.0, 20.0, 7, -24.0, 40.0, 0.25), (0.0, 0.2, 22050.0, 10.0, 5, 0.0, 10.0, 0.5), (0.0, 0.1, 8000.0, 100.0, 10, 1.0, 30.0, 0.0), (0.0, 0.1, 8000.0, 10.0, 5, 1.0, 30.0, 1.0), (0.0, 3.0, 8000.0, 15.0, 3, 240.0, 20.0, 0.9)):
    caso(CS + 'ShepardTone', 'Sound_createShepardToneComplex', [], 'Create Sound as Shepard tone', ('x', *a), a)
for a in ((0.0, 0.1, 10000.0, 30.0), (0.0, 0.0951, 10000.0, 100.0), (0.2, 0.2003, 10000.0, 500.0), (0.0, 0.0002, 10000.0, 100.0), (0.0, 0.0001, 10000.0, 100.0), (0.0, 0.5, 44100.0, 5.0)):
    caso(CS + 'Slepian0', 'Sound_createSlepian', [], 'Create Sound as Slepian0', ('x', *a), a)
    for k in (1, 5): caso(CS + 'Slepians', 'Sound_createSlepians', [], 'Create Sound as Slepians', ('x', k, *a), (k, *a))
caso(CS + 'Slepians', 'Sound_createSlepians', [], 'Create Sound as Slepians', ('x', 3, 0.0, 0.1, 1000.0, 600.0), (3, 0.0, 0.1, 1000.0, 600.0))
espectros = []
for k, x in enumerate(sonidos[:7]):
    for a in ((1000.0, 150.0), (250.0 + 100 * k, 30.0)): caso(C1 + 'Sound_filterByGammaToneFilter4', 'Sound_filterByGammaToneFilter4', x, 'Filter (gammatone)', a)
    for a in ((1, 0.1, 0.05), (0, 0.2, -0.1), (1, -10.0, 0.005), (1, 10.0, -0.005), (0, 0.3, 5.0), (1, 0.01, -0.3), (1, 0.1, 0.0), (9, 0.1, 0.1)):
        for g in (False, True):
            cambia('MODIFY_EACH__Sound_fadeIn', 'Sound_fade', x, 'Fade in', (*a, g), (*a, False, g)); cambia('MODIFY_Sound_fadeOut', 'Sound_fade', x, 'Fade out', (*a, g), (*a, True, g))
    for p in (50, 3): e = caso(C1 + 'Sound_to_Spectrum_resampled', 'Sound_to_Spectrum_resampled', x, 'To Spectrum (resampled)', (p,)); caso(C1 + 'Spectrum_to_Sound_resampled', 'Spectrum_to_Sound_resampled', e, 'To Sound (resampled)', (p,))
    espectros.append(e); espectros.append(dato(f'sp{k}', 'Sound_a_Spectrum', '@' + x, True))
espectros.append(caso(C1 + 'Sound_to_Spectrum_resampled', 'Sound_to_Spectrum_resampled', dato('sp256', 'sintetico', 8000.0, 256, 1, 1), 'To Spectrum (resampled)', (50,)))
espectros.append(caso(C1 + 'Sound_to_Spectrum_resampled', 'Sound_to_Spectrum_resampled', dato('sp1024', 'sintetico', 8000.0, 1024, 1, 2), 'To Spectrum (resampled)', (50,)))
for k, e in enumerate(espectros):
    cambia('MODIFY_EACH__Spectrum_conjugate', 'Spectrum_conjugate', e, 'Conjugate')
    if k in (0, 5) or k > 13: caso(C1 + 'Spectrum_unwrap', 'Spectrum_unwrap', e, 'To Matrix (unwrap)')
    caso('CONVERT_TWO_TO_ONE__Spectra_multiply', 'Spectra_multiply', [e, espectros[k - 1]], 'Multiply'); caso('CONVERT_TWO_TO_ONE__Spectra_multiply', 'Spectra_multiply', [e, e], 'Multiply')
    for a in ((1000.0, 6000.0, 50), (-333.3, 2500.0, 5)): caso(C1 + 'Spectrum_shiftFrequencies', 'Spectrum_shiftFrequencies', e, 'Shift frequencies', a)
    for a in ((3000.0, 50, 'linear'), (1200.0, 7, 'logarithmic')): caso(C1 + 'Spectrum_compressFrequencyDomain', 'Spectrum_compressFrequencyDomain', e, 'Compress frequency domain', a)
    # Si el remuestreo no da justo ese número de frecuencias, Praat se detiene en una comprobación interna.
    for q in (256, 1000) if k < 14 else (): caso(C1 + 'Spectrum_resample', 'Spectrum_resample', e, 'Resample', (q,))
for k, (r, c) in enumerate(((4, 4), (6, 3), (3, 6), (1, 5), (5, 1), (20, 9))):
    m = cel(r, c); m[0] = [0.0] * c if k in (1, 3) else m[0]
    x = matriz(f'mx{k}', m); y = matriz(f'my{k}', cel(r, 3))
    caso(C1 + 'Matrix_transpose', 'Matrix_transpose', x, 'Transpose')
    for t in (1e-7, 0.3): caso(C1 + 'Matrix_solveEquation', 'Matrix_solveEquation', x, 'Solve equation', (t,)); caso('CONVERT_TWO_TO_ONE__Matrix_solveMatrixEquation', 'Matrix_Matrix_solveEquation', [x, y], 'Solve matrix equation', (t,))
    for w in ((0.0, 0.0, 0.0, 0.0), (1.0, 3.0, 0.0, 0.0), (0.7, 0.9, 1.0, 2.0), (0.0, 0.0, 1.5, 4.0), (1.0, 1.4, 1.0, 1.4)): valor(Q1 + 'Matrix_getMean', 'Matrix_getMean', x, 'Get mean...', w); valor(Q1 + 'Matrix_getStandardDeviation', 'Matrix_getStandardDeviation', x, 'Get standard deviation...', w)
for x in ('mx0', 'mx1', 'mgen2', 'mgen3', 'mgen5', 'mgen12', 'mgen35', 'mpos3'):
    for i in (1, 2): caso('CONVERT_EACH_TO_MULTIPLE_Matrix_eigen_complex', 'Matrix_Eigen_complex', x, 'numberOfSelected ()', (), (i,), antes='Eigen (complex)', despues=f'res = selected ({i})')
# Praat abre el archivo en modo de texto: en Windows un byte 26 lo corta y los pares 13 10 pierden uno; aquí no hay ninguno.
_idx = dir / 'praat-algoritmos-idx'; _idx.mkdir(exist_ok=True)
for t, f, vals in ((8, 'B', range(0, 24)), (9, 'b', range(-12, 12)), (0x0B, 'h', range(-6000, 6000, 500)), (0x0C, 'i', range(-6 * 2 ** 26, 6 * 2 ** 26, 2 ** 25)), (0x0D, 'f', [i / 7 for i in range(24)]), (0x0E, 'd', [i / 7 for i in range(24)])):
    for dims in ((24,), (4, 6), (2, 3, 4)):
        q = _idx / f'm{t}_{len(dims)}.idx'; q.write_bytes(bytes([0, 0, t, len(dims)]) + b''.join(_st.pack('>i', z) for z in dims) + b''.join(_st.pack('>' + f, v) for v in vals))
        caso('Matrix_readFromIDXFormatFile', 'Matrix_readFromIDXFormatFile', [], 'Read from file', (q.as_posix(),))
