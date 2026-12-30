from comparar import tabla
FR, DE, HI = 'French (France)', 'German', 'Hindi'
FRASES = {
EN: ['The quick brown fox jumps over the lazy dog.', 'She sells sea shells by the sea shore, doesn’t she?', 'In 1984, Dr. Smith paid $3,250.75 for 12 books; that was 15% more than usual!',
     'Tabla, sitar and tanpura: the three instruments of the evening concert.', 'I’ve read the record. Please record it again at 10:45 a.m.', 'WHO and NASA are acronyms, but UNESCO is one too.', 'Wait... what?! No way.',
     'The 1st, 2nd, 3rd and 21st of May 2026.', 'He said: “I live here”, and they live there.'],
ES: ['El pingüino Wenceslao hizo kilómetros bajo exhaustiva lluvia y frío.', 'Buenos días, ¿a qué hora sale el tren de las 14:35?', 'Tengo 1.234.567 razones y 3,14 dudas; ¡ninguna es buena!', 'La música clásica de la India tiene ragas y talas.',
     'En 1998 cumplí 21 años, y el 2º premio fue para mí.', 'Dr. García vive en la C/ Mayor nº 5, 3º izq.', 'Que llueva, que llueva, la Virgen de la Cueva.'],
FR: ['Les sanglots longs des violons de l’automne.', 'Il est 17 h 45 ; j’ai payé 92,80 euros.', 'Où êtes-vous allés hier soir, mes amis ?', 'Un bon vin blanc vaut quatre-vingt-dix francs.', 'L’œuvre complète est à la bibliothèque.'],
DE: ['Zwölf Boxkämpfer jagen Viktor quer über den großen Sylter Deich.', 'Am 3. Oktober 1990 kamen 1.500.000 Menschen.', 'Ich weiß nicht, was soll es bedeuten.', 'Die Geschwindigkeitsbegrenzung beträgt 130 km/h!', 'Hast du die Straße gesehen?'],
HI: ['नमस्ते, आप कैसे हैं?', 'भारतीय शास्त्रीय संगीत बहुत सुंदर है।', 'राग यमन शाम को गाया जाता है।', 'मेरे पास १२३ और 456 रुपये हैं।', 'तबला, सितार और तानपूरा।'],
}
T = 'This is a test of the voice, number 42.'
SSML = ['<speak>Hello <break time="300ms"/> world.</speak>', '<prosody rate="slow" pitch="high">Slow and high</prosody> and normal.', '<prosody rate="150%" volume="loud">Quick</prosody>, <emphasis level="strong">really</emphasis> quick.',
    'Say <say-as interpret-as="characters">abc</say-as> and <say-as interpret-as="ordinal">12</say-as>.', '<p>First paragraph.</p><p><s>One.</s><s>Two.</s></p>', '<voice name="spanish">Hola amigo.</voice> Hello friend.',
    '<voice xml:lang="fr">Bonjour madame.</voice> Good morning.', '<sub alias="World Wide Web">WWW</sub> is old.', 'a &lt; b &amp; c &gt; d &#233;', '<audio src="nada.wav">missing sound</audio> after.', '<speak xml:lang="de">Guten Tag.</speak>',
    'Phonemes: [[h@l\'oU]] and text.', '<phoneme alphabet="espeak" ph="h@l\'oU">x</phoneme> end.', '<break strength="x-strong"/>Pause.<break/>']
RAROS = [' ', '.', '?!', '...', 'a', 'I', '1', '0', '-5', '3.1415926', '007', '1,000,000', '12345678901234567890', '1/2', '50%', '€20', '#tag @user', 'a_b_c', 'e-mail@example.com', 'http://www.praat.org/index.html', 'XIV', 'Mr. Mrs. Ms.', 'U.S.A.', 'the the the',
    'supercalifragilisticexpialidocious', 'xkcd qwrtp', 'ñandú', 'Привет', '你好', 'مرحبا', '😀 smile', 'one\ntwo\n\nthree', 'tab\there', '(parenthesis) [bracket] {brace}', 'A' * 60, 'word ' * 80, 'don\'t can\'t won\'t', 'HELLO', 'iPhone McDonald', '10:30 5pm', '+34 600 123 456', '2 + 2 = 4', '…', '—dash—', '\'quoted\'']
def todas():
    n = lambda t, o, k: [f.split('\t')[0] for f in praat(t, f'Tabulate SpeechSynthesizer {o} properties\nn = Get number of rows\nfor i to n\na$ = Get value: i, "{k}"\nappendInfoLine: a$, tab$\nendfor\n').splitlines()]
    return n('idiomas_s', 'language', 'language name'), n('voces_s', 'voice', 'voice name')
if len(sys.argv) > 1 and sys.argv[1] in ('idiomas', 'voces', 'fonemas', 'numeros', 'propias'): IDIOMAS, VOCES = todas()
else: IDIOMAS, VOCES = [], []
CASOS = {
'uno': [c('Hello world.'), c('This is some text.'), c('Hola, ¿cómo estás?', ES), c('El perro corre por la calle.', ES)],
'frases': [c(t, l) for l in FRASES for t in FRASES[l]],
'ajustes': [c(FRASES[l][0], l, v, hz=hz, pausa=p, tono=t, rango=r, ppm=w, salida=s) for l, v, hz, p, t, r, w, s in [(EN, 'Female1', 44100, 0.01, 1, 1, 80, 1), (EN, 'Male3', 16000, 0.05, 0.5, 0, 120, 1), (EN, 'Female3', 22050, 0, 2, 2, 260, 2), (EN, 'Male1', 22050, 0.2, 1.3, 0.7, 450, 1),
    (ES, 'Female2', 44100, 0.03, 1.2, 1.5, 350, 2), (ES, 'Male5', 11025, 0.01, 0.8, 0.5, 200, 1), (ES, 'Male1', 22050, 0.01, 1, 1, 399, 2), (FR, 'Female4', 22050, 0.01, 1.7, 0.2, 90, 2), (DE, 'Male7', 48000, 0.01, 0.6, 1.9, 300, 1), (HI, 'Female5', 22050, 0.02, 1.1, 1.1, 150, 2)]]
    + [c(T, ppm=w) for w in (80, 100, 160, 175, 220, 300, 359, 360, 400, 450)] + [c(T, entrada=e, salida=s) for e in (1, 2, 3) for s in (1, 2)] + [c("h@l'oU w'3:ld", entrada=2), c("[[h@l'oU]] w'3:ld", entrada=2), c('<b>x</b> & y', entrada=1)],
'ssml': [c(t, voz=v) for t in SSML for v in ('Male1',)],
'raros': [c(t, l) for l in (EN, ES) for t in RAROS],
'voces': [c('A voice speaks here, softly.', voz=v) for v in VOCES],
'idiomas': [c(t, l) for l in IDIOMAS for t in ['Tabla 12, sitar 345? No.']],
'fonemas': [c('Good morning everyone.', EN, fonemas=f) for f in IDIOMAS[::9]],
}
PROPIAS = {'Russian': 'Добрый вечер, меня зовут Анна. Мне 25 лет.', 'Greek': 'Καλημέρα, τι κάνετε;', 'Arabic': 'مرحبا، كيف حالك اليوم؟', 'Persian': 'سلام، حال شما چطور است؟', 'Bengali': 'আমি বাংলায় গান গাই।', 'Tamil': 'வணக்கம், எப்படி இருக்கிறீர்கள்?', 'Telugu': 'నమస్కారం, మీరు ఎలా ఉన్నారు?',
 'Kannada': 'ನಮಸ್ಕಾರ, ಹೇಗಿದ್ದೀರಾ?', 'Malayalam': 'നമസ്കാരം, സുഖമാണോ?', 'Gujarati': 'નમસ્તે, તમે કેમ છો?', 'Punjabi': 'ਸਤ ਸ੍ਰੀ ਅਕਾਲ, ਤੁਸੀਂ ਕਿਵੇਂ ਹੋ?', 'Marathi': 'नमस्कार, तुम्ही कसे आहात?', 'Nepali': 'नमस्ते, तपाईंलाई कस्तो छ?', 'Urdu': 'آپ کیسے ہیں؟', 'Hebrew': 'שלום, מה שלומך?',
 'Chinese (Mandarin, latin as English)': '你好，今天天气很好。一共12个。', 'Chinese (Cantonese)': '你好，今日天氣好好。', 'Japanese': 'こんにちは、おげんきですか。カタカナ', 'Korean': '안녕하세요, 저는 학생입니다.', 'Vietnamese (Northern)': 'Xin chào, bạn có khỏe không?', 'Thai': 'สวัสดีครับ', 'Turkish': 'Günaydın, İstanbul’da hava güzel. 3. kat.',
 'Polish': 'Dzień dobry, w Szczebrzeszynie chrząszcz brzmi w trzcinie. 21 zł.', 'Czech': 'Příliš žluťoučký kůň úpěl ďábelské ódy, 1985.', 'Hungarian': 'Jó napot, 1956-ban 3 almát ettem, 25-én 14:30-kor. A 3. ház.', 'Finnish': 'Hyvää päivää, 15. kesäkuuta 2024.', 'Swedish': 'God morgon, sjutton sköna sjuksköterskor.', 'Italian': 'Buongiorno, il 3 maggio alle 14:30 c’è il concerto.',
 'Portuguese (Portugal)': 'Bom dia, o avô comeu 2 maçãs e um pão.', 'Portuguese (Brazil)': 'Bom dia, coração! São 22 reais.', 'Dutch': 'Goedemorgen, ik heb 25 euro voor de schuur.', 'Danish': 'Rødgrød med fløde, 53 kroner.', 'Georgian': 'გამარჯობა, როგორ ხარ?', 'Armenian (East Armenia)': 'Բարև, ինչպես ես։', 'Amharic': 'ሰላም እንዴት ነህ',
 'Esperanto': 'Bonan tagon, ĉu vi ŝatas muzikon?', 'Welsh': 'Bore da, sut mae pawb heddiw?', 'Basque': 'Egun on, zer moduz zaude?', 'Catalan': 'Bon dia, vull 3 taronges i l’avi 2.', 'Ukrainian': 'Доброго ранку, як справи?', 'Sinhala': 'ආයුබෝවන්', 'Burmese': 'မင်္ဂလာပါ', 'Icelandic': 'Góðan daginn, þetta er 1. janúar.'}
faltan_ = [l for l in PROPIAS if IDIOMAS and l not in IDIOMAS]
if faltan_: print('no están en la lista:', faltan_)
CASOS['propias'] = [c(t, l) for l, t in PROPIAS.items() if l in IDIOMAS]
CASOS['numeros'] = [c('1, 21, 32, 99, 100, 101, 1999, 2.5, 3,7, 12.345, 1000000, 4. 7th', l, ppm=450) for l in IDIOMAS]
CASOS['etiquetas'] = [c(t) for t in ['<tts:style field="punctuation" mode="all">Well, yes; "no" (maybe)!</tts:style> done, ok.', '<tts:style field="capital_letters" mode="icon">Hello World ABC</tts:style>', '<tts:style field="capital_letters" mode="spelling">Hello World ABC</tts:style>', '<say-as interpret-as="tts:char">,</say-as> <say-as interpret-as="tts:key">F1</say-as> <say-as interpret-as="tts:key">shift_a</say-as>',
    '<say-as interpret-as="tts:digits">1234</say-as>, <say-as interpret-as="digits" detail="2">123456</say-as>', '<prosody pitch="+20%" range="x-high" volume="x-soft">a b c</prosody> <prosody pitch="80Hz">low</prosody><prosody rate="x-fast" pitch="-3st">d e</prosody>', '<voice gender="female" age="10">child</voice> <voice variant="2">two</voice><voice name="nada">none</voice>',
    '<speak>unclosed <prosody rate="fast"> tag', '</prosody> stray', '<unknown a="b">text</unknown>', '<!-- comment -->visible', '<?xml version="1.0"?><speak version="1.0" xml:lang="es-ES" xml:base="x/">Hola, esto es español.</speak>', '&nbsp;&copy;&#x41;&bad; &amp', '<audio src="a.wav"/>x', '<emphasis level="reduced">low</emphasis> <emphasis level="moderate">mid</emphasis> <emphasis>x</emphasis>', '<break time="2s"/><break time="100"/><break strength="none"/>b',
    '[[_^_ES hola]] [[_:]] x [[h\'aI %foo]]', '\u00ad soft\u00adhyphen \u200b zero', 'ᴀ ⓐ Ⅷ ½ ² ™ ☺ ☎ ✂ ʰ ˘ \u20dd ﷺ', '5 000 000 km², 25 °C', 'a\x01b\x02c', '\x0112S fast \x0150P high']]
