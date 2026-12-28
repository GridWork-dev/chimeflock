# The Bell Ox

One guardian carries the first chapter. It is a six-legged ox with a bell on each shoulder. You do not beat it. You learn its dance well enough that it bows with you.

## How a player learns it

Before you meet the Ox, children in the street act it out: two small steps, a dropped shoulder, an imaginary bell. The real one does the same, so the first charge is already familiar.

Then each part comes alone before they join up.

1. **Charge.** One bell swings clear and its ribbon goes tight. Ring that bell before the run ends. A parade float crosses the lane and splits your flock.
2. **Sweep.** The Ox plants its feet and swings the other bell around them. Cross the arc, then ring the far bell.
3. **Final pass.** Both in one movement. Either side can lead. When you make it, the bells meet by themselves. There is no last button to press.

A mistake keeps the fight moving. Earlier parts you got right still count.

## One ring, two endings

The best moment in the encounter: two lines ring the same bell at the same instant and lead to different turns.

- **Land before the last group is home** and the Ox finishes its charge. It then turns wide.
- **Stay in the air until all three are home** and the Ox stops. It turns on the opposite hoof, tighter, and you get an extra second to cross.

So waiting is a real choice. You are safer on the ground and stronger in the air.

To try both, start the first charge with the right bell leading and three groups of starlings. Wait 5.5 seconds for the float to swing back, keep the camera straight, hold W and tap Shift.

| Line | What to press, counted from the tap | Third group rings | Foot lands | Ox turns |
| --- | --- | --- | --- | --- |
| Straight | Right click at 0.93 s | Step 824, you are on foot | Step 818 | Step 900, wide |
| Banked | D until 0.23 s, straight until 0.37 s, A until 0.60 s, right click at 1.10 s | Step 824, you are in the air | Step 838 | Step 834, stopped |

Steps are 1/120 of a second from the start of the ceremony. Release W at 2.0 seconds. These are the inputs of [a real test](../game/app/src/flight/night/tests/ceremony.rs), so the result cannot drift without a check failing.

## Two ways to shape the charge

- **Meet a step.** Run along the outside of the shoulder and strike as a hoof lands. You swing around it and can take off along the curve. This never rings a bell. If a bell is loose, the same press saves that instead.
- **Send one group ahead.** During the warning, fly low to one side and press Q. The Ox may follow the birds. It commits to a lane at least 0.56 seconds before it runs, so a late change by you still works.

In the rematch the Ox also notices if you repeat a line or back away in a straight line, and cuts it off.

## The double turn

A harder version waits in Practice, and in the square after the first rematch. The Ox fakes one turn, plants a hoof and commits to another. There are two answers: call through the raised bell, or strike the planted hoof and take off under the shoulder. Every flock can do both, and each species makes one of them easier.

On a clean stop the drums drop out for one beat and the bell rings alone.

## Why it is fair

- The lane, the planted hoof and the leading bell are drawn at every hint level, including Off. They are the encounter, not advice.
- Every cue has a sound and a picture. The late group leaves a gap in the collar you can see and a missing note you can hear.
- The timings are in [flight.toml](../content/tuning/flight.toml). The rules are in [ceremony.rs](../game/gameplay/src/flight/ceremony.rs) and [contact.rs](../game/gameplay/src/flight/ceremony/contact.rs).
