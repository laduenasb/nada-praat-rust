form Referencia
    sentence archivo wav/real01.wav
endform
s = Read from file: archivo$

procedure serie: .nombre$, .tipo
    .x = Get time from frame number: 1
    .d = Get time step
    .n = Get number of frames
    appendInfoLine: .nombre$, " ", .x, " ", .d
    for .i to .n
        if .tipo = 1
            .v = Get value in frame: .i, "Hertz"
            appendInfoLine: .v
        elsif .tipo = 2
            .v = Get value in frame: .i
            appendInfoLine: .v
        else
            .t = Get time from frame number: .i
            .k = Get number of formants: .i
            .row$ = "F"
            for .j to .k
                .f = Get value at time: .j, .t, "Hertz", "Linear"
                .b = Get bandwidth at time: .j, .t, "Hertz", "Linear"
                .row$ += " " + string$(.f) + " " + string$(.b)
            endfor
            appendInfoLine: .row$
        endif
    endfor
    selectObject: s
endproc

To Pitch (raw autocorrelation): 0, 75, 600, 15, "no", 0.03, 0.45, 0.01, 0.35, 0.14
@serie: "pitch_ac", 1
cc = To Pitch (raw cross-correlation): 0, 75, 600, 15, "no", 0.03, 0.45, 0.01, 0.35, 0.14
@serie: "pitch_cc", 1
To Pitch (filtered autocorrelation): 0, 50, 800, 15, "no", 0.03, 0.09, 0.50, 0.055, 0.35, 0.14
@serie: "pitch_acf", 1
To Pitch (filtered cross-correlation): 0, 50, 800, 15, "no", 0.03, 0.09, 0.50, 0.055, 0.35, 0.14
@serie: "pitch_ccf", 1
To Pitch (shs): 0.01, 50, 15, 1250, 15, 0.84, 600, 48
@serie: "pitch_shs", 1
To Pitch (shs): 0.01, 70, 4, 2500, 10, 0.9, 900, 60
@serie: "pitch_shs2", 1
To Pitch (SPINET): 0.01, 0.04, 70, 5000, 80, 500, 15
@serie: "pitch_spinet", 1
To Intensity: 75, 0, "yes"
@serie: "intensidad", 2
To Formant (burg): 0, 5, 5000, 0.025, 50
@serie: "formantes", 3
To Harmonicity (cc): 0.01, 75, 0.1, 1.0
@serie: "hnr_cc", 2
To Harmonicity (ac): 0.01, 75, 0.1, 4.5
@serie: "hnr_ac", 2

plusObject: cc
pp = To PointProcess (cc)
n = Get number of points
appendInfoLine: "pulsos"
for i to n
    t = Get time from index: i
    appendInfoLine: t
endfor
a = Get jitter (local): 0,0,0.0001,0.02,1.3
b = Get jitter (local, absolute): 0,0,0.0001,0.02,1.3
c = Get jitter (rap): 0,0,0.0001,0.02,1.3
d = Get jitter (ppq5): 0,0,0.0001,0.02,1.3
ee = Get jitter (ddp): 0,0,0.0001,0.02,1.3
appendInfoLine: "jitter ", a, " ", b, " ", c, " ", d, " ", ee
plusObject: s
a = Get shimmer (local): 0,0,0.0001,0.02,1.3,1.6
b = Get shimmer (local_dB): 0,0,0.0001,0.02,1.3,1.6
c = Get shimmer (apq3): 0,0,0.0001,0.02,1.3,1.6
d = Get shimmer (apq5): 0,0,0.0001,0.02,1.3,1.6
ee = Get shimmer (apq11): 0,0,0.0001,0.02,1.3,1.6
f = Get shimmer (dda): 0,0,0.0001,0.02,1.3,1.6
appendInfoLine: "shimmer ", a, " ", b, " ", c, " ", d, " ", ee, " ", f
selectObject: s
To Spectrum: "yes"
a = Get centre of gravity: 2
b = Get standard deviation: 2
c = Get skewness: 2
d = Get kurtosis: 2
appendInfoLine: "espectro ", a, " ", b, " ", c, " ", d
selectObject: s
To PowerCepstrogram: 60, 0.002, 5000, 50
cpps = Get CPPS: "no", 0.01, 0.001, 60, 330, 0.05, "Parabolic", 0.001, 0, "Straight", "Robust"
ls = Get CPPS: "yes", 0.02, 0.0005, 60, 330, 0.05, "Parabolic", 0.001, 0.05, "Exponential decay", "Least squares"
siegel = Get CPPS: "no", 0.01, 0.001, 60, 330, 0.05, "Parabolic", 0.001, 0, "Straight", "Robust (Siegel)"
appendInfoLine: "cpps ", cpps, " ", ls, " ", siegel
