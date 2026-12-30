form: "Comparar"
    infile: "Audio", ""
    real: "Suelo", "100"
    real: "Paso", "0"
    boolean: "Restar", 1
endform
Read from file: audio$
To Intensity: suelo, paso, restar
n = Get number of frames
writeInfo: ""
for i to n
    t = Get time from frame number: i
    y = Get value in frame: i
    appendInfoLine: t, " ", y
endfor
