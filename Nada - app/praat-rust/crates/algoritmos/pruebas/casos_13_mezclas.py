# dwtools/GaussianMixture.cpp y HMM.cpp
Q11, C11, MF = 'QUERY_ONE_AND_ONE_FOR_REAL__', 'CONVERT_ONE_AND_ONE_TO_ONE__', 'MODIFY_FIRST_OF_ONE_AND_ONE__'
sem = dict(antes='random_initializeWithSeedUnsafelyButPredictably (5)')
GU, CRI = ('Complete', 'Diagonals'), ('Likelihood', 'Message length', 'Bayes information', 'Akaike information', 'Akaike corrected', 'Complete-data ML')
G_ = 'GaussianMixture_'; GT = G_ + 'TableOfReal_'
for k, (x, n_, p_, g_) in enumerate([tt[0], tt[1], tt[2], tt[4], tt[6]]):
    ms = []
    for u in GU:
        ms.append((caso(C1 + 'TableOfReal_to_GaussianMixture_rowlabels', 'TableOfReal_to_GaussianMixture_fromRowLabels', x, 'To GaussianMixture (row labels)', (u,)), u))
        # Con covarianzas diagonales todo lo que usa distancias sale en Praat de memoria sin iniciar: no se compara.
        for c, it, la in (('Likelihood', 200, 0.001), ('Message length', 20, 0.0), ('Complete-data ML', 60, 0.1), ('Bayes information', 0, 0.001), ('Akaike corrected', 7, 0.01)):
            if u == 'Diagonals' and it: continue
            m = caso(C1 + 'TableOfReal_to_GaussianMixture', 'TableOfReal_to_GaussianMixture', x, 'To GaussianMixture', (2 + k % 2, 0.001, it, la, u, c), **sem)
            if it in (200, 0): ms.append((m, u))
        for a in ((1, 4, u, 100, 1e-5), (0, 3, u, 50, 1e-4), (2, 5, u, 30, 1e-3), (1, 3, u, 0, 1e-3))[3 if u == 'Diagonals' else 0:]: m = caso(C1 + 'TableOfReal_to_GaussianMixture_CEMM', 'TableOfReal_to_GaussianMixture_CEMM', x, 'To GaussianMixture (CEMM)', (*a, False), a, **sem)
        ms.append((m, u))
    pc = caso(C1 + 'TableOfReal_to_PCA_byRows', 'TableOfReal_to_PCA_byRows', x, 'To PCA')
    for m, u in ms:
        if u == 'Complete':
            for c in CRI: caso(Q11 + GT + 'getLikelihoodValue', GT + 'getLikelihoodValue', [m, x], 'Get likelihood value...', (c,), tipo='valor')
            for c, it, la in (('Likelihood', 30, 0.001), ('Akaike information', 5, 0.0)): caso(MF + GT + 'improveLikelihood', GT + 'improveLikelihood', [m, x], 'Improve likelihood', (0.001, it, la, c), tipo='primero')
            for a in ((1, 1e-3, 50), (2, 1e-5, 20)): caso(C11 + GT + 'to_GaussianMixture_CEMM', GT + 'to_GaussianMixture_CEMM', [m, x], 'To GaussianMixture (CEMM)', (*a, False), a)
            caso(C11 + GT + 'to_TableOfReal_probabilities', GT + 'to_TableOfReal_probabilities', [m, x], 'To TableOfReal (probabilities)'); caso(C11 + GT + 'to_TableOfReal_responsibilities', GT + 'to_TableOfReal_responsibilities', [m, x], 'To TableOfReal (responsibilities)')
            caso(C11 + GT + 'to_ClassificationTable', GT + 'to_ClassificationTable', [m, x], 'To ClassificationTable'); caso(C11 + GT + 'to_Correlation', GT + 'to_Correlation', [m, x], 'To Correlation')
            for h in (1.41, 0.0): caso(C11 + GT + 'to_Table_BHEPNormalityTests', GT + 'to_Table_BHEPNormalityTests', [m, x], 'To Table (BHEP normality tests)', (h,))
            for p in ('1.0 5.0 2.0 1.0', '3 4', '0 0 0 0 0 0 0'): valor('QUERY_ONE_FOR_REAL__' + G_ + 'getProbabilityAtPosition', G_ + 'getProbabilityAtPosition_string', m, 'Get probability at position...', (p,))
            for _ in '1':
                for i in (1, 2): cambia('MODIFY_' + G_ + 'splitComponent', G_ + 'splitComponent', m, 'Split component', (i,))
            for a in ((1, 2, 0.0, 0.0, 10, 0.0, 0.0, 8), (2, 1, -5.0, 5.0, 7, 0.0, 12.0, 9)): caso(C11 + G_ + 'PCA_to_Matrix_density', G_ + 'PCA_to_Matrix_density', [m, pc], 'To Matrix (density)', a)
        for f, t in (('extractCentroids', 'Extract centroids'), ('extractMixingProbabilities', 'Extract mixing probabilities'), ('to_PCA', 'To PCA'), ('to_Covariance_between', 'To Covariance (between)'), ('to_Covariance_within', 'To Covariance (within)'), ('to_Covariance_total', 'To Covariance (total)')): caso(C1 + G_ + f, G_ + f, m, t)
        for i in (1, 9): caso(C1 + G_ + 'extractComponent', G_ + 'extractComponent', m, 'Extract component', (i,))
        caso(C1 + G_ + 'to_TableOfReal_randomSampling', G_ + 'to_TableOfReal_randomSampling', m, '=To TableOfReal (random sampling)...', (40,), **sem)
# HMM
Q1_, H_, HO = 'QUERY_ONE_FOR_REAL__', 'HMM_', 'HMM_HMMObservationSequence_'
hs = []
for a in ((False, 3, 4), (True, 4, 3), (False, 1, 1), (True, 1, 2)): hs.append((caso(CR + 'HMM_create', 'HMM_create', [], 'Create HMM', ('h', *a), a), a[1], a[2]))
for a in ((False, 'Rainy Sunny', 'Walk Shop Clean'), (True, 'c b a', 'z y x w'), (False, 'A B C', ''), (False, '', 'p q')): hs.append((caso(CR + 'HMM_createSimple', 'HMM_createSimple', [], 'Create simple HMM', ('h', *a), a), len((a[1] or a[2]).split()), len((a[2] or a[1]).split())))
for a in ((False, 3, 4, 2, 3, 'Complete'), (True, 2, 3, 1, 2, 'Diagonals')): caso(CR + 'HMM_createContinuousModel', 'HMM_createContinuousModel', [], 'Create continuous HMM', ('h', *a), a)
_q = _r.Random(13); listos = []
def prob(k): return [round(_q.uniform(0.05, 1), 3) for _ in range(k)]
for h, ne, no in hs:
    h = cambia('MODIFY_EACH__HMM_setStartProbabilities', 'HMM_setStartProbabilities', h, 'Set start probabilities', (prob(ne),))
    for i in range(1, ne + 1):
        h = cambia('MODIFY_EACH__HMM_setTransitionProbabilities', 'HMM_setTransitionProbabilities', h, 'Set transition probabilities', (i, prob(ne)))
        if h not in ('nada',) and no != ne or no == 1: h = cambia('MODIFY_EACH__HMM_setEmissionProbabilities', 'HMM_setEmissionProbabilities', h, 'Set emission probabilities', (i, prob(no)))
    listos.append((h, ne, no))
for z in ([1.0], [0.0] * 3, [1.0, -1.0, 2.0]): cambia('MODIFY_EACH__HMM_setStartProbabilities', 'HMM_setStartProbabilities', hs[0][0], 'Set start probabilities', (z,))
cambia('MODIFY_EACH__HMM_setTransitionProbabilities', 'HMM_setTransitionProbabilities', hs[0][0], 'Set transition probabilities', (9, prob(3))); cambia('MODIFY_EACH__HMM_setEmissionProbabilities', 'HMM_setEmissionProbabilities', hs[6][0], 'Set emission probabilities', (1, prob(3)))
sec = {}
for k, (h, ne, no) in enumerate(listos):
    sec[k] = [caso(C1 + 'HMM_to_HMMObservationSequence', 'HMM_to_HMMObservationSequence', h, 'To HMMObservationSequence', a, **sem) for a in ((0, 60), (1, 25), (0, 200))]
    caso(C1 + 'HMM_extractTransitionProbabilities', 'HMM_extractTransitionProbabilities', h, 'Extract transition probabilities'); caso(C1 + 'HMM_extractEmissionProbabilities', 'HMM_extractEmissionProbabilities', h, 'Extract emission probabilities')
    for i in range(1, ne + 1):
        for t in (1, 2, 17): valor(Q1_ + 'HMM_getProbabilityAtTimeBeingInState', 'HMM_getProbabilityAtTimeBeingInState', h, 'Get p (time, state)...', (t, i)); valor(Q1_ + 'HMM_getProbabilityAtTimeBeingInStateEmittingSymbol', 'HMM_getProbabilityAtTimeBeingInStateEmittingSymbol', h, 'Get p (time, state, symbol)...', (t, i, no)); valor(Q1_ + 'HMM_getProbabilityOfStayingInState', 'HMM_getProbabilityOfStayingInState', h, 'Get probability staying in state...', (i, t))
        valor(Q1_ + 'HMM_getExpectedDurationInState', 'HMM_getExpectedValueOfDurationInState', h, 'Get expected duration in state...', (i,))
    for s_ in sec[k]:
        for z in (True, False): caso(C1 + 'HMMObservationSequence_to_TableOfReal_bigrams', 'HMMObservationSequence_to_TableOfReal_transitions', s_, '=To TableOfReal (bigrams)...', (z,)); caso(C11 + 'HMM_HMMObservationSequence_to_TableOfReal_bigrams', HO + 'to_TableOfReal_transitions', [h, s_], '=To TableOfReal (bigrams)...', (z,))
        for f, t in (('getProbability', 'Get probability'), ('getCrossEntropy', 'Get cross-entropy'), ('getPerplexity', 'Get perplexity')): valor(Q11 + HO + f, HO + f, [h, s_], t)
        e_ = caso(C11 + HO + 'to_HMMStateSequence', HO + 'to_HMMStateSequence', [h, s_], 'To HMMStateSequence')
        if ne < no: pass   # Praat busca los estados corridos un número y lee fuera de la matriz
        elif ne > no: continue   # y aquí escribe fuera de la lista de clases
        else: valor(Q11 + 'HMM_HMMStateSequence_getProbability', 'HMM_HMMStateSequence_getProbability', [h, e_], 'Get probability')
        for z in (True, False): caso(C11 + 'HMM_HMMStateSequence_to_TableOfReal_bigrams', 'HMM_HMMStateSequence_to_TableOfReal_transitions', [h, e_], '=To TableOfReal (bigrams)...', (z,)); caso(C1 + 'HMMStateSequence_to_TableOfReal_bigrams', 'Strings_to_TableOfReal_transitions', e_, '=To TableOfReal (bigrams)...', (z,))
        st_ = caso(C1 + 'HMMObservationSequence_to_Strings', 'HMMObservationSequence_to_Strings', s_, 'To Strings'); caso(C1 + 'HMMStateSequence_to_Strings', 'HMMStateSequence_to_Strings', e_, 'To Strings'); caso(C1 + 'Strings_to_HMMObservationSequence', 'Strings_to_HMMObservationSequence', st_, 'To HMMObservationSequence')
        for z in ((0, False), (2, False), (3, True), (0, True)): caso(C1 + 'HMMObservationSequence_to_HMM', 'HMM_createFromHMMObservationSequence', s_, 'To HMM', z)
    for a in ((0.001, 1e-11), (0.1, 0.01)):
        caso('MODIFY_FIRST_OF_ONE_AND_ALL__HMM_HMMObservationSequence_learn', 'HMM_HMMObservationSequenceBag_learn', [h, *sec[k]], 'Learn', (*a, False), a, tipo='primero'); caso('MODIFY_FIRST_OF_ONE_AND_ALL__HMM_HMMObservationSequence_learn', 'HMM_HMMObservationSequenceBag_learn', [h, sec[k][1]], 'Learn', (*a, False), a, tipo='primero')
for a, b in ((0, 0), (1, 1), (4, 4), (5, 5)):
    x, y = listos[a][0], hs[b][0]
    for z in ((50, True), (200, False)): valor('QUERY_TWO_FOR_REAL__HMM_HMM_getCrossEntropy', 'HMM_HMM_getCrossEntropy', [y, x], 'Get cross-entropy...', z, **sem)
    valor('QUERY_TWO_AND_ONE_FOR_REAL__HMM_HMM_HMMObservationSequence_getCrossEntropy', 'HMM_HMM_HMMObservationSequence_getCrossEntropy', [y, x, sec[a][0]], 'Get cross-entropy')
for f in ('getProbability', 'getCrossEntropy', 'to_HMMStateSequence'): caso((C11 if f[0] == 't' else Q11) + HO + f, HO + f, [listos[0][0], sec[4][0]], {'t': 'To HMMStateSequence', 'P': 'Get probability', 'C': 'Get cross-entropy'}[f[0] if f[0] == 't' else f[3]])
