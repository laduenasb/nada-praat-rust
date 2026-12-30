# SPDX-License-Identifier: GPL-3.0-or-later
"""Objetos sintéticos y argumentos para genera.py."""
S1 = 'Create Sound from formula: "s", 1, 0, 0.6, 8000, ~ if x < 0.45 then exp (-3 * x) * 0.3 * (sin (2*pi*130*x) + 0.7 * sin (2*pi*260*x) + 0.5 * sin (2*pi*520*x) + 0.4 * sin (2*pi*1300*x) + 0.2 * sin (2*pi*2600*x)) + 0.01 * sin (1e4 * x * x) else 0 fi'
S2 = 'Create Sound from formula: "t", 1, 0, 0.5, 8000, ~ 0.4 * sin (2*pi*(200*x+60*x*x)) * sin (pi*x/0.5) + 0.05 * sin (2*pi*1800*x)'
SE = 'Create Sound from formula: "e", 2, 0.1, 0.5, 8000, ~ if row = 1 then 0.4 * sin (2*pi*150*x) else 0.3 * sin (2*pi*220*x) + 0.1 fi'
CREA = {
    'Sound': [S1, S2],
    'Matrix': ['Create simple Matrix: "m", 4, 5, ~ x*y - 3*sin(x)', 'Create simple Matrix: "n", 4, 5, ~ x - y/3'],
    'Pitch': [S1 + '\nTo Pitch: 0.01, 75, 600', S2 + '\nTo Pitch: 0.01, 75, 600'],
    'Formant': [S1 + '\nTo Formant (burg): 0.01, 5, 3900, 0.025, 50', S2 + '\nTo Formant (burg): 0.01, 4, 3900, 0.025, 50'],
    'Spectrum': [S1 + '\nTo Spectrum: "yes"', S2 + '\nTo Spectrum: "yes"'],
    'Spectrogram': [S1 + '\nTo Spectrogram: 0.01, 4000, 0.01, 40, "Gaussian"'],
    'Intensity': [S1 + '\nTo Intensity: 100, 0, "yes"', S2 + '\nTo Intensity: 100, 0, "yes"'],
    'Harmonicity': [S1 + '\nTo Harmonicity (cc): 0.01, 75, 0.1, 1', S2 + '\nTo Harmonicity (cc): 0.01, 75, 0.1, 1'],
    'Ltas': [S1 + '\nTo Ltas: 100', S2 + '\nTo Ltas: 100'],
    'Excitation': [S1 + '\nTo Spectrum: "yes"\nTo Excitation: 0.1'],
    'Cochleagram': [S1 + '\nTo Cochleagram: 0.02, 0.1, 0.03, 0.03'],
    'PointProcess': ['Create empty PointProcess: "p", 0, 1\nAdd point: 0.1\nAdd point: 0.21\nAdd point: 0.33\nAdd point: 0.43\nAdd point: 0.7', 'Create Poisson process: "q", 0, 0, 1\nAdd point: 0.21\nAdd point: 0.5'],
    'RealTier': ['Create RealTier: "r", 0, 1\nAdd point: 0.1, 3\nAdd point: 0.5, 5\nAdd point: 0.8, -1.5'],
    'PitchTier': ['Create PitchTier: "pt", 0, 1\nAdd point: 0.1, 150\nAdd point: 0.5, 220\nAdd point: 0.8, 180', 'Create PitchTier: "pu", 0, 1\nAdd point: 0.3, 100'],
    'IntensityTier': ['Create IntensityTier: "it", 0, 1\nAdd point: 0.1, 60\nAdd point: 0.4, 75.5'],
    'DurationTier': ['Create DurationTier: "dt", 0, 1\nAdd point: 0.1, 1.5\nAdd point: 0.4, 0.8'],
    'AmplitudeTier': ['Create AmplitudeTier: "at", 0, 1\nAdd point: 0.1, 0.5\nAdd point: 0.3, 0.7\nAdd point: 0.4, 0.2'],
    'FormantTier': ['Create FormantTier: "ft", 0, 1\nAdd point: 0.2, "500 50 1500 60 2500 70"\nAdd point: 0.6, "700 55 1200 65 2600 75"'],
    'FormantGrid': ['Create FormantGrid: "fg", 0, 1, 4, 550, 1100, 60, 50\nAdd formant point: 1, 0.6, 700'],
    'TextGrid': ['Create TextGrid: 0, 1, "a b p", "p"\nInsert boundary: 1, 0.3\nInsert boundary: 1, 0.6\nSet interval text: 1, 1, "hola"\nSet interval text: 1, 2, "a\\e\'"\nInsert boundary: 2, 0.5\nSet interval text: 2, 2, "x"\nInsert point: 3, 0.2, "uno"\nInsert point: 3, 0.7, "dos"', 'Create TextGrid: 0, 1, "c", ""\nInsert boundary: 1, 0.4\nSet interval text: 1, 1, "z"'],
    'Table': ['Create Table with column names: "ta", 5, { "a", "b", "g" }\nFormula: "a", ~ row * row - 2\nFormula: "b", ~ 7 - row + sin (row)\nSet string value: 1, "g", "x"\nSet string value: 2, "g", "y"\nSet string value: 3, "g", "x"\nSet string value: 4, "g", "y"\nSet string value: 5, "g", "z"', 'Create Table with column names: "tb", 2, { "a", "b", "g" }\nFormula: "a", ~ row\nFormula: "b", ~ 3 - row\nSet string value: 1, "g", "q"\nSet string value: 2, "g", "r"'],
    'TableOfReal': ['Create TableOfReal: "tr", 4, 3\nFormula: ~ row * col - 2.5\nSet row label (index): 1, "ra"\nSet row label (index): 2, "rb"\nSet row label (index): 3, "ra"\nSet column label (index): 1, "ca"\nSet column label (index): 2, "cb"', 'Create TableOfReal: "ts", 4, 3\nFormula: ~ row + col'],
    'Strings': ['Create Strings from tokens: "st", "uno dos tres dos Árbol", " "', 'Create Strings from tokens: "su", "a b", " "'],
    'Polygon': ['Create simple Matrix: "m", 2, 5, ~ if row = 1 then col * 2 else sin (col) fi\nTo Polygon'],
}
CREA |= {
    'Photo': ['Create simple Photo: "ph", 4, 5, "x*y/100", "x*y/1000", "x/7"'],
    'ParamCurve': ['Create simple Matrix: "m", 1, 5, ~ x*x\na1 = selected ()\nCreate simple Matrix: "m", 1, 5, ~ sin(x)\nplusObject: a1\nTo ParamCurve'],
    'VocalTract': ['Create Vocal Tract from phone: "a"'],
    'Transition': ['Create simple Matrix: "m", 3, 3, ~ 1/(row+col)\nTo Transition'],
    'Distributions': ['Read from file: "dis.txt"'],
    'Manipulation': [S1 + '\nTo Manipulation: 0.01, 75, 600'],
    'SpectrumTier': [S1 + '\nTo Ltas: 100\nTo SpectrumTier (peaks)'],
    'WordList': ['Create Strings from tokens: "st", "uno dos tres cuatro cinco", " "\nTo WordList'],
    'SpellingChecker': ['Create Strings from tokens: "st", "uno dos tres cuatro cinco", " "\nTo WordList\nUp to SpellingChecker'],
    'SoundList': [S1 + '\na1 = selected ()\n' + S2 + '\nplusObject: a1\nCombine into SoundList'],
    'SoundSet': [S1 + '\na1 = selected ()\n' + S2 + '\nplusObject: a1\nCombine into SoundSet'],
    'IntervalTier': ['Create TextGrid: 0, 1, "a", ""\nInsert boundary: 1, 0.3\nSet interval text: 1, 1, "hola"\nExtract tier: 1'],
    'TextTier': ['Create TextGrid: 0, 1, "p", "p"\nInsert point: 1, 0.3, "uno"\nInsert point: 1, 0.6, "dos"\nExtract tier: 1'],
}
ARG = {
    'columnLabel': '"a"', 'columnName': '"a"', 'rowLabel': '"ra"', 'formula': '~ self * 2 + 1',
}
# Objetos propios para una función: {función: {clase: [guion…]}}
CUADRADA = 'Create simple Matrix: "m", 3, 3, ~ 1/(row+col) + row'
DOS = 'Create simple Matrix: "m", 2, 9, ~ if row = 1 then col * 2 else sin (col) fi'
PROPIO = {
    'CONVERT_EACH_TO_MULTIPLE_Matrix_eigen': {'Matrix': ['Create simple Matrix: "m", 3, 3, ~ 1/(row+col)']}, 'NEW_Matrix_power': {'Matrix': [CUADRADA]}, 'NEW_Matrix_to_Transition': {'Matrix': [CUADRADA]},
    'NEW_Matrix_to_Polygon': {'Matrix': [DOS]}, 'NEW_Matrix_to_Spectrum': {'Matrix': [DOS]},
    'CONVERT_EACH_TO_ONE__Matrix_to_RealTier': {'Matrix': ['Create simple Matrix: "m", 5, 2, ~ if col = 1 then row / 7 else sin (row) fi']},
}
CASOS, ENTRADA = {}, {}
# Lo que da depende del reloj: no se compara.
SALTA = set()
# Los puntos con menos formantes que el máximo dan en Praat lo que haya en la memoria; aquí, cero.
ARG |= {('MODIFY_FormantTier_addPoint', 'frequenciesAndBandwidths'): '"500 50 1500 100 2500 150"'}
# Los canales que no existen, en órdenes que no lo comprueban: Praat lee fuera de los datos.
EVITA = {('QUERY_ONE_FOR_REAL__Sound_getStandardDeviation', '-1'), ('CONVERT_EACH_TO_ONE__Sound_to_PointProcess_zeroes', '0'), ('CONVERT_EACH_TO_ONE__Sound_to_PointProcess_zeroes', '-1'), ('NEW_Formant_to_Matrix', '0'), ('CREATE_ONE__Sound_createAsToneComplex', '1e6'), ('NEW1_PointProcess_createPoissonProcess', '1e6')}   # valores que solo gastan memoria
# Sus avisos salen de varios hilos de Praat a la vez y revueltos: se compara todo lo demás.
SIN_MENSAJES = {'CONVERT_EACH_TO_ONE__Sound_to_Formant_willems'}
EVITA |= {('NEW_Formant_to_Matrix', '-1')}
# LPC/, dwsys/ y dwtools/
LP = S1 + '\nTo LPC (burg): 10, 0.025, 0.01, 50'
CREA |= {
    'LPC': [LP, S2 + '\nTo LPC (autocorrelation): 8, 0.025, 0.01, 50'],
    'LFCC': [LP + '\nTo LFCC: 0'],
    'LineSpectralFrequencies': [LP + '\nTo LineSpectralFrequencies: 0'],
    'VocalTractTier': ['Create Vocal Tract from phone: "a"\nTo VocalTractTier: 0, 1, 0.5'],
    'PowerCepstrogram': [S1 + '\nTo PowerCepstrogram: 60, 0.01, 3900, 50'],
    'PowerCepstrum': [S1 + '\nTo Spectrum: "yes"\nTo PowerCepstrum'],
    'Cepstrum': [S1 + '\nTo Spectrum: "yes"\nTo Cepstrum'],
    'SpeechSynthesizer': ['Create SpeechSynthesizer: "English (America)", "Female1"'],
    'CPP': [S1 + '\nTo PowerCepstrogram: 60, 0.01, 3900, 50\nTo CPP: "yes", 0.02, 0.0005, 60, 330, "parabolic", 0.001, 0.05, "Straight", "Least squares"'],
    'FormantPath': [S1 + '\nTo FormantPath (burg): 0.01, 5, 3500, 0.025, 50, 0.05, 2'],
    'Covariance': ['Create simple Covariance: "cov", "1 0.2 0.1 2 0 3", "1 2 3", 50', 'Create simple Covariance: "cow", "2 0.1 0.3 1 0.1 4", "0 1 2.5", 40'],
    'Correlation': ['Create simple Correlation: "cor", "1 0.2 0.1 1 0 1", "1 2 3", 50'],
    'Confusion': ['Create simple Confusion: "con", "u i a"\nIncrease: "u", "u"\nIncrease: "u", "i"\nIncrease: "a", "a"\nIncrease: "a", "u"'],
    'Polynomial': ['Create Polynomial: "p", -3, 4, "2.0 -1.0 -2.0 1.0"', 'Create Polynomial: "q", -3, 4, "1 1"'],
    'LegendreSeries': ['Create LegendreSeries: "ls", -1, 1, "0.5 1 -2 1"'],
    'ChebyshevSeries': ['Create ChebyshevSeries: "cs", -1, 1, "0.5 1 -2 1"'],
    'MSpline': ['Create MSpline: "ms", 0, 1, 2, "1.2 2.4 3.5 2 1", "0.3 0.5"'],
    'ISpline': ['Create ISpline: "is", 0, 1, 2, "1.2 2.4 3.5 2", "0.3 0.5"'],
    'Roots': ['Create Polynomial: "p", -3, 4, "2.0 -1.0 -2.0 1.0"\nTo Roots'],
    'Permutation': ['Create Permutation: "pe", 7, "no"', 'Create Permutation: "pf", 7, "yes"'],
    'Categories': ['Create Strings from tokens: "st", "uno dos tres dos", " "\nTo Categories', 'Create Strings from tokens: "su", "uno dos dos cinco", " "\nTo Categories'],
    'StringsIndex': ['Create Strings from tokens: "st", "uno dos tres dos", " "\nTo StringsIndex: "Alphabetical"'],
    'PatternList': ['Create PatternList: "pl", 5, 4\nFormula: ~ row / 5 + col / 50'],
    'SVD': ['Create simple Matrix: "m", 3, 3, ~ 1/(row+col) + row\nTo SVD'],
    'Eigen': ['Create simple Covariance: "cov", "1 0.2 0.1 2 0 3", "1 2 3", 50\nTo PCA\nTo Eigen'],
    'PCA': ['Create simple Covariance: "cov", "1 0.2 0.1 2 0 3", "1 2 3", 50\nTo PCA'],
    'DataModeler': ['Create simple DataModeler: "dm", 0, 3, 12, "0.5 1 0.3", 0.05, "Legendre polynomials"'],
    'Dissimilarity': ['Create letter R example: 32.5'],
}
GR = 'Create TableOfReal: "tg", 9, 3\nFormula: ~ (row mod 3) * col + sin (row * col * 7) + randomGauss (0, 0.1)\nfor i to 9\nSet row label (index): i, mid$ ("abcabcabc", i, 1)\nendfor\nSet column label (index): 1, "x"\nSet column label (index): 2, "y"\nSet column label (index): 3, "z"'
CREA |= {
    'SSCP': [GR + '\nTo SSCP: 0, 0, 0, 0'],
    'Discriminant': [GR + '\nTo Discriminant'],
    'Configuration': [GR + '\nTo Configuration (pca): 2', GR + '\nTo Configuration (lda): 2'],
    'Distance': [GR + '\nTo Configuration (pca): 2\nTo Distance'],
    'Similarity': [CREA['Confusion'][0] + '\nTo Similarity: "yes", "No symmetrization"'],
    'ScalarProduct': [GR + '\nTo Configuration (pca): 2\nTo Distance\nTo ScalarProduct: "yes"'],
    'ContingencyTable': [CREA['TableOfReal'][1] + '\nFormula: ~ row * col\nTo ContingencyTable'],
    'NMF': ['Create simple Matrix: "m", 5, 4, ~ x + y + x*y\nTo NMF (m.u.): 2, 20, 1e-9, 1e-9, "RandomUniform", "no"'],
    'FormantModeler': [CREA['Formant'][0] + '\nTo FormantModeler: 0.1, 0.4, 3, 3'],
}
CREA |= {
    'Eigen': [CREA['PCA'][0] + '\nExtract Eigen'],
    'CCA': [GR + '\nTo CCA: 1'],
    'Salience': [CREA['TableOfReal'][1] + '\nTo Salience'],
    'Weight': [CREA['TableOfReal'][1] + '\nTo Weight'],
    'ClassificationTable': [GR + '\nTo Discriminant\nplusObject: "TableOfReal tg"\nTo ClassificationTable: "yes", "yes"'],
    'Procrustes': [GR + '\nTo Configuration (pca): 2\nselectObject: "TableOfReal tg"\nTo Configuration (lda): 2\nselectObject: 2, 3\nTo Procrustes: "no"'],
}

# Valores para que acaben bien: Table «ta» tiene las columnas a, b (números) y g (texto).
S3 = S1.replace('8000', '11000')
NG = '"a", "b", "g"'
T2 = 'Create Table with column names: "tb", 8, { "a", "b", "g" }\nFormula: "a", ~ row * row - 2 + sin (row * 5)\nFormula: "b", ~ 7 - row + sin (row)\nFormula: "g", ~ if row mod 2 = 0 then "x" else "y" fi'
TABLA = {'Table': [T2]}
def t_(n, **k):
    global ARG
    ARG |= {(n, a): v if v[0] in '{~' or v.replace('.', '').isdigit() else '"' + v + '"' for a, v in k.items()}
for n_ in ['INFO_ONE__Table_reportCorrelation_kendallTau', 'INFO_ONE__Table_reportCorrelation_pearsonR', 'INFO_ONE__Table_reportDifference_studentT', 'MODIFY_EACH__Table_appendDifferenceColumn', 'MODIFY_EACH__Table_appendProductColumn', 'MODIFY_EACH__Table_appendQuotientColumn', 'MODIFY_EACH__Table_appendSumColumn']: t_(n_, column1='a', column2='b')
for n_ in ['INFO_ONE__Table_reportGroupDifference_studentT', 'INFO_ONE__Table_reportGroupDifference_wilcoxonRankSum']: t_(n_, column='a', groupColumn='g', group1='x', group2='y'); PROPIO[n_] = TABLA
t_('INFO_ONE__Table_reportGroupMean_studentT', column='a', groupColumn='g', group='x')
t_('INFO_ONE__Table_reportMean_studentT', column='a')
t_('QUERY_ONE_FOR_INTEGER__Table_drawRowFromDistribution', columnWithDistribution='b')
t_('QUERY_ONE_FOR_REAL__Table_getGroupMean', columnName='a', groupColumnName='g', group='x')
t_('MODIFY_EACH_WEAK__Table_formula_columnRange', fromColumn='a', toColumn='b')
t_('MODIFY_EACH__Table_renameColumn', oldName='a', newName='nueva')
t_('MODIFY_EACH__Table_sortRows', columnNames='{ "g", "a" }')
t_('CONVERT_EACH_TO_ONE__Table_collapseRows', factors='{ "g" }', columnsToSum='{ "a" }', columnsToAverage='{ "b" }', columnsToMedianize='{ "a" }', columnsToAverageLogarithmically='{ }', columnsToMedianizeLogarithmically='{ }')
t_('CONVERT_EACH_TO_ONE__Table_extractRowsWhereColumn_number', extractAllRowsWhereColumn___='a')
t_('CONVERT_EACH_TO_ONE__Table_extractRowsWhereColumn_text', extractAllRowsWhereColumn___='g', ___theText='x')
t_('CONVERT_EACH_TO_ONE__Table_rowsToColumns', factors='{ "h" }', columnToTranspose='g', columnsToExpand='{ "a", "b" }')
PROPIO['CONVERT_EACH_TO_ONE__Table_rowsToColumns'] = {'Table': [T2 + '\nAppend column: "h"\nFormula: "h", ~ if row > 4 then "q" else "r" fi']}
t_('CONVERT_EACH_TO_ONE__Table_to_LogisticRegression', factors='{ "a", "b" }', dependent1='c', dependent2='d')
PROPIO['CONVERT_EACH_TO_ONE__Table_to_LogisticRegression'] = {'Table': [T2 + '\nAppend column: "c"\nAppend column: "d"\nFormula: "c", ~ 3 + row mod 3\nFormula: "d", ~ 5 + row mod 2 + row / 4']}
t_('CONVERT_EACH_TO_ONE__Table_downto_TableOfReal', columnForRowLabels='g')
t_('CONVERT_EACH_TO_ONE__Table_to_RealTier', columnWithTimes='a', columnWithValues='b', startTime='0.0', endTime='100')
for n_ in ['REAL_TableOfReal_getColumnMean_label', 'REAL_TableOfReal_getColumnStdev_label']: t_(n_, columnLabel='ca')
t_('MODIFY_SpellingChecker_addNewWord', newWord='seis')
t_('NEW_TextTier_downto_TableOfReal', label='uno')
t_('MODIFY_TextGrid_removeRightBoundary', intervalNumber='1')
t_('MODIFY_TextGrid_removeBoundaryAtTime', time='0.3')
t_('MODIFY_EACH__VocalTract_setLength', length='0.17')
PROPIO['NEW1_TextGrids_concatenate'] = {'TextGrid': [CREA['TextGrid'][0]]}
PROPIO['CONVERT_EACH_TO_ONE__Sound_extractRightChannel'] = {'Sound': [SE]}
PROPIO['NEW_SpellingChecker_extractUserDictionary'] = {'SpellingChecker': [CREA['SpellingChecker'][0] + '\nCreate Strings from tokens: "us", "seis siete", " "\nTo WordList\nselectObject: 3, 5\nAdd user dictionary\nselectObject: 3']}
PROPIO['NEW_PointProcess_to_Sound_hum'] = {'PointProcess': [CREA['PointProcess'][0]]}
for n_ in ['CONVERT_EACH_TO_ONE__Sound_to_FormantPath', 'CONVERT_EACH_TO_ONE__Sound_to_FormantPath_burg', 'CONVERT_EACH_TO_ONE__Sound_to_FormantPath_robust']: t_(n_, middleFormantCeiling='3500', numberOfStepsUpDown='2')
# Órdenes que no dependen de la clase, o que no son consultas: el guion entero.
V_ = '\nx = selected ()\n'
LIBRES = {
    'PRAAT_Remove': [S1 + V_ + S2 + '\nRemove\nselectObject: x\n@todos'],
    'MODIFY_Rename': [S1 + f'\nRename: "{n_}"\n@todos' for n_ in ('otro', 'con espacio', 'Árbol-1 x', '', 'a.b/c')],
    'NEW1_Copy': [CREA[c_][0] + f'\nCopy: "{n_}"\n@todos' for c_, n_ in (('Sound', 'otro'), ('Table', 'con espacio'), ('Pitch', ''), ('TextGrid', 'Árbol'))],
    'INFO_Info': [CREA[c_][0] + '\nInfo' for c_ in CREA],
    'DO_Quit': ['appendInfoLine: "a"\nQuit\nappendInfoLine: "b"'],
}
ARG['fitMethod'] = '"Least squares"'
# Memoria desmedida: Praat da un error de memoria o no acaba; aquí el programa se detiene.
EVITA |= {('CONVERT_EACH_TO_ONE__Sound_to_CPP', '1e6'), ('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_to_LPC_robust', '1e6')}
# La lista entera de argumentos: con ese sobremuestreo Praat pide decenas de GB, y nosotros igual (el 28-12-2026 llenó la memoria del PC).
EVITA |= {('CONVERT_EACH_TO_ONE__Sound_to_GaborSpectrogram', '0.0, 40.0, 20.0, 1e6, "rectangular"'), ('CONVERT_EACH_TO_ONE__Sound_to_ConstantQLog2FSpectrogram', '110.0, 0.0, 24, 1.0, 1e6, "rectangular"')}
# Avisos que salen al pulsar un botón gris: no se pueden llamar desde un guion.
EVITA |= {('CREATE_ONE__DataModeler_createSimple', '"' + x + '"') for x in ('Exponential', 'Sigmoid', 'Sigmoid plus constant', 'Exponential plus constant')}   # con más parámetros que el modelo, Praat escribe fuera
SALTA |= {'HINT_DurationTier_Manipulation_replace', 'INFO_PitchTier_Manipulation_replace'}
# Con menos filas que columnas Praat lee fuera de la SVD.
for n_ in ['CONVERT_EACH_TO_ONE__Matrix_to_PCA_byRows', 'CONVERT_EACH_TO_ONE__Matrix_to_PCA_byColumns']: PROPIO[n_] = {'Matrix': ['Create simple Matrix: "m", 5, 5, ~ x * y - 3 * sin (x) + randomGauss (0, 1)']}
# Mil vueltas o un techo de 1e6 Hz: aquí tarda más de 40 s.
EVITA |= {('CONVERT_EACH_TO_ONE__Sound_to_LPC_robust', '1000'), ('CONVERT_ONE_AND_ONE_TO_ONE__LPC_Sound_to_LPC_robust', '1000'), ('CONVERT_EACH_TO_ONE__Sound_to_Formant_robust', '1000'), ('CONVERT_EACH_TO_ONE__Sound_to_Formant_robust', '1e6')}
EVITA |= {(n_, '1000') for n_ in ['CONVERT_EACH_TO_ONE__Sound_to_FormantPath', 'CONVERT_EACH_TO_ONE__Sound_to_FormantPath_burg', 'CONVERT_EACH_TO_ONE__Sound_to_FormantPath_robust']}
# Clases que no se pueden crear con una orden traducida: archivos de texto cortos hechos aquí (pruebas/datos).
import pathlib as _p, math as _m
_d = _p.Path(__file__).resolve().parent / 'datos'
def dato(nombre, clase, *v):
    t = f'File type = "ooTextFile"\nObject class = "{clase}"\n\n' + ''.join((f'{x}\n' if isinstance(x, (int, float)) or x.startswith('<') else '"' + x + '"\n') for x in v)
    p = _d / nombre
    if not p.exists() or p.read_text(encoding='utf8') != t: p.write_text(t, encoding='utf8', newline='\n')
    return f'Read from file: "{nombre}"'
def rejilla(nx, ny, f, xmax=0.5): return [0, xmax, nx, xmax / nx, xmax / nx / 2, 1, ny + 1, ny, 1, 1] + [round(f(i, j), 6) for i in range(1, ny + 1) for j in range(1, nx + 1)]
FB = lambda i, j: 30 + 20 * _m.sin(i * 0.7 + j) + i
CREA |= {
    'BarkFilter': [dato('bf.txt', 'BarkFilter 1', *rejilla(12, 8, FB))],
    'MelFilter': [dato('mf.txt', 'MelFilter 1', *rejilla(12, 8, FB))],
    'FormantFilter': [dato('ff.txt', 'FormantFilter 1', *rejilla(12, 8, FB))],
    'BarkSpectrogram': [S1 + '\nTo BarkSpectrogram: 0.03, 0.02, 1, 1, 0', S2 + '\nTo BarkSpectrogram: 0.03, 0.02, 1, 1, 0'],
    'MelSpectrogram': [S1 + '\nTo MelSpectrogram: 0.03, 0.02, 100, 100, 0', S2 + '\nTo MelSpectrogram: 0.03, 0.02, 100, 100, 0'],
    'MFCC': [S1 + '\nTo MFCC: 8, 0.03, 0.02, 100, 100, 0', S2 + '\nTo MFCC: 8, 0.03, 0.02, 100, 100, 0'],
    'ActivationList': [dato('al.txt', 'ActivationList', *rejilla(4, 4, lambda i, j: 1 / (i + j), 4))],
    'AffineTransform': [dato('at.txt', 'AffineTransform', 2, 1.5, -0.5, 2, 0.3, -0.1, 1.2)],
    'FFNet': [dato('fn.txt', 'FFNet 1', 2, 3, 2, 4, 2, 0, 1, 1, 2, 'uno', 'dos', 26, *[round(_m.sin(i * 1.3) / 2, 5) for i in range(1, 27)])],
    'Cepstrumc': [dato('cc.txt', 'Cepstrumc 1', 0, 0.4, 3, 0.1, 0.1, 8000, 4, *[y for k in range(3) for y in (4, 1.5 + k, 0.5, -0.3, 0.2 * k, 0.05)])],
    'DTW': [CREA['MFCC'][0] if 'MFCC' in CREA else ''],
    'HMM': ['Create simple HMM: "weather", "no", "Rainy Sunny", "Walk Shop Clean"\nSet transition probabilities: 1, { 0.7, 0.3 }\nSet transition probabilities: 2, { 0.4, 0.6 }\nSet emission probabilities: 1, { 0.1, 0.4, 0.5 }\nSet emission probabilities: 2, { 0.6, 0.3, 0.1 }\nSet start probabilities: { 0.6, 0.4 }',
            'Create simple HMM: "tiempo", "no", "Rainy Sunny", "Walk Shop Clean"\nSet transition probabilities: 1, { 0.5, 0.5 }\nSet transition probabilities: 2, { 0.2, 0.8 }\nSet emission probabilities: 1, { 0.2, 0.4, 0.4 }\nSet emission probabilities: 2, { 0.5, 0.3, 0.2 }'],
    'GaussianMixture': [GR + '\nTo GaussianMixture (row labels): "Complete"', GR + '\nTo GaussianMixture (row labels): "Diagonals"'],
}
MF2 = S1 + '\nTo MFCC: 8, 0.03, 0.02, 100, 100, 0\nw1 = selected ()\n' + S2 + '\nTo MFCC: 8, 0.03, 0.02, 100, 100, 0\nplusObject: w1'
CREA |= {
    'DTW': [MF2 + '\nTo DTW: 1, 0, 0, 0, 0.056, "yes", "yes", "no restriction"'],
    'HMMObservationSequence': [CREA['HMM'][0] + '\nTo HMMObservationSequence: 0, 40'],
}
CREA['HMMStateSequence'] = [CREA['HMM'][0] + '\nw1 = selected ()\nTo HMMObservationSequence: 0, 40\nplusObject: w1\nTo HMMStateSequence']
# Casos que acaban bien para las que solo daban errores.
SIM = 'Create TableOfReal: "sq", 3, 3\nFormula: ~ if row = col then 0 else abs (row - col) + 0.5 * (row + col) fi'
POS = 'Create TableOfReal: "sp", 3, 3\nFormula: ~ if row = col then 5 else 1 / (row + col) fi\nSet row label (index): 1, "u"\nSet row label (index): 2, "i"\nSet row label (index): 3, "a"\nSet column label (index): 1, "u"\nSet column label (index): 2, "i"\nSet column label (index): 3, "a"'
T3 = 'Create Table with column names: "tf", 24, "F1 F2 F3 g h"\nFormula: "F1", ~ 500 + 300 * sin (row * 7) + 20 * row\nFormula: "F2", ~ 1500 + 200 * cos (row * 5) + row\nFormula: "F3", ~ 2500 + 100 * sin (row * row)\nFormula: "g", ~ mid$ ("abc", 1 + row mod 3, 1)\nFormula: "h", ~ if row mod 4 < 2 then "x" else "y" fi'
for n_ in ['Dissimilarity', 'Distance', 'Similarity', 'Salience', 'Weight', 'ScalarProduct']: PROPIO['CONVERT_EACH_TO_ONE__TableOfReal_to_' + n_] = {'TableOfReal': [SIM]}
for n_ in ['CONVERT_EACH_TO_ONE__TableOfReal_to_Confusion', 'CONVERT_EACH_TO_ONE__TableOfReal_to_ContingencyTable', 'CONVERT_EACH_TO_ONE__TableOfReal_choleskyDecomposition']: PROPIO[n_] = {'TableOfReal': [POS]}
for n_ in ['CONVERT_EACH_TO_ONE__TableOfReal_to_Configuration_lda', 'CONVERT_EACH_TO_ONE__TableOfReal_to_CCA', 'CONVERT_EACH_TO_ONE__TableOfReal_to_Discriminant', 'CONVERT_ONE_AND_ONE_TO_ONE__CCA_TableOfReal_to_TableOfReal_scores', 'CONVERT_ONE_AND_ONE_TO_ONE__Discriminant_TableOfReal_mahalanobis']: PROPIO[n_] = {'TableOfReal': [GR]}
for n_ in ['CONVERT_EACH_TO_ONE__TableOfReal_to_GaussianMixture', 'CONVERT_EACH_TO_ONE__TableOfReal_to_GaussianMixture_rowlabels', 'QUERY_ONE_AND_ONE_FOR_REAL__GaussianMixture_TableOfReal_getLikelihoodValue', 'MODIFY_FIRST_OF_ONE_AND_ONE__GaussianMixture_TableOfReal_improveLikelihood', 'CONVERT_ONE_AND_ONE_TO_ONE__GaussianMixture_TableOfReal_to_Table_BHEPNormalityTests', 'CONVERT_ONE_AND_ONE_TO_ONE__GaussianMixture_TableOfReal_to_ClassificationTable', 'CONVERT_ONE_AND_ONE_TO_ONE__GaussianMixture_TableOfReal_to_Correlation']: PROPIO[n_] = {'TableOfReal': [GR]}
t_('CONVERT_EACH_TO_ONE__TableOfReal_to_CCA', dimensionOfDependentVariate='1')
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__CCA_TableOfReal_predict'] = {'TableOfReal': ['Create TableOfReal: "tp", 9, 2\nFormula: ~ (row mod 3) * col + sin (row * col * 7)']}
for n_ in ['CONVERT_ONE_AND_ONE_TO_ONE__Discriminant_TableOfReal_mahalanobis', 'QUERY_ONE_FOR_REAL__Discriminant_getSigmaEllipseArea', 'QUERY_ONE_FOR_REAL__Discriminant_getConfidenceEllipseArea', 'QUERY_ONE_FOR_REAL__Discriminant_getLnDeterminant_group']: t_(n_, groupLabel='b')
PROPIO['MODIFY_FIRST_OF_ONE_AND_ONE__Discriminant_setGroupLabels'] = {'Strings': ['Create Strings from tokens: "st", "uno dos tres", " "']}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Discriminant_PatternList_to_Categories'] = {'PatternList': ['Create PatternList: "pl", 3, 4\nFormula: ~ row / 5 + col / 50']}
PROPIO['MODIFY_Confusion_ClassificationTable_increaseConfusionCount'] = {'Confusion': ['Create simple Confusion: "con", "a b c"']}
ARG[('CREATE_ONE__Confusion_createSimple', 'labels')] = '"u i a"'
t_('INFO_ONE__Table_reportOneWayAnova', dataColumn_string='F1', factor_string='g', wantMeans='yes', wantDifferencesBetweenMeans='yes', wantTukeyPostHoc='yes')
t_('INFO_ONE__Table_reportTwoWayAnova', dataColumn_string='F1', firstFactor_string='g', secondFactor_string='h', wantMeans='yes')
t_('INFO_ONE__Table_reportOneWayKruskalWallis', dataColumn_string='F1', factor_string='g')
for n_ in ['INFO_ONE__Table_reportOneWayAnova', 'INFO_ONE__Table_reportTwoWayAnova', 'INFO_ONE__Table_reportOneWayKruskalWallis', 'CONVERT_EACH_TO_ONE__Table_extractRowsWhereMahalanobis', 'CONVERT_EACH_TO_ONE__Table_extractRowsMahalanobisWhere', 'QUERY_ONE_FOR_REAL_VECTOR__Table_listRowNumbersWhere', 'CONVERT_EACH_TO_ONE__Table_to_DataModeler']: PROPIO[n_] = {'Table': [T3]}
t_('CONVERT_EACH_TO_ONE__Table_to_DataModeler', xColumnName='F1', yColumnName='F2')
ARG[('QUERY_ONE_FOR_REAL_VECTOR__Table_listRowNumbersWhere', 'condition')] = '~ self [row, "F1"] > 800.0'
ARG[('CONVERT_EACH_TO_ONE__Table_extractRowsMahalanobisWhere', 'condition')] = '~ self$ [row, "h"] = "x"'
for n_ in ['CONVERT_EACH_TO_ONE__Table_extractRowsWhereMahalanobis', 'CONVERT_EACH_TO_ONE__Table_extractRowsMahalanobisWhere']: ARG[(n_, 'dataColumnNames')] = '{ "F1", "F2", "F3" }'; ARG[(n_, 'numberOfSigmas')] = '1.2'
for n_ in ['CONVERT_EACH_TO_ONE__Matrix_to_Eigen', 'CONVERT_EACH_TO_ONE__Matrix_to_Eigen_special']: PROPIO[n_] = {'Matrix': [CUADRADA.replace(' + row', '')]}
MN = 'Create simple Matrix: "m", 5, 4, ~ x + y + x*y'
for n_ in ['CONVERT_EACH_TO_ONE__Matrix_to_NMF_mu', 'CONVERT_EACH_TO_ONE__Matrix_to_NMF_als', 'CONVERT_EACH_TO_ONE__Matrix_to_NMF_is', 'QUERY_ONE_AND_ONE_FOR_REAL__NMF_Matrix_getEuclideanDistance', 'QUERY_ONE_AND_ONE_FOR_REAL__NMF_Matrix_getItakuraSaitoDivergence', 'MODIFY_FIRST_OF_ONE_AND_ONE__NMF_Matrix_improveFactorization_mu', 'MODIFY_FIRST_OF_ONE_AND_ONE__NMF_Matrix_improveFactorization_als', 'MODIFY_FIRST_OF_ONE_AND_ONE__NMF_Matrix_improveFactorization_is']: PROPIO[n_] = {'Matrix': [MN]}
ARG[('CONVERT_EACH_TO_ONE__PCA_to_TableOfReal_reconstruct1', 'coefficients')] = '{ 1, 0.5, -1 }'
PROPIO['MODIFY_Permutations_previous'] = {'Permutation': ['Create Permutation: "pe", 7, "yes"\nNext']}
ARG |= {('MODIFY_EACH__Roots_setRoot', 'x'): '0.7', ('MODIFY_EACH__Roots_setRoot', 'y'): '0.3'}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__TableOfReal_Permutation_permuteRows'] = {'Permutation': ['Create Permutation: "pe", 4, "no"']}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__TableOfReal_Permutation_permuteColumns'] = {'Permutation': ['Create Permutation: "pe", 3, "no"']}
CF = 'Create TableOfReal: "cf", 6, 4\nFormula: ~ (row mod 3) * col + sin (row * col * 7)\nTo Configuration (pca): 2'
DI = 'Create TableOfReal: "di", 6, 6\nFormula: ~ if row = col then 0 else abs (row - col) + 0.1 * sin (row * col) + 0.3 fi\nTo Dissimilarity'
for n_ in ['CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_kruskal'] + ['QUERY_ONE_AND_ONE_FOR_REAL__Dissimilarity_Configuration_' + x for x in ('getStress', 'absolute_stress', 'ratio_stress', 'interval_stress', 'monotone_stress', 'ispline_stress')]: PROPIO[n_] = {'Configuration': [CF], 'Dissimilarity': [DI]}
ARG[('CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_kruskal', 'maximumNumberOfIterations')] = '50'; ARG[('CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_kruskal', 'numberOfRepetitions')] = '1'
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Distance_monotoneRegression'] = {'Distance': [CF + '\nTo Distance'], 'Dissimilarity': [DI]}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Configuration_Procrustes_to_Configuration'] = {'Procrustes': [GR + '\nTo Configuration (pca): 2\nw1 = selected ()\nselectObject: "TableOfReal tg"\nTo Configuration (lda): 2\nplusObject: w1\nTo Procrustes: "no"']}
F2_ = [S1 + f'\nTo Formant (burg): 0.01, 5, {c_}, 0.025, 50' for c_ in (3900, 3600)]
for n_ in ['COMBINE_ALL_TO_ONE__Formants_extractSmoothestPart', 'COMBINE_ALL_TO_ONE__Formants_extractSmoothestPart_constrained']: PROPIO[n_] = {'Formant': F2_}
for n_ in ['QUERY_ONE_FOR_REAL__Sound_getOptimalFormantCeiling', 'CONVERT_EACH_TO_ONE__Sound_to_Formant_interval', 'CONVERT_EACH_TO_ONE__Sound_to_Formant_interval_constrained', 'CONVERT_EACH_TO_ONE__Sound_to_OptimalCeilingTier']: ARG |= {(n_, 'fromFrequency'): '3000', (n_, 'toFrequency'): '3900', (n_, 'windowLength'): '0.03'}
PROPIO['CONVERT_EACH_TO_ONE__Table_collapseRows'] = TABLA
ARG |= {('CONVERT_EACH_TO_ONE__Table_collapseRows', 'columnsToAverageLogarithmically'): '{ "a" }', ('CONVERT_EACH_TO_ONE__Table_collapseRows', 'columnsToMedianizeLogarithmically'): '{ "a" }'}
PROPIO['MODIFY_TextGrid_removeBoundaryAtTime'] = {'TextGrid': ['Create TextGrid: 0, 1, "a b p", "p"\nInsert boundary: 1, 0.25']}
ARG[('MODIFY_TextGrid_removeBoundaryAtTime', 'time')] = '0.25'
PROPIO['NEW_SpellingChecker_extractUserDictionary'] = {'SpellingChecker': [CREA['SpellingChecker'][0] + '\nw1 = selected ()\nCreate Strings from tokens: "us", "seis siete", " "\nTo WordList\nplusObject: w1\nAdd user dictionary\nselectObject: w1']}
LIBRES['PRAAT_Remove'] = [S1 + '\nidA = selected ()\n' + S2 + '\nRemove\nselectObject: idA\n@todos']
# Memoria fuera de los datos en Praat.
EVITA |= {('CONVERT_EACH_TO_ONE__PCA_extractEigenvector', '1000'), ('MODIFY_Permutation_swapOneFromRange', '1000')}
SALTA |= {'HINT__Discriminant_TableOfReal_to_ClassificationTable', 'HINT__hint_PCA_TableOfReal_to_Configuration', 'HINT_hint__PCA_Covariance_Project', 'HINT_hint__PCA_Configuration_to_TableOfReal_reconstruct', 'HINT__hint_FFNet_PatternList_classify', 'HINT__hint_FFNet_PatternList_Categories_learn'}
# Memoria sin iniciar o fuera de los datos en Praat; donde se puede, aquí hay un error o el resultado natural.
EVITA |= {('CONVERT_TWO_TO_ONE__CCs_to_DTW', '1e6'), ('CONVERT_EACH_TO_ONE__MFCC_to_Matrix_features', '1e6'), ('CONVERT_EACH_TO_ONE__Polygon_circularPermutation', '-1'),
    ('QUERY_ONE_AND_ONE_FOR_REAL__Dissimilarity_Configuration_ispline_stress', '-1'),
    ('QUERY_ONE_FOR_REAL__Sound_getOptimalFormantCeiling', '1e6'), ('CONVERT_EACH_TO_ONE__Sound_to_Formant_interval', '1e6'), ('CONVERT_EACH_TO_ONE__Sound_to_Formant_interval_constrained', '1e6')}
SIN_MENSAJES |= {'CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_kruskal'}   # «Current 1: minimum = …» en la consola
EVITA |= {('QUERY_ONE_FOR_REAL__DTW_getDistanceValue', '0'), ('MODIFY_DTW_setDistanceValue', '0')}
# Con cuadros de distinto número de coeficientes, CCs_to_DTW lee fuera del más corto.
PROPIO.setdefault('CONVERT_TWO_TO_ONE__CCs_to_DTW', {})['LFCC'] = ['Create Sound from formula: "' + s_ + '", 1, 0, 0.3, 11025, "randomGauss (0, 0.1)"\nTo LPC (autocorrelation): 6, 0.025, 0.005, 50\nTo LFCC: 0' for s_ in 'st']
# artsynth
AW = 'Create Artword: "aw", 0.05\nSet target: 0, 0.1, "Lungs"\nSet target: 0.03, 0, "Lungs"\nSet target: 0, 0.5, "Interarytenoid"\nSet target: 0.05, 0.5, "Interarytenoid"\nSet target: 0, 0.4, "Hyoglossus"\nSet target: 0.02, 0.7, "Masseter"\nSet target: 0.01, 0.3, "OrbicularisOris"\nSet target: 0.05, 1, "LevatorPalatini"'
CREA |= {'Artword': [AW, 'Create Artword: "ax", 0.02\nSet target: 0, 0.1, "Lungs"\nSet target: 0.02, 0.5, "Stylohyoid"'], 'Art': [AW + '\nTo Art (slice): 0.02', 'Create Articulation: "ar"'],
    'Speaker': ['Create Speaker: "sp", "female", "2"', 'Create Speaker: "sq", "male", "10"'], 'VocalTract': ['Create Vocal Tract from phone: "a"', 'Create Vocal Tract from phone: "y1"']}
for k_, w_ in (('samplingFrequency', '11025'), ('oversamplingFactor', '10')): ARG[('NEW1_Artword_Speaker_to_Sound', k_)] = w_
EVITA |= {('NEW1_Artword_Speaker_to_Sound', '1e6'), ('NEW1_Artword_Speaker_to_Sound', '1000')}
CASOS['NEW1_Artword_Speaker_to_Sound'] = [['11025', '10', '36', '37', '40', '36', '35', '50', '36', '65', '20'], ['22050', '15', '1', '78', '89', '0', '0', '79', '0', '0', '87'], ['11025', '20', '90', *['0'] * 8]]
CASOS['CONVERT_TWO_Art_Speaker_to_VocalTract'] = []
# KlattGrid, redes, distribuciones y tablas del análisis de componentes
KG = ('Create KlattGrid: "kg", 0, 0.2, 3, 1, 1, 2, 1, 1, 1\nAdd pitch point: 0.05, 120\nAdd pitch point: 0.15, 100\nAdd voicing amplitude point: 0.1, 90\nAdd oral formant frequency point: 1, 0.1, 700\nAdd oral formant bandwidth point: 1, 0.1, 50\n'
    'Add oral formant frequency point: 2, 0.05, 1300\nAdd oral formant frequency point: 2, 0.15, 1100\nAdd oral formant bandwidth point: 2, 0.1, 80\nAdd oral formant frequency point: 3, 0.1, 2500\nAdd oral formant bandwidth point: 3, 0.1, 120')
KG2 = (KG.replace('"kg"', '"kh"') + '\nAdd flutter point: 0.1, 0.2\nAdd open phase point: 0.1, 0.6\nAdd power1 point: 0.1, 3\nAdd power2 point: 0.1, 4\nAdd double pulsing point: 0.1, 0.3\nAdd collision phase point: 0.1, 0.04\nAdd spectral tilt point: 0.1, 5'
    '\nAdd aspiration amplitude point: 0.1, 50\nAdd breathiness amplitude point: 0.1, 40\nAdd frication amplitude point: 0.1, 40\nAdd frication amplitude point: 0.15, 60\nAdd frication bypass point: 0.1, 20'
    '\nAdd oral formant amplitude point: 1, 0.1, 50\nAdd oral formant amplitude point: 2, 0.1, 45\nAdd nasal formant frequency point: 1, 0.1, 270\nAdd nasal formant bandwidth point: 1, 0.1, 40\nAdd nasal formant amplitude point: 1, 0.1, 30'
    '\nAdd nasal antiformant frequency point: 1, 0.1, 500\nAdd nasal antiformant bandwidth point: 1, 0.1, 60\nAdd frication formant frequency point: 1, 0.1, 3000\nAdd frication formant bandwidth point: 1, 0.1, 200\nAdd frication formant amplitude point: 1, 0.1, 30'
    '\nAdd tracheal formant frequency point: 1, 0.1, 900\nAdd tracheal formant bandwidth point: 1, 0.1, 100\nAdd tracheal formant amplitude point: 1, 0.1, 20\nAdd tracheal antiformant frequency point: 1, 0.1, 950\nAdd tracheal antiformant bandwidth point: 1, 0.1, 100'
    '\nAdd delta formant frequency point: 1, 0.1, 50\nAdd delta formant bandwidth point: 1, 0.1, 20')
def tabla(nombre, clase, v, *resto, filas='abcdefgh', cols='pqrstuvw'):
    return dato(nombre, clase, len(v[0]), *cols[:len(v[0])], len(v), *[x for k, f in enumerate(v) for x in (filas[k], *f)], *resto)
CREA |= {
    'KlattGrid': [KG2, KG],
    'KlattTable': ['Create KlattTable example'],
    'Net': ['Create Net as deep belief network: "red", "4 3 2", "no"', 'Create Net as deep belief network: "rec", "5 2", "yes"'],
    'Network': ['Create rectangular Network: 0.01, "sigmoid", 0, 1, 1, 0.1, -1, 1, 0, 3, 4, "yes", -0.1, 0.1\nSet activity: 2, 0.7\nSet activity: 3, 0.3', 'Create empty Network: "vac", 0.02, "linear", 0, 1, 1, 0.1, -1, 1, 0, 0, 10, 0, 10\nAdd node: 1, 1, 0.5, "no"\nAdd node: 2, 3, 0.2, "yes"\nAdd connection: 1, 2, 0.4, 1'],
    'PairDistribution': [dato('pd.txt', 'PairDistribution', 4, 'pa', 'ba', 30, 'pa', 'pa', 70, 'ta', 'da', 0, 'ka', 'ga', 5.5)],
    'CubeGrid': [dato('cg.txt', 'CubeGrid', 0, 1, 'rojo', 'verde', 'azul', 2, 0, 1, 2, 0, 0.5, 0.1, 0.2, 0.3, 0.5, 1, 0.4, 0.5, 0.6, 0, 1, 1, 0, 1, 1, 0, 0.25)],
    'NoulliGrid': [dato('ng.txt', 'NoulliGrid', 0, 1, 2, 'uno', 'dos', 1, 0, 1, 2, 0, 0.5, 2, 0.1, 0.9, 0.5, 1, 2, 0.6, 0.4)],
    'CrossCorrelationTable': ['Create simple CrossCorrelationTable: "ct", "1.0 0.3 2.0", "0.1 0.2", 100', 'Create simple CrossCorrelationTable: "cu", "1.5 -0.2 1.0", "0.0 0.4", 50'],
    'MixingMatrix': ['Create simple MixingMatrix: "mm", 2, 2, "1.0 0.3 -0.2 1.0"', 'Create simple MixingMatrix: "mn", 2, 2, "0.5 0.1 0.2 0.7"'],
    'Diagonalizer': [tabla('di.txt', 'Diagonalizer', [[1, 0.2], [0.3, 0.9]]), tabla('dj.txt', 'Diagonalizer', [[2, 0.1], [-0.3, 1]])],
    'EditDistanceTable': [tabla('ed.txt', 'EditDistanceTable', [[0, 1, 2], [1, 0, 1], [2, 1, 1]], '<exists>' if False else '<absent>', 0, '<absent>')],
    'EditCostsTable': ['Create empty EditCostsTable: "ec", 3, 2'],
    'OTHistory': [tabla('oh.txt', 'OTHistory', [[1, 0.2, 3], [0.3, 0.9, -1]])],
}

ENTRADA['READ_ONE__Matrix_readAP'] = '"ejemplo.ap"'
CASOS['READ_ONE__Matrix_readAP'] = [['"corto.ap"'], ['"cabecera.ap"']]

# gramáticas (gram/) y experimentos (fon/ExperimentMFC)
CREA |= {
    'OTGrammar': [dato('ot1.txt', 'OTGrammar 2', '<OptimalityTheory>', 0, 3, 'A', 100, 100.5, 1, 'B', 90, 91, 1, 'C', 100, 99, 0.5, 1, 1, 2, 2,
        'pat', 3, 'pa', 0, 1, 0, 'pat', 1, 0, 0, 'pata', 1, 1, 1, 'pa', 2, 'pa', 0, 0, 1, 'pap', 1, 0, 2), 'Create NoCoda grammar'],
    'OTMulti': [dato('om1.txt', 'OTMulti 2', '<OptimalityTheory>', 0, 3, 'A', 100, 100.5, 1, 'B', 90, 91, 1, 'C', 100, 99, 0.5, 5,
        'pat /pa/', 0, 1, 0, 'pat /pat/', 1, 0, 0, 'pata /pat/', 1, 1, 1, 'ka /pa/', 0, 0, 1, 'ka /pap/', 1, 0, 2)],
    'ResultsMFC': [dato('re.txt', 'ResultsMFC 2', 5, 'uno', 'x', 3, 0.5, 'dos', 'y', 2, 0.75, 'uno', 'y', 1, 1.25, 'tres', 'x', 0, 0.1, 'dos', 'x', 4, 0.6),
        dato('rf.txt', 'ResultsMFC 2', 3, 'uno', 'x', 3, 0.5, 'cuatro', 'y', 2, 0.75, 'dos', 'y', 1, 1.25)],
    'ExperimentMFC': [dato('ex.txt', 'ExperimentMFC 3', 'cabeza', 'cola', '', '', 0.1, 0.2, 2, 'uno', 'dos', 2, 10, '<PermuteBalanced>', 'a', 'b', 'c', 'd', 1, 0, 0.5, 0, 0.5, 'r', 'k', 'n', 0)],
}
_pd = dato('pe.txt', 'PairDistribution', 4, 'pat', 'pa', 30, 'pat', 'pat', 70, 'pa', 'pa', 5.5, 'pa', 'pap', 0)
dato('pf.txt', 'PairDistribution', 4, 'pat', 'pa', 0, 'pat', 'pat', 70, 'pa', 'pa', 5.5, 'pa', 'pap', 0)
dato('pv.txt', 'PairDistribution', 2, 'pat', 'pa', 30, 'pa', 'pa', 70)
dato('ot2.txt', 'OTGrammar 2', '<HarmonicGrammar>', 0, 3, 'A', 100, 100.5, 1, 'B', 90, 91, 1, 'C', 100, 99, 0.5, 0, 2,
    'pat', 3, 'pa', 0, 1, 1, 'pat', 1, 0, 0, 'pata', 2, 1, 1, 'pa', 2, 'pa', 0, 0, 1, 'pap', 1, 0, 2)
def dist(nombre, filas, v): return dato(nombre, 'Distributions', len(v[0]), *'pq'[:len(v[0])], len(v), *[x for k, f in zip(filas, v) for x in (k, *f)])
_dp = dist('dh.txt', ['pa', 'pat', 'pap'], [[30, 1], [70, 2], [20, 0]])
_te = lambda n, s: f'Create Strings from tokens: "{n}", "{s}", " "'
for _n in 'getFractionCorrect getMinimumNumberCorrect learn listObligatoryRankings findPositiveWeights'.split():
    for _m in ('QUERY_ONE_WEAK_AND_ONE_FOR_REAL', 'QUERY_ONE_WEAK_AND_ONE_FOR_INTEGER', 'MODIFY_FIRST_OF_ONE_WEAK_AND_ONE', 'INFO_ONE_AND_ONE', 'MODIFY_FIRST_OF_ONE_AND_ONE'):
        PROPIO[f'{_m}__OTGrammar_PairDistribution_{_n}'] = {'PairDistribution': [_pd]}
        PROPIO[f'{_m}__OTGrammar_Distributions_{_n}'] = {'Distributions': [_dp]}
PROPIO['MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTMulti_PairDistribution_learn'] = {'PairDistribution': [dato('pg.txt', 'PairDistribution', 3, 'pat', '/pa/', 30, 'ka', '/pa/', 70, 'pat', '/pat/', 5.5)]}
# Con jerarquías fijas propias, Praat 7.0.04 no acaba nunca al probar la contraria (OTGrammar_honourLocalRankings da vueltas sin fin): la nuestra lo ve y sigue.
PROPIO['INFO_ONE_AND_ONE__OTGrammar_Distributions_listObligatoryRankings']['OTGrammar'] = [dato('ot0.txt', 'OTGrammar 2', '<OptimalityTheory>', 0, 3, 'A', 100, 100.5, 1, 'B', 90, 91, 1, 'C', 100, 99, 0.5, 0, 2,
    'pat', 3, 'pa', 0, 1, 0, 'pat', 1, 0, 0, 'pata', 1, 1, 1, 'pa', 2, 'pa', 0, 0, 1, 'pap', 1, 0, 2)]
for _n in ('', '_rrip', '_eip', '_wrip'): PROPIO['MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Distributions_learnFromPartialOutputs' + _n] = {'Distributions': [_dp]}
for _n in ('CONVERT_ONE_WEAK_AND_ONE_TO_ONE__OTGrammar_Strings_inputsToOutputs', 'QUERY_ONE_AND_ONE_FOR_BOOLEAN__OTGrammar_Strings_areAllPartialOutputsGrammatical', 'QUERY_ONE_AND_ONE_FOR_BOOLEAN__OTGrammar_Strings_areAllPartialOutputsSinglyGrammatical',
        'MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Strings_learnFromPartialOutputs', 'CONVERT_ONE_WEAK_AND_ONE_TO_ONE__OTMulti_Strings_generateOptimalForms'): PROPIO[_n] = {'Strings': [_te('en', 'pat pa pat')]}
for _n in ('MODIFY_FIRST_OF_ONE_WEAK_AND_TWO__OTGrammar_Stringses_learn', 'CONVERT_ONE_AND_TWO_TO_ONE__OTGrammar_Stringses_tabulateAllCorrectRankings'): PROPIO[_n] = {'Strings': [_te('en', 'pat pa pat'), _te('sa', 'pa pa pat')]}
_OT = [l.split('\t')[1] for l in open(_d.parent.parent / 'src/registro.txt', encoding='utf8') if l.startswith('F\t') and ('OTGrammar' in l.split('\t')[1] or 'OTMulti' in l.split('\t')[1])]
for _n in _OT:
    for _k, _w in (('trialsPerInput', '200'), ('trials', '200'), ('numberOfTrials', '200'), ('replicationsPerPlasticity', '50'), ('replications', '200'), ('replicationsPerInput', '50'), ('partialOutput', '"pat"'), ('inputForm', '"pat"'), ('inputString', '"pat"'),
            ('outputString', '"pa"'), ('partialForm1', '"pat"'), ('partialForm2', '"/pa"'), ('constraintName', '"B"')): ARG[(_n, _k)] = _w

# ISplineTransformator con -1 nudos interiores: Praat escribe fuera de su vector de nudos.
EVITA |= {(n_, '-1') for n_ in ('CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_ispline_mds', 'CONVERT_ONE_AND_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_Weight_ispline_mds',
    'CONVERT_EACH_TO_ONE__Dissimilarity_to_Configuration_ispline_mds', 'CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Weight_ispline_mds', 'QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL__Dissimilarity_Configuration_Weight_ispline_stress')}

# Objetos que casan entre sí, para las órdenes que solo daban errores.
KG1 = KG2.replace(', 0, 0.2,', ', 0, 1,')
for n_ in ('Pitch', 'VoicingAmplitude', 'Flutter', 'Power1', 'Power2', 'OpenPhase', 'CollisionPhase', 'DoublePulsing', 'SpectralTilt', 'AspirationAmplitude', 'BreathinessAmplitude', 'FricationAmplitude', 'FricationBypass', 'OralFormantAmplitude', 'NasalFormantAmplitude', 'TrachealFormantAmplitude', 'FricationFormantAmplitude'): PROPIO[f'MODIFY_KlattGrid_replace{n_}Tier'] = {'KlattGrid': [KG1]}
for n_ in ('OralFormant', 'NasalFormant', 'NasalAntiFormant', 'TrachealFormant', 'TrachealAntiFormant', 'DeltaFormant', 'FricationFormant'): PROPIO[f'MODIFY_KlattGrid_replace{n_}Grid'] = {'KlattGrid': [KG1]}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Sound_KlattGrid_filterByVocalTract'] = {'KlattGrid': [KG], 'Sound': ['Create Sound from formula: "s", 1, 0, 0.2, 8000, ~ sin (700 * x) / 3']}
_pf = 'Create PatternList: "pf", 3, 4\nFormula: ~ (row + col) / 8'
_ca = 'Create Strings from tokens: "sc", "uno dos dos uno", " "\nTo Categories'
_af = dato('af.txt', 'ActivationList', *rejilla(2, 4, lambda i, j: 1 / (i + j), 2))
for n_ in ('CONVERT_ONE_AND_ONE_TO_ONE__FFNet_ActivationList_to_Categories', 'CONVERT_ONE_AND_ONE_TO_ONE__FFNet_Categories_to_ActivationList', 'CONVERT_ONE_AND_ONE_TO_ONE__FFNet_PatternList_to_Categories', 'CONVERT_ONE_AND_ONE_TO_ONE__FFNet_PatternList_to_ActivationList',
    *[f'{a_}__FFNet_PatternList_{b_}_{c_}' for b_ in ('ActivationList', 'Categories') for a_, c_ in (('MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE', 'learn'), ('MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE', 'learnSlow'), ('QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL', 'getTotalCosts'), ('QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL', 'getAverageCosts'))]):
    PROPIO[n_] = {'PatternList': [_pf], 'Categories': [_ca], 'ActivationList': [_af]}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__FFNet_weightsFromMatrix'] = {'Matrix': ['Create simple Matrix: "w", 4, 4, ~ row / col']}
_cw = {'Configuration': [CF], 'Dissimilarity': [DI], 'Weight': ['Create TableOfReal: "we", 6, 6\nFormula: ~ if row = col then 0 else 1 / (1 + abs (row - col)) fi\nTo Weight']}
for k_ in ('absolute', 'ratio', 'interval', 'monotone', 'ispline'):
    for n_ in ('CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_{}_mds', 'CONVERT_ONE_AND_ONE_AND_ONE_TO_ONE__Dissimilarity_Configuration_Weight_{}_mds', 'QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL__Dissimilarity_Configuration_Weight_{}_stress', 'CONVERT_ONE_AND_ONE_TO_ONE__Dissimilarity_Weight_{}_mds'):
        PROPIO[n_.format(k_)] = _cw; EVITA |= {(n_.format(k_), '1000')}
    # Mil repeticiones tardan aquí más de 40 s (el coprocesador de 80 bits se imita con enteros).
    EVITA |= {(f'CONVERT_EACH_TO_ONE__Dissimilarity_to_Configuration_{k_}_mds', '1000')}
_ca3 = [f'Create TableOfReal: "cd{k_}", 6, 4\nFormula: ~ (row mod 3) * col + sin (row * col * {k_})\nTo Configuration (pca): 2\nTo Distance' for k_ in (7, 5, 3)]
_sa = ['Create TableOfReal: "sa", 1, 2\nFormula: ~ 0.4 * col\nTo Salience']
PROPIO['CONVERT_ALL_TO_MULTIPLE__Distances_to_Configuration_indscal'] = PROPIO['CONVERT_ALL_TO_MULTIPLE__old_Distances_to_Configuration_indscal'] = {'Distance': _ca3}
for n_ in ('QUERY_ONE_AND_ONE_AND_ALL_FOR_REAL__Distance_Configuration_Salience_vaf', 'QUERY_ONE_AND_ONE_AND_ALL_FOR_REAL__Dissimilarity_Configuration_Salience_vaf', 'CONVERT_ONE_AND_ONE_AND_ALL_TO_MULTIPLE__Distance_Configuration_Salience_indscal'): PROPIO[n_] = {'Configuration': [CF], 'Dissimilarity': [DI], 'Distance': _ca3, 'Salience': _sa}
_dt = CREA['DTW'][0]
PROPIO['MODIFY_DTW_Matrix_replace'] = {'Matrix': [_dt + '\nTo Matrix (distances)\nFormula: ~ self * 1.5 + 0.1 * col']}
_pd3 = {'Polygon': ['Create simple Matrix: "po", 2, 4, ~ if row = 1 then (if col = 1 then -0.1 else if col = 2 then 0.1 else if col = 3 then 0.8 else 0.4 fi fi fi) else (if col = 1 then -0.1 else if col = 2 then 0.4 else if col = 3 then 0.9 else 0.05 fi fi fi) fi\nTo Polygon']}
for n_ in ('MODIFY_DTW_Polygon_findPathInside', 'CONVERT_ONE_AND_ONE_TO_ONE__DTW_Polygon_to_Matrix_cumulativeDistances'): PROPIO[n_] = _pd3
_tg = S1 + '\nTo TextGrid: "w", ""\nInsert boundary: 1, 0.1\nInsert boundary: 1, 0.35\nSet interval text: 1, 1, "uno"\nSet interval text: 1, 2, "dos"'
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__DTW_TextGrid_to_TextGrid'] = {'TextGrid': [_tg]}; PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__DTW_IntervalTier_to_Table'] = {'IntervalTier': [_tg + '\nExtract tier: 1']}
PROPIO['CONVERT_EACH_TO_MULTIPLE_Matrix_eigen_complex'] = {'Matrix': [CUADRADA]}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__PCA_Matrix_to_Matrix_projectRows'] = PROPIO['CONVERT_ONE_AND_ONE_GENERIC_TO_ONE__Matrix_to_Matrix_projectColumns'] = {'Matrix': ['Create simple Matrix: "m", 3, 3, ~ row * col + sin (row * col)'], 'PatternList': ['Create PatternList: "pl", 3, 4\nFormula: ~ row / 5 + col / 50']}
CASOS['CONVERT_EACH_TO_ONE__Permutation_interleave'] = [['1', '6', '2', '0'], ['1', '6', '3', '0'], ['2', '7', '3', '1'], ['0', '0', '7', '0']]
PROPIO['CONVERT_TWO_TO_ONE__Spectra_multiply'] = {'Spectrum': [S1 + '\nTo Spectrum: "yes"', S1 + '\nTo Spectrum: "yes"\nFormula: ~ self * 2 + 0.01']}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Strings_Permutation_permuteStrings'] = {'Strings': ['Create Strings from tokens: "st", "a b c d e f g", " "']}
PROPIO['CONVERT_EACH_TO_ONE__Table_to_KlattTable'] = {'Table': [CREA['KlattTable'][0] + '\nTo Table']}
_pn = {'PatternList': ['Create PatternList: "pn", 4, 5\nFormula: ~ (row + col) / 10']}
for n_ in ('applyToInput', 'learn', 'learnByLayer', 'learn_twoPhases'): PROPIO[f'MODIFY_FIRST_OF_ONE_AND_ONE__Net_PatternList_{n_}'] = _pn
PROPIO['MODIFY_FIRST_OF_ONE_AND_ONE__Net_PatternList_applyToOutput'] = {'PatternList': ['Create PatternList: "pn", 2, 5\nFormula: ~ (row + col) / 10']}
PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Net_PatternList_to_ActivationList'] = _pn; ARG[('CONVERT_ONE_AND_ONE_TO_ONE__Net_PatternList_to_ActivationList', 'activationType')] = '"Deterministic"'
PROPIO['QUERY_ONE_FOR_REAL__Discriminant_getHomegeneityOfCovariances_box'] = {'Discriminant': ['Create TableOfReal: "tg", 18, 2\nFormula: ~ (row mod 3) * col + sin (row * col * 7) + randomGauss (0, 0.1)\nfor i to 18\nSet row label (index): i, mid$ ("abcabcabcabcabcabc", i, 1)\nendfor\nTo Discriminant']}
PROPIO['CONVERT_ONE_AND_ONE__TO_ONE_PatternList_Categories_to_Discriminant'] = {'PatternList': ['Create PatternList: "pl", 2, 12\nFormula: ~ (row mod 3) / 5 + col / 50 + abs (sin (row * col * 7)) / 9'], 'Categories': ['Create Strings from tokens: "st", "a b c a b c a b c a b c", " "\nTo Categories']}
_h2 = 'Create simple HMM: "wh", "no", "Rainy Sunny", "Walk Shop"\nSet transition probabilities: 1, { 0.7, 0.3 }\nSet transition probabilities: 2, { 0.4, 0.6 }\nSet emission probabilities: 1, { 0.1, 0.9 }\nSet emission probabilities: 2, { 0.6, 0.4 }\nSet start probabilities: { 0.6, 0.4 }'
PROPIO['QUERY_ONE_AND_ONE_FOR_REAL__HMM_HMMStateSequence_getProbability'] = {'HMM': [_h2], 'HMMStateSequence': [_h2 + '\nw1 = selected ()\nTo HMMObservationSequence: 0, 40\nplusObject: w1\nTo HMMStateSequence']}   # con tres símbolos y dos estados Praat lee fuera de la matriz
EVITA |= {('CREATE_ONE__Sound_createAsSlepian0', '1e6'), ('CREATE_ONE__Sound_createAsSlepians', '1e6')}
# EEG, navegadores y espectrogramas de varias frecuencias de muestreo.
import math as _mat
def _eeg(nombre, canales, tiers):
    n = 80
    v = [0, 0.8, len(canales), *canales, '<exists>', 0, 0.8, n, 0.01, 0.005, 0.5, len(canales) + 0.5, len(canales), 1, 1]
    v += [round((_mat.sin((0.21 + 0.03 * k) * j + k) + 0.3 * k * _mat.cos(1.7 * j)) * 1e-5, 9) for k in range(len(canales)) for j in range(n)]
    v += ['<exists>', 0, 0.8, '<exists>', len(tiers)]
    for clase, q, xs in tiers:
        v += [clase, q, 0, 0.8, len(xs)]
        for x in xs: v += list(x)
    return dato(nombre, 'EEG', *v)
_s1 = ('IntervalTier', 'S1', [(0, 0.2, '0'), (0.2, 0.3, '1'), (0.3, 0.5, ''), (0.5, 0.8, '1')])
_s2 = ('IntervalTier', 'S2', [(0, 0.2, '0'), (0.2, 0.4, '1'), (0.4, 0.8, '')])
_CAN = ['Fp1', 'AF3', 'F7', 'F3', 'FC1', 'Cz', 'T7', 'C3', 'CP1', 'CP5', 'P7', 'P3', 'Pz', 'PO3', 'O1', 'Oz', 'EXG1', 'EXG2', 'Status']
CREA |= {
    'EEG': [_eeg('ee1.txt', _CAN, [_s1, _s2]), _eeg('ee2.txt', ['Cz', 'Iz'] + [f'q{i}' for i in range(8)], [_s1, ('TextTier', 'Trigger', [(0.25, 'uno'), (0.45, 'dos'), (0.55, 'uno')])])],
    'NavigationContext': [dato('nc1.txt', 'NavigationContext', '<exists>', 2, 'a', 'e', '<is equal to>', '<OR>', '<exists>', 2, 'p', 't', '<is equal to>', '<OR>', '<exists>', 1, 'm', '<contains>', '<AND>', '<before or after or both>', '<false>'),
                          dato('nc2.txt', 'NavigationContext', '<exists>', 1, 'a', '<starts with>', '<OR>', '<absent>', '<is equal to>', '<OR>', '<absent>', '<is equal to>', '<OR>', '<no before and no after>', '<true>')],
}
_tn = 'Create TextGrid: 0, 1, "f w p", "p"\n' + '\n'.join(f'Insert boundary: 1, {k / 10:g}' for k in range(1, 10)) + '\n' + '\n'.join(f'Set interval text: 1, {i}, "{x}"' for i, x in enumerate('p a m t e s a m p a'.split(), 1)) \
    + '\nInsert boundary: 2, 0.3\nInsert boundary: 2, 0.8\nSet interval text: 2, 1, "pam"\nSet interval text: 2, 2, "tesam"\nInsert point: 3, 0.15, "a"\nInsert point: 3, 0.65, "e"\nInsert point: 3, 0.9, "p"'
_nav = '\nTo TextGridNavigator: 1, { "a", "e" }, "is equal to", "OR", { "p", "t" }, "is equal to", "OR", { "m" }, "is equal to", "OR", "before or after or both", "no", "Match start to Match end"'
CREA |= {
    'ERPTier': [CREA['EEG'][0] + '\nTo ERPTier (bit): -0.1, 0.15, 1', CREA['EEG'][1] + '\nTo ERPTier (triggers): -0.1, 0.2, "is equal to", "uno"'],
    'ComplexSpectrogram': [S1 + '\nTo ComplexSpectrogram: 0.03, 0.01', S2 + '\nTo ComplexSpectrogram: 0.03, 0.01'],
    'ConstantQLog2FSpectrogram': [S1 + '\nTo ConstantQLog2FSpectrogram: 110, 0, 12, 1, 1, "rectangular"', S2 + '\nTo ConstantQLog2FSpectrogram: 200, 2000, 6, 1, 1, "Hanning"'],
    'GaborSpectrogram': [S1 + '\nTo GaborSpectrogram: 0, 200, 100, 1, "rectangular"', S2 + '\nTo GaborSpectrogram: 2000, 300, 150, 2, "Hanning"'],
    'AnalyticSound': [S1 + '\nTo AnalyticSound', S2 + '\nTo AnalyticSound'],
    'CrossCorrelationTableList': [S1 + '\nw1 = selected ()\n' + S2 + '\nplusObject: w1\nCombine to stereo\nTo CrossCorrelationTables: 0, 0, 5, 0.002'],
    'ExcitationList': [CREA['Excitation'][0] + '\nw1 = selected ()\n' + S2 + '\nTo Spectrum: "yes"\nTo Excitation: 0.1\nplusObject: w1\nTo ExcitationList'],
    'Electroglottogram': [S1 + '\nExtract Electroglottogram: 1, "no"', S2 + '\nExtract Electroglottogram: 1, "yes"'],
    'TextGridNavigator': [_tn + _nav, _tn + '\nTo TextGridNavigator (topic only): 3, { "a", "p" }, "is equal to", "OR", "Match start to Match end"'],
}
CREA['ERP'] = [CREA['ERPTier'][0] + '\nExtract ERP: 1', CREA['ERPTier'][1] + '\nTo ERP (mean)']
CREA['TextGridTierNavigator'] = [_tn + '\nw1 = selected ()\n' + CREA['NavigationContext'][0] + '\nplusObject: w1\nTo TextGridTierNavigator: 1, "Match start to Match end"']
EVITA |= {('CONVERT_ONE_AND_ONE_TO_ONE__Sound_Pitch_changeGender', '1e6'), ('CONVERT_EACH_TO_ONE__Sound_changeGender', '1e6'), ('MODIFY_EEG_setChannelName', '1000')}
# Dependen de memoria sin iniciar o de fuera de los datos de Praat: se miran, pero nunca cuentan como iguales.
# Casos sueltos con ese mismo mal: (función, argumento) y por qué. Se corren, pero van en su propia columna.
APARTE_CASOS = {
    ('MODIFY_TableOfReal_insertColumn', 'Confusion', '1'): 'Confusion_getFractionCorrect vuelve sin dar la fracción si falta una etiqueta, y v1_info escribe `frac` sin iniciar',
    ('MODIFY_TableOfReal_insertRow', 'Confusion', '1'): 'lo mismo',
    ('MODIFY_EACH_WEAK__Formant_formula', '0.0, 0.0, 1000, 5, ~ self * 2 + 1'): 'Formant_formula deja numberOfFormants = 999 en marcos de 5 formantes; lo que sigue lee fuera',
    ('MODIFY_FIRST_OF_ONE_AND_ONE__Net_PatternList_applyToInput', '1000'): 'gram/Net.cpp lee thy z [1000] sin comprobar la fila',
    ('MODIFY_FIRST_OF_ONE_AND_ONE__Net_PatternList_applyToOutput', '1000'): 'gram/Net.cpp lee thy z [1000] sin comprobar la fila',
}
APARTE = {'CONVERT_EACH_TO_ONE__Cepstrumc_to_Matrix',
          'CONVERT_EACH_TO_ONE__Sound_to_SPINET', 'CONVERT_EACH_TO_ONE__Sound_to_Pitch_SPINET'}   # aex y ain sin iniciar
# Órdenes que solo leen memoria sin iniciar con algunos argumentos: aquí, cuáles.
APARTE_SI = {
    # SteepestDescentMinimizer: dpp = raw_VEC y en el primer paso se lee momentum * dpp [i]
    **{f'MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_{x}_learnSlow': lambda a: len(a) > 3 and a[3] != '0' for x in ('ActivationList', 'Categories')},
    # las distancias de las covarianzas diagonales
    'CONVERT_EACH_TO_ONE__TableOfReal_to_GaussianMixture': lambda a: len(a) > 4 and 'iagonals' in a[4] and a[2] not in ('0', '-1'),
    # el tiempo va en la salida; los casos escritos lo tapan
    'INFO_Praat_test': lambda a: True}
# archivos: los hace haz_datos.py
def lee_(n, *v): ENTRADA[n] = f'"{v[0]}"'; CASOS[n] = [[f'"{x}"'] for x in v[1:]]
lee_('READ_ONE__Table_readFromTableFile', 't1.tab', 't2.tab', 't3.tab', 'no.tab')
lee_('READ_ONE__Table_readFromTabSeparatedFile', 't1.tsv', 't2.tsv', 'l3.txt')
lee_('READ_ONE__Table_readFromCommaSeparatedFile', 't1.csv', 't2.csv', 't3.csv', 't4.csv', 't5.csv', 't6.csv', 'no.csv')
lee_('READ_ONE__Table_readFromSemicolonSeparatedFile', 't1.scsv')
lee_('READ_ONE__TableOfReal_readFromHeaderlessSpreadsheetFile', 'h1.txt', 'h2.txt', 'h3.txt', 'h4.txt')
lee_('READ_ONE__Matrix_readFromRawTextFile', 'm1.txt', 'm2.txt', 'm3.txt', 'm4.txt')
lee_('READ_ONE__Strings_readFromRawTextFile', 'l1.txt', 'l2.txt', 'l3.txt', 'no.txt')
for _n in ('Alaw', 'FileLE', 'FileBE'): lee_(f'READ_ONE__Sound_readFromRaw{_n}{"File" if _n == "Alaw" else ""}', 'a1.raw', 'a2.raw', 'a3.raw', 'a4.raw')
lee_('READ_ONE__FileInMemory_create', 'l1.txt', 'l3.txt', 'c.10.txt')
lee_('READMANY_Data_readFromFile', 'ti1.phn', 'ti1.wrd', 'ti2.phn', 'ti3.phn', 'ti4.phn', 'ti5.phn', 'ti6.wrd', 'ti7.phn', 'k01be1.s1h', 'k01be2.s1h', 'k01be3.s1h', 'k01be4.s1h', 'c1.skp', 'c2.skp', 'c3.skp', 'c4.skp', 'c5.skp', 'ti1.wav', 't1.csv', 'cine.mov', 'cine.AVI', 'corto.avi')
def abre_(n, *v): ARG[(n, 'soundFileName')] = f'"{v[0]}"'; CASOS[n] = [[f'"{x}"'] for x in v[1:]]
abre_('NEW_Sound_readWithAdjacentAnnotationFiles_buckeye', 'bu1.wav', 'bu2.wav', 'bu3.aif', 'bu4', 'bu5.wav')
abre_('NEW_Sound_readWithAdjacentAnnotationFiles_timit', 'ti1.wav', 'ti2.wav', 'bu3.aif')
abre_('NEW_Sound_readWithAdjacentAnnotationFiles_kiel', 'k01be1.wav', 'k01be2.wav', 'k01be4.wav', 'kiel.wav', 'k01be1.s1h')
abre_('NEW_Sound_readWithAdjacentAnnotationFiles_cgn', 'data\\audio\\wav\\comp-a\\nl\\fn000001.wav', 'data\\audio\\wav\\comp-a\\vl\\fv000002.wav', 'data\\audio\\wav\\comp-a\\nl\\fn000003.wav', 'data\\audio\\wav\\comp-a\\xx\\fn000001.wav', 'fn000001.wav', 'data/audio/wav/comp-a/nl/fn000001.wav')
_n = 'READ_ONE__TextGrid_readFromEspsLabelFile'; ARG[(_n, 'soundFilePath')] = '"x1.lab"'; CASOS[_n] = [[f'"x{i}.lab"', b, k] for i in range(1, 10) for b, k in (('"no"', '0'), ('"yes"', '0'), ('"no"', '4'), ('"yes"', '4'))]
for _n in ('NEW1_Strings_createAsFileList', 'NEW1_Strings_createAsFolderList'): ARG[(_n, 'path')] = ARG[(_n, 'folder')] = '"carpeta"' if 'Folder' in _n else '"carpeta/*.wav"'
CREA['FileInMemory'] = ['Create FileInMemory: "l1.txt"', 'Create FileInMemory: "carpeta/a.txt"']
CREA['FileInMemorySet'] = ['Create FileInMemorySet from directory contents: "fs", "carpeta", "*"', 'Create FileInMemorySet from directory contents: "ft", "carpeta/sub", "*"']
_n = 'CREATE_ONE__FileInMemorySet_createFromDirectoryContents'; ARG[(_n, 'directory')] = '"carpeta"'; CASOS[_n] = [['"x"', '"carpeta"', '"*.wav"'], ['"x"', '"carpeta/sub"', '"*"'], ['"x"', '"noesta"', '"*"'], ['"x"', '"carpeta"', '"*.zzz"']]
for _n in ('extractFiles', 'removeFiles'): ARG[(f'CONVERT_EACH_TO_ONE__FileInMemorySet_{_n}', 'criterion')] = '"a.txt"'; CASOS[f'CONVERT_EACH_TO_ONE__FileInMemorySet_{_n}'] = [['"contains"', '"txt"'], ['"ends with"', '"wav"']]
CASOS['QUERY_ONE_FOR_BOOLEAN__FileInMemorySet_hasDirectory'] = [['"carpeta"'], ['""'], ['"arp"']]
_d = r'D:\Nada-pruebas\ordenes' + '\\'
CASOS['NEW_Sound_readWithAdjacentAnnotationFiles_cgn'] += [[f'"{_d}{x}"'] for x in ('data\\audio\\wav\\comp-a\\nl\\fn000001.wav', 'data\\audio\\wav\\comp-a\\vl\\fv000002.wav', 'data\\audio\\wav\\comp-a\\nl\\fn000003.wav', 'data\\audio\\wav\\comp-a\\xx\\fn000001.wav', 'fn000001.wav')]
CASOS['NEW_Sound_readWithAdjacentAnnotationFiles_kiel'] += [[f'"{_d}{x}"'] for x in ('k01be1.wav', 'k01be2.wav', 'k01be3.wav', 'k01be4.wav')]
for _n in ('buckeye', 'timit'): CASOS['NEW_Sound_readWithAdjacentAnnotationFiles_' + _n].append([f'"{_d}{_n[:2]}1.wav"'])
CREA['CGNCorpus'] = [f'Import Corpus from CGN: "{_d[:-1]}"']; CREA['TIMITCorpus'] = ['Import Corpus from TIMIT: "tim1"']; CREA['Corpus'] = ['Create Corpus: "co", "cor", "wav", "", "TextGrid"']
ARG[('NEW1_Corpus_create', 'folderWithSoundFiles')] = '"cor"'; ARG[('NEW1_Corpus_create', 'folderWithAnnotationFiles')] = '""'
CASOS['NEW1_Corpus_create'] = [['"c"', '"cor"', '"wav"', '"cor/otra"', '"TextGrid"'], ['"c"', '"noesta"', '"wav"', '""', '"TextGrid"'], ['"c"', '"cor"', '"aif"', '""', '"TextGrid"']]
ARG[('NEW_Corpus_importFromCGN', 'folderName')] = f'"{_d[:-1]}"'; CASOS['NEW_Corpus_importFromCGN'] = [[f'"{x}"'] for x in ('cg2', 'cg3', 'cg4', 'noesta', _d + 'cg2')]
ARG[('NEW_Corpus_importFromTIMIT', 'folderName')] = '"tim1"'; CASOS['NEW_Corpus_importFromTIMIT'] = [[f'"{x}"'] for x in ('tim2', 'tim3', 'tim4', 'noesta', _d + 'tim1')]
CASOS['NEW_Corpus_extractSound_number'] = CASOS['NEW_Corpus_extractTextGrid_number'] = [['2'], ['5'], ['9']]
CASOS['READMANY_Data_readFromFile'] += [[f'"{x}"'] for x in [f'i{i}.idx' for i in range(1, 8)] + [f'q{i}.adc' for i in range(1, 6)] + ['v1.fb', 'v2.fb', 'v3.fbx', 'v4.fb'] + ['e1.bdf', 'e2.bdf', 'e3.bdf', 'e4.edf', 'e5.edf', 'e6.edf', 'e7.bdf', 'e8.bdf', 'e9.edf'] + ['g1.pos', 'g2.pos', 'g3.pos', 'g1.amp'] + [f'w{i}.xlsx' for i in range(1, 10)]]
lee_('READ_ONE__Movie_openFromSoundFile', 'peli.wav', 'sinfotos.wav', 'nosonido.wav', 'noesta.wav')
lee_('READ_ONE__KlattTable_readFromRawTextFile', 'kt1.txt', 'kt2.txt', 'noesta.txt'); lee_('READ_MULTIPLE__Sound_readSeparateChannelsFromSoundFile', 'es.wav', 'peli.wav', 'noesta.wav')
CREA['StringSet'] = ['Read from file: "sset.txt"']
PROPIO['NEW_SpellingChecker_extractUserDictionary'] = {'SpellingChecker': ['d9 = Read from file: "sset.txt"\n' + CREA['SpellingChecker'][0] + '\nw9 = selected ()\nplusObject: d9\nReplace user dictionary\nselectObject: w9']}
PROPIO['MODIFY_SpellingChecker_addNewWord'] = PROPIO['NEW_SpellingChecker_extractUserDictionary']
