# LPC/: cepstrum, PowerCepstrum, PowerCepstrogram y CPP.
R1, M1 = 'QUERY_ONE_FOR_REAL__', 'MODIFY_EACH__'
pcs = []
for k, x in enumerate([s1, s4, wavs[0], wavs[2]]):
    pc = caso(C1 + 'Sound_to_PowerCepstrogram', 'Sound_to_PowerCepstrogram', x, 'To PowerCepstrogram', [(60.0, 0.01, 5000.0, 50.0), (75.0, 0.02, 11025.0, 300.0), (60.0, 0.004, 5000.0, 50.0), (150.0, 0.0151, 4000.0, 100.0)][k])
    ph = caso(C1 + 'Sound_to_PowerCepstrogram_hillenbrand', 'Sound_to_PowerCepstrogram_hillenbrand', x, 'To PowerCepstrogram (hillenbrand)', [(60.0, 0.01), (75.0, 0.02), (60.0, 0.0333), (150.0, 0.0151)][k])
    pcs += [pc, ph]
AJ = [(0.001, 0.0, 'Straight', 'Robust slow'), (0.001, 0.05, 'Exponential decay', 'Robust'), (0.002, 0.0, 'Exponential decay', 'Least squares'), (0.003, 0.008, 'Straight', 'Robust (Siegel)'), (0.0, 0.0, 'Exponential decay', 'Robust slow'), (0.001, 0.02, 'Straight', 'Least squares')]
PK = ['none', 'parabolic', 'cubic', 'sinc70']
pks = []
for k, largo in enumerate(pcs):
    p = largo
    caso(C1 + 'PowerCepstrogram_to_Matrix', 'PowerCepstrogram_to_Matrix', p, 'To Matrix')
    for a in ((0.02, 0.0005), (0.0, 0.001), (0.05, 0.0)): caso(C1 + 'PowerCepstrogram_smooth', 'PowerCepstrogram_smooth', p, 'Smooth', a)
    for j in range(3):
        a = AJ[(k + j) % 6]
        ve = {}; p = largo
        if a[3] == 'Robust slow': continue   # se compara con la semilla fija, cuadro a cuadro, en ordenes/pruebas/robusto.py
        if a[3] == 'Robust slow':   # Praat sortea y falla en algún cuadro: pocos cuadros y varias veces
            ve = dict(repite=60)
            p = caso(C1 + 'Sound_to_PowerCepstrogram', 'Sound_to_PowerCepstrogram', [s1, s4, wavs[0], wavs[2]][k // 2], 'To PowerCepstrogram', (75.0, 0.12, 5000.0, 50.0))
        caso(C1 + 'PowerCepstrogram_subtractTrend', 'PowerCepstrogram_subtractTrend', p, 'Subtract trend', a, **ve)
        valor(R1 + 'PowerCepstrogram_getCPPS', 'PowerCepstrogram_getCPPS', p, 'Get CPPS...', (j % 2 == 0, 0.02, 0.0005, 60.0, 330.0, 0.05, PK[(k + j) % 4], *a), **ve)
        cpp = caso(C1 + 'PowerCepstrogram_to_CPP', 'PowerCepstrogram_to_CPP', p, 'To CPP', (True, 0.02, 0.0005, 60.0, 330.0, PK[j], *a), (60.0, 330.0, PK[j], *a), **ve)
        caso('NEW__PowerCepstrogram_to_Table_CPPvalues', 'PowerCepstrogram_to_Table_CPPvalues', p, 'To Table (CPP values)', (70.0, 300.0, 0.05, PK[j], *a), **ve)
        caso('NEW__PowerCepstrogram_to_Table_CPP', 'PowerCepstrogram_to_Table_CPP', p, 'To Table (cepstral peak prominences)', (j == 0, j != 1, 6, 3, j == 1, 5, 70.0, 300.0, 0.05, PK[j], *a), **ve)
        if j == 0:
            cambia(M1 + 'PowerCepstrogram_subtractTrend_inplace', 'PowerCepstrogram_subtractTrend_inplace', p, 'Subtract trend (in-place)', a, **ve)
            caso('NEW__PowerCepstrogram_to_Table_peakProminence', 'PowerCepstrogram_to_Table_peakProminence', p, 'To Table (peak prominence)', (70.0, 300.0, 0.05, PK[j], *a), **ve)
    p = largo; suelo = 160.0 if k == 7 else 60.0; hasta = 0.006 if k == 7 else 0.02   # el último dominio es más corto
    aj = (0.001, hasta, 'Straight', 'Least squares')
    cpp = caso(C1 + 'PowerCepstrogram_to_CPP', 'PowerCepstrogram_to_CPP', p, 'To CPP', (False, 0.02, 0.0005, suelo, 330.0, 'cubic', *aj), (suelo, 330.0, 'cubic', *aj))
    for f0, f1 in ((0.0, 0.0), (0.1, 0.33)):
        for i, m in enumerate(('Maximum', 'Minimum')):
            for q in PK:
                valor('REAL_CPP_get' + m, 'Vector_get' + m, cpp, f'Get {m.lower()}...', (f0, f1, q)); valor('REAL_CPP_getTimeOf' + m, 'Vector_getXOf' + m, cpp, f'Get time of {m.lower()}...', (f0, f1, q))
        # un CPP leído de un archivo hace fallar estas dos en Praat (`voiced` vacío): se crea en el momento
        ya = f'xx = To CPP: "no", 0.02, 0.0005, {suelo}, 330, "cubic", 0.001, 0, "Straight", "Least squares"'
        valor('REAL_CPP_getMean', 'CPP_getMean', p, 'Get mean...', (f0, f1), rust_objs=[cpp], antes=ya); valor('REAL_CPP_getStandardDeviation', 'CPP_getStandardDeviation', p, 'Get standard deviation...', (f0, f1), rust_objs=[cpp], antes=ya)
    for q in ('nearest', 'linear', 'cubic', 'sinc70', 'sinc700'): valor('REAL_CPP_getValueAtTime', 'CPP_getValueAtTime', cpp, 'Get value at time...', (0.2345, q))
    valor('REAL_CPP_getValueInFrame', 'CPP_getValueInFrame', cpp, 'Get value in frame...', (5,))
    for u in (True, False): valor(R1 + 'PowerCepstrogram_getCPPS_hillenbrand', 'PowerCepstrogram_getCPPS_hillenbrand', p, 'Get CPPS (hillenbrand)...', (u, 0.02, 0.0005, 60.0, 330.0))
    caso(C1 + 'PowerCepstrogram_to_Table_hillenbrand', 'PowerCepstrogram_to_Table_hillenbrand', p, 'To Table (hillenbrand)', (60.0, 330.0))
    for t in (0.1, 0.42): pks.append(caso(C1 + 'PowerCepstrogram_to_PowerCepstrum_slice', 'PowerCepstrogram_to_PowerCepstrum_slice', p, 'To PowerCepstrum (slice)', (t,)))
for k, p in enumerate(pks):
    for a in ((0.0005, 1), (0.001, 3)):
        caso(C1 + 'PowerCepstrum_smooth', 'PowerCepstrum_smooth', p, 'Smooth', a); cambia(M1 + 'PowerCepstrum_smooth_inplace', 'PowerCepstrum_smooth_inplace', p, 'Smooth (in-place)', a)
    for a in AJ:
        caso(C1 + 'PowerCepstrum_subtractTrend', 'PowerCepstrum_subtractTrend', p, 'Subtract trend', a); cambia(M1 + 'PowerCepstrum_subtractTrend_inplace', 'PowerCepstrum_subtractTrend_inplace', p, 'Subtract trend (in-place)', a)
        valor(R1 + 'PowerCepstrum_getTrendLineSlope', 'PowerCepstrum_slope', p, 'Get trend line slope...', a); valor(R1 + 'PowerCepstrum_getTrendLineIntercept', 'PowerCepstrum_intercept', p, 'Get trend line intercept...', a)
        valor(R1 + 'PowerCepstrum_getTrendLineValue', 'PowerCepstrum_getTrendLineValue', p, 'Get trend line value...', (0.0123, *a))
        valor(R1 + 'PowerCepstrum_getPeakProminence', 'PowerCepstrum_getPeakProminence', p, 'Get peak prominence...', (60.0, 333.3, PK[k % 4], *a), repite=60 if a[3] == 'Robust slow' else 0)   # el sorteo de Praat falla a veces
    for q in PK:
        valor(R1 + 'PowerCepstrum_getPeak', 'PowerCepstrum_getPeak', p, 'Get peak...', (60.0, 333.3, q)); valor(R1 + 'PowerCepstrum_getQuefrencyOfPeak', 'PowerCepstrum_getQuefrencyOfPeak', p, 'Get quefrency of peak...', (60.0, 333.3, q))
        if q != 'sinc70': valor(R1 + 'PowerCepstrum_getPeakInQuefrencyInterval', 'PowerCepstrum_getMaximumAndQuefrency_q', p, 'Get peak in quefrency interval...', (0.004, 0.012, q))
    valor(R1 + 'PowerCepstrum_getRNR', 'PowerCepstrum_getRNR', p, 'Get rhamonics to noise ratio...', (60.0, 333.3, 0.05)); valor(R1 + 'PowerCepstrum_getPeakProminence_hillenbrand', 'PowerCepstrum_getPeakProminence_hillenbrand', p, 'Get peak prominence (hillenbrand)...', (60.0, 333.3))
    valor(R1 + 'PowerCepstrum_getValueInBin', 'PowerCepstrum_getValueInBin', p, 'Get value in bin...', (50,)); valor(R1 + 'PowerCepstrum_getQuefrencyFromIndex', 'PowerCepstrum_getQuefrencyFromIndex', p, 'Get quefrency from index...', (33,)); valor(R1 + 'PowerCepstrum_getIndexFromQuefrency', 'PowerCepstrum_getIndexFromQuefrency', p, 'Get index from quefrency...', (0.0077,))
    caso(C1 + 'PowerCepstrum_to_Matrix', 'PowerCepstrum_to_Matrix', p, 'To Matrix'); caso(C1 + 'PowerCepstrum_to_Spectrum', 'PowerCepstrum_to_Spectrum', p, 'To Spectrum', (False,))
for x in (s1, s2, s3, s4, wavs[0], wavs[3]):
    sp = caso('CONVERT_EACH_TO_ONE__Sound_to_Spectrum_fft', 'Sound_to_Spectrum', x, 'To Spectrum', (True,))
    caso('NEW_Spectrum_to_Sound', 'Spectrum_to_Sound', sp, 'To Sound'); caso(C1 + 'Spectrum_to_PowerCepstrum', 'Spectrum_to_PowerCepstrum', sp, 'To PowerCepstrum')
    c = caso(C1 + 'Spectrum_to_Cepstrum', 'Spectrum_to_Cepstrum', sp, 'To Cepstrum')
    caso(C1 + 'Cepstrum_downto_PowerCepstrum', 'Cepstrum_downto_PowerCepstrum', c, 'Down to PowerCepstrum'); caso(C1 + 'Cepstrum_to_Spectrum', 'Cepstrum_to_Spectrum', c, 'To Spectrum')
for x in (s1, wavs[1]):
    for a in AJ[1:3]: caso(C1 + 'Sound_to_CPP', 'Sound_to_CPP', x, 'To CPP', (60.0, 330.0, 5000.0, 0.12, 50.0, True, 0.02, 0.0005, 'cubic', *a), (60.0, 330.0, 0.12, 5000.0, 50.0, True, 0.02, 0.0005, 'cubic', *a))
