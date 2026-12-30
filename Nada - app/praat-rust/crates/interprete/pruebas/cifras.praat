# Últimas cifras de lo que calcula la propia Formula
for i to 400
	a = i * 0.731 - 90
	b = 0.1 + i * 0.0137
	appendInfoLine: a mod b, " ", a div b, " ", a ^ 2, " ", b ^ 0.37, " ", b ^ -3, " ", log2 (b), " ", ln (b), " ", exp (a / 30), " ", sigmoid (b), " ", arctan2 (a, b)
endfor
for n from 2 to 9
	appendInfoLine: linear# (0.1, 0.77, n), "|", linear# (0.1, 0.77, n, 1), "|", between_count# (0.1, 0.77, n), "|", from_to_count# (0.1, 0.77, n)
	x# = linear# (0.1, 3.77, n)
	y# = x# * x# - 1 / x#
	appendInfoLine: sum (x#), " ", mean (y#), " ", stdev (y#), " ", center (x#), " ", norm (y#), " ", norm (y#, 3), " ", inner (x#, y#), " ", correlation (x#, y#), " ", quantile (y#, 0.3)
	appendInfoLine: softmax# (y#), "|", outer## (x#, y#), "|", mul# (outer## (x#, y#), y#), "|", rowSums# (outer## (x#, y#))
endfor
