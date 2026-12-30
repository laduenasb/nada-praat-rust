# dwtools/: CC, MFCC, BarkSpectrogram, MelSpectrogram, DTW y Polygon.
CR = 'CREATE_ONE__'
e1 = sin1('e1', 11000.0, 5000, 1, 0); e2 = sin1('e2', 11000.0, 6500, 1, 2); e3 = sin1('e3', 16000.0, 4000, 2, 1); e4 = sin1('e4', 44100.0, 12000, 1, 3)
cortos = [e1, e2, e3, e4, wavs[0], wavs[2]]; barks, mels = [], []
for k, x in enumerate(cortos):
    for w in ((0.015, 0.005, 1.0, 1.0, 0.0), (0.03, 0.011, 2.5, 0.5, 14.0 + k)): barks.append(caso(C1 + 'Sound_to_BarkSpectrogram', 'Sound_to_BarkSpectrogram', x, 'To BarkSpectrogram', w))
    for w in ((0.015, 0.005, 100.0, 100.0, 0.0), (0.025, 0.01, 60.0 + k, 70.0, 1500.0), (0.012, 0.02, 3000.0, 150.0, 2000.0)): mels.append(caso(C1 + 'Sound_to_MelSpectrogram', 'Sound_to_MelSpectrogram', x, 'To MelSpectrogram', w))
    caso(C1 + 'Sound_to_BarkSpectrogram', 'Sound_to_BarkSpectrogram', x, 'To BarkSpectrogram', (0.015, 0.005, 20.0, 1.0, 10.0)); caso(C1 + 'Sound_to_MelSpectrogram', 'Sound_to_MelSpectrogram', x, 'To MelSpectrogram', (5.0, 0.005, 100.0, 100.0, 0.0))
    caso(C1 + 'Sound_to_MFCC', 'Sound_to_MFCC', x, 'To MFCC', (12, 0.015, 0.005, 100.0, 100.0, 0.0)); caso(C1 + 'Sound_to_MFCC', 'Sound_to_MFCC', x, 'To MFCC', (18 + k, 0.02, 0.013, 80.0, 60.0, 0.0))
escalas = [(a, b) for a in ('integral', 'sum', 'normalize', 'peak 0.99') for b in ('zero', 'similar')]
for k, x in enumerate(barks + mels):
    for z in (True, False): caso(C1 + 'BandFilterSpectrogram_to_Matrix', 'BandFilterSpectrogram_to_Matrix', x, 'To Matrix', (z,))
    caso(C1 + 'BandFilterSpectrogram_to_Intensity', 'BandFilterSpectrogram_to_Intensity', x, 'To Intensity'); cambia('MODIFY_EACH__BandFilterSpectrogram_equalizeIntensities', 'BandFilterSpectrogram_equalizeIntensities', x, 'Equalize intensities', (60.0 + k,))
for l_ in (barks, mels):
    for i, (a, b) in enumerate(((0, 0), (0, 2), (5, 1), (3, 3))):
        for z in escalas[i::2]:
            for f, t in (('crossCorrelate', 'Cross-correlate'), ('convolve', 'Convolve')): caso(f'CONVERT_TWO_TO_ONE__BandFilterSpectrograms_{f}', 'BandFilterSpectrograms_' + f, [l_[a], l_[b]], t, z)
mfcs = []
for k, x in enumerate(mels):
    for n_ in (12, 5, 60): mfcs.append(caso(C1 + 'MelSpectrogram_to_MFCC', 'MelSpectrogram_to_MFCC', x, 'To MFCC', (n_,)))
lf = [c['n'] for c in casos if c['rust'] == 'LPC_to_LFCC'][:4]
for k, x in enumerate(mfcs):
    for z in ((0, 0, True), (2, 7, False), (9, 3, True)): caso(C1 + 'MFCC_to_MelSpectrogram', 'MFCC_to_MelSpectrogram', x, 'To MelSpectrogram', z)
    for z in (True, False): caso(C1 + 'MFCC_to_TableOfReal', 'MFCC_to_TableOfReal', x, 'To TableOfReal', (z,))
    for z in ((0.025, True), (0.05, False)): caso(C1 + 'MFCC_to_Matrix_features', 'MFCC_to_Matrix_features', x, '=To Matrix (features)...', z)
    caso(C1 + 'MFCC_to_Sound', 'MFCC_to_Sound', x, 'To Sound')
for x in mfcs[:9] + lf:
    caso(C1 + 'CC_to_Matrix', 'CC_to_Matrix', x, 'To Matrix')
    for i in (1, 4, 9999):
        valor('QUERY_ONE_FOR_INTEGER__CC_getNumberOfCoefficients', 'CC_getNumberOfCoefficients', x, 'Get number of coefficients...', (i,)); valor('QUERY_ONE_FOR_REAL__CC_getC0ValueInFrame', 'CC_getC0ValueInFrame', x, 'Get c0 value in frame...', (i,))
        for j in (1, 3, 99): valor('QUERY_ONE_FOR_REAL__CC_getValueInFrame', 'CC_getValueInFrame', x, 'Get value in frame...', (i, j))
    for z in ((0.1, 1), (0.2222, 3), (-1.0, 1), (0.1, 50)): valor('QUERY_ONE_FOR_REAL__CC_getValue', 'CC_getValue', x, 'Get value...', z)
for i, (a, b) in enumerate(((0, 0), (0, 9), (10, 1), (3, 3), (0, 3), (2, 11))):
    for z in escalas[i % 2::2]:
        for f, t in (('crossCorrelate', 'Cross-correlate'), ('convolve', 'Convolve')): caso(f'CONVERT_TWO_TO_ONE__MFCCs_{f}', 'MFCCs_' + f, [mfcs[a], mfcs[b]], t, z)
P4 = ('no restriction', '1/3 < slope < 3', '1/2 < slope < 2', '2/3 < slope < 3/2'); dtws = []
for i, (a, b) in enumerate(((0, 9), (9, 0), (0, 36), (3, 12), (0, 0), (0, 1), (1, 10))):
    for z in ((1.0, 0.0, 0.0, 0.0, 0.056), (1.0, 0.5, 0.0, 0.0, 0.056)):
        r = caso('CONVERT_TWO_TO_ONE__CCs_to_DTW', 'CCs_to_DTW', [mfcs[a], mfcs[b]], 'To DTW', (*z, i % 2 == 0, False, P4[i % 4]))
        if i < 5: dtws.append(r if i != 2 else caso('CONVERT_TWO_TO_ONE__CCs_to_DTW', 'CCs_to_DTW', [mfcs[12], mfcs[3]], 'To DTW', (*z, False, False, P4[3])))   # 0 y 36 tienen distinto número de coeficientes: solo el error
caso('CONVERT_TWO_TO_ONE__CCs_to_DTW', 'CCs_to_DTW', [mfcs[0], mfcs[9]], 'To DTW', (1.0, 0.0, 1.0, 0.0, 0.005, False, False, P4[0])); caso('CONVERT_TWO_TO_ONE__CCs_to_DTW', 'CCs_to_DTW', lf[:2], 'To DTW', (1.0, 1.0, 0.0, 0.0, 0.056, False, False, P4[0]))
for a, b, vale in ((e1, e2, 1), (e2, e1, 1), (e4, e1, 0), (wavs[0], wavs[2], 0), (e4, wavs[2], 1), (wavs[0], wavs[1], 1)):   # con distinta frecuencia de muestreo, solo el error
    for w in ((0.015, 0.005, 0.1, P4[0]), (0.015, 0.005, 0.1, P4[1]), (0.02, 0.01, 0.0, P4[2]), (0.02, 0.01, 0.05, P4[3])):
        r = caso('CONVERT_TWO_TO_ONE__Sounds_to_DTW', 'Sounds_to_DTW', [a, b], 'To DTW', w)
        if vale: dtws.append(r)
_h = _r.Random(12)
def pit(n_, nf, dx, base, sordo=0.2): return dato(n_, 'Pitch_de', 0.0, (nf + 1) * dx, dx, dx, 600.0, [0.0 if _h.random() < sordo else base * (1 + 0.3 * _h.random()) for _ in range(nf)])
ps_ = [pit('pi1', 40, 0.01, 120.0), pit('pi2', 55, 0.01, 200.0), pit('pi3', 30, 0.015, 90.0, 0.0), pit('pi4', 30, 0.015, 90.0, 1.1)]
for a, b in ((0, 1), (1, 0), (0, 2), (2, 1), (0, 3), (3, 3)):
    for z in ((24.0, 10.0, False, False, P4[0]), (5.0, 0.0, True, False, P4[1]), (12.0, 100.0, False, True, P4[2]), (12.0, 1.5, True, True, P4[3])): dtws.append(caso('CONVERT_TWO_TO_ONE__Pitches_to_DTW', 'Pitches_to_DTW', [ps_[a], ps_[b]], 'To DTW', z))
for z in ((-1.0, 1.0), (1.0, -1.0)): caso('CONVERT_TWO_TO_ONE__Pitches_to_DTW', 'Pitches_to_DTW', ps_[:2], 'To DTW', (*z, False, False, P4[0]))
def mat(n_, f, c): return dato(n_, 'Matrix_de', f, c, [round(_h.uniform(-5, 5), 3) for _ in range(f * c)])
ma = [mat('dtw_m1', 3, 30), mat('dtw_m2', 3, 41), mat('dtw_m3', 1, 12), mat('dtw_m4', 1, 9), mat('dtw_m5', 3, 30), mat('dtw_m6', 5, 25), mat('dtw_m7', 5, 33)]
for a, b in ((0, 1), (1, 0), (2, 3), (0, 4), (0, 2), (5, 6)):
    for z in ((2.0, False, False, P4[0]), (1.0, False, False, P4[1]), (3.5, True, True, P4[2]), (2.0, True, True, P4[3])): 
        r = caso('CONVERT_TWO_TO_ONE__Matrices_to_DTW', 'Matrices_to_DTW', [ma[a], ma[b]], 'To DTW', z)
        if (a, b) != (0, 2): dtws.append(r)
esp = [c['n'] for c in casos if c['rust'] == 'LPC_to_Spectrogram'][:3]
for z in P4: dtws.append(caso('CONVERT_TWO_TO_ONE__Spectrograms_to_DTW', 'Spectrograms_to_DTW', [esp[0], esp[0]], 'To DTW', (False, False, z)))
caso('CONVERT_TWO_TO_ONE__Spectrograms_to_DTW', 'Spectrograms_to_DTW', esp[:2], 'To DTW', (False, False, P4[0]))
for x in esp:
    for z in ((0.3, 0.1, 400.0, 5000.0), (0.1, 0.001, 1.0, 9000.0), (0.3, 0.1, 5000.0, 400.0)): caso(C1 + 'Spectrogram_getLongtermSpectralFlatness', 'Spectrogram_getLongtermSpectralFlatness', dato(f'{x}_{z[0]}{z[2]}', 'copia_Spectrogram', '@' + x), 'Get long-term spectral flatness', z)
poli = caso(CR + 'Polygon_createSimple', 'Polygon_createSimple', [], 'Create simple Polygon', ('p', [0.0, 0.0, 0.0, 0.3, 0.2, 0.7, 0.7, 0.6, 0.5, 0.1]), rust_args=([0.0, 0.0, 0.0, 0.3, 0.2, 0.7, 0.7, 0.6, 0.5, 0.1],))
for k, x in enumerate(dtws):
    for z in P4 if k % 3 == 0 else P4[k % 4:k % 4 + 1]:
        cambia('MODIFY_DTW_findPath', 'DTW_findPath', x, 'Find path', (k % 2 == 0, False, z))
        for bd in (0.0, 0.05, 0.3):
            caso(C1 + 'DTW_to_Polygon', 'DTW_to_Polygon', x, 'To Polygon', (bd, z)); cambia('MODIFY_DTW_findPath_bandAndSlope', 'DTW_findPath_bandAndSlope', x, '=Find path (band & slope)...', (bd, z)); caso(C1 + 'DTW_to_Matrix_cumulativeDistances', 'DTW_to_Matrix_cumulativeDistances', x, '=To Matrix (cum. distances)...', (bd, z))
    if k % 4 == 0:
        q = caso(C1 + 'DTW_to_Polygon', 'DTW_to_Polygon', x, 'To Polygon', (0.1, P4[1]))
        for p_ in (q, poli): caso('CONVERT_ONE_AND_ONE_TO_ONE__DTW_Polygon_to_Matrix_cumulativeDistances', 'DTW_Polygon_to_Matrix_cumulativeDistances', [x, p_], '=To Matrix (cum. distances)...', (P4[k // 4 % 4],)); caso('MODIFY_DTW_Polygon_findPathInside', 'DTW_Polygon_findPathInside', [x, p_], 'Find path inside', (P4[k // 4 % 4],), tipo='primero')
    caso(C1 + 'DTW_to_Matrix_distances', 'DTW_to_Matrix_distances', x, 'To Matrix (distances)'); caso(C1 + 'DTW_swapAxes', 'DTW_swapAxes', x, 'Swap axes')
    for t in (0.0, 0.0312, 0.123456, 0.27, 0.41, 1.5, 7.0): valor('QUERY_ONE_FOR_REAL__DTW_getYTimeFromXTime', 'DTW_getYTimeFromXTime', x, 'Get y time from x time...', (t,)); valor('QUERY_ONE_FOR_REAL__DTW_getXTimeFromYTime', 'DTW_getXTimeFromYTime', x, 'Get x time from y time...', (t,))
    for t in ('X', 'Y', 'Diagonal'): valor('QUERY_ONE_FOR_INTEGER__DTW_getMaximumConsecutiveSteps', 'DTW_getMaximumConsecutiveSteps', x, 'Get maximum consecutive steps...', (t,))
for k, x in enumerate((dtws[0], dtws[2], dtws[10])):
    m_ = caso(C1 + 'DTW_to_Matrix_distances', 'DTW_to_Matrix_distances', x, 'To Matrix (distances)'); caso('MODIFY_DTW_Matrix_replace', 'DTW_Matrix_replace', [x, m_], 'Replace matrix', tipo='primero'); caso('MODIFY_DTW_Matrix_replace', 'DTW_Matrix_replace', [x, ma[0]], 'Replace matrix', tipo='primero')
for x, xm in ((dtws[10], 5000 / 11000), (dtws[11], 6500 / 11000), (dtws[14], 6500 / 11000), (dtws[26], 0.41), (dtws[27], 0.56), (dtws[30], 0.41), (dtws[34], 0.465), (dtws[0], 3.0)):
    cs_ = sorted(round(_h.uniform(0.02, 0.9) * xm, 5) for _ in range(5)); f_ = dato('tg' + x, 'TextGrid_de', 0.0, xm, cs_, cs_[1:4]); g_ = dato('it' + x, 'TextGrid_de', 0.0, xm, cs_, cs_, 'solo')
    caso('CONVERT_ONE_AND_ONE_TO_ONE__DTW_TextGrid_to_TextGrid', 'DTW_TextGrid_to_TextGrid', [x, f_], 'To TextGrid (warp times)'); caso('CONVERT_ONE_AND_ONE_TO_ONE__DTW_IntervalTier_to_Table', 'DTW_IntervalTier_to_Table', [x, g_], 'To Table (distances)')
for x, p_ in ((e1, 'pq1'), (e2, 'pq2'), (e4, 'pq3'), (e1, 'pi4')):
    p_ = p_ if p_ == 'pi4' else pit(p_, 100, 0.01, 130.0)
    for z in ((0.015, 0.005, 100.0, 50.0, 0.0, 1.1), (0.03, 0.02, 300.0, 210.0, 4000.0, 0.5)): caso('CONVERT_ONE_AND_ONE_TO_ONE__Sound_Pitch_to_Spectrogram', 'Sound_Pitch_to_Spectrogram', [x, p_], '=To Spectrogram (pitch-dependent)...', z)
# polígonos
sem = dict(antes='random_initializeWithSeedUnsafelyButPredictably (5)')
pols = [poli]
for v in ([0.0, 0.0, 0.0, 1.0, 1.0, 0.0], [0.0, 0.0, 1.0, 0.0, 2.0, 0.0, 2.0, 1.0, 2.0, 2.0, 1.0, 2.0, 0.0, 2.0, 0.0, 1.0], [1.0, 0.0, 2.0, 0.0, 2.0, 2.0, 2.0, 2.0, 0.0, 2.0, 0.0, 0.0, 0.5, 0.0], [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0], [0.0, 0.0, 0.0, 0.0, 1.0, 1.0], [0.1, 0.2, 0.3, 0.9, 0.4, 1.2, 0.9, 1.1, 0.8, 0.5, 0.5, 0.45, 0.4, 0.1], [0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0]): pols.append(caso(CR + 'Polygon_createSimple', 'Polygon_createSimple', [], 'Create simple Polygon', ('p', v), rust_args=(v,)))
for v in ([1.0, 2.0], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]): caso(CR + 'Polygon_createSimple', 'Polygon_createSimple', [], 'Create simple Polygon', ('p', v), rust_args=(v,))
for v in ((10, 0.0, 1.0, 0.0, 1.0), (3, -5.0, 1.0, 2.0, 7.0), (60, 0.0, 100.0, -3.0, 3.0)): pols.append(caso(CR + 'Polygon_createFromRandomPoints', 'Polygon_createFromRandomPoints', [], '=Create Polygon (random vertices)...', ('p', *v), rust_args=v, **sem))
puntos = 'xx = Simplify\nn_ = Get number of points\nw# = zero# (2 * n_)\nfor i_ to n_\nw# [2 * i_ - 1] = Get point (x): i_\nw# [2 * i_] = Get point (y): i_\nendfor\nremoveObject: xx'   # Praat no puede guardar ni comparar lo que da Simplify
for x in pols:
    valor('QUERY_ONE_FOR_REAL__Polygon_getAreaOfConvexHull', 'Polygon_getAreaOfConvexHull', x, 'Get area of convex hull...'); lista(C1 + 'Polygon_simplify', 'Polygon_simplify', x, 'w#', antes=puntos); caso(C1 + 'Polygon_convexHull', 'Polygon_convexHull', x, 'Convex hull')
    for i in (0, 1, 7): caso(C1 + 'Polygon_circularPermutation', 'Polygon_circularPermutation', x, 'Circular permutation', (i,))
    for f, a in (('Translate', (0.3, -2.7)), ('Rotate', (33.3, 0.0, 0.0)), ('Rotate', (-90.0, 1.5, 2.5)), ('Scale', (3.3, 0.1)), ('Reverse X', ()), ('Reverse Y', ())): u = 'Polygon_' + f[0].lower() + f[1:].replace(' ', ''); cambia('MODIFY_EACH__' + u, u, x, f, a)
    for i in range(14): caso('QUERY_ONE_FOR_STRING__Polygon_getLocationOfPoint', 'Polygon_getLocationOfPoint', x, 'Get location of point', ([(0.0, 0.0), (1.0, 1.0), (0.5, 0.5), (0.0, 0.2), (2.0, 0.5), (0.1, 0.2)][i] if i < 6 else (round(_h.uniform(-1, 3), 2), round(_h.uniform(-1, 3), 2))) + (1.64e-15,), tipo='texto')
for a, b in ((e1, e2), (e2, e1), (e3, e4)):
    for z in ((1, 0.0, 0.0, 0.0, 0.0, 0.0), (1, 0.1, 0.2, -0.1, 0.1, 0.05), (1, -3.0, 0.15, 0.0, 1.0, 0.0), (2 if a == e3 else 1, 0.0, 0.0, 0.0, 0.0, 0.3)): caso(C1 + 'Sound_to_Polygon', 'Sound_to_Polygon', a, 'To Polygon', z); caso('CONVERT_TWO_TO_ONE__Sounds_to_Polygon_enclosed', 'Sounds_to_Polygon_enclosed', [a, b], '=To Polygon (enclosed)...', z[:5])
