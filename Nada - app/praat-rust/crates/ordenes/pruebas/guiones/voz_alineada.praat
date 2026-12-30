# Voz sintética y alineación (dwtools/SpeechSynthesizer.cpp, SpeechSynthesizer_and_TextGrid.cpp; TextGrid_anySound_alignInterval). Se pasa a Praat.exe y a praat-rust y se compara la salida.
# Male3 y no Female2 para la «grabación»: el ruido de Female2 cambia con el reloj, también en Praat.
procedure vuelca
  n = numberOfSelected ( )
  for i to n
    id [i] = selected (i)
  endfor
  for i to n
    selectObject: id [i]
    x$ = selected$ ( )
    appendInfoLine: "== ", x$
    if startsWith (x$, "Sound")
      m = Get number of samples
      appendInfo: m, " "
      for j to m
        appendInfo: object [id [i], 1, j], " "
      endfor
      appendInfoLine: ""
    elsif startsWith (x$, "TextGrid")
      t = Get number of tiers
      for k to t
        nn$ = Get tier name: k
        m = Get number of intervals: k
        appendInfoLine: "tier ", k, " ", nn$
        for j to m
          a = Get start time of interval: k, j
          b = Get end time of interval: k, j
          c$ = Get label of interval: k, j
          appendInfoLine: a, " ", b, " <", c$, ">"
        endfor
      endfor
    elsif startsWith (x$, "Table")
      a$ = List: "yes"
      appendInfoLine: a$
    endif
  endfor
endproc
procedure caso: .lengua$, .texto$, .hz
  s = Create SpeechSynthesizer: .lengua$, "Male1"
  Speech output settings: .hz, 0.01, 1.2, 1.0, 160, "IPA"
  To Sound: .texto$, "yes"
  @vuelca
  Debug: "no", -2
  selectObject: s
  To Sound: .texto$, "yes"
  Debug: "no", 0
  @vuelca
  selectObject: s
  a$ = Get phonemes from text: .texto$
  b$ = Get phonemes from text (space-separated): .texto$
  appendInfoLine: a$, " | ", b$
  # otra voz como «grabación», más lenta y con silencios a los lados
  f = Create SpeechSynthesizer: .lengua$, "Male3"
  Speech output settings: .hz, 0.05, 1.0, 1.0, 130, "IPA"
  To Sound: .texto$, "no"
  r = selected ("Sound")
  q1 = Create Sound from formula: "q1", 1, 0, 0.4, .hz, "0.0001*sin(x*300)"
  q2 = Create Sound from formula: "q2", 1, 0, 0.5, .hz, "0.0001*sin(x*200)"
  selectObject: q1, r
  c1 = Concatenate
  selectObject: q2
  q3 = Copy: "q3"
  selectObject: c1, q3
  c = Concatenate
  Rename: "voz"
  @vuelca
  g = To TextGrid: "frase puntos", "puntos"
  Set interval text: 1, 1, .texto$
  selectObject: s, c, g
  al = To TextGrid (align): 1, 1, 1, -35, 0.1, 0.1
  @vuelca
  selectObject: s
  Speech output settings: .hz, 0.01, 1.2, 1.0, 160, "IPA"
  selectObject: s, c, g
  al = To TextGrid (align,trim): 1, 1, 1, -35, 0.1, 0.1, 0.08
  @vuelca
  selectObject: s, g
  To Sound: 1, 1, "yes"
  @vuelca
  selectObject: g, c
  Align interval: 1, 1, .lengua$, "yes", "yes"
  selectObject: g
  d = Extract one tier: 1
  selectObject: g
  nt = Get number of tiers
  for k to nt
    if k <> 4
    n$ = Get tier name: k
    m = Get number of intervals: k
    appendInfoLine: "capa ", n$
    for j to m
          a = Get start time of interval: k, j
          b = Get end time of interval: k, j
          c$ = Get label of interval: k, j
          appendInfoLine: a, " ", b, " <", c$, ">"
    endfor
    endif
  endfor
  select all
  Remove
endproc
@caso: "English (Great Britain)", "This is some text to align, spoken slowly.", 22050
@caso: "Spanish (Spain)", "Hola, me llamo Ana y vivo en Madrid.", 16000
@caso: "Hindi", "भारतीय शास्त्रीय संगीत बहुत सुंदर है।", 44100
@caso: "French (France)", "Bonjour madame, je suis là.", 22050
@caso: "German", "Guten Tag, wie geht es Ihnen heute?", 44100
# errores
procedure falla: .orden$
  nocheck '.orden$'
  appendInfoLine: .orden$, " -> ", numberOfSelected ( )
endproc
s = Create SpeechSynthesizer: "English (Great Britain)", "Male1"
To Sound: "One. Two three. Four five six.", "no"
c = selected ("Sound")
Rename: "largo"
g = To TextGrid: "a b", "b"
Insert boundary: 1, 1
Set interval text: 1, 1, "One. Two three."
Insert boundary: 1, 1.9
Set interval text: 1, 3, "Four five six."
t = Create TextGrid: 0, 1, "a", ""
selectObject: c, g
for a to 3
  Align interval: 1, a, "English (Great Britain)", "yes", "yes"
endfor
selectObject: g
@vuelca2
procedure vuelca2
  nt = Get number of tiers
  for k to nt
    int = Is interval tier: k
    if int
      m = Get number of intervals: k
      for j to m
        a1 = Get start time of interval: k, j
        b1 = Get end time of interval: k, j
        c$ = Get label of interval: k, j
        appendInfoLine: k, " ", a1, " ", b1, " <", c$, ">"
      endfor
    endif
  endfor
endproc
selectObject: c, g
Align interval: 1, 1, "Spanish (Spain)", "yes", "no"
Align interval: 1, 3, "English (Great Britain)", "no", "yes"
selectObject: g
@vuelca2
selectObject: s, c, g
al = To TextGrid (align): 1, 1, 3, -35, 0.1, 0.1
@vuelca2
