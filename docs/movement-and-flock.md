# Movement and the flock

The question behind the whole game: after ten minutes alone in an empty square, what can you do on purpose that you could only do by accident in the first minute?

## The slip sets up the return

A dodge can feel good and still lead nowhere if every dodge gives the same result. A clever recall can feel clumsy if you have to stop to set it up. So the two are one chain: **the way you fly past something decides what comes back through it.**

Three rules protect that chain.

- **The turn starts the moment you steer.** The mask banks along a short curve. An instant corner would make it feel weightless. A long arc would demand planning too far ahead.
- **Groups keep their old heading for a moment after you call.** The gap between the mask and the birds is what you play with. Without the delay, there would be nothing to aim.
- **The landing is the first running step.** With W held there is no skid, no pause and no second press.

You can also land early. The late birds are still in the air, and they can still ring a bell while you run.

## One call, three groups

Early versions could have given each group its own command. That would move attention from flying to managing. Instead you call once and steer, and each group behaves in its own way. You learn a species by watching how it takes a corner.

| Species | On the way back | What it is good for |
| --- | --- | --- |
| Starlings | Cut inside a turn, quickly | Tight turns. More room to hit a high bell |
| Porcelain beetles | Swing wide around the outside | A second, later contact on the same call. Longer reach on foot |
| Silk spiders | Hold the corner where you banked for 0.4 seconds, then come straight from there | Drawing a line from a place you have already left |

The practice post at the Aviary makes the difference visible. Two paper ribbons hang beside it, one inside the turn and one outside. With a mixed flock, one call can touch both.

The code for the groups is in [colony.rs](../game/gameplay/src/flight/colony.rs). Birds you see around each group are decoration. They follow the group's real path and never decide a hit.

## Earning a creature

Nothing is caught or bought. You move with an animal until it moves with you. The beetle closes its shell if you cut across the basin and opens again when you give it room. What you do with the beetle is what it later does in your flock, so the lesson and the reward are the same thing.

The wind carp is different. It only follows a group that leaves at the right moment, and it never joins the flock. It keeps you company along its stretch of the canal and teaches a move, the River bend.

## Making a clean line count

- A **clean return** does the full job alone.
- A **graze** leaves a bell rattling for a moment. You can turn back and strike it once, close up.
- A **miss** leaves nothing to save.

If every return needed a finishing blow, a perfect line would only be preparation. If every miss had a free fix, the line would not matter.

## Three ways to fly

The final controls were chosen from three versions, each built into the same fight so they could be compared. All three are still in **Practice → Compare flight**.

- **Carry.** Hold to fly, release to call. One finger, but it ties the call to letting go.
- **Launch.** Hold to gather speed, release to take off, call separately. This won: you choose the moment of takeoff while still running.
- **Wingbeat.** Tap to fly, tap again for a push.

## Camera

The horizon stays level, so the moving part of the picture is you. The view widens a little on takeoff and settles on the call. The camera looks ahead for pillars that are about to cross the line of sight and slides around them. **Steady camera** turns off automatic tilt, zoom and lead. All its numbers are in [camera.toml](../content/tuning/camera.toml).
