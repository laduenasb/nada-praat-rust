# gram/OTGrammar.cpp y OTMulti.cpp: aprendizaje; OTGrammar_ex_tongueRoot, OTGrammar_ex_metrics y OTMulti_ex_metrics.
REGLAS = ('Demotion only', 'Symmetric one', 'Symmetric all', 'Symmetric all (skippable)', 'Weighted uncancelled', 'Weighted all', 'EDCD', 'EDCD with vacation', 'Weighted all up, highest down', 'Weighted all up, highest down (2012)', 'Weighted all up, high down', 'Weighted all up, high down (2012)')
def conh(h_, orden, rust, objs, praat_, args, rust_args=None):
    # Con historia, la orden deja elegida la historia, pero no devuelve nada.
    if not h_: return caso(orden, rust, objs, praat_, args, rust_args, tipo='primero', **SEM)
    aa = ', '.join(map(a_praat, args))
    return caso(orden, rust, objs, 'numberOfSelected ()', (), rust_args or args, antes=SEM['antes'] + '\n' + f'{praat_}: {aa}', despues='res = selected ()')
OG, CW, HI_ = 'OTGrammar_', 'CONVERT_EACH_WEAK_TO_ONE__OTGrammar_', 'MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_'
gl = [caso('CREATE_ONE__Create_tongue_root_grammar', OG + 'create_tongueRoot_grammar', [], 'Create tongue-root grammar', (c_, r_), **SEM) for c_ in ('Five', 'Nine') for r_ in ('equal', 'random', 'infant', 'Wolof')]
mets = []
multis = []
for M_, l_ in ((OG, mets), ('OTMulti_', multis)):
    for a in (('equal', 'FtNonfinal', False, False, False, 'Nonfinal', True, False, False), ('foot form high', 'Trochaic', True, True, True, 'MainNonfinal', False, True, False), ('WSP high', 'FtNonfinal', False, True, False, 'HeadNonfinal', True, True, False)):
        l_.append(caso('CREATE_ONE__Create_' + ('' if l_ is mets else 'multi_level_') + 'metrics_grammar', M_ + 'create_metrics', [], 'Create ' + ('' if l_ is mets else 'multi-level ') + 'metrics grammar', a, (a[0], ('FtNonfinal', 'Trochaic').index(a[1]) + 1, *a[2:5], ('Nonfinal', 'MainNonfinal', 'HeadNonfinal').index(a[5]) + 1, *a[6:]), **SEM))
# Con codas, Praat reserva más candidatos de los que hay: OTMulti se detiene siempre y OTGrammar no se puede guardar ni comparar; se miran los tableros de dos y tres sílabas.
for a in (('equal', 'FtNonfinal', True, True, True, 'Nonfinal', True, True, True), ('WSP high', 'Trochaic', False, True, False, 'HeadNonfinal', False, False, True)):
    vuelca = '\n'.join(('gg = Create metrics grammar: ' + ', '.join(map(a_praat, a)), 'nc_ = Get number of constraints', 'w$ = ""', 'for t_ to 36', 'x$ = Get input: t_', 'w$ += x$ + "|"', 'k_ = Get number of candidates: t_', 'for i_ to k_', 'x$ = Get candidate: t_, i_', 'w$ += x$', 'for j_ to nc_', 'y_ = Get number of violations: t_, i_, j_', 'w$ += " " + string$ (y_)', 'endfor', 'w$ += "|"', 'endfor', 'endfor'))
    caso('CREATE_ONE__Create_metrics_grammar', OG + 'create_metrics_texto', [], 'w$', (), (a[0], ('FtNonfinal', 'Trochaic').index(a[1]) + 1, *a[2:5], ('Nonfinal', 'MainNonfinal', 'HeadNonfinal').index(a[5]) + 1, *a[6:]), antes=vuelca, tipo='texto')
nc_ = next(c['n'] for c in casos if c['rust'] == 'OTGrammar_create_NoCoda_grammar'); np_ = next(c['n'] for c in casos if c['rust'] == 'OTGrammar_create_NPA_grammar'); npd = next(c['n'] for c in casos if c['rust'] == 'OTGrammar_create_NPA_distribution')
grs = [(nc_, 'pat', 'pa', 'pat'), (np_, 'an+pa', 'ampa', 'atma'), (gl[1], 'et\\ef', 'ete', '\\ef'), (gl[7], 'at\\sw', '\\swt\\sw', 'it'), (gl[5], 'iti', '\\ict\\ic', 'xx')]
for k, (g, en, sal, par) in enumerate(grs):
    cambia('MODIFY_EACH__OTGrammar_resetAllRankings', OG + 'reset', g, 'Reset all rankings', (12.5,)); cambia('MODIFY_EACH__OTGrammar_resetToRandomRanking', OG + 'resetToRandomRanking', g, 'Reset to random ranking', (10.0, 3.0), **SEM); cambia('MODIFY_EACH__OTGrammar_resetToRandomTotalRanking', OG + 'resetToRandomTotalRanking', g, 'Reset to random total ranking', (100.0, 0.7), **SEM)
    for i in (1, 2, 99):
        cambia('MODIFY_EACH__OTGrammar_setRanking', OG + 'setRanking', g, 'Set ranking', (i, 77.7, 66.6)); cambia('MODIFY_EACH__OTGrammar_setConstraintPlasticity', OG + 'setConstraintPlasticity', g, 'Set constraint plasticity', (i, 0.3)); valor('QUERY_ONE_FOR_REAL__OTGrammar_getRankingValue', OG + 'checkConstraintNumber', g, 'Get ranking value...', (i,))
        for j in (1, 77): caso('QUERY_ONE_FOR_STRING__OTGrammar_getCandidate', OG + 'checkTableauAndCandidateNumber', g, 'Get candidate', (i, j), tipo='texto')
    for x in ('N\\s{O}C\\s{ODA}', '*[atr / lo]', '*G\\s{ESTURE}', 'nada'): cambia('MODIFY_EACH__OTGrammar_removeConstraint', OG + 'removeConstraint', g, 'Remove constraint', (x,))
    for z in (True, False): cambia('MODIFY_EACH__OTGrammar_removeHarmonicallyBoundedCandidates', OG + 'removeHarmonicallyBoundedCandidates', g, 'Remove harmonically bounded candidates', (z,), **SEM)
    valor('QUERY_ONE_FOR_BOOLEAN__OTGrammar_areAllOutputsDistinguishable', OG + 'areAllOutputsDistinguishable', g, 'Are all outputs distinguishable?'); caso('CONVERT_EACH_TO_ONE_OTGrammar_tabulateEquivalentPairs', OG + 'tabulateEquivalentPairs', g, 'Tabulate equivalent pairs')
    caso(C1 + OG + 'generateInputs', OG + 'generateInputs', g, 'Generate inputs', (40,), **SEM); caso(C1 + OG + 'getInputs', OG + 'getInputs', g, 'Get inputs')
    if k < 3 or k == 4: caso(CW + 'measureTypology', OG + 'measureTypology_WEAK', g, 'Measure typology')
    ss_ = [dato(f'ot_{q_}{k}', 'Strings_de', z) for q_, z in (('e', f'{en}|{en}|{en}'), ('s', f'{sal}|{sal}|{sal}'), ('p', f'{par}|{sal}|{sal}'), ('c', en))]
    for D_ in range(8):
        x = dato(f'ot_{k}_{D_}', OG + 'estrategia', '@' + g, D_, 0.0 if D_ % 2 else 0.01); ru = 2.0 if D_ not in (3, 6) else 0.2
        if D_ in (3, 6): x = dato(f'ot_{k}_{D_}b', OG + 'resetToRandomRanking', '@' + x, 1.0, 0.5)   # exp (100) taparía todo lo demás
        for w in (0.0, ru):
            y = cambia('MODIFY_EACH__OTGrammar_evaluate', OG + 'newDisharmonies', x, 'Evaluate', (w,), **SEM)
            for t in (1, 2):
                valor('QUERY_ONE_FOR_INTEGER__OTGrammar_getWinner', OG + 'getWinner', y, 'Get winner...', (t,), **SEM); valor('QUERY_ONE_FOR_INTEGER__OTGrammar_getNumberOfOptimalCandidates', OG + 'getNumberOfOptimalCandidates', y, 'Get number of optimal candidates...', (t,))
                for i in range(1, 2 if (k, t) == (0, 2) else 3):
                    for q_ in ('Grammatical', 'SinglyGrammatical'): valor(f'QUERY_ONE_FOR_BOOLEAN__OTGrammar_isCandidate{q_}', f'OTGrammar_isCandidate{q_}', y, 'Is candidate ' + ('singly ' if q_[0] == 'S' else '') + 'grammatical...', (t, i))
            for z in (par, sal, 'nada'):
                caso('INFO_ONE__OTGrammar_getInterpretiveParse', OG + 'getInterpretiveParse', y, 'Get interpretive parse', (z,), tipo='informe', **SEM)
                for q_ in ('Grammatical', 'SinglyGrammatical'): valor(f'QUERY_ONE_FOR_BOOLEAN__OTGrammar_isPartialOutput{q_}', f'OTGrammar_isPartialOutput{q_}', y, 'Is partial output ' + ('singly ' if q_[0] == 'S' else '') + 'grammatical...', (z,))
            for q_ in ('Grammatical', 'SinglyGrammatical'):
                for z in ss_[1:3]: valor(f'QUERY_ONE_AND_ONE_FOR_BOOLEAN__OTGrammar_Strings_areAllPartialOutputs{q_}', f'OTGrammar_areAllPartialOutputs{q_}', [y, z], 'Are all partial outputs ' + ('singly ' if q_[0] == 'S' else '') + 'grammatical?')
            for z in (en, 'nada'): caso('QUERY_ONE_WEAK_FOR_STRING__OTGrammar_inputToOutput', OG + 'inputToOutput', x, 'Input to output', (z, w), tipo='texto', **SEM)
            caso(CW + 'inputToOutputs', OG + 'inputToOutputs', x, 'Input to outputs', (17, w, en), **SEM); caso('CONVERT_ONE_WEAK_AND_ONE_TO_ONE__OTGrammar_Strings_inputsToOutputs', OG + 'inputsToOutputs', [x, ss_[0]], 'Inputs to outputs', (w,), **SEM)
        ds = caso(CW + 'to_Distributions', OG + 'to_Distribution', x, 'To output Distributions', (30, ru), **SEM); pd = caso(CW + 'to_PairDistribution', OG + 'to_PairDistribution', x, 'To PairDistribution', (30, ru), **SEM)
        if k == 1: pd = npd
        if D_ == 0: caso('CONVERT_ONE_AND_TWO_TO_ONE__OTGrammar_Stringses_tabulateAllCorrectRankings', OG + 'tabulateAllCorrectRankings', [x, ss_[0], ss_[1]], 'Tabulate all correct rankings')
        if D_ == 1: caso('CONVERT_ONE_AND_TWO_TO_ONE__OTGrammar_Stringses_tabulateAllCorrectRankings', OG + 'tabulateAllCorrectRankings', [x, ss_[0], ss_[1]], 'Tabulate all correct rankings')
        for r, R_ in enumerate(REGLAS):
            b_ = (1.3, 0.1) if (r + D_) % 2 else (0.7, 0.0)
            for z in (sal, 'nada') if r < 2 else (sal,): cambia('MODIFY_EACH_WEAK__OTGrammar_learnOne', OG + 'learnOne', x, 'Learn one', (en, z, ru, R_, *b_, r % 3 > 0), **SEM)
            cambia('MODIFY_EACH_WEAK__OTGrammar_learnOneFromPartialOutput', OG + 'learnOneFromPartialOutput', x, 'Learn one from partial output', (par, ru, R_, *b_, r % 3 > 0, 1 + r % 4), **SEM)
            caso('MODIFY_FIRST_OF_ONE_WEAK_AND_TWO__OTGrammar_Stringses_learn', OG + 'learn', [x, ss_[0], ss_[1]], 'Learn', (ru, R_, *b_, r % 3 > 0, 2), tipo='primero', **SEM)
            caso('MODIFY_FIRST_OF_ONE_WEAK_AND_ONE__OTGrammar_PairDistribution_learn', OG + 'PairDistribution_learn', [x, pd], 'Learn', (ru, R_, 1.0, 20, 0.1, 3, 0.1, True, 1), tipo='primero', **SEM)
            for h_ in (0, 2): conh(h_, HI_ + 'Strings_learnFromPartialOutputs', OG + 'learnFromPartialOutputs', [x, ss_[2 if r % 2 else 1]], 'Learn from partial outputs', (ru, R_, *b_, True, 1 + r % 3, h_))
            if k == 2 and r % 4 == D_ % 4 or k == 1 and r % 2 == D_ % 2:   # en las demás, las salidas de la tabla no están en los candidatos
                dp = dato(f'odp{len(filas)}', 'Distributions_de', '|'.join((par, sal, 'nada')), [3.0, 7.0, 0.0])
                for v_ in ('', '_rrip', '_eip', '_wrip'):
                    for h_ in (0, 15): conh(h_, HI_ + 'Distributions_learnFromPartialOutputs' + v_, OG + 'Distributions_learnFromPartialOutputs' + v_ + ('_historia' if h_ else ''), [x, dp], 'Learn from partial outputs' + (f' ({v_[1:]})' if v_ else ''), (1, ru, R_, 1.0, 40, 0.1, 2, 0.1, True, 1 + r % 2, h_))
        valor('QUERY_ONE_WEAK_AND_ONE_FOR_REAL__OTGrammar_PairDistribution_getFractionCorrect', OG + 'PairDistribution_getFractionCorrect', [x, pd], 'Get fraction correct...', (ru, 60), **SEM); valor('QUERY_ONE_WEAK_AND_ONE_FOR_INTEGER__OTGrammar_PairDistribution_getMinimumNumberCorrect', OG + 'PairDistribution_getMinimumNumberCorrect', [x, pd], 'Get minimum number correct...', (ru, 40), **SEM)
        if k in (1, 2):
            dp = dato(f'odq{k}_{D_}', 'Distributions_de', '|'.join((par, sal, 'nada')), [3.0, 7.0, 0.0])
            for c_ in (1, 2): valor('QUERY_ONE_WEAK_AND_ONE_FOR_REAL__OTGrammar_Distributions_getFractionCorrect', OG + 'Distributions_getFractionCorrect', [x, dp], 'Get fraction correct...', (c_, ru, 60), **SEM)
            if D_ < 2: caso('INFO_ONE_AND_ONE__OTGrammar_Distributions_listObligatoryRankings', OG + 'Distributions_listObligatoryRankings', [x, dp], 'List obligatory rankings', (1,), tipo='informe', **SEM)
    for w in (0.0, 5.0):   # con jerarquías fijas, Praat prueba también las contrarias y no acaba nunca; con todos los ganadores de una jerarquía, el conjunto se puede aprender
        pp_ = dato(f'opp{k}_{w}', OG + 'to_PairDistribution', '@' + dato(f'opg{k}_{w}', OG + 'resetToRandomTotalRanking', '@' + g, 100.0, 5.0), 1, w)
        if k < 3: caso('INFO_ONE_AND_ONE__OTGrammar_PairDistribution_listObligatoryRankings', OG + 'PairDistribution_listObligatoryRankings', [g, pp_], 'List obligatory rankings', tipo='informe', **SEM)
for k, g in enumerate(mets):
    en, sal = (('|L H|', '[L1 H]'))
    caso(CW + 'inputToOutputs', OG + 'inputToOutputs', g, 'Input to outputs', (5, 2.0, en), **SEM)
    if k < 2: cambia('MODIFY_EACH_WEAK__OTGrammar_learnOneFromPartialOutput', OG + 'learnOneFromPartialOutput', g, 'Learn one from partial output', (sal, 2.0, 'EDCD', 1.0, 0.0, True, 5), **SEM)
for k, g in enumerate(multis):
    f1, f2 = ('|L H|', '[L1 H]')
    ss_ = dato(f'om_s{k}', 'Strings_de', f'{f1}|{f1}|{f1}')
    for D_ in range(8):
        x = dato(f'om_{k}_{D_}', 'OTMulti_estrategia', '@' + g, D_, 0.0 if D_ % 2 else 0.01) if k == 1 or D_ < 1 else dato(f'om_{k}_{D_}', 'OTMulti_estrategia', '@multi1', D_, 0.0 if D_ % 2 else 0.01)
        if x[3] != str(k) or k != 1 and D_ >= 1: a_, b_ = 'a', 'b'
        else: a_, b_ = f1, f2
        pd = dato(f'om_p{k}_{D_}', 'PairDistribution_de', a_, b_)
        ru = 2.0 if D_ not in (3, 6) else 0.05
        if k == 0 or D_ == 0: caso('CONVERT_ONE_WEAK_AND_ONE_TO_ONE__OTMulti_Strings_generateOptimalForms', 'OTMulti_Strings_generateOptimalForms', [x, ss_ if a_ == f1 else dato(f'om_t{k}_{D_}', 'Strings_de', 'a|b|c|d')], '=Get outputs...', (ru,), **SEM)
        for r, R_ in enumerate(REGLAS):
            if k == 1 and r % 3 != D_ % 3: continue
            for d_ in ('forward', 'backward', 'bidirectionally') if k == 0 else ('bidirectionally',):
                dd = ('forward', 'backward', 'bidirectionally').index(d_) + 1
                cambia('MODIFY_EACH_WEAK__OTMulti_learnOne', 'OTMulti_learnOne', x, 'Learn one', (a_, b_, R_, d_, 0.7, 0.1 * (r % 2)), (a_, b_, R_, dd, 0.7, 0.1 * (r % 2)), **SEM)
                for h_ in (0, 3): conh(h_, 'MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTMulti_PairDistribution_learn', 'OTMulti_PairDistribution_learn', [x, pd], 'Learn', (ru, R_, d_, 1.0, 6, 0.1, 2, 0.1, h_), (ru, R_, dd, 1.0, 6, 0.1, 2, 0.1, h_))
# Pesos positivos: programación lineal (GLPK)
# la orden no reordena la jerarquía; «Evaluate: 0», sí, y es lo que hace Rust al leer el objeto
fp = lambda x, pd, a: caso('MODIFY_FIRST_OF_ONE_AND_ONE__OTGrammar_PairDistribution_findPositiveWeights', OG + 'PairDistribution_findPositiveWeights', [x, pd], 'Find positive weights', a, tipo='primero', despues='selectObject: res\nEvaluate: 0')
gs_ = [z[0] for z in grs]
# las gramáticas métricas enteras dan 15000 restricciones y Praat tarda un cuarto de minuto con cada una: se recortan
for k, g in enumerate(gs_ + [dato(f'olm{i}_{t}', OG + 'recorta', '@' + m_, t) for t in (3, 9, 13) for i, m_ in enumerate(mets)]):
    for D_ in (1, 2, 3, 5):
        for v_ in range(3 if k < len(gs_) else 6):
            x = dato(f'olp{k}_{D_}_{v_}', OG + 'estrategia', '@' + g, D_, 0.0)
            y = dato(f'olq{k}_{D_}_{v_}', OG + 'resetToRandomRanking', '@' + x, *((1.0, 0.5) if D_ == 3 else (10.0, 1.0 + v_)))
            fp(x, dato(f'olr{k}_{D_}_{v_}', OG + 'to_PairDistribution', '@' + y, 1, 0.0), [(1.0, 1.0), (0.5, 3.0), (1e-3, 0.1)][(v_ + D_) % 3])
    nada_ = dato(f'olz{k}', 'PairDistribution_de', 'nada', 'nada')
    for z in (x, g): fp(z, nada_, (1.0, 1.0))
