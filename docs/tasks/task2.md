# Task T2: light animation presets (flicker, broken lamp, magic, candle, strobe)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T2.md, task id T2. Do T1 first if possible; if
the lamp record already has a `type` field keep it, otherwise just add the new fields next to the existing ones.
1. Per lamp add `anim` (0 steady, 1 candle flicker, 2 broken lamp, 3 pulse, 4 magic shimmer, 5 strobe), `animSpeed`,
   `animAmount`, plus an `animSeed` so lamps do not blink together. Save/load in *.lights.ini (missing = steady).
2. Compute a per frame multiplier (and optional colour shift) on the CPU from time: candle = smooth noise; broken lamp =
   mostly on with random sharp dropouts and short buzz flicker, sometimes dark for 0.2-1s; pulse = sine; magic = slow hue
   drift between two colours (add `color2` to the lamp) plus gentle brightness shimmer; strobe = square wave.
3. Apply to the lamp intensity (and beam brightness if the lamp has a beam) before upload. Use real time, not game time,
   so it also runs in pause/free camera.
4. F1 lamp panel: combo + speed + amount + colour2, and the preview always on. Named presets appear as combo labels.
