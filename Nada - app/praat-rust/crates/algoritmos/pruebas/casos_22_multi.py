# SPDX-License-Identifier: GPL-3.0-or-later
# gram/OTMulti.cpp
for strategy in range(8):
    multi = dato(f'multi{strategy}', 'OTMulti_de', strategy)
    for name_ in ('Z', 'A', 'X', 'x'):
        valor('QUERY_ONE_FOR_INTEGER__OTMulti_getConstraintIndexFromName', 'OTMulti_getConstraintIndexFromName', multi, 'Get constraint number...', (name_,))
    for op_, ru_, title, params in (
        ('evaluate', 'newDisharmonies', 'Evaluate', (3.5,)),
        ('resetAllRankings', 'reset', 'Reset all rankings', (-3.5,)),
        ('removeConstraint', 'removeConstraint', 'Remove constraint', ('X',)),
        ('removeConstraint', 'removeConstraint', 'Remove constraint', ('missing',)),
        ('setRanking', 'setRanking', 'Set ranking', (2, 3, -0.5)),
        ('setRanking', 'setRanking', 'Set ranking', (4, 3, -0.5)),
        ('setConstraintPlasticity', 'setConstraintPlasticity', 'Set constraint plasticity', (3, -1))):
        cambia('MODIFY_EACH__OTMulti_' + op_, 'OTMulti_' + ru_, multi, title, params, **sem)
    for pair_ in (('', ''), ('a', ''), ('c', 'd'), ('b', '')):
        valor('QUERY_ONE_FOR_INTEGER__OTMulti_getWinner', 'OTMulti_getWinner', multi, 'Get winner...', pair_, **sem)
        for noise_ in (0, 4):
            caso('QUERY_ONE_WEAK_FOR_STRING__OTMulti_generateOptimalForm', 'OTMulti_generateOptimalForm', multi, 'Get output', (*pair_, noise_), tipo='texto', **sem)
            caso('CONVERT_EACH_WEAK_TO_ONE__OTMulti_generateOptimalForms', 'OTMulti_generateOptimalForms', multi, 'Get outputs', (*pair_, 12, noise_), **sem)
            caso('CONVERT_EACH_WEAK_TO_ONE__OTMulti_to_Distribution', 'OTMulti_to_Distribution', multi, 'To output Distribution', (*pair_, 85, noise_), **sem)
