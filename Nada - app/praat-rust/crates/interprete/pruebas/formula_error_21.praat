m = Create simple Matrix: "xy", 2, 2, "x*y"
Formula: "if self then 1 else 0 fi + foo"
for r to 2
for c to 2
appendInfo: object [m, r, c], " "
endfor
endfor
