# dwsys/: polinomios, raíces, series de Legendre y Chebyshev, splines; dwtools/: sus espectros.
import random as _r
_g = _r.Random(4)
q, f = 'QUERY_ONE_FOR_REAL__', 'FunctionSeries_'
def info(orden, rust, objs, praat_, args=()): return caso(orden, rust, objs, praat_, args, tipo='info')
def comunes(p, dom):
    for x in (dom[0], 0.123, 0.5, dom[1] * 0.9, dom[1] + 1): valor(q + f + 'getValue', f + 'evaluate', p, 'Get value...', (x,))
    valor('QUERY_ONE_FOR_INTEGER__' + f + 'getNumberOfCoefficients', f + 'getNumberOfCoefficients', p, 'Get number of coefficients'); valor(q + f + 'getCoefficient', f + 'getCoefficient', p, 'Get coefficient...', (2,))
    for a in ((0.0, 0.0), (0.1, 0.8)):
        for i, m in enumerate(('XOfMinimum', 'Minimum', 'XOfMaximum', 'Maximum')): valor(q + f + 'get' + m, f + 'getExtremum', p, 'Get ' + ('x of ' if m[0] == 'X' else '') + m[-7:].lower() + '...', a, (*a, i))
polis = []
for k in range(8):
    dom = (-1.0 - k / 7, 1.5 + k / 3); c = [round(_g.gauss(0, 2), 3) for _ in range(3 + k)]
    p = caso('CREATE_ONE__Polynomial_create', 'Polynomial_create', [], 'Create Polynomial', ('p', *dom, c), (*dom, c)); polis.append(p); comunes(p, dom)
    caso('CREATE_ONE__Polynomial_createFromRealZeros', 'Polynomial_createFromRealRoots', [], 'Create Polynomial from real zeros', ('p', *dom, c[:5]), (*dom, c[:5]))
    caso('CREATE_ONE__Polynomial_createFromProductTerms', 'Polynomial_createFromProductOfSecondOrderTerms', [], 'Create Polynomial from product terms', ('p', *dom, c[:5]), (*dom, c[:5]))
    valor(q + 'Polynomial_getArea', 'Polynomial_getArea', p, 'Get area...', (0.0, 0.0)); valor(q + 'Polynomial_getArea', 'Polynomial_getArea', p, 'Get area...', (0.1, 0.7))
    valor(q + 'Polynomial_getRemainderAfterDivision', 'Polynomial_getRemainder', p, 'Get remainder after division...', (0.7,)); cambia(M1 + 'Polynomial_divide_secondOrderFactor', 'Polynomial_divide_secondOrderFactor', p, 'Divide (second order factor)', (0.8,))
    z = caso('CREATE_ONE__Polynomial_createFromRealZeros', 'Polynomial_createFromRealRoots', [], 'Create Polynomial from real zeros', ('p', *dom, [0.3, -0.7 - k]), (*dom, [0.3, -0.7 - k]))
    valor(q + 'Polynomial_getOneRealRoot', 'Polynomial_getOneRealRoot', z, 'Get one real root...', (0.0, 1.0))
    info('INFO_ONE__Polynomial_evaluate_z', 'Polynomial_evaluate_z', p, 'Get value (complex)', (0.3, -0.4 + k / 5)); info('INFO_ONE__Polynomial_getDerivativesAtX', 'Polynomial_evaluateDerivatives', p, 'Get derivatives at X', (0.37, 2))
    caso(C1 + 'Polynomial_getDerivative', 'Polynomial_getDerivative', p, 'To Polynomial (derivative)'); caso(C1 + 'Polynomial_getPrimitive', 'Polynomial_getPrimitive', p, 'To Polynomial (primitive)', (0.5,))
    caso(C1 + 'Polynomial_scaleX', 'Polynomial_scaleX', p, 'Scale x', (-2.0, 1.1)); cambia('MODIFY_Polynomial_scaleCoefficients_monic', 'Polynomial_scaleCoefficients_monic', p, 'Scale coefficients (monic)')
    caso(C1 + 'Polynomial_to_Spectrum', 'Polynomial_to_Spectrum', p, 'To Spectrum', (5000.0, 65 + k))
    cambia(M1 + f + 'setCoefficient', f + 'setCoefficient', p, 'Set coefficient', (2, 3.21)); cambia(M1 + f + 'setDomain', f + 'setDomain', p, 'Set domain', (0.0, 1.7))
    r = caso(C1 + 'Polynomial_to_Roots', 'Polynomial_to_Roots', p, 'To Roots')
    valor('QUERY_ONE_FOR_INTEGER__Roots_getNumberOfRoots', 'Roots_getNumberOfRoots', r, 'Get number of roots')
    valor(q + 'Roots_getRealPartOfRoot', 'Roots_getRoot', r, 'Get real part of root...', (1,), (1, 0)); valor(q + 'Roots_getImaginaryPartOfRoot', 'Roots_getRoot', r, 'Get imaginary part of root...', (2,), (2, 1))
    info('COMPLEX_Roots_getRoot', 'Roots_getRootComplex', r, 'Get root', (1,))
    caso(C1 + 'Roots_to_Spectrum', 'Roots_to_Spectrum', r, 'To Spectrum', (4000.0, 40 + k)); s = caso(M1 + 'Roots_setRoot', 'Roots_setRoot', r, 'Set root', (1, 0.5, 0.25), tipo='cambia')
    caso('MODIFY_FIRST_OF_ONE_AND_ONE__Roots_Polynomial_polish', 'Roots_Polynomial_polish', [r, p], 'Polish roots', tipo='primero')
    u = (-1.0, 1.0)
    for nom in ('Legendre', 'Chebyshev'):
        x = caso(f'CREATE_ONE__{nom}Series_create', nom + 'Series_create', [], f'Create {nom}Series', ('p', *u, c), (*u, c)); comunes(x, u)
        caso(C1 + nom + 'Series_to_Polynomial', nom + 'Series_to_Polynomial', x, 'To Polynomial')
    grado = 1 + k % 5; nudos = sorted(round(_g.uniform(0.05, 0.95), 2) for _ in range(1 + k % 4)); d = (0.0, 1.0)
    for nom, extra in (('MSpline', 1), ('ISpline', 0)):
        cc = [round(_g.uniform(0, 3), 2) for _ in range(len(nudos) + grado + extra)]
        x = caso(f'CREATE_ONE__{nom}_create', nom + '_create', [], f'Create {nom}', ('s', *d, grado, cc, nudos), (*d, grado, cc, nudos)); comunes(x, d)
        valor('QUERY_ONE_FOR_INTEGER__Spline_getOrder', nom + '_getOrder', x, 'Get order'); caso(C1 + 'Spline_scaleX', nom + '_scaleX', x, 'Scale x', (-1.0, 2.2))
for a, b in [*zip(polis, polis[1:]), (polis[0], polis[-1]), (polis[1], polis[5])]:
    caso(C1 + 'Polynomials_multiply', 'Polynomials_multiply', [a, b], 'Multiply')
    caso('CONVERT_TWO_TO_MULTIPLE__Polynomials_divide', 'Polynomials_divide_q', [a, b], 'Divide', (True, False), ()); caso('CONVERT_TWO_TO_MULTIPLE__Polynomials_divide', 'Polynomials_divide_r', [a, b], 'Divide', (False, True), ())
