# gram/: Net, NoulliGrid, CubeGrid, Network
ME = 'MODIFY_EACH__'; MF = 'MODIFY_FIRST_OF_ONE_AND_ONE__'
for ns, bi in (((4, 6), False), ((5, 3), True), ((4, 7, 3), False), ((3, 5, 4, 2), True), ((4,), True), ((40, 25, 9), False)):
    x = caso('CREATE_ONE__CreateNetAsDeepBeliefNetwork', 'Net_createAsDeepBeliefNet', [], 'Create Net as deep belief network', ('x', ns, bi), (ns, bi))
    if len(ns) < 2: continue
    p_ = caso(C1 + 'Matrix_to_PatternList', 'Matrix_to_PatternList', matriz01(f'np{len(filas)}', (15, ns[0])), 'To PatternList', (1,)); q_ = caso(C1 + 'Matrix_to_PatternList', 'Matrix_to_PatternList', matriz01(f'np{len(filas)}', (15, ns[-1])), 'To PatternList', (1,))
    y = caso(MF + 'Net_PatternList_learn', 'Net_PatternList_learn', [x, p_], 'Learn', (0.1,), tipo='primero', **SEM)
    z = caso(MF + 'Net_PatternList_learnByLayer', 'Net_PatternList_learnByLayer', [y, p_], 'Learn by layer', (0.03,), tipo='primero', **SEM)
    if len(ns) > 2: w = caso(MF + 'Net_PatternList_learn_twoPhases', 'Net_PatternList_learn_twoPhases', [z, p_], 'Learn (two phases)', (0.05,), tipo='primero', **SEM)
    else: w = y
    for r in (1, 9): z = caso(MF + 'Net_PatternList_applyToInput', 'Net_PatternList_applyToInput', [z, p_], 'Apply to input', (r,), tipo='primero'); z = caso(MF + 'Net_PatternList_applyToOutput', 'Net_PatternList_applyToOutput', [z, q_], 'Apply to output', (r,), tipo='primero')
    caso(MF + 'Net_PatternList_applyToInput', 'Net_PatternList_applyToInput', [z, trios[0][1]] if ns[0] != 4 else [z, q_], 'Apply to input', (1,), tipo='primero'); caso(MF + 'Net_PatternList_applyToOutput', 'Net_PatternList_applyToOutput', [z, p_], 'Apply to output', (1,), tipo='primero'); caso(MF + 'Net_PatternList_learn', 'Net_PatternList_learn', [z, q_], 'Learn', (0.1,), tipo='primero')
    for v in (z, w):
        for M in ('deterministic', 'stochastic'):
            u = cambia(ME + 'Net_spreadUp', 'Net_spreadUp', v, 'Spread up', (M,), **SEM); u = cambia(ME + 'Net_spreadDown', 'Net_spreadDown', u, 'Spread down', (M,), **SEM)
            caso('CONVERT_ONE_AND_ONE_TO_ONE__Net_PatternList_to_ActivationList', 'Net_PatternList_to_ActivationList', [v, p_], '=To ActivationList', (M,), **SEM)
            u = cambia(ME + 'Net_spreadDown_reconstruction', 'Net_spreadDown_reconstruction', u, 'Spread down (reconstruction)'); u = cambia(ME + 'Net_spreadUp_reconstruction', 'Net_spreadUp_reconstruction', u, 'Spread up (reconstruction)')
            u = cambia(ME + 'Net_sampleInput', 'Net_sampleInput', u, 'Sample input', **SEM); u = cambia(ME + 'Net_sampleOutput', 'Net_sampleOutput', u, 'Sample output', **SEM); u = cambia(ME + 'Net_update', 'Net_update', u, 'Update', (0.02,))
            for E_ in ('InputActivities', 'OutputActivities', 'InputReconstruction', 'OutputReconstruction'): caso(C1 + 'Net_extract' + E_, 'Net_extract' + E_, u, 'Extract ' + re.sub('([A-Z])', r' \1', E_).strip().lower())
            for c in (1, 2, 4):
                for E_ in ('InputBiases', 'OutputBiases', 'Weights'): caso(C1 + 'Net_extract' + E_, 'Net_extract' + E_, u, 'Extract ' + re.sub('([A-Z])', r' \1', E_).strip().lower(), (c,))
                if c < len(ns): caso('QUERY_ONE_FOR_MATRIX__Net_getWeights', 'Net_getWeights', u, 'Get weights', (c,), tipo='tabla')
for G, g, op_, t in (('NoulliGrid_getAverageProbabilities', dato('ng', 'NoulliGrid_prueba'), 'NoulliGrid_getAverageProbabilities', 'Get average probabilities'), ('CubeGrid_getAverage', dato('cg', 'CubeGrid_prueba'), 'CubeGrid_getAverages', 'Get average')):
    for r in ((1, 0, 10), (2, 0.5, 1.9), (1, 3.7, 4.2), (3, 0, 1), (2, 4, 5)): lista('QUERY_ONE_FOR_REAL_VECTOR__' + G, op_, g, t, r)
N_ = [caso('CREATE_ONE__Create_empty_Network', 'Network_create', [], 'Create empty Network', ('x', 0.01, 'linear', 0, 1, 1, 0.1, -1, 1, 0, 0, 10, 0, 7), (0.01, 'linear', 0, 1, 1, 0.1, -1, 1, 0, 0, 10, 0, 7))]
for i, R_ in enumerate(('sigmoid', 'linear', 'top-sigmoid')):
    for cl in (False, True):
        a = (0.03, R_, -0.2 * i, 1.3, 0.7 + i / 7, 0.1, -0.9, 1, 0.01 * i, 3 + i, 4, cl, -0.1, 0.6)
        N_ += [caso('CREATE_ONE__Create_rectangular_Network', 'Network_create_rectangle', [], 'Create rectangular Network', a, **SEM), caso('CREATE_ONE__Create_rectangular_Network_vertical', 'Network_create_rectangle_vertical', [], 'Create rectangular Network (vertical)', a, **SEM)]
N_ += [caso('CREATE_ONE__Create_rectangular_Network', 'Network_create_rectangle', [], 'Create rectangular Network', (0.01, 'linear', 0, 1, 1, 0.1, -1, 1, 0, f_, c_, True, -0.1, 0.1), **SEM) for f_, c_ in ((1, 1), (1, 6), (5, 1))]
for x in N_:
    y = x
    for op_, t, args in (('addNode', 'Add node', (2.3, 4.1, 0.37, False)), ('addNode', 'Add node', (1.3, 0.1, -0.7, True)), ('addConnection', 'Add connection', (1, 2, 0.45, 0.8)), ('addConnection', 'Add connection', (2, 1, -0.3, 1.0)), ('setActivity', 'Set activity', (1, 0.61)), ('setClamping', 'Set clamping', (2, True)),
                         ('spreadActivities', 'Spread activities', (3,)), ('setShunting', 'Set shunting', (0.4,)), ('setActivity', 'Set activity', (1, 0.7)), ('formula_activities', 'Formula (activities)', (1, 0, 'col * 2 + 1 / ncol')), ('spreadActivities', 'Spread activities', (20,)), ('setInstar', 'Set instar', (0.3,)), ('setOutstar', 'Set outstar', (0.17,)),
                         ('updateWeights', 'Update weights', ()), ('normalizeActivities', 'Normalize activities', (1, 0)), ('setWeightLeak', 'Set weight leak', (0.05,)), ('updateWeights', 'Update weights', ()), ('normalizeWeights', 'Normalize weights', (1, 0, 1, 10, 1.7)), ('setWeight', 'Set weight', (1, 0.77)), ('zeroActivities', 'Zero activities', (2, 2)), ('spreadActivities', 'Spread activities', (5,))):
        y = cambia('MODIFY_EACH_WEAK__Network_formula_activities' if op_[0] == 'f' else ME + 'Network_' + op_, 'Network_' + op_, y, t, args)
        valor(Q1 + 'Network_getActivity', 'Network_getActivity', y, 'Get activity...', (1,))
    for v in (x, y):
        for op_, t, args in (('setActivityLeak', 'Set activity leak', (0.3,)), ('setActivityClippingRule', 'Set activity clipping rule', ('sigmoid',)), ('setActivity', 'Set activity', (99, 1)), ('setClamping', 'Set clamping', (99, False)), ('setWeight', 'Set weight', (999, 1)), ('zeroActivities', 'Zero activities', (2, 99)), ('normalizeActivities', 'Normalize activities', (3, 2)), ('normalizeWeights', 'Normalize weights', (2, 3, 2, 3, 0.5))): cambia(ME + 'Network_' + op_, 'Network_' + op_, v, t, args)
        for i in (1, 2, 99): valor(Q1 + 'Network_getActivity', 'Network_getActivity', v, 'Get activity...', (i,)); valor(Q1 + 'Network_getWeight', 'Network_getWeight', v, 'Get weight...', (i,))
        for r in ((1, 2), (2, 1), (1, 99), (2, 2)): lista('QUERY_ONE_FOR_REAL_VECTOR__Network_getActivities', 'Network_getActivities', v, 'Get activities', r)
        for r in ((1, 1000, True, False, False, 6, False, True, False, 6), (2, 5, True, True, True, 3, True, True, True, 12), (5, 2, False, True, False, 0, False, False, True, 0)): caso(C1 + 'Network_nodes_downto_Table', 'Network_nodes_downto_Table', v, 'Nodes down to table', r)
