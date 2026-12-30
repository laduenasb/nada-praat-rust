# dwsys/: Permutation. Las órdenes al azar se comparan con la misma semilla.
sem = dict(antes='random_initializeWithSeedUnsafelyButPredictably (5)')
E1, MP = 'QUERY_ONE_FOR_INTEGER__', 'MODIFY_Permutation_'
ps = [caso('CREATE_ONE__Permutation_create', 'Permutation_create', [], 'Create Permutation', ('p', k, i), (k, i), **sem) for k, i in ((12, False), (24, False), (1, True), (12, True), (60, False), (12, False))]
ps.append(caso('CREATE_ONE__Permutation_createSimplePermutation', 'Permutation_createSimplePermutation', [], 'Create simple Permutation', ('p', [3, 1, 2, 5, 4]), ([3, 1, 2, 5, 4],)))
for mal in ([3, 1, 1], [2, 3], [1, 2, 7]): caso('CREATE_ONE__Permutation_createSimplePermutation', 'Permutation_createSimplePermutation', [], 'Create simple Permutation', ('p', mal), (mal,))
for k, p in enumerate(ps):
    valor(E1 + 'Permutation_getNumberOfElements', 'Permutation_getNumberOfElements', p, 'Get number of elements'); valor(E1 + 'Permutation_getNumberOfInversions', 'Permutation_getNumberOfInversions', p, 'Get number of inversions')
    for i in (1, 3, 70): valor(E1 + 'Permutation_getValueAtIndex', 'Permutation_getValueAtIndex', p, 'Get value...', (i,)); valor(E1 + 'Permutation_getIndexAtValue', 'Permutation_getIndexAtValue', p, 'Get index...', (i,))
    lista('QUERY_ONE_FOR_REAL_VECTOR__Permutation_listValues', 'Permutation_listValues', p, 'List values')
    if k not in (2, 3):
        lista('QUERY_ONE_FOR_MATRIX__Permutation_listAllInversions', 'Permutation_getAllInversions', p, 'List all inversions', tipo='tabla'); lista('QUERY_ONE_FOR_MATRIX__Permutation_listRandomInversions', 'Permutation_getRandomInversions', p, 'List random inversions...', (7,), tipo='tabla', **sem)
    for a in ((4, 1), (5, 3)): cambia(MP + 'tableJump', 'Permutation_tableJump_inline', p, 'Jump', a)
    cambia(MP + 'sort', 'Permutation_sort', p, 'Sort')
    for a in ((1, 5, 2), (2, 3, 1)): cambia(MP + 'swapBlocks', 'Permutation_swapBlocks', p, 'Swap blocks', a)
    for a in ((1, 5), (2, 3)): cambia(MP + 'swapPositions', 'Permutation_swapPositions', p, 'Swap positions', a); cambia(MP + 'swapNumbers', 'Permutation_swapNumbers', p, 'Swap numbers', a)
    cambia('MODIFY_Permutations_next', 'Permutation_next_inplace', p, 'Next'); cambia('MODIFY_Permutations_previous', 'Permutation_previous_inplace', p, 'Previous')
    for r in ((0, 0), (2, 5)):
        cambia(MP + 'swapOneFromRange', 'Permutation_swapOneFromRange', p, 'Swap one from range', (*r, 1, True), **sem); cambia('MODIFY__Permutation_permuteRandomlyInplace', 'Permutation_permuteRandomly_inplace', p, 'Permute randomly (in-place)', r, **sem)
        caso(C1 + 'Permutation_permuteRandomly', 'Permutation_permuteRandomly', p, 'Permute randomly', r, **sem); caso(C1 + 'Permutation_reverse', 'Permutation_reverse', p, 'Reverse', r)
        for t in (1, 3, -2, 15): caso(C1 + 'Permutation_rotate', 'Permutation_rotate', p, 'Rotate', (*r, t))
        for w, b, z in ((True, 2, False), (False, 2, False), (True, 3, False)): caso(C1 + 'Permutation_permuteBlocksRandomly', 'Permutation_permuteBlocksRandomly', p, 'Permute randomly (blocks)', (*r, b, w, z), **sem)
        for b, d in ((3, 0), (2, 1), (4, 1), (6, 2)): caso(C1 + 'Permutation_interleave', 'Permutation_interleave', p, 'Interleave', (*r, b, d))
    caso(C1 + 'Permutation_invert', 'Permutation_invert', p, 'Invert')
caso('COMBINE_ALL_TO_ONE__Permutations_multiply', 'Permutations_multiply', [ps[0], ps[5]], 'Multiply'); caso('COMBINE_ALL_TO_ONE__Permutations_multiply', 'Permutations_multiply', [ps[0], ps[3], ps[5]], 'Multiply'); caso('COMBINE_ALL_TO_ONE__Permutations_multiply', 'Permutations_multiply', [ps[0], ps[1]], 'Multiply')
pa, pb = dato('pa', 'Permutation_createSimplePermutation', [4, 2, 9, 1, 3, 8, 7, 5, 6]), dato('pb', 'Permutation_createSimplePermutation', [2, 4, 1, 3])
for i in (2, 6, 7): caso('CONVERT_TWO_TO_ONE__Permutation_permutePartByOther', 'Permutation_permutePartByOther', [pa, pb], 'Permute part', (i,))
