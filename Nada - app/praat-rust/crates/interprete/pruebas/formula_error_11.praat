m = Create simple Matrix: "xy", 2, 2, "x*y"
Formula: "object [m, 5, 5] + object [m, row]"
for r to 2
for c to 2
appendInfo: object [m, r, c], " "
endfor
endfor
