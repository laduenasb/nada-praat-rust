# dwtools/Table_dataSets.cpp y Table_extensions.cpp
IN, CR = 'INFO_ONE__Table_', 'CREATE_ONE__'
pb, h95, pvn, wee = (caso(CR + 'Table_create_' + f, 'Table_create_' + f, [], t) for f, t in (('petersonBarney1952', 'Create formant table (Peterson & Barney 1952)'), ('hillenbrandEtAl1995', 'Create formant table (Hillenbrand et al. 1995)'), ('polsVanNierop1973', 'Create formant table (Pols & Van Nierop 1973)'), ('weenink1983', 'Create formant table (Weenink 1985)')))
kea = caso(CR + 'Table_create_keatingEsposito2006', 'Table_create_keatingEsposito2006', [], 'Create H1H2 table (Keating & Esposito 2006)'); gan = caso(CR + 'Table_create_ganong1980', 'Table_create_ganong1980', [], 'Create Table (Ganong 1980)')
for z in (False, True): caso(CR + 'TableOfReal_create_pols1973', 'TableOfReal_create_pols1973', [], 'Create TableOfReal (Pols 1973)', (z,)); caso(CR + 'TableOfReal_create_vanNierop1973', 'TableOfReal_create_vanNierop1973', [], 'Create TableOfReal (Van Nierop 1973)', (z,))
for z in ('men', 'women', 'children'): caso(CR + 'TableOfReal_create_weenink1983', 'TableOfReal_create_weenink1983', [], 'Create TableOfReal (Weenink 1985)', (z,))
for x, cols, fac in ((pb, ('F0', 'F1', 'F2', 'F3'), ('Vowel', 'Type', 'Sex', 'Speaker', 'IPA')), (pvn, ('F1', 'F3', 'L2'), ('Vowel', 'Sex', 'Speaker')), (wee, ('F0', 'F2'), ('Vowel', 'Type', 'Speaker')), (h95, ('dur', 'F1', 'F2_50', 'perc'), ('Vowel', 'Type', 'Sex')), (kea, ('Modal', 'Breathy'), ('Language', 'Modal')), (gan, ('VOT', 'dask-task'), ())):
    for y in cols:
        valor('QUERY_ONE_FOR_REAL__Table_getMedianAbsoluteDeviation', 'Table_getMedianAbsoluteDeviation', x, 'Get median absolute deviation...', (y,))
        for k in ((1.5, 1e-6, 30), (2.5, 1e-10, 3)): lista(IN + 'reportRobustStatistics', 'Table_reportHuberMStatistics', x, 'Report robust statistics', (y, *k), tipo='info')
        lista('QUERY_ONE_FOR_REAL_VECTOR__Table_listRowNumbersWhere', 'Table_listRowNumbersWhere', x, 'List row numbers where', (f'self [row, "{y}"] > 700',), rust_args=(y, 700.0)); valor('QUERY_ONE_FOR_INTEGER__Table_getNumberOfRowsWhere', 'Table_getNumberOfRowsWhere', x, 'Get number of rows where...', (f'self [row, "{y}"] > 700',), rust_args=(y, 700.0)); caso(C1 + 'Table_extractRowsWhere', 'Table_extractRowsWhere', x, 'Extract rows where', (f'self [row, "{y}"] > 700',), rust_args=(y, 700.0))
        for f in fac:
            if f == y: continue
            lista(IN + 'reportOneWayKruskalWallis', 'Table_getOneWayKruskalWallis', x, 'Report one-way Kruskal-Wallis', (y, f), tipo='informe')
            if f == 'Speaker' and x != wee: continue
            lista(IN + 'reportOneWayAnova', 'Table_getOneWayAnalysisOfVarianceF', x, 'Report one-way anova', (y, f, False, False, False), tipo='informe', rust_args=(y, f))
            for k, m in enumerate(('medias', 'diferencias', 'probabilidades')): caso(IN + 'reportOneWayAnova', 'Table_getOneWayAnalysisOfVarianceF', x, 'numberOfSelected ()', rust_args=(y, f, m), antes=f'xx$ = Report one-way anova: "{y}", "{f}", {", ".join(a_praat(k == j) for j in range(3))}', despues='res = selected ()')
        for f, g in ((f, g) for f in fac for g in fac if f != g and 'Speaker' not in (f, g)):
            lista(IN + 'reportTwoWayAnova', 'Table_getTwoWayAnalysisOfVarianceF', x, 'Report two-way anova', (y, f, g, False), tipo='informe', rust_args=(y, f, g))
        if len(fac) > 1 and fac[1] != 'Modal': caso(IN + 'reportTwoWayAnova', 'Table_getTwoWayAnalysisOfVarianceF', x, 'numberOfSelected ()', rust_args=(y, fac[0], fac[1], 'medias'), antes=f'xx$ = Report two-way anova: "{y}", "{fac[0]}", "{fac[1]}", "yes"', despues='res = selected ()')
    for f in (*fac, *cols[:1]): caso(C1 + 'Table_to_StringsIndex_column', 'Table_to_StringsIndex_column', x, 'To StringsIndex (column)', (f,))
    caso(C1 + 'Table_extractColumnsByNumber', 'Table_extractColumnsByNumber', x, 'Extract columns by number', ([2, 1, 3],)); caso(C1 + 'Table_extractColumnsByNumber', 'Table_extractColumnsByNumber', x, 'Extract columns by number', ([2, 99],))
for x, cs, f in ((pb, 'F1 F2 F3', 'Vowel'), (pb, 'F0 F1', 'Type'), (pvn, 'F1 F2 F3 L1 L2 L3', 'Vowel'), (wee, 'F1 F2', '')):
    for w, k in (('greater than', 2.0), ('less than or equal to', 1.5)): caso(C1 + 'Table_extractRowsWhereMahalanobis', 'Table_extractMahalanobis', x, 'Extract rows where (mahalanobis)', (cs, w, k, f))
# casillas de tamaño 1 (sin repeticiones) y desiguales
m = [(a, b, _g.gauss(10 + a + 2 * b, 1)) for a in range(4) for b in range(3)]
def larga(nombre, v): return dato(nombre, 'tabla_de', 'A B Data', ' '.join(str(x) for f in v for x in f))
chicas = [larga('tl1', [(f'a{a}', f'b{b}', round(z, 3)) for a, b, z in m]), larga('tl2', [(f'a{a}', f'b{b}', round(z + 0.1 * k * a, 1)) for k in range(4) for a, b, z in m if k < 2 + (a + b) % 3]),
          larga('tl3', [('x', 'y', 3), ('x', 'z', 4), ('w', 'y', 1), ('w', 'y', 2), ('w', 'y', 7)]), larga('tl4', [('x', 'y', '?'), ('x', 'y', 4), ('w', 'y', 1), ('w', 'z', 2)]), larga('tl5', [('x', 'y', 'uno'), ('x', 'y', 'dos'), ('w', 'z', 'uno'), ('w', 'z', 'tres')]), larga('tl6', [('x', 1, 2), ('x', 2, 2), ('y', 10, 3), ('y', 1, 3), ('x', 2, 5), ('y', 10, 7.5)])]
for x in chicas:
    for f, g in (('A', 'B'), ('B', 'A')):
        if (x, f) != ('tl6', 'A'): lista(IN + 'reportTwoWayAnova', 'Table_getTwoWayAnalysisOfVarianceF', x, 'Report two-way anova', ('Data', f, g, False), tipo='informe', rust_args=('Data', f, g))
        lista(IN + 'reportOneWayKruskalWallis', 'Table_getOneWayKruskalWallis', x, 'Report one-way Kruskal-Wallis', ('Data', f), tipo='informe')
        lista(IN + 'reportOneWayAnova', 'Table_getOneWayAnalysisOfVarianceF', x, 'Report one-way anova', ('Data', f, False, False, False), tipo='informe', rust_args=('Data', f))
        caso(C1 + 'Table_to_StringsIndex_column', 'Table_to_StringsIndex_column', x, 'To StringsIndex (column)', (f,))
    valor('QUERY_ONE_FOR_REAL__Table_getMedianAbsoluteDeviation', 'Table_getMedianAbsoluteDeviation', x, 'Get median absolute deviation...', ('Data',)); caso(C1 + 'Table_to_StringsIndex_column', 'Table_to_StringsIndex_column', x, 'To StringsIndex (column)', ('nada',))
# medias repetidas y más de 24 grupos: el orden lo deciden las tripas de std::sort
_empate = [(f'g{i:02d}', f'h{i % 3}', [3, 1, 2, 2, 5][(i * 7) % 5] + d) for i in range(41) for d in (-1, 0, 1, 0)]
emp = larga('tl_empate', _empate); emp2 = larga('tl_empate2', _empate[:24]); emp3 = larga('tl_empate3', [('p', 'x', 2), ('q', 'x', 1), ('r', 'x', 1), ('s', 'x', 3), ('q', 'x', 3), ('p', 'x', 2), ('r', 'x', 3), ('s', 'x', 1)])
for x in (emp, emp2, emp3):
    lista(IN + 'reportOneWayAnova', 'Table_getOneWayAnalysisOfVarianceF', x, 'Report one-way anova', ('Data', 'A', False, False, False), tipo='informe', rust_args=('Data', 'A'))
    caso(IN + 'reportOneWayAnova', 'Table_getOneWayAnalysisOfVarianceF', x, 'numberOfSelected ()', rust_args=('Data', 'A', 'medias'), antes='xx$ = Report one-way anova: "Data", "A", "yes", "no", "no"', despues='res = selected ()')
