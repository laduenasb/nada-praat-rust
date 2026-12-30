# dwtools/: Proximity, Distance, MDSVec, ContingencyTable, Minimizers y MDS (Kruskal, smacof, INDSCAL).
_g = _r.Random(10)
QP, QPP, C11, C111, C2, CA = 'QUERY_ONE_AND_ONE_FOR_REAL__', 'QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL__', 'CONVERT_ONE_AND_ONE_TO_ONE__', 'CONVERT_ONE_AND_ONE_AND_ONE_TO_ONE__', 'CONVERT_TWO_TO_ONE__', 'COMBINE_ALL_LISTED_TO_ONE__'
TI, ME, KR = ('Primary approach', 'Secondary approach'), ('Normalized', "Kruskal's stress-1", "Kruskal's stress-2", 'Raw'), ("Kruskal's stress-1", "Kruskal's stress-2")
for x in (0.0, 32.5): caso('CREATE_ONE__Dissimilarity_createLetterRExample', 'Dissimilarity_createLetterRExample', [], 'Create letter R example', (x,), **sem)
cw = [caso('CREATE_MULTIPLE_INDSCAL_createCarrollWishExample', 'INDSCAL_createCarrollWishExample', [], '=Create INDSCAL Carroll Wish example...', (x,), rust_args=(x, i), despues=f'res = selected ({i})', **sem) for x in (0.0, 0.7) for i in (1, 4, 8)]
def disim(nombre, n_, empates=False, ruido=0.3, asim=False):
    p = [[_g.gauss(0, 1) for _ in range(2)] for _ in range(n_)]
    m = [[0.0 if i == j else round(math.dist(p[i], p[j]) ** 1.3 + 0.2 + ruido * _g.random(), 1 if empates else 4) for j in range(n_)] for i in range(n_)]
    if not asim: m = [[m[min(i, j)][max(i, j)] for j in range(n_)] for i in range(n_)]
    return tabla(nombre, m, [f'p{i}' for i in range(n_)], [f'p{i}' for i in range(n_)])
import math
datos_ = [disim('dm0', 6), disim('dm1', 9, True), disim('dm2', 12, ruido=2.0), disim('dm3', 7, asim=True), disim('dm4', 15, True, 1.0)]
for k, x in enumerate(datos_):
    nd = (2, 1, 3, 2, 2)[k]; np_ = (6, 9, 12, 7, 15)[k]
    d_ = caso(C1 + 'TableOfReal_to_Dissimilarity', 'TableOfReal_to_Dissimilarity', x, 'To Dissimilarity'); di = caso(C1 + 'TableOfReal_to_Distance', 'TableOfReal_to_Distance', x, 'To Distance'); s_ = caso(C1 + 'TableOfReal_to_Similarity', 'TableOfReal_to_Similarity', x, 'To Similarity')
    caso(C1 + 'TableOfReal_to_ScalarProduct', 'TableOfReal_to_ScalarProduct', x, 'To ScalarProduct'); caso(C1 + 'TableOfReal_to_Salience', 'TableOfReal_to_Salience', x, 'To Salience')
    w_ = caso(C1 + 'TableOfReal_to_Weight', 'TableOfReal_to_Weight', tabla(f'tpe{k}', [[1.0 if i == j else round(0.5 + ((i + j) * 7 % 5) / 4, 2) for j in range(np_)] for i in range(np_)]), 'To Weight')
    valor(Q1 + 'Dissimilarity_getAdditiveConstant', 'Dissimilarity_getAdditiveConstant', d_, 'Get additive constant')
    for z in (True, False): caso(C1 + 'Dissimilarity_to_Distance', 'Dissimilarity_to_Distance', d_, 'To Distance', (z,)); caso(C1 + 'Distance_to_ScalarProduct', 'Distance_to_ScalarProduct', di, 'To ScalarProduct', (z,))
    caso(C1 + 'Dissimilarity_to_Weight', 'Dissimilarity_to_Weight', d_, 'To Weight'); caso(C1 + 'Dissimilarity_to_MDSVec', 'Dissimilarity_to_MDSVec', d_, 'To MDSVec'); caso(C1 + 'Distance_to_Dissimilarity', 'Distance_to_Dissimilarity', di, 'To Dissimilarity')
    for m in (0.0, 1.0, 20.0): caso(C1 + 'Similarity_to_Dissimilarity', 'Similarity_to_Dissimilarity', s_, 'To Dissimilarity', (m,))
    c0 = caso(C1 + 'Distance_to_Configuration_torsca', 'Distance_to_Configuration_torsca', di, 'To Configuration (torsca)', (nd,), **sem)
    c1 = caso(C1 + 'TableOfReal_to_Configuration', 'TableOfReal_to_Configuration', tabla(f'tci{k}', cel(np_, nd), [f'p{i}' for i in range(np_)]), 'To Configuration')
    dc = caso(C1 + 'Configuration_to_Distance', 'Configuration_to_Distance', c1, 'To Distance')
    for t_ in TI:
        caso(C11 + 'Dissimilarity_Distance_monotoneRegression', 'Dissimilarity_Distance_monotoneRegression', [d_, dc], 'Monotone regression', (t_,))
        for u in KR:
            valor(QP + 'Dissimilarity_Configuration_getStress', 'Dissimilarity_Configuration_getStress', [d_, c1], 'Get stress...', (t_, u)); caso(C11 + 'Dissimilarity_Configuration_kruskal', 'Dissimilarity_Configuration_kruskal', [d_, c1], 'To Configuration (kruskal)', (t_, u, 1e-5, 30, 2), **sem); caso(C1 + 'Dissimilarity_to_Configuration_kruskal', 'Dissimilarity_to_Configuration_kruskal', d_, 'To Configuration (kruskal)', (nd, 2, t_, u, 1e-5, 30, 1), **sem)
    for clase, ps, spl in (('absolute', [()], None), ('ratio', [()], None), ('interval', [()], None), ('monotone', [(t_,) for t_ in TI], None), ('ispline', [(1, 1), (2, 3), (0, 2)], None)):
        tit = 'i-spline' if clase == 'ispline' else clase
        for p_ in ps:
            for u in ME:
                valor(QP + f'Dissimilarity_Configuration_{clase}_stress', f'Dissimilarity_Configuration_Weight_{clase}_stress', [d_, c1], f'Get stress ({tit} mds)...', (*p_, u)); valor(QPP + f'Dissimilarity_Configuration_Weight_{clase}_stress', f'Dissimilarity_Configuration_Weight_{clase}_stress', [d_, c1, w_], f'Get stress ({tit} mds)...', (*p_, u))
            for v in ((1e-5, 50, 1), (1e-3, 10, 4)):
                caso(C11 + f'Dissimilarity_Configuration_{clase}_mds', f'Dissimilarity_Configuration_Weight_{clase}_mds', [d_, c1], f'To Configuration ({tit} mds)', (*p_, *v), **sem); caso(C111 + f'Dissimilarity_Configuration_Weight_{clase}_mds', f'Dissimilarity_Configuration_Weight_{clase}_mds', [d_, c1, w_], f'To Configuration ({tit} mds)', (*p_, *v), **sem)
                caso(C1 + f'Dissimilarity_to_Configuration_{clase}_mds', f'Dissimilarity_Weight_{clase}_mds', d_, f'To Configuration ({tit} mds)', (nd, *p_, *v), **sem); caso(C11 + f'Dissimilarity_Weight_{clase}_mds', f'Dissimilarity_Weight_{clase}_mds', [d_, w_], f'To Configuration ({tit} mds)', (nd, *p_, *v), **sem)
for n_, p_ in ((8, 2), (5, 3), (3, 1)):
    x = [caso(C1 + 'TableOfReal_to_Configuration', 'TableOfReal_to_Configuration', tabla(f'tsc{n_}{z}', cel(n_, p_)), 'To Configuration') for z in 'abc']
    caso(CA + 'Configurations_to_Similarity_cc', 'ConfigurationList_to_Similarity_cc', x, 'To Similarity (cc)')
    caso('CONVERT_ONE_AND_ALL_LISTED_TO_ONE__Configuration_Weight_to_Similarity_cc', 'ConfigurationList_to_Similarity_cc', [*x, caso(C1 + 'TableOfReal_to_Weight', 'TableOfReal_to_Weight', tabla(f'tsw{n_}', cel(n_, n_, lambda i, j: round(_g.random(), 3))), 'To Weight')], 'To Similarity (cc)')
# INDSCAL
def pesadas(k, n_, ns):
    p = [[_g.gauss(0, 1) for _ in range(2)] for _ in range(n_)]; ds, dd = [], []
    for z in range(ns):
        u = (_g.random() + 0.2, _g.random() + 0.2); m = [[0.0] * n_ for _ in range(n_)]
        for i in range(n_):
            for j in range(i): m[i][j] = m[j][i] = round(math.sqrt(sum(w * (a - b) ** 2 for w, a, b in zip(u, p[i], p[j]))) + 0.1 * _g.random() + 0.05, 4)
        x = tabla(f'tin{k}{z}', m, [f'p{i}' for i in range(n_)], [f'p{i}' for i in range(n_)]); ds.append(caso(C1 + 'TableOfReal_to_Distance', 'TableOfReal_to_Distance', x, 'To Distance')); dd.append(caso(C1 + 'TableOfReal_to_Dissimilarity', 'TableOfReal_to_Dissimilarity', x, 'To Dissimilarity'))
    return ds, dd
AM, OAM, OOAM = 'CONVERT_ALL_TO_MULTIPLE__', 'CONVERT_ONE_AND_ALL_TO_MULTIPLE__', 'CONVERT_ONE_AND_ONE_AND_ALL_TO_MULTIPLE__'
for k, (n_, ns) in enumerate(((6, 2), (8, 4), (10, 3))):
    ds, dd = pesadas(k, n_, ns); c_ = caso(C1 + 'TableOfReal_to_Configuration', 'TableOfReal_to_Configuration', tabla(f'tii{k}', cel(n_, 2)), 'To Configuration'); sa = caso(C1 + 'TableOfReal_to_Salience', 'TableOfReal_to_Salience', tabla(f'tsl{k}', cel(ns, 2, lambda i, j: round(0.1 + _g.random(), 3))), 'To Salience')
    for z in (True, False):
        for j, que in ((1, 'conf'), (2, 'salience')):
            caso(AM + 'Distances_to_Configuration_ytl', 'DistanceList_to_Configuration_ytl/' + que, ds, '=To Configuration (ytl)...', (2, z, True), despues=f'res = selected ({j})', **sem)
            for v in ((1e-5, 100, 1), (1e-3, 5, 3)): caso(AM + 'Distances_to_Configuration_indscal', 'DistanceList_to_Configuration_indscal/' + que, ds, '=To Configuration (indscal)...', (2, z, *v, True, False), despues=f'res = selected ({j})', **sem)
            caso(OAM + 'Distance_Configuration_indscal', 'DistanceList_Configuration_indscal/' + que, [c_, *ds], '=To Configuration (indscal)...', (z, 1e-5, 60), despues=f'res = selected ({j})', **sem)
            caso(OOAM + 'Distance_Configuration_Salience_indscal', 'DistanceList_Configuration_Salience_indscal/' + que, [c_, sa, *ds], '=To Configuration (indscal)...', (z, 1e-5, 60), despues=f'res = selected ({j})', **sem)
        valor(QP + 'Distance_Configuration_vaf', 'DistanceList_Configuration_vaf', [c_, *ds], 'Get VAF...', (z,)); valor('QUERY_ONE_AND_ONE_AND_ALL_FOR_REAL__Distance_Configuration_Salience_vaf', 'DistanceList_Configuration_Salience_vaf', [c_, sa, *ds], 'Get VAF...', (z,))
        for t_ in TI: valor('QUERY_ONE_AND_ONE_AND_ALL_FOR_REAL__Dissimilarity_Configuration_Salience_vaf', 'DissimilarityList_Configuration_Salience_vaf', [c_, sa, *dd], 'Get VAF...', (t_, z))
    sp_ = [caso(C1 + 'Distance_to_ScalarProduct', 'Distance_to_ScalarProduct', x, 'To ScalarProduct', (True,)) for x in ds]
    for j, que in ((1, 'conf'), (2, 'salience')): caso(AM + 'ScalarProducts_to_Configuration_ytl', 'ScalarProductList_to_Configuration_ytl/' + que, sp_, '=To Configuration (ytl)...', (2, True), despues=f'res = selected ({j})', **sem)
# Confusion y ContingencyTable
for k, n_ in enumerate((3, 5, 8)):
    x = tabla(f'tcm{k}', cel(n_, n_, lambda i, j: float(_g.randrange(9) + (20 if i == j else 0))), [f's{i}' for i in range(n_)], [f's{i}' for i in range(n_)]); y = tabla(f'tcn_{k}', cel(n_, n_, lambda i, j: float(_g.randrange(9) + 1)), [f's{i}' for i in range(n_)], [f's{i}' for i in range(n_)])
    z = [caso(C1 + 'TableOfReal_to_Confusion', 'TableOfReal_to_Confusion', u, 'To Confusion') for u in (x, y)]
    for b_ in (True, False):
        for q in ('no symmetrization', 'average (s[i][j] = (c[i][j]+c[j][i])/2)', 'Houtgast (s[i][j]= sum (min(c[i][k],c[j][k])))'): caso(C1 + 'Confusion_to_Similarity', 'Confusion_to_Similarity', z[0], 'To Similarity', (b_, q), rust_args=(b_, 1 + 'nAH'.upper().index(q[0].upper())))
    for q in (0.5, 0.01): caso(C1 + 'Confusion_to_Dissimilarity_pdf', 'Confusion_to_Dissimilarity_pdf', z[0], 'To Dissimilarity (pdf)', (q,))
    caso(CA + 'Confusions_sum', 'ConfusionList_sum', z, 'Sum'); caso(C1 + 'Confusion_to_ContingencyTable', 'Confusion_to_ContingencyTable', z[0], 'To ContingencyTable')
for k, (n_, p_) in enumerate(((4, 3), (3, 7), (6, 6), (1, 4), (5, 2))):
    z = caso(C1 + 'TableOfReal_to_ContingencyTable', 'TableOfReal_to_ContingencyTable', tabla(f'tct{k}', cel(n_, p_, lambda i, j: float(_g.randrange(30) + 1)), [f'f{i}' for i in range(n_)], [f'g{i}' for i in range(p_)]), 'To ContingencyTable')
    for f, t in (('chisqProbability', 'Get chi squared probability'), ('cramersStatistic', "Get Cramer's statistic"), ('contingencyCoefficient', 'Get contingency coefficient')): valor(Q1 + 'ContingencyTable_' + f, 'ContingencyTable_' + f, z, t)
    for nd in (1, 2) if n_ >= p_ or n_ == 1 else ():
        for j, q in enumerate(('row points in centre of gravity of column points', 'column points in centre of gravity of row points', 'row points and column points symmetric')): caso(C1 + 'ContingencyTable_to_Configuration_ca', 'ContingencyTable_to_Configuration_ca', z, 'To Configuration (ca)', (nd, q), rust_args=(nd, j + 1), **sem)
for x, n_, p_, g_, ss_, cv, co, pc in mats:
    if p_ > 1 and n_ > p_: caso(C1 + 'Covariance_to_Configuration', 'SSCP_to_Configuration', cv, 'To Configuration', (2,), **sem); caso(C1 + 'Correlation_to_Configuration', 'SSCP_to_Configuration', co, 'To Configuration', (1,), **sem)
