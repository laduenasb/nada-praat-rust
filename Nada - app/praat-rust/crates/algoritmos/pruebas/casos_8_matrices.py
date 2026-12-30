# dwsys/: Eigen, SVD, GSVD, NMF, Index, y las órdenes de dwtools/ que los usan.
import random as _r
_g = _r.Random(8); sem = dict(antes='random_initializeWithSeedUnsafelyButPredictably (5)')
Q1, QI, QV = 'QUERY_ONE_FOR_REAL__', 'QUERY_ONE_FOR_INTEGER__', 'QUERY_ONE_FOR_REAL_VECTOR__'
def cel(r, c, f=lambda i, j: _g.gauss(0, 1)): return [[f(i, j) for j in range(c)] for i in range(r)]
def matriz(nombre, m): return dato(nombre, 'Matrix_de', len(m), len(m[0]), [x for f in m for x in f])
def tabla(nombre, m, filas_=None, cols=None): return dato(nombre, 'TableOfReal_de', len(m), len(m[0]), [x for f in m for x in f], ' '.join(filas_ or [f'f{i % 3}' for i in range(len(m))]), ' '.join(cols or [f'c{j + 1}' for j in range(len(m[0]))]))
def sim(n):
    a = cel(n, n); return [[a[i][j] + a[j][i] for j in range(n)] for i in range(n)]
def tri(n):
    a = sim(n); return [[a[i][j] if abs(i - j) < 2 else 0.0 for j in range(n)] for i in range(n)]
eig = []
for n_ in (1, 2, 3, 5, 12, 35, 60):
    for nom, m in (('sim', sim(n_)), ('tri', tri(n_)), ('gen', cel(n_, n_)), ('pos', [[1.0 / (i + j + 1) for j in range(n_)] for i in range(n_)])):
        x = matriz(f'm{nom}{n_}', m)
        if nom in ('sim', 'pos'):
            e = caso(C1 + 'Matrix_to_Eigen', 'Matrix_to_Eigen', x, 'To Eigen'); eig.append((e, x, n_))
            caso(C1 + 'Matrix_to_Eigen_special', 'Matrix_to_Eigen_special', x, 'To Eigen (special)', ('symmetric', 0, True))
        if nom == 'tri':
            for k, asc in ((0, False), (0, True), ((n_ + 1) // 2, False), ((n_ + 1) // 2, True)): eig.append((caso(C1 + 'Matrix_to_Eigen_special', 'Matrix_to_Eigen_special', x, 'To Eigen (special)', ('symmetric tridiagonal', k, asc)), x, n_))
        if nom == 'gen': eig.append((caso(C1 + 'Matrix_to_Eigen_special', 'Matrix_to_Eigen_special', x, 'To Eigen (special)', ('general', 0, False)), x, n_)); caso(C1 + 'Matrix_to_Eigen', 'Matrix_to_Eigen', x, 'To Eigen')
        y = caso(C1 + 'Matrix_to_SVD', 'Matrix_to_SVD', x, 'To SVD')
caso(C1 + 'Matrix_to_Eigen_special', 'Matrix_to_Eigen_special', 'msim5', 'To Eigen (special)', ('symmetric', 3, False))
for e, x, n_ in eig:
    for t in ('Number of eigenvalues', 'Number of eigenvectors'): f = 'Eigen_get' + t.title().replace(' ', '').replace('NumberOf', 'NumberOf'); f = 'Eigen_getNumberOfEigenvalues' if 'values' in t else 'Eigen_getNumberOfEigenvectors'; valor(QI + f, f, e, 'Get n' + t[1:])
    valor(QI + 'Eigen_getEigenvectorDimension', 'Eigen_getDimensionOfComponents', e, 'Get eigenvector dimension'); valor('QUERY_ONE_FOR_BOOLEAN__Eigen_areAllEigenvaluesReal', 'Eigen_areAllEigenvaluesReal', e, 'Are all eigenvalues real?')
    lista(QV + 'Eigen_listEigenvalues', 'Eigen_listEigenvalues', e, 'List eigenvalues'); lista(QV + 'Eigen_listEigenvalues_imag', 'Eigen_listEigenvalues_imag', e, 'List eigenvalues (imag)')
    for i in (1, 2):
        valor(Q1 + 'Eigen_getEigenvalue', 'Eigen_getEigenvalue', e, 'Get eigenvalue...', (i,)); valor(Q1 + 'Eigen_getEigenvectorElement', 'Eigen_getEigenvectorElement', e, 'Get eigenvector element...', (i, 1)); lista(QV + 'Eigen_getEigenvector', 'Eigen_getEigenvector', e, 'Get eigenvector...', (i,)); lista(QV + 'Eigen_getEigenvector_imag', 'Eigen_getEigenvector_imag', e, 'Get eigenvector (imag)...', (i,))
    for r in ((1, 0), (2, 2), (1, 3), (0, 1)): valor(Q1 + 'Eigen_getSumOfEigenvalues', 'Eigen_getSumOfEigenvalues', e, 'Get sum of eigenvalues...', r)
    for z in (True, False): cambia('MODIFY__Eigen_sort', 'Eigen_sort_special', e, 'Sort', (z,))
    cambia('MODIFY__Eigen_invertEigenvector', 'Eigen_invertEigenvector', e, 'Invert eigenvector', (1,))
svds = []
for k, (r, c) in enumerate(((4, 4), (7, 3), (3, 7), (1, 5), (5, 1), (40, 12), (12, 40), (60, 60))):
    m = cel(r, c)
    if k == 5:
        for f in m: f[3] = f[1] + f[2]   # sin rango completo
    x = tabla(f'ts{k}', m); s_ = caso(C1 + 'TableOfReal_to_SVD', 'TableOfReal_to_SVD', x, 'To SVD'); svds.append((s_, r, c))
for s_, r, c in svds:
    valor(QI + 'SVD_getNumberOfRows', 'SVD_getNumberOfRows', s_, 'Get number of rows'); valor(QI + 'SVD_getNumberOfColumns', 'SVD_getNumberOfColumns', s_, 'Get number of columns')
    valor(Q1 + 'SVD_getRank', 'SVD_getRank', s_, 'Get rank'); valor(Q1 + 'SVD_getConditionNumber', 'SVD_getConditionNumber', s_, 'Get condition number'); valor(Q1 + 'SVD_getSingularValue', 'SVD_getSingularValue', s_, 'Get singular value...', (min(r, c),))
    for p_ in ((1, 0), (1, 1), (min(r, c), 0)):
        for q in ('', 'AsFractionOfTotal'): valor(Q1 + 'SVD_getSumOfSingularValues' + q, 'SVD_getSumOfSingularValues' + q, s_, 'Get sum of singular values' + (' (fraction)' if q else '') + '...', p_)
        caso(C1 + 'SVD_to_Matrix', 'SVD_to_Matrix', s_, 'To Matrix', p_); caso(C1 + 'SVD_to_TableOfReal', 'SVD_to_TableOfReal', s_, 'To TableOfReal', p_)
    for f in (0.3, 0.95, 1.0): valor(QI + 'SVD_getMinimumNumberOfSingularValues', 'SVD_getMinimumNumberOfSingularValues', s_, 'Get minimum number of singular values...', (f,))
    for f in (0.5, 2.0): valor(Q1 + 'SVD_getShrinkageParameter', 'SVD_getShrinkageParameter', s_, 'Get shrinkage parameter...', (f,)); valor(Q1 + 'SVD_getEffectiveDegreesOfFreedom', 'SVD_getEffectiveDegreesOfFreedom', s_, 'Get effective degrees of freedom...', (f,))
    for q, t in (('LeftSingularVectors', 'left singular vectors'), ('RightSingularVectors', 'right singular vectors'), ('SingularValues', 'singular values')): caso(C1 + 'SVD_extract' + q, 'SVD_extract' + q, s_, 'Extract ' + t)
for k, (r1, r2, c) in enumerate(((5, 6, 3), (12, 9, 5), (30, 40, 11), (4, 4, 4), (3, 9, 2), (50, 50, 35))):
    x, y = tabla(f'g{k}', cel(r1, c)), tabla(f'h{k}', cel(r2, c))
    caso('CONVERT_TWO_TO_ONE__TablesOfReal_to_Eigen_gsvd', 'TablesOfReal_to_Eigen_gsvd', [x, y], 'To Eigen (gsvd)')
for k, (r, c) in enumerate(((6, 4), (12, 5), (9, 9), (30, 20))):
    x = matriz(f'nm{k}', cel(r, c, lambda i, j: round(abs(_g.gauss(0, 1)) + 0.01, 3)))
    for ini in ('RandomUniform', 'SVDAbsNegatives'):
        for t, u, its in (('mu', 'm.u.', (3, 60)), ('als', 'ALS', (2, 15)), ('is', 'IS', (2, 15))):
            for v_ in its:
                z = caso(C1 + 'Matrix_to_NMF_' + t, 'Matrix_to_NMF_' + t, x, f'To NMF ({u})', (2 + k % 2, v_, 1e-9, 1e-9, ini, False), **sem)
            valor('QUERY_ONE_AND_ONE_FOR_REAL__NMF_Matrix_getEuclideanDistance', 'NMF_getEuclideanDistance', [z, x], 'Get Euclidean distance'); valor('QUERY_ONE_AND_ONE_FOR_REAL__NMF_Matrix_getItakuraSaitoDivergence', 'NMF_getItakuraSaitoDivergence', [z, x], 'Get Itakura-Saito distance')
            caso(C1 + 'NMF_to_Matrix', 'NMF_to_Matrix', z, 'To Matrix')
            for t2, u2 in (('mu', 'm.u.'), ('als', 'ALS'), ('is', 'IS')): caso('MODIFY_FIRST_OF_ONE_AND_ONE__NMF_Matrix_improveFactorization_' + t2, 'NMF_improveFactorization_' + t2, [z, x], f'Improve factorization ({u2})', (3, 1e-9, 1e-9, False), tipo='primero')
for k, t in enumerate(('a|b|a|c|b|a', 'x', 'a10|a2|a1|a10|b|a2|A|ñ|z|ñ', '10|9|1|10|100|9|9', 'uno dos|tres|uno dos|')):
    x = dato(f'st{k}', 'Strings_de', t); num = len(t.split('|'))
    caso(C1 + 'Strings_to_Categories', 'Strings_to_Categories', x, 'To Categories')
    for so in ('None', 'Alphabetical', 'Number-aware'):
        i_ = caso(C1 + 'Strings_to_StringsIndex', 'Strings_to_StringsIndex', x, 'To StringsIndex', (so,))
        valor(QI + 'Index_getNumberOfClasses', 'StringsIndex_getNumberOfClasses', i_, 'Get number of classes'); lista('QUERY_ONE_FOR_STRING_ARRAY__StringsIndex_listAllClasses', 'StringsIndex_listAllClasses', i_, 'List all classes', tipo='textos')
        for j in (1, 3): lista('QUERY_ONE_FOR_STRING__StringsIndex_getClassLabelFromClassIndex', 'StringsIndex_getClassLabelFromClassIndex', i_, 'Get class label...', (j,), tipo='texto'); lista('QUERY_ONE_FOR_STRING__StringsIndex_getItemLabelFromItemIndex', 'StringsIndex_getItemLabelFromItemIndex', i_, 'Get item label...', (j,), tipo='texto'); valor(QI + 'StringsIndex_getClassIndexFromItemIndex', 'Index_getClassIndexFromItemIndex', i_, 'Get class index from item index...', (j,)); valor(QI + 'Index_getIndex', 'Index_getClassIndexFromItemIndex', i_, 'Get index...', (j,))
        for w in ('a', 'b', '9', 'zz'): valor(QI + 'StringsIndex_getClassIndex', 'StringsIndex_getClassIndexFromClassLabel', i_, 'Get class index...', (w,))
        for r in ((0, 0), (1, 1), (2, 5)): caso(C1 + 'Index_extractPart', 'Index_extractPart', i_, 'Extract part', r)
        caso(C1 + 'StringsIndex_to_Strings', 'StringsIndex_to_Strings', i_, 'To Strings')
        for w in (True, False):
            for se in (5, 6): lista(C1 + 'Index_to_Permutation', 'Index_to_Permutation_permuteRandomly', i_, 'List values', (), (w, se), antes=f'random_initializeWithSeedUnsafelyButPredictably ({se})\nTo Permutation: {a_praat(w)}')
cats = [caso(C1 + 'Strings_to_Categories', 'Strings_to_Categories', dato(f'sc{k}', 'Strings_de', t), 'To Categories') for k, t in enumerate(('b|a|b|c', 'b|b|a|c', 'z|Z|10|9|10', ''))]
for c in cats:
    valor(QI + 'Categories_getNumberOfCategories', 'Categories_getNumberOfCategories', c, 'Get number of categories'); caso(C1 + 'Categories_selectUniqueItems', 'Categories_selectUniqueItems', c, 'To unique Categories'); caso(C1 + 'Categories_to_Strings', 'Categories_to_Strings', c, 'To Strings')
    cambia('MODIFY_Categories_appendCategory', 'OrderedOfString_append', c, 'Append category', ('nueva',)); cambia('MODIFY_EACH__Categories_permuteItems_inplace', 'Collection_permuteItems_inplace', c, 'Permute items (in-place)', **sem); caso(C1 + 'Categories_permuteItems', 'Collection_permuteItems_inplace', c, 'Permute items', **sem)
for x, y in ((cats[0], cats[1]), (cats[0], cats[2]), (cats[1], cats[1 - 1])):
    valor('QUERY_TWO_FOR_REAL__Categories_getNumberOfDifferences', 'OrderedOfString_getNumberOfDifferences', [x, y], 'Get number of differences'); valor('QUERY_TWO_FOR_REAL__Categories_getFractionDifferent', 'OrderedOfString_getFractionDifferent', [x, y], 'Get fraction different')
    caso('CONVERT_TWO_TO_ONE__Categories_join', 'OrderedOfString_joinItems', sorted([x, y], key=lambda z: int(z[1:])), 'Join', despues='res = To Strings')
for k, (r, c) in enumerate(((5, 3), (4, 4), (6, 2))):
    x = tabla(f'tp{k}', cel(r, c), [_g.choice('abcd') + str(_g.randint(1, 9)) for _ in range(r)]); pf, pc = [dato(f'p{q}{k}', 'Permutation_createSimplePermutation', _g.sample(range(1, w + 1), w)) for q, w in (('f', r), ('c', c))]
    caso('CONVERT_ONE_AND_ONE_TO_ONE__TableOfReal_Permutation_permuteRows', 'TableOfReal_Permutation_permuteRows', [x, pf], 'Permute rows'); caso('CONVERT_ONE_AND_ONE_TO_ONE__TableOfReal_Permutation_permuteColumns', 'TableOfReal_Permutation_permuteColumns', [x, pc], 'Permute columns'); caso(C1 + 'TableOfReal_to_Permutation_sortRowlabels', 'TableOfReal_to_Permutation_sortRowLabels', x, 'To Permutation (sort row labels)')
