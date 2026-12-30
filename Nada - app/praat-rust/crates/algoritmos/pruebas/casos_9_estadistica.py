# dwtools/: TableOfReal_extensions, SSCP, Covariance, Correlation, PCA, CCA, Discriminant, Confusion, Configuration y Procrustes.
_g = _r.Random(9)
QP, C11, C2, CA = 'QUERY_ONE_AND_ONE_FOR_REAL__', 'CONVERT_ONE_AND_ONE_TO_ONE__', 'CONVERT_TWO_TO_ONE__', 'COMBINE_ALL_LISTED_TO_ONE__'
def datos(n, p, grupos=3, sep=1.5):
    """Tabla con correlación entre columnas y los grupos mezclados."""
    m, f = [], []
    for i in range(n):
        g = _g.randrange(grupos); z = [_g.gauss(0, 1) for _ in range(p)]
        m.append([round(z[j] + 0.6 * z[j - 1] + sep * g * (1 if j % 2 else -0.7) + 5 * j, 4) for j in range(p)]); f.append('abcdefgh'[g])
    return m, f
iris = caso('CREATE_ONE__CreateIrisDataset', 'TableOfReal_createIrisDataset', [], 'Create iris data set')
caso('CREATE_ONE__Table_create_sandwell1987', 'TableOfReal_create_sandwell1987', [], 'Create TableOfReal (Sandwell 1987)')
tt = [(iris, 150, 4, ['1', '2', '3'])]
for k, (n_, p_, g_) in enumerate(((12, 2, 2), (40, 3, 3), (25, 6, 2), (90, 5, 4), (8, 3, 1), (10, 1, 2), (6, 6, 2))):
    m, f = datos(n_, p_, g_); tt.append((tabla(f'ta{k}', m, f), n_, p_, sorted(set(f))))
sinrot = tabla('tsr', cel(9, 4), ['?'] * 9, ['?'] * 4); rota = tabla('trota', [[1.0, 2.0, 2.0], [2.0, 4.0, 4.0], [3.0, 7.0, 7.0], [5.0, 1.0, 1.0], [2.5, 0.0, 0.0]])
tt += [(sinrot, 9, 4, []), (rota, 5, 3, [])]
mats = []
for x, n_, p_, g_ in tt:
    for u in ('centreRows', 'centreColumns', 'doubleCentre', 'standardizeRows', 'standardizeColumns'): cambia('MODIFY_EACH__TableOfReal_' + u, 'TableOfReal_' + u, x, {'centreRows': 'Centre rows', 'centreColumns': 'Centre columns', 'doubleCentre': 'Double centre', 'standardizeRows': 'Standardize rows', 'standardizeColumns': 'Standardize columns'}[u])
    for u in ('Table', 'Rows', 'Columns'): cambia('MODIFY_EACH__TableOfReal_normalize' + u, 'TableOfReal_normalize' + u, x, f'Normalize {u.lower()}', (2.5,))
    valor(Q1 + 'TableOfReal_getTableNorm', 'TableOfReal_getTableNorm', x, 'Get table norm')
    for r in ((0, 0), (1, 1)): caso(C1 + 'TableOfReal_to_TableOfReal_rankColumns', 'TableOfReal_rankColumns', x, 'To TableOfReal (rank columns)', r)
    for e in (True, False): caso(C1 + 'TableOfReal_meansByRowLabels', 'TableOfReal_meansByRowLabels', x, 'To TableOfReal (means by row labels)', (e,)); caso(C1 + 'TableOfReal_mediansByRowLabels', 'TableOfReal_mediansByRowLabels', x, 'To TableOfReal (medians by row labels)', (e,))
    ss_ = caso(C1 + 'TableOfReal_to_SSCP', 'TableOfReal_to_SSCP', x, 'To SSCP', (0, 0, 0, 0)); caso(C1 + 'TableOfReal_to_SSCP', 'TableOfReal_to_SSCP', x, 'To SSCP', (2, 0, 1, 1))
    if p_ > 2: caso(C1 + 'TableOfReal_to_SSCP_rowWeights', 'TableOfReal_to_SSCP_rowWeights', x, 'To SSCP (row weights)', (2, 0, 1, 2, 3))
    cv = caso(C1 + 'TableOfReal_to_Covariance', 'TableOfReal_to_Covariance', x, 'To Covariance'); co = caso(C1 + 'TableOfReal_to_Correlation', 'TableOfReal_to_Correlation', x, 'To Correlation'); caso(C1 + 'TableOfReal_to_Correlation_rank', 'TableOfReal_to_Correlation_rank', x, 'To Correlation (rank)')
    pc = caso(C1 + 'TableOfReal_to_PCA_byRows', 'TableOfReal_to_PCA_byRows', x, 'To PCA'); mats.append((x, n_, p_, g_, ss_, cv, co, pc))
    for e in ((1, 1), (2, 1), (min(2, p_), 0)): caso(C1 + 'TableOfReal_to_Configuration_pca', 'TableOfReal_to_Configuration_pca', x, 'To Configuration (pca)', (e[0],))
    caso(C1 + 'TableOfReal_to_TableOfReal', 'TableOfReal_to_TableOfReal', ss_, 'To TableOfReal')
    for r in ((0, 0, 0, 0), (2, 4, 1, 1)): caso(C1 + 'TableOfReal_to_PatternList_and_Categories', 'TableOfReal_to_PatternList', x, '=To PatternList and Categories...', r, despues='res = selected (1)', tipo='objeto'); caso(C1 + 'TableOfReal_to_PatternList_and_Categories', 'TableOfReal_to_Categories', x, '=To PatternList and Categories...', r, despues='res = selected (2)')
    for h in (0.0, 0.5, 2.0): lista('INFO_ONE__TableOfReal_reportMultivariateNormality', 'TableOfReal_normalityTest_BHEP', x, 'Report multivariate normality', (h,), tipo='info')
    if n_ < 100:
        for z in (True, False):
            for t, f in (('sphericity', 'TableOfReal_testSphericityOfCovariance'), ('compound symmetry', 'TableOfReal_testCovarianceCompoundSymmetry'), ('identity', 'TableOfReal_testCovarianceEqualsIdentityMatrix')): lista('INFO_ONE__TableOfReal_report' + {'s': 'SphericityOfCovariance', 'c': 'CompoundSymmetryOfCovariance', 'i': 'CovarianceIdentity'}[t[0]], f, x, f'Report covariance {t}', (30, z), tipo='info', **sem)
for a_, b_ in ((0, 0), (1, 1), (2, 2)):
    x = tabla(f'tx{a_}', cel(7, 4)); y = tabla(f'ty{a_}', cel(7, 4))
    for w in ('rows', 'columns'):
        for z in ((False, False), (True, False), (False, True), (True, True)): caso(C2 + 'TableOfReal_TableOfReal_crossCorrelations', 'TableOfReal_TableOfReal_crossCorrelations', [x, y], 'To TableOfReal (cross-correlations)', (w, *z))
    caso(CA + 'TableOfReal_appendColumns', 'TableOfRealList_appendColumnsMany', [x, y, tabla(f'tz{a_}', cel(7, 1 + a_))], 'Append columns')
    for z in (True, False): lista('INFO_TWO__TableOfReal_reportEqualityOfCovariances', 'TableOfReal_testEqualityOfCovariances', [tabla(f'tv{a_}{z}', cel(7, 4)), tabla(f'tw{a_}{z}', cel(12, 4))], 'Report equality of covariances', (25, z), tipo='info', **sem)
for k, n_ in enumerate((1, 3, 10)):
    a = cel(n_ + 3, n_); x = tabla(f'tch{k}', [[sum(f[i] * f[j] for f in a) for j in range(n_)] for i in range(n_)])
    for z in ((True, True), (True, False), (False, True), (False, False)): caso(C1 + 'TableOfReal_choleskyDecomposition', 'TableOfReal_choleskyDecomposition', x, 'To TableOfReal (cholesky)', z)
simple = [caso('CREATE_ONE__Covariance_createSimple', 'Covariance_createSimple', [], 'Create simple Covariance', ('c', a, b, c), rust_args=(a, b, c)) for a, b, c in (([1.0, 0.0, 1.0], [0.0, 0.0], 100), ([2.0, 0.3, -0.1, 1.5, 0.2, 3.0], [1.0, -2.0, 0.5], 20), ([2.1, 0.4, 0.1, 1.2, 0.3, 2.5], [0.7, -1.0, 0.8], 33))]
caso('CREATE_ONE__Correlation_createSimple', 'Correlation_createSimple', [], 'Create simple Correlation', ('c', [1.0, 0.5, 0.2, 1.0, -0.3, 1.0], [0.0, 1.0, 2.0], 50), rust_args=([1.0, 0.5, 0.2, 1.0, -0.3, 1.0], [0.0, 1.0, 2.0], 50))
for t, a in (('Covariance', ([1.0, 0.0], [0.0, 0.0], 100)), ('Covariance', ([1.0, 5.0, 1.0], [0.0, 0.0], 100)), ('Correlation', ([1.0, 1.5, 1.0], [0.0, 0.0], 100)), ('Correlation', ([1.0, 0.5, 0.9], [0.0, 0.0], 100))): caso(f'CREATE_ONE__{t}_createSimple', t + '_createSimple', [], f'Create simple {t}', ('c', *a), rust_args=a)
def de_sscp(x, p_, cov=False):
    caso(C1 + 'SSCP_extractCentroid', 'SSCP_extractCentroid', x, 'Extract centroid')
    if p_ > 1:
        for w in ((0.95, 1, 2), (0.5, p_, 1)): valor(Q1 + 'SSCP_getConfidenceEllipseArea', 'SSCP_getConfidenceEllipseArea', x, 'Get confidence ellipse area...', w)
        for w in ((1.0, 1, 2), (2.5, p_, 1)): valor(Q1 + 'SSCP_getConcentrationEllipseArea', 'SSCP_getConcentrationEllipseArea', x, 'Get sigma ellipse area...', w)
    for w in ((1, 1), (1, p_)): valor(Q1 + 'SSCP_getFractionVariation', 'SSCP_getFractionVariation', x, 'Get fraction variation...', w)
    for f, t in (('SSCP_getDegreesOfFreedom', 'Get degrees of freedom'), ('SSCP_getTotalVariance', 'Get total variance'), ('SSCP_getLnDeterminant', 'Get ln(determinant)')): valor(Q1 + f, f, x, t)
    valor(QI + 'SSCP_getNumberOfObservations', 'SSCP_getNumberOfObservations', x, 'Get number of observations'); valor(Q1 + 'SSCP_getCentroidElement', 'SSCP_getCentroidElement', x, 'Get centroid element...', (p_,))
for x, n_, p_, g_, ss_, cv, co, pc in mats:
    de_sscp(ss_, p_)
    for i in (1, 2): valor(Q1 + 'SSCP_getDiagonality_bartlett', 'SSCP_getDiagonality_bartlett', ss_, 'Get diagonality (bartlett)...', (i,)); valor(Q1 + 'Correlation_getDiagonality_bartlett', 'Correlation_testDiagonality_bartlett', co, 'Get diagonality (bartlett)...', (i,)); caso(C1 + 'SSCP_to_Covariance', 'SSCP_to_Covariance', ss_, 'To Covariance', (i,))
    caso(C1 + 'SSCP_to_Correlation', 'SSCP_to_Correlation', ss_, 'To Correlation'); caso(C1 + 'Covariance_to_Correlation', 'SSCP_to_Correlation', cv, 'To Correlation')
    for o_, z in (('SSCP', ss_), ('Covariance', cv), ('Correlation', co)): caso(C1 + o_ + '_to_PCA', 'SSCP_to_PCA', z, 'To PCA')
    for w in ((0.95, 0, 'Ruben'), (0.95, 0, 'Fisher'), (0.5, 3, 'Ruben'), (0.9, 1, 'Fisher')): caso(C1 + 'Correlation_confidenceIntervals', 'Correlation_confidenceIntervals', co, 'Confidence intervals', w)
    valor(Q1 + 'Covariance_getProbabilityAtPosition', 'Covariance_getProbabilityAtPosition_string', cv, 'Get probability at position...', (' '.join(str(5 * j + 0.5) for j in range(p_)),))
    for w in ((1, 0.0), (p_, 5.0)): valor(Q1 + 'Covariance_getSignificanceOfOneMean', 'Covariance_getSignificanceOfOneMean', cv, 'Get significance of one mean...', w); valor(Q1 + 'Covariance_getSignificanceOfOneVariance', 'Covariance_getSignificanceOfOneVariance', cv, 'Get significance of one variance...', w)
    if p_ > 1:
        for a in (True, False):
            for b in (True, False): valor(Q1 + 'Covariance_getSignificanceOfMeansDifference', 'Covariance_getSignificanceOfMeansDifference', cv, 'Get significance of means difference...', (1, 2, 0.1, a, b))
        for w in ((1, 2, 1.0), (2, 1, 1.7)): valor(Q1 + 'Covariance_getSignificanceOfVariancesRatio', 'Covariance_getSignificanceOfVariancesRatio', cv, 'Get significance of variances ratio...', w)
    valor(Q1 + 'Covariance_getFractionVariance', 'SSCP_getFractionVariation', cv, 'Get fraction variance...', (1, 1))
    for k in (0, 7): caso(C1 + 'Covariance_to_TableOfReal_randomSampling', 'Covariance_to_TableOfReal_randomSampling', cv, 'To TableOfReal (random sampling)', (k,), **sem)
    for z in (True, False): caso(C11 + 'Covariance_TableOfReal_mahalanobis', 'Covariance_TableOfReal_mahalanobis', [cv, x], 'To TableOfReal (mahalanobis)', (z,))
    # PCA
    for w in ((1, 1), (1, p_)): valor(QP + 'PCA_TableOfReal_getFractionVariance', 'PCA_TableOfReal_getFractionVariance', [pc, x], 'Get fraction variance...', w); valor(Q1 + 'PCA_getFractionVAF', 'Eigen_getCumulativeContributionOfComponents', pc, 'Get fraction variance accounted for...', w)
    for k in (0, 1):
        caso(C11 + 'PCA_TableOfReal_to_TableOfReal_projectRows', 'PCA_TableOfReal_to_TableOfReal_projectRows', [pc, x], 'To TableOfReal (project rows)', (k,)); caso('CONVERT_ONE_AND_ONE_GENERIC_TO_ONE__PCA_TableOfReal_to_TableOfReal_zscores', 'PCA_TableOfReal_to_TableOfReal_zscores', [pc, x], 'To TableOfReal (z-scores)', (k,))
        c = caso('CONVERT_ONE_AND_ONE_GENERIC_TO_ONE__PCA_TableOfReal_to_Configuration', 'PCA_TableOfReal_to_Configuration', [pc, x], 'To Configuration', (k,)); caso(C11 + 'PCA_Configuration_to_TableOfReal_reconstruct', 'PCA_Configuration_to_TableOfReal_reconstruct', [pc, c], 'To TableOfReal (reconstruct)')
        caso(C11 + 'PCA_Matrix_to_Matrix_projectRows', 'PCA_Matrix_projectRows', [pc, matriz(f'{pc}r{k}', cel(5, p_))], 'To Matrix (project rows)', (k,)); caso('CONVERT_ONE_AND_ONE_GENERIC_TO_ONE__Matrix_to_Matrix_projectColumns', 'PCA_Matrix_projectColumns', [pc, matriz(f'{pc}c{k}', cel(p_, 5))], 'To Matrix (project columns)', (k,))
    valor(Q1 + 'PCA_getCentroidElement', 'PCA_getCentroidElement', pc, 'Get centroid element...', (p_,))
    for w in ((0, 0), (1, p_), (2, p_)):
        for z in (True, False): valor(Q1 + 'PCA_getEqualityOfEigenvalues', 'PCA_getEqualityOfEigenvalues', pc, 'Get equality of eigenvalues...', (*w, z))
    for f in (0.1, 0.5, 0.95, 1.0): valor(QI + 'PCA_getNumberOfComponents_VAF', 'Eigen_getDimensionOfFraction', pc, 'Get number of components (VAF)...', (f,))
    cambia('MODIFY_PCA_invertEigenvector', 'PCA_Eigen_invertEigenvector', pc, 'Invert eigenvector', (1,)); caso(C1 + 'PCA_extractEigen', 'PCA_to_Eigen', pc, 'Extract Eigen'); caso(C1 + 'PCA_extractEigenvector', 'PCA_Eigen_extractEigenvector', pc, 'Extract eigenvector', (1, 0, 0))
    caso(C1 + 'PCA_to_TableOfReal_reconstruct1', 'PCA_to_TableOfReal_reconstruct1', pc, 'To TableOfReal (reconstruct 1)', ([round(_g.gauss(0, 1), 3) for _ in range(p_)],))
    caso(C11 + 'PCA_SSCP_project', 'Eigen_SSCP_project', [pc, ss_], 'Project')
    if p_ > 1 and x != rota and n_ > p_:
        pc2 = caso(C1 + 'Matrix_to_PCA_byRows', 'Matrix_to_PCA_byRows', matriz(f'{pc}m', cel(p_ + 4, p_)), 'To PCA (by rows)'); caso(C1 + 'Matrix_to_PCA_byColumns', 'Matrix_to_PCA_byColumns', matriz(f'{pc}n', cel(p_, p_ + 4)), 'To PCA (by columns)')
        for w in ((1, 2), (1, 1), (1, p_)): caso(C2 + 'PCAs_to_Procrustes', 'Eigens_to_Procrustes', [pc, pc2], 'To Procrustes', w)
        valor('QUERY_TWO_FOR_REAL__PCAs_getAngleBetweenPc1Pc2Plane_degrees', 'Eigens_getAngleBetweenEigenplanes_degrees', [pc, pc2], 'Get angle between pc1-pc2 planes')
    # CCA
    for ny in range(1, p_ // 2 + 1):
        nx = p_ - ny; cc = caso(C1 + 'TableOfReal_to_CCA', 'TableOfReal_to_CCA', x, 'To CCA', (ny,)) if nx == ny else dato(f'cca{x}{ny}', 'TableOfReal_to_CCA', '@' + x, ny)
        if nx > ny:   # aquí Praat lee fuera de la matriz al sumar los vectores de y: se comparan las correlaciones y los vectores de x
            for i in range(1, ny + 1):
                k = dict(antes=f'x_ = To CCA: {ny}', rust_objs=[cc]); valor(Q1 + 'CCA_getCorrelation', 'CCA_getCorrelationCoefficient', x, 'Get correlation...', (i,), **k)
                for j in range(1, nx + 1): valor(Q1 + 'CCA_getEigenvectorElement', 'CCA_getEigenvectorElement', x, 'Get eigenvector element...', ('x', i, j), **k)
        valor(QI + 'CCA_getNumberOfCorrelations', 'CCA_getNumberOfCorrelations', cc, 'Get number of correlations')
        for i in range(1, ny + 1):
            valor(Q1 + 'CCA_getCorrelation', 'CCA_getCorrelationCoefficient', cc, 'Get correlation...', (i,)); valor(Q1 + 'CCA_getZeroCorrelationProbability', 'CCA_getZeroCorrelationProbability', cc, 'Get zero correlation probability...', (i,))
            for w in ('y', 'x'): valor(Q1 + 'CCA_getEigenvectorElement', 'CCA_getEigenvectorElement', cc, 'Get eigenvector element...', (w, i, 1))
        caso(C11 + 'CCA_Correlation_to_TableOfReal_loadings', 'CCA_Correlation_factorLoadings', [cc, co], 'To TableOfReal (loadings)'); caso(C11 + 'CCA_TableOfReal_to_TableOfReal_loadings', 'CCA_TableOfReal_factorLoadings', [cc, x], 'To TableOfReal (loadings)')
        for w in ('y', 'x'): valor(QP + 'CCA_Correlation_getVarianceFraction', 'CCA_Correlation_getVarianceFraction', [cc, co], 'Get variance fraction...', (w, 1, ny)); valor(QP + 'CCA_Correlation_getRedundancy_sl', 'CCA_Correlation_getRedundancy_sl', [cc, co], 'Get redundancy (sl)...', (w, 1, ny))
        if nx == ny: caso(C11 + 'CCA_TableOfReal_to_TableOfReal_scores', 'CCA_TableOfReal_scores', [cc, x], 'To TableOfReal (scores)', (0,))
        caso(C11 + 'CCA_TableOfReal_predict', 'CCA_TableOfReal_predict', [cc, x], 'Predict', (ny + 1,))
covs = [[m[5] for m in mats if m[2] == 4], simple[1:], [caso(C1 + 'TableOfReal_to_Covariance', 'TableOfReal_to_Covariance', tabla(f'tcv{k}', datos(20 + 7 * k, 3)[0]), 'To Covariance') for k in range(4)]]
for v in covs:
    for f, t in (('pool', 'Pool'), ('between', 'To Covariance (between)'), ('within', 'To Covariance (within)')): caso(CA + ('Covariances_pool' if f == 'pool' else 'Covariances_to_Covariance_' + f), 'CovarianceList_to_Covariance_' + f, v, t)
    if len(v) == 2: lista('INFO_NONE__Covariances_reportEquality', 'Covariances_equality', v, 'Difference', tipo='info')
    for z in (True, False): lista('INFO_TWO__Covariances_reportMultivariateMeanDifference', 'Covariances_getMultivariateCentroidDifference', v[:2], 'Report multivariate mean difference', (z,), tipo='info')
# Discriminant
for x, n_, p_, g_ in tt[:7]:
    d_ = caso(C1 + 'TableOfReal_to_Discriminant', 'TableOfReal_to_Discriminant', x, 'To Discriminant')
    if len(g_) < 2: continue
    for k in (0, 1): caso(C1 + 'TableOfReal_to_Configuration_lda', 'TableOfReal_to_Configuration_lda', x, 'To Configuration (lda)', (k,)); caso(C11 + 'Discriminant_TableOfReal_to_Configuration', 'Discriminant_TableOfReal_to_Configuration', [d_, x], 'To Configuration', (k,))
    for a in (True, False):
        for b in (True, False):
            c = caso(C11 + 'Discriminant_TableOfReal_to_ClassificationTable', 'Discriminant_TableOfReal_to_ClassificationTable', [d_, x], 'To ClassificationTable', (a, b))
            caso(C11 + 'Discriminant_PatternList_to_Categories', 'Discriminant_PatternList_to_Categories', [d_, caso(C1 + 'TableOfReal_to_PatternList_and_Categories', 'TableOfReal_to_PatternList', x, '=To PatternList and Categories...', (0, 0, 0, 0), despues='res = selected (1)')], 'To Categories', (a, b))
            for i in (1, n_): valor(QI + 'ClassificationTable_getClassIndexAtMaximumInRow', 'ClassificationTable_getClassIndexAtMaximumInRow', c, 'Get class index at maximum in row...', (i,)); lista('QUERY_ONE_FOR_STRING__ClassificationTable_getClassLabelAtMaximumInRow', 'ClassificationTable_getClassLabelAtMaximumInRow', c, 'Get class label at maximum in row...', (i,), tipo='texto')
            for z in (True, False): cf_ = caso(C1 + 'ClassificationTable_to_Confusion', 'ClassificationTable_to_Confusion', c, 'To Confusion', (z,))
            caso(C1 + 'ClassificationTable_to_Correlation_columns', 'ClassificationTable_to_Correlation_columns', c, 'To Correlation (columns)'); caso(C1 + 'ClassificationTable_to_Strings_maximumProbability', 'ClassificationTable_to_Strings_maximumProbability', c, 'To Strings (max. prob.)')
            caso('MODIFY_Confusion_ClassificationTable_increaseConfusionCount', 'Confusion_ClassificationTable_increase', [cf_, c], 'Increase confusion count', tipo='primero')
        caso(C11 + 'Discriminant_TableOfReal_mahalanobis', 'Discriminant_TableOfReal_mahalanobis', [d_, x], 'To TableOfReal (mahalanobis)', (g_[0], a)); caso(C11 + 'Discriminant_TableOfReal_mahalanobis_all', 'Discriminant_TableOfReal_mahalanobis_all', [d_, x], 'To TableOfReal (mahalanobis, all)', (a,))
        if p_ > 1 and len(g_) > 2:
            valor(Q1 + 'Discriminant_getSigmaEllipseArea', 'Discriminant_getSigmaEllipseArea', d_, 'Get sigma ellipse area...', (g_[1], 1.5, a, 1, 2)); valor(Q1 + 'Discriminant_getConfidenceEllipseArea', 'Discriminant_getConfidenceEllipseArea', d_, 'Get confidence ellipse area...', (g_[1], 0.9, a, 1, 2))
    for f, t in (('getNumberOfEigenvectors', 'Get number of eigenvectors'), ('getEigenvectorDimension', 'Get eigenvector dimension'), ('getNumberOfFunctions', 'Get number of functions'), ('getDimensionOfFunctions', 'Get dimension of functions'), ('getNumberOfGroups', 'Get number of groups')): valor(QI + 'Discriminant_' + f, 'Discriminant_' + f, d_, t)
    for i in (0, 1): valor(QI + 'Discriminant_getNumberOfObservations', 'Discriminant_getNumberOfObservations', d_, 'Get number of observations...', (i,)); valor(Q1 + 'Discriminant_getPartialDiscriminationProbability', 'Discriminant_getPartialDiscriminationProbability', d_, 'Get partial discrimination probability...', (i,))
    valor(Q1 + 'Discriminant_getEigenvalue', 'PCA_Eigen_getEigenvalue', d_, 'Get eigenvalue...', (1,)); valor(Q1 + 'Discriminant_getSumOfEigenvalues', 'PCA_Eigen_getSumOfEigenvalues', d_, 'Get sum of eigenvalues...', (0, 0)); valor(Q1 + 'Discriminant_getEigenvectorElement', 'PCA_Eigen_getEigenvectorElement', d_, 'Get eigenvector element...', (1, p_)); valor(Q1 + 'Discriminant_getWilksLambda', 'Discriminant_getWilksLambda', d_, 'Get Wilks lambda...', (1,)); valor(Q1 + 'Discriminant_getCumulativeContributionOfComponents', 'Eigen_getCumulativeContributionOfComponents', d_, 'Get cumulative contribution of components...', (1, 1))
    valor(Q1 + 'Discriminant_getHomegeneityOfCovariances_box', 'Discriminant_getHomegeneityOfCovariances_box', d_, 'Get homogeneity of covariances (box)'); lista('INFO_ONE__Discriminant_reportEqualityOfCovarianceMatrices', 'Discriminant_reportEqualityOfCovarianceMatrices', d_, 'Report equality of covariance matrices', tipo='info')
    valor(Q1 + 'Discriminant_getLnDeterminant_group', 'Discriminant_getLnDeterminant_group', d_, 'Get ln(determinant_group)...', (g_[0],)); valor(Q1 + 'Discriminant_getLnDeterminant_total', 'Discriminant_getLnDeterminant_total', d_, 'Get ln(determinant_total)')
    cambia('MODIFY_Discriminant_invertEigenvector', 'Discriminant_invertEigenvector', d_, 'Invert eigenvector', (1,))
    for f, t in (('BetweenGroupsSSCP', 'between-groups SSCP'), ('GroupCentroids', 'group centroids'), ('GroupStandardDeviations', 'group standard deviations'), ('GroupLabels', 'group labels'), ('Eigen', 'Eigen'), ('PooledWithinGroupsSSCP', 'pooled within-groups SSCP')): caso(C1 + 'Discriminant_extract' + f, 'Discriminant_extract' + f, d_, 'Extract ' + t)
    caso(C1 + 'Discriminant_extractWithinGroupSSCP', 'Discriminant_extractWithinGroupSSCP', d_, 'Extract within-group SSCP', (2,))
    caso('MODIFY_FIRST_OF_ONE_AND_ONE__Discriminant_setGroupLabels', 'Discriminant_setGroupLabels', [d_, dato(f'lab{d_}', 'Strings_de', '|'.join('xyzw'[:len(g_)]))], 'Set group labels', tipo='primero')
ca_ = dato('catp', 'Strings_de', '|'.join('ab'[i % 2] for i in range(12))); ca_ = caso(C1 + 'Strings_to_Categories', 'Strings_to_Categories', ca_, 'To Categories')
caso(C11 + 'Matrix_Categories_to_TableOfReal', 'Matrix_Categories_to_TableOfReal', [matriz('mcat', cel(12, 3)), ca_], 'To TableOfReal')
caso('CONVERT_ONE_AND_ONE__TO_ONE_PatternList_Categories_to_Discriminant', 'PatternList_Categories_to_Discriminant', [caso(C1 + 'TableOfReal_to_PatternList_and_Categories', 'TableOfReal_to_PatternList', tt[1][0], '=To PatternList and Categories...', (0, 0, 0, 0), despues='res = selected (1)'), ca_], 'To Discriminant')
# Confusion
for t in ('u i a', 'x', 'a b a'): caso('CREATE_ONE__Confusion_createSimple', 'Confusion_createSimple', [], 'Create simple Confusion', ('simple', t), rust_args=(t,))
cs = []
for k, (f, c) in enumerate((('u i a o', 'u i a o'), ('u i a', 'a i u e o'), ('p t k', 'x y'))):
    x = tabla(f'tcf{k}', cel(len(f.split()), len(c.split()), lambda i, j: float(_g.randrange(12))), f.split(), c.split()); z = caso(C1 + 'TableOfReal_to_Confusion', 'TableOfReal_to_Confusion', x, 'To Confusion'); cs.append(z); a, b = f.split()[0], c.split()[-1]
    cambia('MODIFY_Confusion_increase', 'Confusion_increase', z, 'Increase', (a, b)); valor(Q1 + 'Confusion_getValue_labels', 'Confusion_getValue', z, 'Get value (labels)...', (a, b)); valor(Q1 + 'Confusion_getFractionCorrect', 'Confusion_getFractionCorrect', z, 'Get fraction correct')
    valor(Q1 + 'Confusion_getResponseSum', 'TableOfReal_getColumnSumByLabel', z, 'Get response sum...', (b,)); valor(Q1 + 'Confusion_getStimulusSum', 'TableOfReal_getRowSumByLabel', z, 'Get stimulus sum...', (a,)); caso(C1 + 'Confusion_to_TableOfReal_marginals', 'Confusion_to_TableOfReal_marginals', z, 'To TableOfReal (marginals)')
    caso(C2 + 'Confusion_difference', 'Confusion_difference', [z, caso(C1 + 'TableOfReal_to_Confusion', 'TableOfReal_to_Confusion', tabla(f'tcg{k}', cel(len(f.split()), len(c.split()), lambda i, j: float(_g.randrange(12))), f.split(), c.split()), 'To Confusion')], 'To difference matrix')
    for w in (('^(u|i)$', 'alta', 0, 'Regular Expressions'), ('u', 'w', 0, 'literals'), ('[aeiou]', 'V', 0, 'Regular Expressions')): caso(C1 + 'Confusion_condense', 'Confusion_condense', z, 'Condense', w)
    for p_ in (0, 2, 9):
        caso(C1 + 'Confusion_group', 'Confusion_group', z, 'Group', ('u i', 'alta', p_)); caso(C1 + 'Confusion_groupStimuli', 'Confusion_groupStimuli', z, 'Group stimuli', ('u i', 'alta', p_)); caso(C1 + 'Confusion_groupResponses', 'Confusion_groupResponses', z, 'Group responses', ('a i', 'baja', p_))
caso(C1 + 'TableOfReal_to_Confusion', 'TableOfReal_to_Confusion', 'tx0', 'To Confusion')
for a, b in (('a|b|a|c', 'a|a|b|c'), ('1|2', '1|1|2')): caso(C2 + 'Categories_to_Confusion', 'Categories_to_Confusion', [caso(C1 + 'Strings_to_Categories', 'Strings_to_Categories', dato('cc' + t.replace('|', ''), 'Strings_de', t), 'To Categories') for t in (a, b)], 'To Confusion')
# Configuration, Procrustes, AffineTransform
cfs = []
for k, (n_, p_) in enumerate(((10, 2), (12, 3), (6, 1), (30, 5), (4, 4))):
    x = [caso(C1 + 'TableOfReal_to_Configuration', 'TableOfReal_to_Configuration', tabla(f'tcn{k}{z}', cel(n_, p_)), 'To Configuration') for z in 'ab']
    x.append(caso('CREATE_ONE__Configuration_create', 'Configuration_create', [], 'Create Configuration', ('cfg', n_, p_, '0'), rust_args=(n_, p_), antes='', despues='Formula: "randomUniform (-1, 1)"', repite=0) if False else x[0])
    c, e = x[:2]
    cambia('MODIFY_Configuration_randomize', 'Configuration_randomize', c, 'Randomize', **sem); cambia('MODIFY_Configuration_centralize', 'Configuration_centralize', c, 'Centralize'); cambia('MODIFY_Configuration_rotateToPrincipalDirections', 'Configuration_rotateToPrincipalDirections', c, 'Rotate (pc)'); cambia('MODIFY_Configuration_invertDimension', 'Configuration_invertDimension', c, 'Invert dimension', (p_,))
    for w in ((0.0, True), (0.0, False), (3.0, True), (3.0, False)): cambia('MODIFY_Configuration_normalize', 'Configuration_normalize', c, 'Normalize', w)
    for w in ((1, 2, 60.0), (p_, 1, -33.0)): cambia('MODIFY_Configuration_rotate', 'Configuration_rotate', c, 'Rotate', w)
    for w in ((True, False, 50, 1e-6), (False, False, 3, 1e-6), (True, True, 50, 1e-6), (False, True, 50, 1e-3)): caso(C1 + 'Configuration_varimax', 'Configuration_varimax', c, 'To Configuration (varimax)', w)
    for z in (True, False):
        p = caso(C2 + 'Configurations_to_Procrustes', 'Configurations_to_Procrustes', [c, e], 'To Procrustes', (z,)); caso(C11 + 'Configuration_Procrustes_to_Configuration', 'Configuration_Procrustes_to_Configuration', [e, p], 'To Configuration')
        valor(Q1 + 'Procrustes_getScale', 'Procrustes_getScale', p, 'Get scale'); caso(C1 + 'AffineTransform_invert', 'Procrustes_invert', p, 'Invert')
        valor(Q1 + 'AffineTransform_getTransformationElement', 'AffineTransform_getTransformationElement', p, 'Get transformation element...', (p_, 1)); valor(Q1 + 'AffineTransform_getTranslationElement', 'AffineTransform_getTranslationElement', p, 'Get translation element...', (p_,))
        caso(C1 + 'AffineTransform_extractMatrix', 'AffineTransform_extractMatrix', p, 'Extract transformation matrix'); caso(C1 + 'AffineTransform_extractTranslationVector', 'AffineTransform_extractTranslationVector', p, 'Extract translation vector')
    for w in ((50, 1e-6), (1, 1e-6), (400, 1e-9)): at_ = caso(C2 + 'Configurations_to_AffineTransform_congruence', 'Configurations_to_AffineTransform_congruence', [c, e], 'To AffineTransform (congruence)', w)
    caso(C1 + 'AffineTransform_invert', 'AffineTransform_invert', at_, 'Invert'); caso(C11 + 'Configuration_AffineTransform_to_Configuration', 'Configuration_AffineTransform_to_Configuration', [c, at_], 'To Configuration')
