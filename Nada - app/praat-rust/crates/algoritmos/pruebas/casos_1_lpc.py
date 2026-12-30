# LPC/: LPC por todos los métodos, formantes, filtros, espectros, LFCC y frecuencias de línea espectral.
C1 = 'CONVERT_EACH_TO_ONE__'
def sin1(n, fs, nx, can, tipo): return dato(n, 'sintetico', fs, nx, can, tipo)
s1 = sin1('s1', 11000.0, 8000, 1, 0); s2 = sin1('s2', 16000.0, 9001, 2, 1); s3 = sin1('s3', 10000.0, 7000, 1, 2); s4 = sin1('s4', 22050.0, 6000, 3, 3)
s5 = sin1('s5', 44100.0, 20000, 1, 1)
wavs = [dato('w' + str(i), 'wav', str(audios / (n + '.wav')), d0, nn) for i, (n, d0, nn) in enumerate([('habla1', 20000, 24000), ('habla2', 9000, 24000), ('real01', 100000, 30000), ('real07', 150000, 30000), ('sint_Bhairav_chau', 60000, 30000), ('sint_Todi_bans_to', 90000, 30000)])]
sonidos = [s1, s2, s3, s4] + wavs
lpcs = []
for k, x in enumerate(sonidos):
    for p, w, dt, pre in [(16, 0.025, 0.005, 50.0), (10 + k, 0.03, 0.01, 0.0), (1, 0.02, 0.02, 50.0), (31, 0.05, 0.0123, 300.0)]:
        if x in wavs and p == 1: continue
        for m, t in (('auto', 'autocorrelation'), ('covar', 'covariance'), ('burg', 'burg')):
            r = caso(f'{C1}Sound_to_LPC_{t}', f'Sound_to_LPC_{m}', x, f'To LPC ({t})', (p, w, dt, pre))
            if p != 1: lpcs.append((r, x))
        if p < 31 or k < 4: caso(f'{C1}Sound_to_LPC_marple', 'Sound_to_LPC_marple', x, 'To LPC (marple)', (p, w, dt, pre, 1e-6, 1e-6))
        if p <= 16 and dt > 0.004: caso(f'{C1}Sound_to_LPC_robust', 'Sound_to_LPC_robust', x, 'To LPC (robust)', (p, w, 2 * dt, pre, 1.5, 5, 1e-6), (p, w, 2 * dt, pre, 1.5, 5, 1e-6, True))
    for f in (8000.0, 9999.0, 48000.0):
        if k < 6: caso('CONVERT_EACH_TO_ONE__Sound_resample', 'Sound_resample', x, 'Resample', (f, 50)); caso('CONVERT_EACH_TO_ONE__Sound_resample', 'Sound_resample', x, 'Resample', (f, 1))
    if k in (0, 2, 4, 6):
        caso(f'{C1}Sound_to_Formant_robust', 'Sound_to_Formant_robust', x, 'To Formant (robust)', (0.01, 5.0, 5500.0 if k else 5000.0, 0.025, 50.0, 1.5, 5, 1e-6), (0.01, 5.0, 5500.0 if k else 5000.0, 0.025, 50.0, 1.5, 5, 1e-6, True))
caso(f'{C1}Sound_to_LPC_marple', 'Sound_to_LPC_marple', s1, 'To LPC (marple)', (20, 0.03, 0.01, 50.0, 1e-3, 1e-2))
for i, (l, x) in enumerate(lpcs[::4]):
    f = caso(f'{C1}LPC_to_Formant', 'LPC_to_Formant', l, 'To Formant', (), (50.0,))
    fa = caso(f'{C1}LPC_to_Formant_keep_all', 'LPC_to_Formant', l, 'To Formant (keep all)', (), (0.0,))
    caso(f'{C1}Formant_to_LPC', 'Formant_to_LPC', f, 'To LPC', (16000.0,)); caso(f'{C1}Formant_to_LPC', 'Formant_to_LPC', fa, 'To LPC', (11000.0,))
    caso(f'{C1}LPC_downto_Matrix_lpc', 'LPC_downto_Matrix_lpc', l, 'Down to Matrix (lpc)')
    caso(f'{C1}LPC_downto_Matrix_rc', 'LPC_downto_Matrix_rc', l, 'Down to Matrix (rc)')
    caso(f'{C1}LPC_downto_Matrix_area', 'LPC_downto_Matrix_area', l, 'Down to Matrix (area)')
    for t in (0.0, 0.21, 9.0): caso(f'{C1}LPC_to_Polynomial_slice', 'LPC_to_Polynomial', l, 'To Polynomial (slice)', (t,))
    for a in ((0.2, 20.0, 0.0, 50.0), (0.3, 0.0, 30.0, 50000.0), (0.11, 100.0, 5.0, 100.0)): caso(f'{C1}LPC_to_Spectrum_slice', 'LPC_to_Spectrum', l, 'To Spectrum (slice)', a)
    caso(f'{C1}LPC_to_Spectrogram', 'LPC_to_Spectrogram', l, 'To Spectrogram', (20.0, 0.0, 50.0) if i % 2 else (0.0, 10.0, 90000.0))
    for n in (0, 7):
        c = caso(f'{C1}LPC_to_LFCC', 'LPC_to_LFCC', l, 'To LFCC', (n,)); caso(f'{C1}LFCC_to_LPC', 'LFCC_to_LPC', c, 'To LPC', (0,)); caso(f'{C1}LFCC_to_LPC', 'LFCC_to_LPC', c, 'To LPC', (5,))
    c = dato(f'ce{i}', 'LPC_to_Cepstrumc', '@' + l)
    caso(f'{C1}Cepstrumc_to_LPC', 'Cepstrumc_to_LPC', c, 'To LPC')
    for u in (True, False): caso('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_filter', 'LPC_Sound_filter', (l, x), 'Filter', (u,))
    caso('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_filter', 'LPC_Sound_filter', (l, s3), 'Filter', (True,))
    caso('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_filterInverse', 'LPC_Sound_filterInverse', (l, x), 'Filter (inverse)')
    for a, a_ in ((('Left', 0.2), (1, 0.2)), (('Both', 0.3), (0, 0.3))):
        caso('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_filterWithFilterAtTime', 'LPC_Sound_filterWithFilterAtTime', (l, x), 'Filter with filter at time', a, a_)
        caso('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_filterInverseWithFilterAtTime', 'LPC_Sound_filterInverseWithFilterAtTime', (l, x), 'Filter (inverse) with filter at time', a, a_)
    if i % 3 == 0: caso('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_to_LPC_robust', 'LPC_and_Sound_to_LPC_robust', (l, x), 'To LPC (robust)', (0.025, 50.0, 1.5, 5, 1e-6, i % 2 == 0))
    for fr in (1, 7):
        valor('QUERY_ONE_FOR_REAL__LPC_getGainInFrame', 'LPC_getGainInFrame', l, 'Get gain in frame...', (fr,)); valor('QUERY_ONE_FOR_INTEGER__LPC_getNumberOfCoefficients', 'LPC_getNumberOfCoefficients', l, 'Get number of coefficients...', (fr,))
        lista('QUERY_ONE_FOR_REAL_VECTOR_LPC_listAllCoefficientsInFrame', 'LPC_listCoefficientsInFrame', l, 'Get coefficients in frame...', (fr,))
    valor('QUERY_ONE_FOR_REAL__LPC_getSamplingInterval', 'LPC_getSamplingInterval', l, 'Get sampling interval'); lista('QUERY_ONE_FOR_REAL_VECTOR_LPC_listAllGains', 'LPC_listAllGains', l, 'List all gains')
    lista('QUERY_ONE_FOR_MATRIX__LPC_listAllCoefficients', 'LPC_listAllCoefficients', l, 'List all coefficients', tipo='tabla')
    if i % 2 == 0:
        q = caso(f'{C1}LPC_to_LineSpectralFrequencies', 'LPC_to_LineSpectralFrequencies', l, 'To LineSpectralFrequencies', (0.0,))
        valor('QUERY_ONE_FOR_INTEGER__LineSpectralFrequencies_getNumberOfFrequencies', 'LineSpectralFrequencies_getNumberOfFrequencies', q, 'Get number of frequencies...', (5,))
        lista('QUERY_ONE_FOR_REAL_VECTOR__LineSpectralFrequencies_listFrequenciesInFrame', 'LineSpectralFrequencies_listFrequenciesInFrame', q, 'List frequencies in frame...', (5,)); lista('QUERY_ONE_FOR_MATRIX__LineSpectralFrequencies_listAllFrequencies', 'LineSpectralFrequencies_listAllFrequencies', q, 'List all frequencies', tipo='tabla')
        caso(f'{C1}LineSpectralFrequencies_to_LPC', 'LineSpectralFrequencies_to_LPC', q, 'To LPC')
caso(f'{C1}Sound_to_LPC_burg', 'Sound_to_LPC_burg', s1, 'To LPC (burg)', (400, 0.01, 0.005, 50.0), error=True)
caso(f'{C1}Sound_to_LPC_burg', 'Sound_to_LPC_burg', s1, 'To LPC (burg)', (16, 1.0, 0.005, 50.0), error=True)
