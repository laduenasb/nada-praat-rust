# Imágenes leídas con «Read from file»: tamaño y cifras de cada color.
carpeta$ = "../../../../../../Laboratorio/praat-fuente/test/sys/"
for i to 2
  f$ = if i = 1 then carpeta$ + "paul.png" else carpeta$ + "paul.jpg" fi
  p = Read from file: f$
  x$ = Info
  appendInfoLine: replace_regex$ (x$, "Date.*", "", 1)
  for c to 4
    selectObject: p
    c$ = if c = 1 then "red" else if c = 2 then "green" else if c = 3 then "blue" else "transparency" fi fi fi
    Extract 'c$'
    nx = Get number of columns
    ny = Get number of rows
    s = 0
    for k to 4000
      ix = (k * 7919) mod nx + 1
      iy = (k * 104729) mod ny + 1
      v = Get value in cell: iy, ix
      s = (s * 31 + round (v * 255) + k) mod 1000000007
    endfor
    m = Get sum
    appendInfoLine: c$, " ", nx, " ", ny, " ", s, " ", m
  endfor
endfor
