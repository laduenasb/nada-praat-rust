# SPDX-License-Identifier: GPL-3.0-or-later
# gram/OTGrammar_ex_NoCoda.cpp, OTGrammar_ex_NPA.cpp y OTGrammar.cpp
caso('CREATE_ONE__Create_NPA_distribution', 'OTGrammar_create_NPA_distribution', [], 'Create place assimilation distribution')
for ex, title in (('NoCoda', 'NoCoda'), ('NPA', 'place assimilation')):
    grammar = caso(f'CREATE_ONE__Create_{ex}_grammar', f'OTGrammar_create_{ex}_grammar', [], f'Create {title} grammar')
    for noise in (0, 2, 1000):
        g_ = cambia('MODIFY_EACH__OTGrammar_evaluate', 'OTGrammar_newDisharmonies', grammar, 'Evaluate', (noise,), **sem)
        for tab in (1, 2):
            for name_, what in (('getWinner', 'Get winner'), ('getNumberOfOptimalCandidates', 'Get number of optimal candidates')):
                valor('QUERY_ONE_FOR_INTEGER__OTGrammar_' + name_, 'OTGrammar_' + name_, g_, what + '...', (tab,), **sem)
            for candidate in range(1, 2 if tab == 2 and ex == 'NoCoda' else 3):
                for name_, what in (('isCandidateGrammatical', 'Is candidate grammatical'), ('isCandidateSinglyGrammatical', 'Is candidate singly grammatical')):
                    valor('QUERY_ONE_FOR_BOOLEAN__OTGrammar_' + name_, 'OTGrammar_' + name_, g_, what + '...', (tab, candidate))
                valor('QUERY_ONE_FOR_INTEGER__OTGrammar_compareCandidates', 'OTGrammar_compareCandidates', g_, 'Compare candidates...', (tab, candidate, 1, 2))
