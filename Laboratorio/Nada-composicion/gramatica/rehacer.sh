# bash rehacer.sh <carpeta temporal> · rehace todo. Las transcripciones completas se quedan en la carpeta temporal a propósito
cd "$(dirname "$0")"; export PYTHONUTF8=1; T="$1"; mkdir -p "$T"
node transcribe.cjs "$T/tr.json"
python gramatica.py "$T/tr.json" gramatica.json --sin-reserva      # la que se puede integrar
python gramatica.py "$T/tr.json" gramatica-todos.json              # solo consulta
python fiabilidad.py "$T/tr.json" --sin-reserva; python identifica.py "$T/tr.json" N --sin-reserva; python identifica.py "$T/tr.json" A --sin-reserva
node transcribe_nada.cjs "$T/nada.json" 3; python compara.py "$T/tr.json" "$T/nada.json" --sin-reserva; python juzga.py "$T/tr.json" "$T/nada.json" --sin-reserva
node transcribe_nada.cjs "$T/nuevos.json" 3 ragas_nuevos.js Durga,Darbari,Kedar,Hansadhwani,Hindol,Gujari,Multani,Madhuvanti,Patdeep,Jaunpuri,Puriya,Bageshri; python juzga.py "$T/tr.json" "$T/nuevos.json" --sin-reserva
node prueba_nuevos.cjs 2; EXTRA=correcciones.js node prueba_nuevos.cjs 2 Bhairav,Marwa,Yaman,Todi; node prueba_negativa.cjs 2
