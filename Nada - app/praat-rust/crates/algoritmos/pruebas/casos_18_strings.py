# SPDX-License-Identifier: GPL-3.0-or-later
# Strings_extensions.cpp. Los cinco objetos de casos_8 incluyen repetidos y texto vacio.
for j in range(5):
    st = f'st{j}'
    for sort in ('None', 'Alphabetical', 'Number-aware'):
        perm = caso('CONVERT_EACH_TO_ONE__Strings_to_Permutation', 'Strings_to_Permutation', st, 'To Permutation', (sort,))
        caso('CONVERT_ONE_AND_ONE_TO_ONE__Strings_Permutation_permuteStrings', 'Strings_Permutation_permuteStrings', [st, perm], 'Permute strings')
caso('CONVERT_ONE_AND_ONE_TO_ONE__Strings_Permutation_permuteStrings', 'Strings_Permutation_permuteStrings', ['st1', perm], 'Permute strings')
