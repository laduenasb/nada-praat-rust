# bash fragmentos.sh carpetaDeTrabajo : genera los 20 fragmentos igualados de la prueba (12 de flauta y 8 tal cual)
python(){ command python "$@" | tr -d "\r"; }; D="$(cd "$(dirname "$0")" && pwd)"; A="$D/../../Audios/Rag"; M="${A}_Malkauns_-_NCERT.ogg"; P="${A}_Puriya_-_NCERT.ogg"; mkdir -p "$1"; cd "$1" || exit 1
g(){ node "$D/guia.cjs" "$@"; }
k=0; for t in 95 340 620 910; do g Malkauns contemplativa prueba$k $t 40 na$k.wav bansuri sarangi & k=$((k+1)); done; for t in 400 560 720 1010; do g Malkauns khayal prueba$k $t 40 na$k.wav bansuri sarangi & k=$((k+1)); done; wait
python "$D/extraer.py" rA.json 3 v2 130.4 "$M" 140 166 "$M" 175 189 "$M" 203 217 & python "$D/extraer.py" rB.json 3 v2 130.4 "$M" 240 293 "$M" 310 357 "$M" 385 432 "$M" 445 490 &
python "$D/extraer.py" nA.json 3 v2 130.8 na0.wav 0 40 na1.wav 0 40 na2.wav 0 40 na3.wav 0 40 & python "$D/extraer.py" nB.json 3 v2 130.8 na4.wav 0 40 na5.wav 0 40 na6.wav 0 40 na7.wav 0 40 & wait
for x in rA rB nA nB; do node "$D/resintesis.cjs" $x.json f_$x & done
g Malkauns khayal oida1 640 18 t_n0.wav bansuri & g Marwa khayal oida2 900 18 t_n1.wav bansuri & g Marwa instrumental oida3 1050 18 t_n2.wav sitar & g Malkauns instrumental oida4 260 18 t_n3.wav sitar &
r(){ ffmpeg -v error -y -ss $2 -t 18 -i "$1" $3; }; r "$M" 262 t_r0.wav; r "$M" 326 t_r1.wav; r "$P" 210 t_r2.wav; r "$P" 540 t_r3.wav; wait
# mismo camino para todos: mono, mismo ancho de banda, mismo volumen, dos compresiones con pérdida y sin metadatos
for f in f_*.wav t_*.wav; do ( I=$(ffmpeg -v info -i $f -ac 1 -af "highpass=f=70,lowpass=f=9000,lowpass=f=9000,ebur128" -f null - 2>&1 | grep "I:" | tail -1 | grep -o "\-[0-9.]*"); G=$(python -c "print(round(-20-($I),2))"); L=$(ffprobe -v error -show_entries format=duration -of csv=p=0 $f | tr -d "\r"); F=$(python -c "print(float('$L')-.7)")
 ffmpeg -v error -y -i $f -ac 1 -ar 44100 -af "highpass=f=70,lowpass=f=9000,lowpass=f=9000,volume=${G}dB,alimiter=limit=0.89:level=0,afade=t=in:d=0.35,afade=t=out:st=$F:d=0.7" -c:a libvorbis -q:a 4 ${f%.wav}.ogg && ffmpeg -v error -y -i ${f%.wav}.ogg -map_metadata -1 -fflags +bitexact -c:a libmp3lame -b:a 96k -write_xing 0 -id3v2_version 0 ${f%.wav}.mp3 ) & [ $(( $(jobs -r | wc -l) )) -ge 9 ] && wait -n; done; wait; ls *.mp3 | wc -l
