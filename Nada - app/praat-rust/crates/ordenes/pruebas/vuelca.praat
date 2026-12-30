procedure vuelca: .i
	selectObject: .i
	.n$ = selected$ ()
	.c$ = extractWord$ (.n$, "")
	appendInfoLine: "== ", .n$
	.t$ = Info
	appendInfoLine: replace_regex$ (replace_regex$ (.t$, "Date: [^\n]*\n", "", 0), "Object id: [^\n]*\n", "", 0)
	if index (" Matrix Sound Spectrogram Spectrum Cochleagram TableOfReal Distributions ", " " + .c$ + " ")
		@celdas: .i, object [.i].nrow, object [.i].ncol, "row, col"
	elsif index (" Harmonicity Intensity Ltas Excitation VocalTract ", " " + .c$ + " ")
		@celdas: .i, 1, object [.i].ncol, "col"
	endif
	selectObject: .i
	if .c$ = "TableOfReal" or .c$ = "Distributions"
		for .k to object [.i].ncol
			.x$ = Get column label: .k
			appendInfo: .x$, "|"
		endfor
		for .k to object [.i].nrow
			.x$ = Get row label: .k
			appendInfo: .x$, "|"
		endfor
		appendInfoLine: ""
	elsif index (" RealTier PitchTier IntensityTier DurationTier AmplitudeTier ", " " + .c$ + " ")
		.n = Get number of points
		for .k to min (.n, 400)
			.t = Get time from index: .k
			.v = Get value at index: .k
			appendInfoLine: .t, " ", .v
		endfor
	elsif .c$ = "PointProcess"
		.n = Get number of points
		for .k to min (.n, 400)
			.t = Get time from index: .k
			appendInfoLine: .t
		endfor
	elsif .c$ = "TextGrid"
		.n = Get number of tiers
		for .k to .n
			.x$ = Get tier name: .k
			.p = Is interval tier: .k
			appendInfoLine: .p, " ", .x$
			if .p
				.m = Get number of intervals: .k
				for .j to .m
					.a = Get start time of interval: .k, .j
					.b = Get end time of interval: .k, .j
					.x$ = Get label of interval: .k, .j
					appendInfoLine: .a, " ", .b, " ", .x$
				endfor
			else
				.m = Get number of points: .k
				for .j to .m
					.a = Get time of point: .k, .j
					.x$ = Get label of point: .k, .j
					appendInfoLine: .a, " ", .x$
				endfor
			endif
		endfor
	elsif .c$ = "IntervalTier" or .c$ = "TextTier"
		.o = Into TextGrid
		@vuelca2: .o
	elsif .c$ = "Table"
		.m = Get number of rows
		.n = Get number of columns
		for .k to .n
			.x$ [.k] = Get column label: .k
			appendInfo: .x$ [.k], "|"
		endfor
		appendInfoLine: ""
		for .j to min (.m, 200)
			for .k to .n
				appendInfo: object$ [.i, .j, .k], "|"
			endfor
			appendInfoLine: ""
		endfor
	elsif .c$ = "Strings"
		.n = Get number of strings
		for .k to min (.n, 300)
			.x$ = Get string: .k
			appendInfoLine: .x$
		endfor
	elsif .c$ = "Pitch"
		.o = Down to PitchTier
		@vuelca2: .o
		selectObject: .i
		.o = To Matrix
		@vuelca2: .o
	elsif .c$ = "Formant"
		.o = Down to Table: "yes", "yes", 17, "yes", 17, "yes", 17, "yes"
		@vuelca2: .o
	elsif .c$ = "FormantTier" and extractNumber (.t$, "Number of points: ") > 0
		.o = Down to TableOfReal: "yes", "yes"
		@vuelca2: .o
	elsif .c$ = "FormantGrid"
		.o = To Formant: 0.05, 0.1
		@vuelca2: .o
	elsif .c$ = "WordList"
		.o = To Strings
		@vuelca2: .o
	elsif .c$ = "Manipulation"
		nocheck Extract pulses
		if numberOfSelected ("PointProcess") = 1
			@vuelca2: selected ("PointProcess")
		endif
		selectObject: .i
		nocheck Extract pitch tier
		if numberOfSelected ("PitchTier") = 1
			@vuelca2: selected ("PitchTier")
		endif
		selectObject: .i
		nocheck Extract duration tier
		if numberOfSelected ("DurationTier") = 1
			@vuelca2: selected ("DurationTier")
		endif
	elsif .c$ = "SpectrumTier"
		.o = Down to Table
		@vuelca2: .o
	elsif .c$ = "PairDistribution"
		.o = To Table
		@vuelca2: .o
	elsif .c$ = "Transition"
		.o = To Matrix
		@vuelca2: .o
	elsif .c$ = "Photo"
		.o = Extract red
		@vuelca2: .o
		selectObject: .i
		.o = Extract transparency
		@vuelca2: .o
	endif
endproc
procedure celdas: .i, .f, .c, .q$
	.n = .f * .c
	.p = max (1, floor (.n / 300))
	.o = Create simple Matrix: "v", .f, .c, "object [" + string$ (.i) + ", " + .q$ + "]"
	.m## = Get all values
	Remove
	.k = 0
	while .k < .n
		.a = .k div .c + 1
		.b = .k mod .c + 1
		appendInfo: .m## [.a, .b], " "
		if .k < 8 or .k > .n - 12
			.k += 1
		else
			.k += .p
		endif
	endwhile
	appendInfoLine: ""
endproc
procedure todos
	todos.id# = selected# ()
	for todos.q to size (todos.id#)
		@vuelca: todos.id# [todos.q]
	endfor
	if size (todos.id#)
		selectObject: todos.id#
	endif
endproc
