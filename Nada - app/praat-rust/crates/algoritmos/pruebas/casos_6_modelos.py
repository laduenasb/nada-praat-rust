# dwtools/: DataModeler.
D1, DM = 'QUERY_ONE_FOR_INTEGER__DataModeler_', 'QUERY_ONE_FOR_REAL__DataModeler_'
TIPOS = {2: 'Standard polynomials', 3: 'Legendre polynomials', 4: 'Sigmoid', 5: 'Sigmoid plus constant', 6: 'Exponential', 7: 'Exponential plus constant'}
VERDAD = {2: [1.0, -2.0, 3.0, 0.5], 3: [1.0, 0.4, -0.7, 0.2], 4: [3.0, 0.5, 0.12], 5: [1.0, 3.0, 0.45, 0.1], 6: [2.0, 1.3], 7: [1.0, 2.0, -1.7]}
modelos = []
for t, nom in TIPOS.items():
    for k, (m, ruido, dom, hueco) in enumerate(((30, 0.05, (0.0, 1.0), False), (47, 0.01, (0.0, 1.0), True), (21, 0.02, (0.2, 1.1), False))):
        if t == 7 and k == 1: hueco = False
        tab = dato(f'tm{t}_{k}', 'tabla_modelo', t, m, ruido, *dom, VERDAD[t], hueco)
        for s in (False, True):
            if s and hueco and t > 3: continue   # Praat se cuelga: el punto sin valor queda con sigma 0
            np = 4 - k if t in (2, 3) else len(VERDAD[t])
            x = caso(C1 + 'Table_to_DataModeler', 'Table_to_DataModeler', tab, 'To DataModeler', (0.0, 0.0, 'x', 'y', 's' if s else '', nom, np - 1 if t in (2, 3) else 3), (0.0, 0.0, s, nom, np)); modelos.append((t, np, x, s and hueco))
    for i in (1, 13, 20): valor('CREATE_ONE__DataModeler_createSimple', 'DataModeler_createSimple_valores', [], 'Get data point y value...', (i,), (0.0, 1.0, 20, VERDAD[t], 0.2, nom, i), antes='random_initializeWithSeedUnsafelyButPredictably (5)\nxx = Create simple DataModeler: "dm", 0, 1, 20, ' + a_praat(VERDAD[t]) + ', 0.2, "' + nom + '"')
for t, np, x, cuelga in [m for i, m in enumerate(modelos) if i % 6 in (0, 1, 2, 3)][:22]:
    for f, tit in (('getNumberOfParameters', 'number of parameters'), ('getNumberOfFixedParameters', 'number of fixed parameters'), ('getNumberOfDataPoints', 'number of data points'), ('getNumberOfInvalidDataPoints', 'number of invalid data points')): valor(D1 + f, 'DataModeler_' + f, x, 'Get ' + tit)
    for f, tit in (('getCoefficientOfDetermination', 'coefficient of determination'), ('getDataStandardDeviation', 'data standard deviation'), ('getDegreesOfFreedom', 'degrees of freedom'), ('getResidualStandardDeviation', 'residual standard deviation'), ('getResidualSumOfSquares', 'residual sum of squares')): valor(DM + f, 'DataModeler_' + f, x, 'Get ' + tit)
    for i in (1, 2, 9): valor(DM + 'getParameterValue', 'DataModeler_getParameterValue', x, 'Get parameter value...', (i,)); valor(DM + 'getParameterStandardDeviation', 'DataModeler_getParameterStandardDeviation', x, 'Get parameter standard deviation...', (i,))
    for i in (3, 5, 99):
        for c, f in (('x value', 'getDataPointXValue'), ('y value', 'getDataPointYValue'), ('y sigma', 'getDataPointYSigma')): valor(DM + f, 'DataModeler_' + f, x, f'Get data point {c}...', (i,))
    valor(DM + 'getVarianceOfParameters', 'DataModeler_getVarianceOfParameters', x, 'Get variance of parameters...', (1, 0)); valor(DM + 'getModelValueAtX', 'DataModeler_getModelValueAtX', x, 'Get model value at x...', (0.43,))
    lista('QUERY_ONE_FOR_REAL_VECTOR__DataModeler_listParameterValues', 'DataModeler_listParameterValues', x, 'List parameter values')
    if not cuelga: lista('QUERY_ONE_FOR_MATRIX__DataModeler_getHessian', 'DataModeler_getHessian', x, 'Get hessian matrix', tipo='tabla')
    caso('INFO_ONE__DataModeler_reportChiSquared', 'DataModeler_reportChiSquared', x, 'Report chi squared', tipo='info')
    caso(C1 + 'DataModeler_to_Covariance_parameters', 'DataModeler_to_Covariance_parameters', x, 'To Covariance (parameters)'); caso(C1 + 'DataModeler_to_Table_zscores', 'DataModeler_to_Table_zscores', x, 'To Table (z-scores)')
    def op(orden, que, praat_, args, i=0, v=0.0, ajusta=False): cambia('MODIFY_EACH__DataModeler_' + orden, 'DataModeler_operaciones', x, praat_, args, (que, i, v), despues='Fit model' if ajusta else '')
    op('fitModel', 'ajusta', 'Fit model', ())
    for i in range(1, np + 1): op('setParameterValue', 'fija', 'Set parameter value', (i, VERDAD[t][i - 1], 'Fixed'), i, VERDAD[t][i - 1], True)
    for i in (1, 2, 4): op('setDataWeighing', 'peso', 'Set data weighing', ({1: 'Equal', 2: 'One over sigma', 3: 'One over sqrt(sigma)', 4: 'Relative'}[i],), i, 0.0, True)
    op('setDataPointStatus', 'invalida', 'Set data point status', (4, 'invalid'), 4, 0.0, True); op('setTolerance', 'tolerancia', 'Set tolerance', (1e-3,), 0, 1e-3, True); op('setParameterFree', 'libera', 'Set parameter free', (0, 0))
    if t in (2, 3): op('setParameterValuesToZero', 'aCero', 'Set parameter values to zero', (2.0,), 0, 2.0)
    op('setDataPointXValue', 'puntoX', 'Set data point x value', (3, 0.11), 3, 0.11); op('setDataPointYValue', 'puntoY', 'Set data point y value', (3, 0.11), 3, 0.11); op('setDataPointYSigma', 'puntoS', 'Set data point y sigma', (3, 0.11), 3, 0.11); op('setParameterName', 'nombre', 'Set parameter name', (2, 'abc'), 2)
