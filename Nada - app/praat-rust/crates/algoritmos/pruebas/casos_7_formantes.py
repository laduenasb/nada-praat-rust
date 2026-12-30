# LPC/: FormantModeler, FormantPath y Formant_extensions.
FM = 'FormantModeler_'; R1, E1 = 'QUERY_ONE_FOR_REAL__', 'QUERY_ONE_FOR_INTEGER__'
fsl = [(dato(f'lm{i}', 'Sound_to_LPC_burg', '@' + x, p, 0.025, 0.00625, 50.0), x) for i, (x, p) in enumerate(((s1, 10), (s1, 11), (s1, 12), (s3, 10), (wavs[0], 16), (wavs[2], 14)))]
fsf = [dato(f'ff{i}', 'LPC_to_Formant', '@' + l, 50.0) for i, (l, _) in enumerate(fsl)]
mods = []
for k, f in enumerate(fsf):
    for t1, t2, nf, orden in ((0.0, 0.0, 3, 3), (0.1, 0.25, 4, 2), (0.31, 0.44, 5, 3), (0.0, 0.5, 3, 1)): mods.append(caso(C1 + 'Formant_to_FormantModeler', 'Formant_to_FormantModeler', f, 'To FormantModeler', (t1, t2, nf, orden)))
    for i in (1, 2, 4):
        if k == 3: break   # tiene cuadros sin formantes: Praat lee fuera de la lista y se cierra
        for c in ('Exponential plus constant', 'Parabolic', 'Sigmoid plus constant'):
            for t in ((0.0, 0.0), (0.1, 0.2), (0.35, 0.41))[k == 4:]: lista('QUERY_ONE_FOR_REAL_VECTOR__Formant_listFormantSlope', 'Formant_listFormantSlope', f, 'List formant slope', (i, *t, c))
    for a in ((False, True, 6, False, 3, True, 3, True), (True, False, 2, True, 8, False, 1, False)): caso('NEW_Formant_downto_Table', 'Formant_downto_Table', f, 'Down to Table', a)
    sp = dato(f'sg{k}', 'LPC_to_Spectrogram', '@' + fsl[k][0], 20.0, 0.0, 50.0)
    for i in (1, 3, 9): caso('CONVERT_ONE_AND_ONE_TO_ONE__Formant_Spectrogram_to_IntensityTier', 'Formant_Spectrogram_to_IntensityTier', [f, sp], 'To IntensityTier', (i,))
for t in ((0.0, 0.0), (0.12, 0.3), (0.3, 0.45)):
    for nf, orden in ((3, 3), (4, 2), (9, 1)):
        b = (*t, nf, orden, 'One over bandwidth', 1.0, 1.5)
        caso('COMBINE_ALL_TO_ONE__Formants_extractSmoothestPart', 'Formants_extractSmoothestPart', fsf[:3], 'Extract smoothest part', b)
        caso('COMBINE_ALL_TO_ONE__Formants_extractSmoothestPart_constrained', 'Formants_extractSmoothestPart', fsf[:3], 'Extract smoothest part (constrained)', b + (300.0, 600.0, 0.0, 1100.0, 2500.0))
for m in mods[:20]:
    for f, tit in (('getNumberOfTracks', 'number of tracks'), ('getNumberOfDataPoints', 'number of data points')): valor(E1 + FM + f, FM + f, m, 'Get ' + tit)
    for i in (1, 3, 4):
        for f, tit, q in (('getNumberOfParameters', 'number of parameters', E1), ('getNumberOfFixedParameters', 'number of fixed parameters', E1), ('getNumberOfInvalidDataPoints', 'number of invalid data points', E1), ('getDegreesOfFreedom', 'degrees of freedom', R1), ('getResidualSumOfSquares', 'residual sum of squares', R1)): valor(q + FM + f, FM + f, m, f'Get {tit}...', (i,))
        valor(R1 + FM + 'getFormantStandardDeviation', FM + 'getStandardDeviation', m, 'Get formant standard deviation...', (i,)); valor(R1 + FM + 'getModelValueAtTime', FM + 'getModelValueAtTime', m, 'Get model value at time...', (i, 0.17))
        for j in (1, 2, 7):
            for f, tit in (('getParameterValue', 'parameter value'), ('getParameterStandardDeviation', 'parameter standard deviation'), ('getDataPointValue', 'data point value'), ('getDataPointSigma', 'data point sigma')): valor(R1 + FM + f, FM + f, m, f'Get {tit}...', (i, j))
        caso(C1 + FM + 'to_Covariance_parameters', FM + 'to_Covariance_parameters', m, 'To Covariance (parameters)', (i,)); caso(C1 + FM + 'extractDataModeler', FM + 'extractDataModeler', m, 'Extract DataModeler', (i,))
    for a in ((0, 0, 0, 0), (1, 2, 2, 3)): valor(R1 + FM + 'getVarianceOfParameters', FM + 'getVarianceOfParameters', m, 'Get variance of parameters...', a)
    for a in ((0, 0), (2, 3), (3, 0)): valor(R1 + FM + 'getCoefficientOfDetermination', FM + 'getCoefficientOfDetermination', m, 'Get coefficient of determination...', a); valor(R1 + FM + 'getStress', FM + 'getStress', m, 'Get stress...', (*a, 2, 1.5)); valor(R1 + FM + 'getStress', FM + 'getStress', m, 'Get stress...', (*a, 0, 1.25))
    for a in ((1, 2, 'data points'), (2, 3, 'modelled'), (2, 2, 'modelled'), (1, 9, 'data points')): valor(R1 + FM + 'getAverageDistanceBetweenTracks', FM + 'getAverageDistanceBetweenTracks', m, 'Get average distance between tracks...', a)
    valor(R1 + FM + 'getFormantsConstraintsFactor', FM + 'getFormantsConstraintsFactor', m, 'Get formants constraints factor...', (300.0, 600.0, 0.0, 1100.0, 2700.0))
    caso('INFO_ONE__' + FM + 'reportChiSquared', FM + 'reportChiSquared', m, 'Report chi squared', tipo='info'); caso(C1 + FM + 'to_Table_zscores', FM + 'to_Table_zscores', m, 'To Table (z-scores)')
    for s in (3.0, 0.3): caso(C1 + FM + 'to_FormantModeler_processOutliers', FM + 'processOutliers', m, 'To FormantModeler (process outliers)', (s,))
    def op(orden, que, praat_, args, ajusta=False, mio=None): cambia('MODIFY_EACH__' + FM + orden, FM + 'operaciones', m, praat_, args, (que, *(args if mio is None else mio)), despues='Fit model' if ajusta else '')
    op('fitModel', 'ajusta', 'Fit model', ()); op('setTolerance', 'tolerancia', 'Set tolerance', (1e-2,), True); op('setParameterValueFixed', 'fija', 'Set parameter value fixed', (2, 2, 12.5), True); op('setParameterFree', 'libera', 'Set parameter free', (1, 2, 0, 0))
    for w, tx in ((2, 'One over bandwidth'), (3, 'One over sqrt(bandwidth)'), (4, 'Q-factor'), (1, 'Equal')): op('setFormantWeighing', 'peso', 'Set data weighing', (1, 3, tx), True, (1, 3, w))
    op('setParameterValuesToZero', 'aCero', 'Set parameter values to zero', (0, 0, 2.0), True); op('setDataPointValue', 'valor', 'Set data point value', (1, 3, 444.0)); op('setDataPointSigma', 'sigma', 'Set data point sigma', (1, 3, 44.0)); op('setDataPointStatus', 'estado', 'Set data point status', (2, 3, 'invalid'), True)
# FormantPath
FP = 'FormantPath_'; caminos = []
for x in (s3, wavs[0]):
    for metodo in ('Burg', 'Autocorrelation', 'Covariance', 'Marple', 'Robust'):
        for fuentes in (False,):   # con las fuentes, Praat 7.0.04 se cierra (usa midCeiling después de moverlo)
            a = (0.01, 5.0, 4000.0 if x == s3 else 6000.0, 0.025, 50.0, metodo, 0.05, 2 if metodo != 'Burg' else 3, 1e-6, 1e-6, 1.5, 5, 1e-6, fuentes)
            r = caso(C1 + 'Sound_to_FormantPath', 'Sound_to_FormantPath_any', x, 'To FormantPath', a)
            if not fuentes: caminos.append(r)
    b = (0.01, 5.0, 4000.0 if x == s3 else 6000.0, 0.025, 50.0)
    caso(C1 + 'Sound_to_FormantPath_burg', 'Sound_to_FormantPath_any', x, 'To FormantPath (burg)', (*b, 0.04, 3), (*b, 'Burg', 0.04, 3, 1e-6, 1e-6, 1.5, 5, 1e-6, False))
    caso(C1 + 'Sound_to_FormantPath_burg', 'Sound_to_FormantPath_any', x, 'To FormantPath (burg)', (*b, 0.2, 4), (*b, 'Burg', 0.2, 4, 1e-6, 1e-6, 1.5, 5, 1e-6, False))
P3 = [3, 3, 3]
for c in (caminos[0], caminos[2], caminos[5], caminos[9]):
    lista('QUERY_ONE_FOR_REAL_VECTOR__' + FP + 'listCeilingFrequencies', FP + 'listCeilingFrequencies', c, 'List ceiling frequencies'); valor(R1 + FP + 'getNumberOfCandidates', FP + 'getNumberOfCandidates', c, 'Get number of candidates')
    for t in ((0.0, 0.0), (0.11, 0.3), (0.35, 0.5)):
        for p, pw in ((P3, 1.25), ([4, 3, 2, 1], 1.5)):
            valor(R1 + FP + 'getOptimalCeiling', FP + 'getOptimalCeiling', c, 'Get optimal ceiling...', (*t, p, pw)); valor(R1 + FP + 'getStressOfCandidate', FP + 'getStressOfCandidate', c, 'Get stress of candidate...', (*t, 2, p, pw))
            lista('QUERY_ONE_FOR_REAL_VECTOR__' + FP + 'listStressOfCandidates', FP + 'getStressOfCandidates', c, 'List stress of candidates', (*t, p, pw)); cambia('MODIFY_EACH__' + FP + 'setOptimalPath', FP + 'setOptimalPath', c, 'Set optimal path', (*t, p, pw))
            for tab in ((2, True, 6), (9, False, 3)): caso('NEW__' + FP + 'downTo_Table_stresses', FP + 'downTo_Table_stresses', c, 'Down to Table (stresses)', (*t, p, pw, *tab))
            for col in ((True, True, 6, False, 3, True, 3, True, True, True), (False, False, 6, True, 12, False, 1, False, False, False)): caso('NEW__' + FP + 'downTo_Table_optimalInterval', FP + 'downTo_Table_optimalInterval', c, 'Down to Table (optimal interval)', (*t, p, pw, *col))
        cambia('MODIFY_EACH__' + FP + 'setPath', FP + 'setPath', c, 'Set path', (*t, 2)); cambia('MODIFY_EACH__' + FP + 'setPath', FP + 'setPath_dos', c, 'Set path: 0.2, 0.4, 2\nSet path', (*t, 1)); cambia('MODIFY_EACH__' + FP + 'setPath', FP + 'setPath_dos', c, 'Set path: 0.2, 0.4, 2\nSet path', (*t, 2))
    cambia('MODIFY_EACH__' + FP + 'setPath', FP + 'setPath', c, 'Set path', (0.0, 0.0, 99))
    for a in ((0.05, P3, 1.25), (0.1, [3, 0, 2], 1.0)):
        if 0 not in a[1]: caso(C1 + FP + 'to_Matrix_stress', FP + 'to_Matrix_stress', c, 'To Matrix (stress)', a)
    for q in (0, 3): caso(C1 + FP + 'to_Matrix_qsums', FP + 'to_Matrix_qSums', c, 'To Matrix (qsums)', (q,)); caso(C1 + FP + 'to_Matrix_transition', FP + 'to_Matrix_transition', c, 'To Matrix (transition)', (q, True)); caso(C1 + FP + 'to_Matrix_transition', FP + 'to_Matrix_transition', c, 'To Matrix (transition)', (q, False))
    for w in ((1.0, 1.0, 1.0, 1.0), (0.5, 0.0, 0.0, 0.3), (0.0, 0.7, 0.4, 0.0), (1.0, 1.0, 0.0, 1.0)):
        for paso, ventana in ((5.0, 0.05), (0.09, 0.08)):
            caso(C1 + FP + 'to_Matrix_deltas', FP + 'getOptimumPath', c, 'To Matrix (deltas)', (*w, ventana, paso, P3, 1.25), (*w, paso, ventana, P3, 1.25))   # Praat cambia el orden de los dos
            caminos.append(cambia('MODIFY_EACH__' + FP + 'pathFinder', FP + 'pathFinder', c, 'Path finder', (*w, paso, ventana, P3, 1.25)))
for c in caminos: caso(C1 + FP + 'extractFormant', FP + 'extractFormant', c, 'Extract Formant')
