# bash fragmentos3.sh carpetaDeTrabajo jasraj.mp3 moonlight.mp3 veena.mp3 shiv.mp3 : tercera ronda. 12 fraseos con la misma flauta (Jasraj, Joshi, Nāda) y 8 fragmentos de rudra veena tal cual (4 reales, 4 de Nāda)
python(){ command python "$@" | tr -d "\r"; }; D="$(cd "$(dirname "$0")" && pwd)"; J="$2"; L="$3"; V="$4"; H="$5"; mkdir -p "$1"; cd "$1" || exit 1
g(){ node "$D/guia.cjs" "$@"; }
k=0; for q in "Bhairav 95" "Bhimpalasi 340" "Yaman 620"; do set -- $q; g $1 contemplativa ter$k $2 40 na$k.wav bansuri sarangi & k=$((k+1)); done; for q in "Bhairav 430" "Bhimpalasi 720" "Yaman 1010"; do set -- $q; g $1 khayal ter$k $2 40 na$k.wav bansuri sarangi & k=$((k+1)); done
i=0; for q in "w11 260" "w12 420" "w13 640" "w14 820"; do set -- $q; g Yaman dhrupad $1 $2 18 t_n$i.wav veena & i=$((i+1)); done; wait
i=0; for t in 860 1250 1520 2030; do ffmpeg -v error -y -ss $t -t 18 -i "$V" -vn t_r$i.wav & i=$((i+1)); done
e(){ python "$D/extraer.py" "$@"; }; T="v2"
e x0.json 1 $T 139.2 "$J" 12 100 & e x1.json 1 $T 140.6 "$H" 20 108 & e x2.json 1 $T 139.2 "$L" 1840 1950 & e y0.json 1 $T 139.2 "$J" 250 330 & e y1.json 1 $T 140.6 "$H" 420 520 & e y2.json 1 $T 139.2 "$L" 2150 2230 &
SA=(117.3 0 0); wait
for k in 0 1 2 3 4 5; do sa=$(node -e "const M=require(process.argv[1]);console.log(M.ajustes(['Bhairav','Bhimpalasi','Yaman'][process.argv[2]%3],'sarangi').sa)" "$D/guia.cjs" $k); o=$([ $k -lt 3 ] && echo u$k || echo w$((k-3))); e $o.json 1 $T $sa na$k.wav 0 40 & done; wait
j(){ node -e "const fs=require('fs');fs.writeFileSync(process.argv[1],JSON.stringify([0,1,2].flatMap(i=>JSON.parse(fs.readFileSync(process.argv[2]+i+'.json')))))" $1.json $2; }
j rA x; j rB y; j nA u; j nB w; for x in rA rB nA nB; do FONDO=Yaman node "$D/resintesis.cjs" $x.json f_$x & done; wait
# mismo camino para todos. A la veena se le suma además el mismo soplo de cinta y el mismo ancho de banda, para que no la delate la limpieza
for f in ${SOLO:-f_*.wav t_*.wav}; do ( W=9000; N=9000; Z=0; case $f in t_*) W="3300,lowpass=f=3300,lowpass=f=3300"; N=4500; Z=0.010;; esac
 ffmpeg -v error -y -i $f -ac 1 -ar 44100 -af "highpass=f=70,lowpass=f=$W,lowpass=f=$W" p_$f; I=$(ffmpeg -v info -i p_$f -af ebur128 -f null - 2>&1 | grep "I:" | tail -1 | grep -o "\-[0-9.]*"); G=$(python -c "print(round(-20-($I),2))"); X=$(ffprobe -v error -show_entries format=duration -of csv=p=0 $f | tr -d "\r"); F=$(python -c "print(float('$X')-.7)")
 ffmpeg -v error -y -i p_$f -f lavfi -t $X -i "anoisesrc=c=pink:r=44100:a=1" -filter_complex "[0]volume=${G}dB[a];[1]volume=$Z,lowpass=f=$N[b];[a][b]amix=2:duration=first:normalize=0,alimiter=limit=0.89:level=0,afade=t=in:d=0.35,afade=t=out:st=$F:d=0.7" -c:a libvorbis -q:a 4 ${f%.wav}.ogg && ffmpeg -v error -y -i ${f%.wav}.ogg -map_metadata -1 -fflags +bitexact -c:a libmp3lame -b:a 96k -write_xing 0 -id3v2_version 0 ${f%.wav}.mp3 ) & [ $(jobs -r | wc -l) -ge 7 ] && wait -n; done; wait; ls f_*.mp3 t_*.mp3 | wc -l
