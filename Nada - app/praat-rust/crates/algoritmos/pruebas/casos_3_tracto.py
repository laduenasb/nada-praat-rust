# LPC/: tracto vocal.
vts = []
for k, (l, *_) in enumerate(lpcs[:8]):
    for j, t in enumerate((0.05, 0.2)):
        v = caso(C1 + 'LPC_to_VocalTract_slice', 'LPC_to_VocalTract_slice', l, 'To VocalTract (slice)', (t, 0.17)); vts.append((k, v))
        caso(C1 + 'LPC_to_VocalTract_slice_special', 'LPC_to_VocalTract_slice_special', l, 'To VocalTract (slice, special)', (t, 0.1, k % 2 == 0, j == 0))
        caso('NEW_VocalTract_to_Spectrum', 'VocalTract_to_Spectrum', v, 'To Spectrum', (513, 5000.0, 0.1, k % 2 == 0, j == 0))
        valor('QUERY_ONE_FOR_REAL__VocalTract_getLength', 'VocalTract_getLength', v, 'Get length')
        cambia('MODIFY_EACH__VocalTract_setLength', 'VocalTract_setLength', v, '=Set length', (0.1533,))
for i in range(0, len(vts), 2):
    a, b = vts[i][1], vts[i + 1][1]
    tt = caso(C1 + 'VocalTract_to_VocalTractTier', 'VocalTract_to_VocalTractTier', a, 'To VocalTractTier', (0.0, 1.0, 0.31))
    t2 = dato(f'tt{i}', 'VocalTractTier_addVocalTract', '@' + tt, '@' + b, 0.72)
    caso('MODIFY_FIRST_OF_ONE_AND_ONE__VocalTractTier_addVocalTract', 'VocalTractTier_addVocalTract', [tt, b], 'Add VocalTract', (0.72,), tipo='primero')
    for q in (tt, t2):
        for t in (0.1, 0.5, 0.72): caso(C1 + 'VocalTractTier_to_VocalTract', 'VocalTractTier_to_VocalTract', q, 'To VocalTract', (t,))
        caso(C1 + 'VocalTractTier_to_LPC', 'VocalTractTier_to_LPC', q, 'To LPC', (0.05,))
