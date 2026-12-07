# Enhanced effects ready before the level shows
Intent (user): not faster loading; the level must not be seen until the enhanced effects (own sea, lighting) are in,
and no moments of the game may be lost.
## Approaches
- A. Cover the screen until ready, game keeps running. Rejected by user: loses moments of play.
- B. Freeze the game until ready. Keeps everything; risk to sound/timing, effects must progress while frozen.
- C. Only build sooner, keep original sea meanwhile. Effects would still be seen appearing.
Chosen (user approved): build during the game's own loading screen (C's early build); if still not ready, freeze the
game before the level's first frame (B) with the loading picture held; safety timeout about 5 s.
## Order
1. Measure per level entry (PS2X_READY_LOG=1): name change, data stable, first 3D frame, each effect ready,
   original sea removed. 2. Early build. 3. Freeze backstop sized from the measurement.
