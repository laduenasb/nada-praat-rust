writeInfoLine: 1
runScriptWithForm: "partes/nieto.praat"
appendInfoLine: "vuelta ", right$ (defaultDirectory$, 7)
setWorkingDirectory: "partes"
appendInfoLine: fileNames$# ("*.txt")
runScriptWithForm: "roto.praat"
