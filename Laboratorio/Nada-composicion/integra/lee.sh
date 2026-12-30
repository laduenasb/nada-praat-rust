# lee.sh archivo...: positivo = gana la carpeta nueva (el juez resta segunda menos primera)
for f in "$@"; do echo "== $f"|sed 's#.*/##'; grep "Error" "$f"; grep "IC95" "$f" | cut -c1-90; grep "por forma" "$f" | sed 's/ \[[^]]*\]//g; s/^ *por forma: //' | cut -c1-260; done
