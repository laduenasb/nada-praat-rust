# SPDX-License-Identifier: GPL-3.0-or-later
"""Objetos y argumentos propios de los dibujos, además de los de ../ordenes/pruebas/objetos.py."""
import objetos as O
CREA, PROPIO, ARG, CASOS, EVITA = {}, {}, {}, {}, set()
TT = ('Create Table with column names: "tt", 24, "F0 F1 F2 Sex Vowel speaker age errors data x y error1 error2 gender"\n'
      'Formula: "F0", ~ 150 + 40 * sin (row * 3) + 2 * row\nFormula: "F1", ~ 500 + 300 * sin (row * 7) + 20 * row\nFormula: "F2", ~ 1500 + 200 * cos (row * 5) + row\n'
      'Formula: "Sex", ~ if row mod 2 then "m" else "f" fi\nFormula: "Vowel", ~ mid$ ("aiu", 1 + row mod 3, 1)\nFormula: "speaker", ~ 3 + row mod 7\nFormula: "age", ~ 10 + row / 2\n'
      'Formula: "errors", ~ sin (row * row)\nFormula: "data", ~ row mod 5 + cos (row) / 3\nFormula: "x", ~ row\nFormula: "y", ~ sin (row / 3)\nFormula: "error1", ~ 0.1 + row / 100\n'
      'Formula: "error2", ~ 0.2 + row / 200\nFormula: "gender", ~ if row mod 4 < 2 then "male" else "female" fi')
def t(n, **k):
    PROPIO[n] = {'Table': [TT]}
    for a, b in k.items(): ARG[(n, a)] = b
_x, _y, _c = '"F1"', '"F2"', '~ self$ ["gender"] = "male"'
_xy = dict(xColumnName=_x, yColumnName=_y)
for n in ['scatterPlotWhere', 'scatterPlotMarkWhere', 'drawEllipseWhere', 'drawEllipsesWhere', 'horizontalErrorBarsPlotWhere', 'verticalErrorBarsPlotWhere', 'LineGraphWhere', 'barPlotWhere', 'boxPlotsWhere', 'lagPlotWhere', 'distributionPlotWhere', 'normalProbabilityPlotWhere']:
    t('GRAPHICS_EACH__Table_' + n, condition=_c)
for n in ['scatterPlotWhere', 'scatterPlotMarkWhere', 'LineGraphWhere', 'LineGraph_old', 'LineGraph', 'drawEllipseWhere', 'quantileQuantilePlot', 'horizontalErrorBarsPlotWhere', 'verticalErrorBarsPlot', 'verticalErrorBarsPlotWhere']:
    t('GRAPHICS_EACH__Table_' + n, **(_xy if not n.startswith('Line') else dict(yColumnName='"F0"', xColumnName='"x"')))
for n in ['horizontalErrorBarsPlotWhere', 'verticalErrorBarsPlot', 'verticalErrorBarsPlotWhere']: t('GRAPHICS_EACH__Table_' + n, xColumnName='"x"', yColumnName='"y"')
for n in ['barPlot', 'boxPlots', 'drawEllipses', 'lagPlot', 'distributionPlot', 'horizontalErrorBarsPlot', 'normalProbabilityPlot']: t('GRAPHICS_EACH__Table_' + n)
t('GRAPHICS_EACH__Table_normalProbabilityPlot', dataColumn='"F1"', dataColumnName='"F1"'); t('GRAPHICS_EACH__Table_normalProbabilityPlotWhere', dataColumnName='"F1"')
t('GRAPHICS_EACH__Table_scatterPlotWhere', markColumnName='"Vowel"'); t('GRAPHICS_EACH__Table_boxPlotsWhere', factorColumnName='"Vowel"')
t('GRAPHICS_EACH__Table_quantileQuantilePlot_betweenLevels', xLevel_string='"m"', yLevelString='"f"')
for n in ['barPlot', 'barPlotWhere']:
    t('GRAPHICS_EACH__Table_' + n, labelColumnName='"Vowel"')
    CASOS['GRAPHICS_EACH__Table_' + n] = [dict(columnNames='{ "age" }', colours='{ "red" }', labelColumnName='""'), dict(columnNames='{ "y", "errors", "data" }', colours='{ "Grey", "{0.2, 0.4, 0.9}", "White" }', angle='45'), dict(colours='{ "nada" }'), dict(columnNames='{ }')]
for n in ['Table_scatterPlot', 'Table_scatterPlot_mark', 'Table_drawEllipse']: t('GRAPHICS_EACH__' + n, horizontalColumnName=_x, verticalColumnName=_y, marksColumnName='"Vowel"')
CASOS['GRAPHICS_EACH__Table_LineGraph'] = [dict(xColumnName='""'), dict(xColumnName='"Sex"', angle='30'), dict(text='""')]
CASOS['GRAPHICS_EACH__Table_boxPlots'] = [dict(dataColumnNames='{ "F0" }', factorColumnName='"Vowel"'), dict(dataColumnNames='{ "Sex" }'), dict(dataColumnNames='{ }')]

for n in ['Shepard', 'Absolute', 'Ratio', 'Interval', 'Monotone', 'ISpline']:
    PROPIO[f'GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_draw{n}' + ('Diagram' if n == 'Shepard' else 'Regression')] = {'Configuration': [O.CF], 'Dissimilarity': [O.DI]}
PROPIO['GRAPHICS_ONE_AND_ONE__Distance_Dissimilarity_drawShepardDiagram'] = {'Distance': [O.CF + '\nTo Distance'], 'Dissimilarity': [O.DI]}
PROPIO['GRAPHICS_EACH__TableOfReal_drawBiplot'] = {'TableOfReal': [O.GR]}
PROPIO['GRAPHICS_ONE_AND_ONE__Confusion_Matrix_draw'] = {'Matrix': ['Create simple Matrix: "mx", 3, 2, ~ row * 2 + col * (row - 2)']}
PROPIO['GRAPHICS_ONE_AND_ONE__FFNet_PatternList_drawActivation'] = {'PatternList': ['Create PatternList: "pl", 2, 5\nFormula: ~ row / 5 + col / 50']}
CREA['LogisticRegression'] = [O.PROPIO['CONVERT_EACH_TO_ONE__Table_to_LogisticRegression']['Table'][0] + '\nTo logistic regression: { "a", "b" }, "c", "d"']
for k, x in dict(horizontalFactor='"a"', verticalFactor='"b"').items(): ARG[('GRAPHICS_EACH__LogisticRegression_drawBoundary', k)] = x
CASOS['GRAPHICS_EACH__LogisticRegression_drawBoundary'] = [dict(fromHorizontal='-5', toHorizontal='60', fromVertical='-10', toVertical='10'), dict(horizontalFactor='"nada"'), dict(verticalFactor='"a"')]
for n in ['GRAPHICS_EACH__Sound_paintWhere', 'GRAPHICS_TWO__Sounds_paintEnclosed', 'GRAPHICS_Polygon_paint']:
    ARG[(n, 'colour')] = '0.5'
    CASOS[n] = [dict(colour=c) for c in ('"red"', '"{0.2, 0.5, 0.8}"', '"nada"', '{ 1, 0, 0.5 }', '2')]
CREA['Movie'] = ['Open movie file: "peli.wav"']
for n in ['speckle', 'drawModel', 'drawEstimatedTrack', 'drawResiduals', 'drawOutliersMarked', 'normalProbabilityPlot']: PROPIO['GRAPHICS_EACH__DataModeler_' + n] = {'DataModeler': [TT + '\nTo DataModeler: 0, 0, "x", "y", "", "Legendre polynomials", 3']}
ARG[('GRAPHICS_DrawFunction', 'formula')] = '~ x^2 - 3'
CASOS['GRAPHICS_DrawFunction'] = [dict(formula='~ if x > 3 then x / 2 else ln (x) fi'), dict(formula='~ nada (x)'), dict(numberOfHorizontalSteps='1'), dict(formula='~ xmin + xmax * col / nx + dx'),
    *(dict(formula='~ ' + x) for x in ('self', 'self [col]', 'self [1, col]', 'self$', 'self.nx', 'self.dx * col + self.xmin', 'self.x1', 'row + col', 'ncol', 'nrow', 'y', 'x + self.xmax'))]
CASOS['GRAPHICS_TextSpecial'] = [dict(rotation=f'"{a}"', text='"%hola #a^2"') for a in ('45', '1;2', '-30.5', 'x')]
for n in ('GRAPHICS_InsertPictureFromFile', 'GRAPHICS_InsertPictureFromFile_embedded'):
    ARG[(n, 'fileName')] = '"foto.png"'; ARG[(n, 'fromX')] = '2'; ARG[(n, 'toX')] = '3'
    CASOS[n] = [dict(fromX='1', toX='1'), dict(fileName='"noesta.png"'), dict(fromY='2', toY='1'), dict(toX='2', fromY='1')]
for n in ['Colour', 'PaintRectangle', 'PaintRoundedRectangle', 'PaintEllipse', 'PaintCircle', 'PaintCircle_mm']:
    ARG[('GRAPHICS_' + n, 'colour')] = '0.5'
    CASOS['GRAPHICS_' + n] = [dict(colour=c) for c in ('"red"', '"{0.2, 0.5, 0.8}"', '"nada"', '{ 1, 0, 0.5 }', '2')]
for n in ['Top', 'Bottom']:
    ARG[('GRAPHICS_OneMark' + n, 'position')] = '3'; ARG[('GRAPHICS_OneLogarithmicMark' + n, 'position')] = '500'
    for m in ('GRAPHICS_OneMark', 'GRAPHICS_OneLogarithmicMark'): CASOS[m + n] = [dict(position=x) for x in ('0.7', '5.6', '5.8', '20', '2e5', '8e5')] + [dict(text='"eje"')]
# Objetos con los que el dibujo tiene algo que enseñar
_cap = 'Fp1 AF3 F7 F3 FC1 FC5 T7 C3 CP1 CP5 P7 P3 Pz PO3 O1 Oz O2 PO4 P4 P8 CP6 CP2 C4 T8 FC6 FC2 F4 F8 AF4 Fp2 Fz Cz EXG1 EXG2 Status'.split()
import pathlib
O._d = pathlib.Path('D:/Nada-pruebas/astra-graficos/ordenes')
CREA['ERP'] = [O._eeg('ee35.txt', _cap, [O._s1, O._s2]) + '\nTo ERPTier (bit): -0.1, 0.15, 1\nExtract ERP: 1', *O.CREA['ERP']]
PROPIO['GRAPHICS_ONE_AND_ONE__FFNet_PatternList_drawActivation'] = {'PatternList': ['Create PatternList: "pl", 3, 5\nFormula: ~ row / 5 + col / 50']}
CASOS['GRAPHICS_ONE_AND_ONE__FFNet_PCA_drawDecisionPlaneInEigenspace'] = [dict(fromHorizontal=a, toHorizontal=b, fromVertical=a, toVertical=b) for a, b in (('-3', '3'), ('-50', '50'), ('0.1', '0.2'))]
PROPIO['GRAPHICS_Polygons_drawConnection'] = {'Polygon': ['Create simple Matrix: "m", 2, 5, ~ if row = 1 then col * 2 else sin (col) fi\nTo Polygon', 'Create simple Matrix: "m", 2, 7, ~ if row = 1 then col + 1 else cos (col) / 2 fi\nTo Polygon']}
ARG[('GRAPHICS_EACH__PowerCepstrum_drawTrendLine', 'toQuefrency_trendLine')] = '0.05'
CASOS['GRAPHICS_EACH__PowerCepstrum_drawTrendLine'] = [dict(fromAmplitude_dB='10', toAmplitude_dB='90', lineType=a, fitMethod=b) for a in ('"Straight"', '"Exponential decay"') for b in ('"Robust"', '"Robust slow"', '"Least squares"')]
PROPIO['GRAPHICS_EACH__EditDistanceTable_drawEditOperations'] = {'EditDistanceTable': ['a = Create Strings from tokens: "sa", "i n t e n t i o n", " "\nb = Create Strings from tokens: "sb", "e x e c u t i o n", " "\nselectObject: a, b\nTo EditDistanceTable', 'Read from file: "ed.txt"']}
CASOS['GRAPHICS_EACH__CCA_drawEigenvector'] = [dict(fromElement=a, toElement=b) for a, b in (('1', '2'), ('1', '3'), ('2', '9'))]
for n in ('', 'Where'): ARG[('GRAPHICS_EACH__Table_normalProbabilityPlot' + n, 'columnName')] = '"F1"'
PROPIO['GRAPHICS_EACH__TableOfReal_drawVectors'] = {'TableOfReal': ['Create TableOfReal: "tr", 6, 4\nFormula: ~ sin (row * col) + row / 3\nSet row label (index): 2, "ra"']}
CASOS['GRAPHICS_EACH__TableOfReal_drawVectors'] = [dict(vectorType=x) for x in ('"double arrow"', '"line"')] + [dict(labelSize='0'), dict(garnish='"no"')]
_u = [dict(fromProximity='0', toProximity='6', fromDistance='-1', toDistance='4'), dict(fromProximity='2', toProximity='3', fromDistance='0', toDistance='12')]
for n in ('Interval', 'Monotone', 'ISpline', 'Ratio', 'Absolute'): CASOS[f'GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_draw{n}Regression'] = _u
CASOS['GRAPHICS_EACH__FunctionSeries_drawBasisFunction'] = [dict(index=i, xmin=a, xmax=b, ymin='-1.5', ymax='1.5', extrapolate=e) for i in '134' for a, b, e in (('-1', '1', '"no"'), ('-2', '0.5', '"no"'), ('-2', '2', '"yes"'))]
PROPIO['GRAPHICS_ONE_AND_ONE__Polygon_Categories_draw'] = {'Polygon': ['Create simple Matrix: "m", 2, 5, ~ if row = 1 then col * 2 else sin (col) fi\nTo Polygon'], 'Categories': ['Create Strings from tokens: "st", "a b c a b", " "\nTo Categories']}
