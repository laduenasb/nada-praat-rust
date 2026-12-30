# FFNet/ y dwtools/PatternList, ActivationList
# La inercia de «Learn slow» va a 0: con otra, el primer paso de Praat usa memoria sin iniciar.
MSE, MCE = 'minimum-squared-error', 'minimum-cross-entropy'
def matriz01(n, m): return matriz(n, [[_r2.random() for _ in range(m[1])] for _ in range(m[0])])
redes = []
for a in ((4, 3, 0, 0), (5, 2, 3, 0), (5, 2, 0, 4), (3, 4, 5, 2), (1, 1, 1, 1)):
    for lin in (False, True):   # sin categorías no se pueden comparar con un archivo: se comparan los pesos de cada capa
        for c in range(1, 2 + (a[2] > 0) + (a[3] > 0)): caso('CREATE_ONE__FFNet_create' + ('_linearOutputs' if lin else ''), 'FFNet_create', [], 'Create FFNet' + (' (linear outputs)' if lin else ''), ('x', *a), (*a, lin, c), **SEM, despues=f'res = Extract weights: {c}')
        redes.append((dato(f'fn{len(redes)}', 'FFNet_create', *a, lin, 0), a))
trios = []
for h in ((0, 0), (3, 0), (4, 2)):
    trios.append([caso('CREATE_MULTIPLE__FFNet_createIrisExample', 'FFNet_createIrisExample', [], 'numberOfSelected ()', (), (*h, i), antes=SEM['antes'] + f'\nCreate iris example: {h[0]}, {h[1]}', despues=f'res = selected ({i})') for i in (1, 2, 3)])
CF = 'CONVERT_ONE_AND_ONE_TO_ONE__'
for j, h in enumerate(((0, 0), (5, 0), (2, 3))):
    _, p_, c_ = trios[0]; f_ = caso(CF + 'PatternList_Categories_to_FFNet', 'PatternList_Categories_to_FFNet', [p_, c_], 'To FFNet', h, **SEM); trios.append([f_, p_, c_])
for x, (ni, no, h1, h2) in (*redes, (trios[1][0], (4, 3, 3, 0)), (trios[2][0], (4, 3, 4, 2)), (trios[5][0], (4, 3, 2, 3))):
    I_ = 'QUERY_ONE_FOR_INTEGER__FFNet_get'; caps = [ni, *[k for k in (h1, h2) if k], no]; W = 'FFNet_getNumberOfWeightsToLayer'; U = 'FFNet_getNumberOfUnitsInLayer'
    valor(I_ + 'NumberOfLayers', 'FFNet_getNumberOfLayers', x, 'Get number of layers'); valor(I_ + 'NumberOfOutputs', U, x, 'Get number of outputs', (), ('salida',)); valor(I_ + 'NumberOfInputs', U, x, 'Get number of inputs', (), ('entrada',))
    valor(I_ + 'NumberOfOutputWeights', W, x, 'Get number of output weights', (), ('salida',))
    for c in (1, 2, 3, 9): valor(I_ + 'NumberOfHiddenUnits', U, x, 'Get number of hidden units...', (c,)); valor(I_ + 'NumberOfHiddenWeights', W, x, 'Get number of hidden weights...', (c,))
    for i in (1, 3, 9): caso('QUERY_ONE_FOR_STRING__FFNet_getCategoryOfOutputUnit', 'FFNet_getCategoryOfOutputUnit', x, 'Get category of output unit', (i,), tipo='texto')
    for s_ in ('2', 'virginica', 'versicolor', ''): valor(I_ + 'OutputUnitOfCategory', 'FFNet_getOutputUnitOfCategory', x, 'Get output unit of category...', (s_,))
    for c in range(1, len(caps)):
        for u in (1, caps[c]):
            valor(Q1 + 'FFNet_getBias', 'FFNet_getBias', x, 'Get bias...', (c, u)); cambia('MODIFY_EACH__FFNet_setBias', 'FFNet_setBias', x, 'Set bias', (c, u, 0.123))
            for v in (1, caps[c - 1]): valor(Q1 + 'FFNet_getWeight', 'FFNet_getWeight', x, 'Get weight...', (c, u, v)); cambia('MODIFY_EACH__FFNet_setWeight', 'FFNet_setWeight', x, 'Set weight', (c, u, v, -1.7))
        w = caso('NEW_FFNet_extractWeights', 'FFNet_extractWeights', x, 'Extract weights', (c,)); w = caso('NEW_FFNet_weightsToMatrix', 'FFNet_weightsToMatrix', x, 'Weights to Matrix', (c,))
        for y in (w, matriz01(f'mw{len(filas)}', (caps[c - 1] + 1, caps[c])), 'mx0'): caso(CF + 'FFNet_weightsFromMatrix', 'FFNet_weightsFromMatrix', [x, y], 'Weights from Matrix', (c,))
        cambia('MODIFY_EACH__FFNet_selectBiasesInLayer', 'FFNet_selectBiasesInLayer', x, 'Select biases', (c,), despues=SEM['antes'] + '\nReset: 0.3')
    for c, u, v in ((1, 99, 1), (9, 1, 1), (1, 1, 99)): valor(Q1 + 'FFNet_getBias', 'FFNet_getBias', x, 'Get bias...', (c, u)); cambia('MODIFY_EACH__FFNet_setBias', 'FFNet_setBias', x, 'Set bias', (c, u, 0.5)); cambia('MODIFY_EACH__FFNet_setWeight', 'FFNet_setWeight', x, 'Set weight', (c, u, v, 1.0))
    caso('NEW_FFNet_extractWeights', 'FFNet_extractWeights', x, 'Extract weights', (9,)); caso('NEW_FFNet_weightsToMatrix', 'FFNet_weightsToMatrix', x, 'Weights to Matrix', (9,))
    cambia('MODIFY_EACH__FFNet_selectAllWeights', 'FFNet_selectAllWeights', x, 'Select biases: 1', (), despues='Select all weights\n' + SEM['antes'] + '\nReset: 0.3')
    cambia('MODIFY_EACH__FFNet_reset', 'FFNet_reset', x, 'Reset', (0.7,), **SEM)
    p_ = caso(C1 + 'Matrix_to_PatternList', 'Matrix_to_PatternList', matriz01(f'mp{len(filas)}', (12, ni)), 'To PatternList', (1,)); a_ = caso(C1 + 'Matrix_to_ActivationList', 'Matrix_to_ActivationList', matriz01(f'ma{len(filas)}', (12, no)), 'To ActivationList')
    for c in (1, 2, 3, 9): caso(CF + 'FFNet_PatternList_to_ActivationList', 'FFNet_PatternList_to_ActivationList', [x, p_], 'To ActivationList', (c,))
    for M in ('winner-takes-all', 'stochastic') if x not in [r_[0] for r_ in redes] else (): caso(CF + 'FFNet_PatternList_to_Categories', 'FFNet_PatternList_to_Categories', [x, p_], 'To Categories', (M,), **SEM); caso(CF + 'FFNet_ActivationList_to_Categories', 'FFNet_ActivationList_to_Categories', [x, a_], 'To Categories', (M,), **SEM)
    for C_ in (MSE, MCE):
        for Z, z in (('Total', 'total'), ('Average', 'average')): valor(f'QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL__FFNet_PatternList_ActivationList_get{Z}Costs', f'FFNet_PatternList_ActivationList_getCosts_{z}', [dato(f'fc{len(filas)}', 'FFNet_copia', '@' + x), p_, a_], f'Get {z} costs...', (C_,))
        for e, t in ((1, 1e-7), (30, 1e-7), (200, 1e-3)):
            caso('MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_ActivationList_learn', 'FFNet_PatternList_ActivationList_learnSM', [x, p_, a_], 'Learn', (e, t, C_), tipo='primero')
            caso('MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_ActivationList_learnSlow', 'FFNet_PatternList_ActivationList_learnSD', [x, p_, a_], 'Learn slow', (e, t, 0.1, 0.0, C_), tipo='primero', repite=20)   # Praat parte de memoria sin iniciar: 0 · basura puede no ser 0
for j, (x, p_, c_) in enumerate(trios):
    a_ = caso(CF + 'FFNet_Categories_to_ActivationList', 'FFNet_Categories_to_ActivationList', [x, c_], 'To ActivationList'); caso(C1 + 'ActivationList_to_Matrix', 'ActivationList_to_Matrix', a_, 'To Matrix'); caso(C1 + 'ActivationList_to_PatternList', 'ActivationList_to_PatternList', a_, 'To PatternList'); caso(C1 + 'PatternList_to_Matrix', 'PatternList_to_Matrix', p_, 'To Matrix')
    for M in ('winner-takes-all', 'stochastic'): c2 = caso(CF + 'FFNet_PatternList_to_Categories', 'FFNet_PatternList_to_Categories', [x, p_], 'To Categories', (M,), **SEM); caso(CF + 'FFNet_Categories_to_ActivationList', 'FFNet_Categories_to_ActivationList', [x, c2], 'To ActivationList')
    for C_ in (MSE, MCE):
        for Z, z in (('Total', 'total'), ('Average', 'average')): valor(f'QUERY_ONE_AND_ONE_AND_ONE_FOR_REAL__FFNet_PatternList_Categories_get{Z}Costs', f'FFNet_PatternList_Categories_getCosts_{z}', [dato(f'fc{len(filas)}', 'FFNet_copia', '@' + x), p_, c_], f'Get {z} costs...', (C_,))
        for e, t in ((1, 1e-7), (60, 1e-7)):
            caso('MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_Categories_learn', 'FFNet_PatternList_Categories_learnSM', [x, p_, c_], 'Learn', (e, t, C_), tipo='primero')
            y = caso('MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_Categories_learnSlow', 'FFNet_PatternList_Categories_learnSD', [x, p_, c_], 'Learn slow', (e, t, 0.01, 0.0, C_), tipo='primero', repite=20)
    caso(CF + 'FFNet_PatternList_to_Categories', 'FFNet_PatternList_to_Categories', [y, p_], 'To Categories', ('winner-takes-all',), **SEM)
    pasos = [f'Learn: 20, 1e-7, "{MSE}"', f'Learn: 20, 1e-7, "{MCE}"', f'Learn slow: 9, 1e-7, 0.05, 0.0, "{MSE}"']
    for k in range(4): valor(Q1 + 'FFNet_getMinimum', 'FFNet_getMinimum', [dato(f'fm{j}_{k}', 'FFNet_copia', '@' + x), p_, c_], 'Get minimum', (), (k,), antes='\n'.join(['f_ = selected ("FFNet")', *pasos[:k], 'selectObject: f_']))
caso('CREATE_ONE__PatternList_create', 'PatternList_create', [], 'Create PatternList', ('x', 3, 7), (3, 7)); caso('CREATE_ONE__Categories_create', 'Categories_create', [], 'Create Categories', ('x',), ())
for q in (1, 2, 5): caso(C1 + 'Matrix_to_PatternList', 'Matrix_to_PatternList', 'mx1', 'To PatternList', (q,))
