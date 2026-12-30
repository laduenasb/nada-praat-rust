# SPDX-License-Identifier: GPL-3.0-or-later
# artsynth/praat_Artsynth.cpp
neutral = caso('NEW1_Art_create', 'Art_create', [], 'Create Articulation', ('a',))
speakers = [caso('NEW1_Speaker_create', 'Speaker_create', [], 'Create Speaker', ('s', kind, count))
            for kind in ('female', 'male', 'child') for count in ('1', '2', '10')]
for duration in (0.002, 0.025):
    word = caso('NEW1_Artword_create', 'Artword_create', [], 'Create Artword', ('w', duration))
    for muscle in ('Lungs', 'Interarytenoid', 'Genioglossus', 'Buccinator'):
        for time_, level in ((0.8, 1.2), (0.0, 0.15), (0.4, -0.08), (0.4, 0.33), (1.5, 0.1)):
            word = cambia('MODIFY_EACH_Artword_setTarget', 'Artword_setTarget', word, 'Set target', (time_ * duration, level, muscle))
        for time_ in (-0.1, 0, 0.4, 0.55, 1, 2):
            valor('REAL_Artword_getTarget', 'Artword_getTarget', word, 'Get target...', (time_ * duration, muscle))
    for time_ in (0, 0.55, 0.8, 1.1):
        slice_ = caso('CONVERT_EACH_Artword_to_Art', 'Artword_to_Art', word, 'To Art (slice)', (time_ * duration,))
    for speaker in speakers:
        for articulation in (neutral, slice_):
            caso('CONVERT_TWO_Art_Speaker_to_VocalTract', 'Art_Speaker_to_VocalTract', [articulation, speaker], 'To VocalTract')
        args_ = (22050, 25, *([0] * 9))
        caso('NEW1_Artword_Speaker_to_Sound', 'Artword_Speaker_to_Sound', [word, speaker], 'To Sound', args_, (*args_, 0), **sem)
    for k in range(1, 10):
        args_ = (44100, 20, *(35 + k if i == k else 0 for i in range(1, 10)))
        caso('NEW1_Artword_Speaker_to_Sound', 'Artword_Speaker_to_Sound', [word, speakers[1]], '=To Sound...', args_, (*args_, k), despues='res = selected (2)', **sem)
