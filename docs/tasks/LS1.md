# LS1: loading screen with running silhouettes (plan, approved by the user 2026-12-24)

## What the player sees
- Dark background over the whole window; white silhouettes run in the lower part, like the approved mock-up v7.
- All effects (dust, gust, splash) are one layer behind all characters.
- One random scene per load; it does not change during a load. Cooldown (user): after an animation (one character with one gadget) has been shown, 4 other loading screens must pass before it can appear again. If a scene type has nothing free, pick another type.

## Random rules (user, 2026-12-24)
| Scene | Who | Gadgets |
|---|---|---|
| chasing a monkey | one hero or both | nothing, net, club, slingshot, radar |
| chased by a monkey (always with the net) | one hero or both | nothing, club, slingshot, radar |
| alone | one hero | any, incl. flyer, swim, hoop, RC car (these four ONLY here) |

- The fleeing monkey holds nothing.
- Proposal: Spike or Jimmy takes Kei's place while the player is playing as him.

## Facts
- Loads take about 1-2 s, startup about 5 s (logs play_1224_0142 / 0156, GS frames per second; one sample per second, so rough).
- The game code runs on its own thread (ps2_runtime.cpp, gameThread); the window and its overlay are drawn by the main loop.
  [INFERRED] the overlay keeps moving while the game loads. Step 2 checks this first.
- The character change goes through the continue load 0x20C3F8; a warp goes through 0x20C378; a scene starts at 0x4DDFA4.

## Step 1: pictures (asset script, no engine code)
- Built from the player's own disc into git-ignored mods/loading/. Never in the repo.
- Per runner and move: one looping strip for the character, one for its effect. 60 frames a second, one brightness channel.
- Kei, Yumi, Spike, Jimmy x 9 moves, monkey x 2. Only the chosen scene is loaded into memory (at most 3 runners).
- Check: loops join without a jump, nothing is cut off at the picture edge, total size reported.

## Step 2: engine (Sonnet, .cpp only; one line in CMakeLists.txt for a new file)
- New file dev/loading_screen.cpp: reads mods/loading, picks the scene by the rules above, draws the effect strips and then the
  characters on the overlay. Files missing = today's behaviour.
- PS2X_LOADSCREEN=0 turns it off; PS2X_LOADSCREEN_SCENE=<n> forces a scene for testing.
- The next scene is prepared in the background, so showing it never adds a wait.
- First place: the character change. Shows at once with a short fade, leaves when the new area draws its first full frame.

## Step 3: the other loads
- EVERY load gets this screen (user, 2026-12-24): startup, save loading, level entry, doors, retry after losing a life, return to the hub.
- First list every load and what the game shows there now (swirl, briefing tunnel). Where the game has its own animation, show the user
  the list before replacing it.

- White screens (briefing tunnel): BLACK runners over the game's own white picture (user, 2026-12-24); same pictures, tinted.

- RULE (user, 2026-12-24): fill the empty black or white moments only; never replace the game's transitions. Doors 1 s minimum.

## Decided
- Shortest time on screen: 1.5 s (user, 2026-12-24). It can add up to about half a second on the quickest loads.

## Done when
- The user has seen every scene type in game; movement stays smooth during a load; steady 60 afterwards; no load is longer than
  before, apart from the shortest time above.
