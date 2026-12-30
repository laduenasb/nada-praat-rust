# SPDX-License-Identifier: GPL-3.0-or-later
# dwtools/MixingMatrix.cpp y LPC/Formant_extensions.cpp
for ni in (1, 2, 3, 4, 6):
    for no in (1, 2, 4, 6):
        x = caso('CREATE_ONE__MixingMatrix_createSimple', 'MixingMatrix_createSimple', [], 'Create simple MixingMatrix',
                 ('m', ni, no, ' '.join(['sqrt(2)/2', *[str(i-1) for i in range(1, ni*no)]])))
        cambia('MODIFY_EACH__MixingMatrix_setStandardChannelInterpretation', 'MixingMatrix_setStandardChannelInterpretation', x, 'Set standard channel interpretation')
        for channel in (1, ni, ni+1):
            cambia('MODIFY_EACH__MixingMatrix_multiplyInputChannel', 'MixingMatrix_multiplyInputChannel', x, 'Multiply input channel', (channel, -2.5))
for coeff in ('1 2', '1 2 3 4 5', '1 2 3 sqrt('):
    caso('CREATE_ONE__MixingMatrix_createSimple', 'MixingMatrix_createSimple', [], 'Create simple MixingMatrix', ('m', 2, 2, coeff))
for form in ('ff0','ff2','ff3'):
    for bounds in ((0, 0, 1, 5), (0.02, 0.09, 2, 3), (50, 51, 1, 1)):
        for formula in ('self', 'self * 1.01', 'if row = 3 then 0 else self fi', 'if row mod 2 = 1 and self [row,col] / self [row+1,col] < 5 then 0 else self fi', 'if col > 1 then self[row,col-1] else self fi', 'invalidName'):
            cambia('MODIFY_EACH_WEAK__Formant_formula', 'Formant_formula', form, 'Formula', (*bounds, formula))
