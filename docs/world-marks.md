# World marks, function by function

Generated from `game/app/src/flight/guidance/audit/registry.rs` by the test `every_world_drawing_function_is_registered_with_one_class`. Do not edit it by hand. To rewrite it, run that test with `CF_WRITE_WORLD_MARKS=1`. [Guidance](guidance.md) explains the classes and the rules.

| Class | Functions |
| --- | --- |
| Guidance | 34 |
| Telegraph | 29 |
| State | 122 |
| Scenery | 161 |
| Level art | 138 |
| Primitive | 67 |
| All | 551 |

| File | Function | Class | Reason |
| --- | --- | --- | --- |
| `aviary.rs` | `children` | Telegraph | Dancing children whose sleeves predict the rematch lead. |
| `aviary.rs` | `cord` | Primitive | Shape helper. |
| `aviary.rs` | `crossing` | State | Street chimes; forwards the mark to the bird trails. |
| `aviary.rs` | `crowd` | Scenery | Festival crowd. |
| `aviary.rs` | `diamond` | Primitive | Shape helper. |
| `aviary.rs` | `fitting` | State | Dispatches the wardrobe fitting; reads which gates are open. |
| `aviary.rs` | `gate` | State | District gates; the side gate stays dark until the water route opens. |
| `aviary.rs` | `gate_lamp` | State | A district gate's hung lamp, drawn by gate. |
| `aviary.rs` | `gate_lintel` | State | A district gate's lintel and seal, drawn by gate. |
| `aviary.rs` | `gate_post` | State | A district gate's post, cap and braces, drawn by gate. |
| `aviary.rs` | `hanging_lamp` | Level art | Fixed hanging lamp. |
| `aviary.rs` | `home` | Level art | Baked Aviary set. |
| `aviary.rs` | `homecoming` | State | Keepsakes earned on the outing. |
| `aviary.rs` | `lamp` | Level art | Fixed lamp. |
| `aviary.rs` | `lanterns` | Scenery | Street lanterns swaying in the wake. |
| `aviary.rs` | `loop_band` | Primitive | Shape helper. |
| `aviary.rs` | `mascot` | State | The rescued toy on the cart. |
| `aviary.rs` | `paper_ox` | Scenery | Paper ox puppet and its own motion. |
| `aviary.rs` | `scenery` | Primitive | Wraps a draw in the scenery layer. |
| `aviary.rs` | `seamstress` | Scenery | The tailor among the guests at the last dance. |
| `aviary.rs` | `streamers` | Scenery | Street streamers moving in the wake. |
| `aviary.rs` | `street` | Level art | Baked Street set. |
| `aviary.rs` | `toy` | State | The child's toy until the flock lifts it. |
| `aviary.rs` | `troupe` | State | A street child at the last dance; answers with the square. |
| `aviary/fitting.rs` | `bird` | Scenery | A fitted bird. |
| `aviary/fitting.rs` | `cups` | State | A requested group's cup leans toward the Saint until the flock gathers. |
| `aviary/fitting.rs` | `curtains` | State | Curtains pull aside when a route becomes available. |
| `aviary/fitting.rs` | `draw` | State | The fitting frame and the opened water gate. |
| `aviary/fitting.rs` | `ribbon` | Scenery | Fitting ribbons and their charge flick. |
| `aviary/fitting.rs` | `sill` | State | The fitting sill lifts once its occupant steps off. |
| `aviary/fitting.rs` | `starling` | Scenery | The fitted starling. |
| `aviary/market.rs` | `Stand::build` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `Stand::fruit` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `arcade` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `build` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `crest` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `crossing` | State | Street chimes; forwards the mark to the bird trails. |
| `aviary/market.rs` | `face_mask` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `fan` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `lanterns` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `string` | Level art | Market stall and decoration. |
| `aviary/market.rs` | `swatches` | Level art | Market stall and decoration. |
| `aviary/market/awning.rs` | `crossing` | State | Street chimes; forwards the mark to the bird trails. |
| `aviary/market/awning.rs` | `folds` | Guidance | Bird trails lead from the street to each target and on to the landing. |
| `aviary/market/awning.rs` | `frame` | Level art | Awning frame. |
| `aviary/market/awning.rs` | `tube` | State | Street chime tubes and their stamps. |
| `aviary/pattern.rs` | `cord_from_the_child` | State | The pattern bench records what happened on the water. |
| `aviary/pattern.rs` | `paper` | State | The pattern bench records what happened on the water. |
| `aviary/people.rs` | `Figure::coat` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people.rs` | `Figure::sleeve` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people.rs` | `Figure::stitch` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people.rs` | `bead` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people.rs` | `child` | Telegraph | A child whose sleeve predicts the rematch lead. |
| `aviary/people.rs` | `children` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people.rs` | `dancer` | Telegraph | A child in a given step; in the street the sleeve predicts the rematch lead. |
| `aviary/people.rs` | `seamstress` | Scenery | The tailor among the guests at the last dance. |
| `aviary/people.rs` | `sew` | Scenery | The tailor stitching, at home or in the square. |
| `aviary/people.rs` | `tailor` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people.rs` | `troupe` | State | A street child at the last dance; answers with the square. |
| `aviary/people/audience.rs` | `Onlooker::draw` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `Onlooker::face` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `crowd` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `crown` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `fan` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `fold` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `lantern` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `parasol` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `pinwheel` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/audience.rs` | `sleeve` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/faces.rs` | `Figure::head` | Scenery | A festival crowd figure and its own motion. |
| `aviary/people/faces.rs` | `Figure::ornament` | Scenery | A festival crowd figure and its own motion. |
| `aviary/post.rs` | `draw` | State | Practice post that nods when touched. |
| `aviary/post.rs` | `fish` | State | The post fish answers a touch. |
| `aviary/post.rs` | `reed` | State | The post reed nods when touched. |
| `aviary/workshop.rs` | `bower` | Level art | Workshop set. |
| `aviary/workshop.rs` | `build` | Level art | Workshop set. |
| `aviary/workshop.rs` | `corner` | Level art | Workshop set. |
| `aviary/workshop.rs` | `gallery` | State | Workshop lamps lit by earned rewards. |
| `aviary/workshop.rs` | `hoop` | Level art | Workshop set. |
| `aviary/workshop.rs` | `perch` | Level art | Workshop set. |
| `aviary/workshop.rs` | `plume` | Level art | Workshop set. |
| `aviary/workshop.rs` | `sewing_table` | State | The sewing table shows the current pattern. |
| `aviary/workshop.rs` | `streamers` | Level art | Workshop set. |
| `aviary/workshop.rs` | `vine` | Level art | Folded leaves on the outside of the rail. |
| `aviary/workshop.rs` | `warp` | Level art | Workshop set. |
| `city.rs` | `Frame::block` | Level art | Baked city set. |
| `city.rs` | `Frame::board` | Level art | Baked city set. |
| `city.rs` | `Frame::line` | Level art | Baked city set. |
| `city.rs` | `Frame::panel` | Level art | Baked city set. |
| `city.rs` | `Frame::slat` | Level art | Baked city set. |
| `city.rs` | `Roof::draw` | Level art | Baked city set. |
| `city.rs` | `Roof::rafters` | Level art | Baked city set. |
| `city.rs` | `Roof::ridges` | Level art | Baked city set. |
| `city.rs` | `Roof::slope` | Level art | Baked city set. |
| `city.rs` | `Roof::tiles` | Level art | Baked city set. |
| `city.rs` | `awning` | Level art | Baked city set. |
| `city.rs` | `balcony` | Level art | Baked city set. |
| `city.rs` | `banner` | Level art | Baked city set. |
| `city.rs` | `batter` | Primitive | Shape helper for the baked city. |
| `city.rs` | `bays` | Level art | Baked city set. |
| `city.rs` | `bell_gable` | Level art | Baked city set. |
| `city.rs` | `bell_tower` | Level art | Baked city set. |
| `city.rs` | `bronze_bell` | Level art | Baked city set. |
| `city.rs` | `build` | Level art | Baked city set. |
| `city.rs` | `cottage` | Level art | Baked city set. |
| `city.rs` | `crest` | Level art | Baked city set. |
| `city.rs` | `curtain` | Level art | Baked city set. |
| `city.rs` | `drum_tower` | Level art | Baked city set. |
| `city.rs` | `east_row` | Level art | Baked city set. |
| `city.rs` | `face` | Primitive | Shape helper for the baked city. |
| `city.rs` | `far_house` | Level art | Baked city set. |
| `city.rs` | `festival_edge` | Level art | Baked city set. |
| `city.rs` | `flanks` | Level art | Baked city set. |
| `city.rs` | `garden_wall` | Level art | Baked city set. |
| `city.rs` | `garland` | Level art | Baked city set. |
| `city.rs` | `glyph` | Primitive | Shape helper for the baked city. |
| `city.rs` | `great_gate` | Level art | Baked city set. |
| `city.rs` | `hill_stair` | Level art | Baked city set. |
| `city.rs` | `hills` | Level art | Baked city set. |
| `city.rs` | `kites` | Level art | Baked city set. |
| `city.rs` | `lake` | Level art | Baked city set. |
| `city.rs` | `lantern` | Level art | Baked city set. |
| `city.rs` | `lathe` | Primitive | Shape helper for the baked city. |
| `city.rs` | `mask` | Level art | Baked city set. |
| `city.rs` | `moon_window` | Level art | Baked city set. |
| `city.rs` | `mountains` | Level art | Baked city set. |
| `city.rs` | `needle_pagoda` | Level art | Baked city set. |
| `city.rs` | `neighbourhoods` | Level art | Baked city set. |
| `city.rs` | `paving` | Level art | Baked city set. |
| `city.rs` | `playhouse` | Level art | Baked city set. |
| `city.rs` | `procession` | Level art | Baked city set. |
| `city.rs` | `rope` | Primitive | Shape helper for the baked city. |
| `city.rs` | `section` | Primitive | Shape helper for the baked city. |
| `city.rs` | `shadow_play` | Level art | Baked city set. |
| `city.rs` | `shop` | Level art | Baked city set. |
| `city.rs` | `sign` | Level art | Baked city set. |
| `city.rs` | `spark` | Level art | Baked city set. |
| `city.rs` | `stall` | Level art | Baked city set. |
| `city.rs` | `stone_lamp` | Level art | Baked city set. |
| `city.rs` | `sweep` | Primitive | Shape helper for the baked city. |
| `city.rs` | `temple` | Level art | Baked city set. |
| `city.rs` | `tower` | Level art | Baked city set. |
| `city.rs` | `tree` | Level art | Baked city set. |
| `city.rs` | `west_row` | Level art | Baked city set. |
| `city.rs` | `window` | Level art | Baked city set. |
| `court.rs` | `Fit::apply` | Primitive | Fits a piece drawn for its box as built onto the run's box. |
| `court.rs` | `Fitter::part` | Primitive | Draws one part of a court piece and fits it onto the run's box. |
| `court.rs` | `bridge` | Level art | Baked court set. |
| `court.rs` | `build` | Level art | Bakes the court floor, its edges and the city into one mesh. |
| `court.rs` | `build_parts` | Level art | Bakes the court floor, its edges and the city; names the posts on a terrace. |
| `court.rs` | `edges` | Level art | Baked court set. |
| `court.rs` | `lantern` | Level art | Baked court set. |
| `court.rs` | `paper` | Level art | A baked lantern's paper, caps and tassel. |
| `court.rs` | `pier` | Level art | Baked court set. |
| `court.rs` | `props` | Level art | Baked court set. |
| `court.rs` | `steps` | Level art | Baked court set. |
| `court.rs` | `tower` | Level art | Baked court set. |
| `dancer.rs` | `Wing::draw` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `Wing::enamel` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `Wing::lace` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `Wing::starling` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_arm_and_sleeve` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_cloak` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_collar` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_crest` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_layered_skirt` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_leg` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_mask_and_headdress` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_outfit` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `draw_torso_and_obi` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `emit_limb_segment` | Primitive | Limb mesh helper. |
| `dancer.rs` | `emit_ring_cap_bottom` | Primitive | Limb mesh helper. |
| `dancer.rs` | `emit_ring_cap_top` | Primitive | Limb mesh helper. |
| `dancer.rs` | `emit_ring_strip` | Primitive | Limb mesh helper. |
| `dancer.rs` | `portrait` | Scenery | The Saint's costume and body. |
| `dancer.rs` | `silk` | Scenery | The Saint's costume and body. |
| `dancer/finery.rs` | `hand` | Scenery | The Saint's costume and body. |
| `dancer/finery.rs` | `pendant` | Scenery | The Saint's costume and body. |
| `dancer/finery.rs` | `temples` | Scenery | The Saint's costume and body. |
| `dancer/mantle.rs` | `Wing::epaulette` | Scenery | The three shoulder feathers fold with their groups. |
| `dancer/mantle.rs` | `lap` | Scenery | The shorter silk layer of the robe. |
| `dancer/plumage.rs` | `Wing::plumage` | Scenery | The Saint's costume and body. |
| `dancer/plumage.rs` | `Wing::shoulder` | Scenery | The Saint's costume and body. |
| `dancer/plumage.rs` | `ferrule` | Scenery | The Saint's costume and body. |
| `dancer/plumage.rs` | `train` | Scenery | The Saint's costume and body. |
| `dancer/portrait.rs` | `draw` | Scenery | The Saint's costume and body. |
| `dancer/portrait/costume.rs` | `glaze` | Scenery | The Saint's costume and body. |
| `dancer/portrait/costume.rs` | `hand` | Scenery | The Saint's costume and body. |
| `dancer/portrait/costume.rs` | `necklace` | Scenery | The Saint's costume and body. |
| `dancer/portrait/costume.rs` | `paint` | Scenery | The Saint's costume and body. |
| `dancer/portrait/costume.rs` | `shoulders` | Scenery | The Saint's costume and body. |
| `dancer/portrait/costume.rs` | `sleeve` | Scenery | The Saint's costume and body. |
| `dancer/portrait/starling.rs` | `breast` | Scenery | The Saint's costume and body. |
| `dancer/portrait/starling.rs` | `draw` | Scenery | The Saint's costume and body. |
| `dancer/portrait/starling.rs` | `face` | Scenery | The Saint's costume and body. |
| `dancer/portrait/starling.rs` | `feet` | Scenery | The Saint's costume and body. |
| `dancer/portrait/starling.rs` | `tail` | Scenery | The Saint's costume and body. |
| `dancer/portrait/starling.rs` | `wing` | Scenery | The Saint's costume and body. |
| `dancer/robe.rs` | `draw_robe` | State | The practice robe; its collar holds the lights already lit. |
| `dancer/robe.rs` | `hood` | Scenery | The empty hood of the practice robe. |
| `dancer/robe.rs` | `lamps` | State | Three collar lamps, one lit by each catch. |
| `dancer/sash.rs` | `Braid::join` | Scenery | The Saint's costume and body. |
| `dancer/sash.rs` | `brocade` | Scenery | The Saint's costume and body. |
| `dancer/sash.rs` | `knot` | Scenery | The Saint's costume and body. |
| `dancer/sash.rs` | `pendant` | Scenery | The Saint's costume and body. |
| `dancer/wardrobe.rs` | `crown` | Scenery | The Saint's costume and body. |
| `dancer/wardrobe.rs` | `fin` | Scenery | The Saint's costume and body. |
| `dancer/wardrobe.rs` | `horn` | Scenery | The Saint's costume and body. |
| `dancer/wardrobe.rs` | `inlay` | Scenery | The Saint's costume and body. |
| `districts.rs` | `bake` | Level art | Bakes each place's fixed set into one mesh. |
| `districts.rs` | `bake_in` | Level art | Bakes one place's fixed set from a given layout. |
| `districts.rs` | `bake_pieces` | Level art | Bakes one place's fixed set from a given layout, piece by piece. |
| `districts.rs` | `basin` | Guidance | The luminous trail around the Garden basin. |
| `districts.rs` | `draw` | Level art | Selects the registered district scenery. |
| `districts.rs` | `invitation` | State | The gold ring the title names ("Step into the gold circle"). |
| `districts.rs` | `moving` | Scenery | Each district's moving cast; retimes and forwards the mark. |
| `districts.rs` | `sill` | Guidance | Gold sills show the direction of travel through a gate. |
| `districts.rs` | `square_set` | Level art | Builds Festival Square from its court. |
| `garden.rs` | `basin` | Level art | Baked Garden set. |
| `garden.rs` | `beetle` | Scenery | A beetle. |
| `garden.rs` | `canal` | Level art | Baked Garden set. |
| `garden.rs` | `district` | Level art | Baked Garden set. |
| `garden.rs` | `gate_post` | Level art | Baked Garden set. |
| `garden.rs` | `gateway` | Level art | Baked Garden set. |
| `garden.rs` | `lamp` | Level art | Baked Garden set. |
| `garden.rs` | `living` | Scenery | The Garden's moving cast. |
| `garden.rs` | `ripples` | Primitive | Ripple rings. |
| `garden.rs` | `water` | Scenery | Water surface in the wake. |
| `garden/beetles.rs` | `Beetle::cap` | Scenery | A beetle's body; it opens as the colony trusts the player. |
| `garden/beetles.rs` | `Beetle::case` | Scenery | A beetle's body; it opens as the colony trusts the player. |
| `garden/beetles.rs` | `Beetle::draw` | Scenery | A beetle's body; it opens as the colony trusts the player. |
| `garden/beetles.rs` | `Beetle::legs` | Scenery | A beetle's body; it opens as the colony trusts the player. |
| `garden/beetles.rs` | `Beetle::wing` | Scenery | A beetle's body; it opens as the colony trusts the player. |
| `garden/beetles.rs` | `flock` | Scenery | Beetle colony. |
| `garden/beetles.rs` | `guide` | State | The guide beetle is the creature the lesson follows; its walk is its own. |
| `garden/crossing.rs` | `baluster` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `bridge` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `build` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `canal` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `carp_arch` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `corner` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `deck` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `drift` | Scenery | Drifting lanterns on the canal. |
| `garden/crossing.rs` | `gate_tower` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `knot` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `needle` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `pier_body` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `pier_end` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `sampan` | Scenery | A moored sampan. |
| `garden/crossing.rs` | `shops` | Level art | Baked Garden set. |
| `garden/crossing.rs` | `window` | Level art | Baked Garden set. |
| `garden/pool.rs` | `aureole` | Level art | Baked Garden set. |
| `garden/pool.rs` | `basin` | Level art | Baked Garden set. |
| `garden/pool.rs` | `breathe` | Scenery | Pool surface breathing in the wake. |
| `garden/pool.rs` | `build` | Level art | Baked Garden set. |
| `garden/pool.rs` | `crane` | Level art | Baked Garden set. |
| `garden/pool.rs` | `fracture` | State | Cracks in the pool as the bends are learned. |
| `garden/pool.rs` | `gate_cap` | Level art | Baked Garden set. |
| `garden/pool.rs` | `lotus` | Level art | Baked Garden set. |
| `garden/pool.rs` | `moon` | Level art | Baked Garden set. |
| `garden/pool.rs` | `moon_gate` | Level art | Baked Garden set. |
| `garden/pool.rs` | `plum` | Level art | Baked Garden set. |
| `garden/pool.rs` | `screen` | Level art | Baked Garden set. |
| `garden/pool.rs` | `screen_side` | Level art | Baked Garden set. |
| `guardian.rs` | `Pen::blade` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::block` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::cap` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::decal` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::leaf` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::orient` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::quad` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::quad_n` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::shell` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::spike` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::sub` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::tri` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::tri_n` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::tri_out` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::tube` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `Pen::with` | Primitive | The Ox's pen: a shape helper; ink from the caller. |
| `guardian.rs` | `band` | Primitive | A banded ring; ink from the caller. |
| `guardian.rs` | `bell` | State | A bell on the Ox; it recoils from the player's strike. |
| `guardian.rs` | `ceremony` | Telegraph | The Ox in the ceremony, with its recoil. |
| `guardian.rs` | `dancing` | State | The Ox at the last dance; it answers the player's two steps, looks up and bows. |
| `guardian.rs` | `draw` | Scenery | The resting Ox. |
| `guardian.rs` | `draw_banner` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `draw_bells` | State | The Ox's bells; they swing and recoil from the player's strike. |
| `guardian.rs` | `draw_body` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `draw_drape` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `draw_head` | Telegraph | Carries the Ox's gesture from `draw_pose`: the wind-up, the wary look and the step are the telegraph. |
| `guardian.rs` | `draw_legs` | Telegraph | Carries the Ox's gesture from `draw_pose`: the wind-up, the wary look and the step are the telegraph. |
| `guardian.rs` | `draw_mane` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `draw_pose` | Telegraph | The Ox body in every pose; its wind-up and sweep are the telegraph. |
| `guardian.rs` | `draw_streamers` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `draw_tail` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `ears` | Telegraph | Carries the Ox's gesture from `draw_pose`: the wind-up, the wary look and the step are the telegraph. |
| `guardian.rs` | `eyes` | State | The Ox's eyes blink and flinch at the player's strike. |
| `guardian.rs` | `face_paint` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `head_fur` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `horns` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `knot` | State | A bell cord's knot; it recoils from the player's strike. |
| `guardian.rs` | `lantern` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `leg` | Telegraph | Carries the Ox's gesture from `draw_pose`: the wind-up, the wary look and the step are the telegraph. |
| `guardian.rs` | `mouth` | State | A bell's bronze lip and throat; a flash of light runs along the lip when the player strikes it. |
| `guardian.rs` | `nose` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `practice` | Telegraph | The Ox in Bell Practice, with its recoil. |
| `guardian.rs` | `tassel` | Scenery | Part of the Ox and its own motion; the pose comes from `draw_pose`. |
| `guardian.rs` | `walking` | Scenery | The Ox walking in the parade. |
| `opera.rs` | `bake_in` | Level art | Baked Opera set, fitted onto a run's court. |
| `opera.rs` | `moving` | Scenery | The Opera's moving cast; forwards the mark. |
| `opera.rs` | `pendant` | Primitive | A hanging pendant. |
| `opera.rs` | `ripple` | Primitive | A ripple ring. |
| `opera.rs` | `stripe` | Primitive | A flat stripe. |
| `opera/house.rs` | `bay` | Level art | Baked opera house. |
| `opera/house.rs` | `boards` | Level art | Baked opera house. |
| `opera/house.rs` | `build` | Level art | Baked opera house. |
| `opera/house.rs` | `fly_loft` | Level art | Baked opera house. |
| `opera/house.rs` | `galleries` | Level art | Baked opera house. |
| `opera/house.rs` | `slab` | Level art | Baked opera house. |
| `opera/house.rs` | `south_door` | Level art | Baked opera house. |
| `opera/rain.rs` | `breaker` | Level art | Breakwater. |
| `opera/rain.rs` | `carpet` | Guidance | The landing carpet; its pulse and jade time Drop. |
| `opera/rain.rs` | `course` | Guidance | The silk arc and flag that lead the next leg. |
| `opera/rain.rs` | `crane` | Scenery | Paper crane. |
| `opera/rain.rs` | `draw` | Scenery | The rain course; retimes and forwards the mark. |
| `opera/rain.rs` | `fan` | Guidance | The live fan stays lit; its pulse calls the next opening. |
| `opera/rain.rs` | `halo` | Primitive | A flat ring. |
| `opera/rain.rs` | `hang` | Scenery | Rain veils in the wind. |
| `opera/rain.rs` | `inlay` | Primitive | An inlaid petal. |
| `opera/rain.rs` | `invitation` | Scenery | The waiting course before a run; forwards the mark. |
| `opera/rain.rs` | `launch` | Guidance | The pad calls the start: waiting glow pulse and raised streamers. |
| `opera/rain.rs` | `lay` | Primitive | A flat stripe. |
| `opera/rain.rs` | `light` | Primitive | A six-sided lantern; colour and strength from the caller. |
| `opera/rain.rs` | `pad` | Primitive | The lacquer launch pad and its gilt arrowhead; glow from the caller. |
| `opera/rain.rs` | `pearl` | State | The pearl at the finish. |
| `opera/rain.rs` | `pennant` | Guidance | The landing flag; turning jade times Drop. |
| `opera/rain.rs` | `rim` | Guidance | A fan rim: live, scored or spent; its shine and the next-fan beat come from the mark. |
| `opera/rain.rs` | `tassel` | Primitive | A tassel swinging in the wind; colour and glow from the caller. |
| `opera/rain/boat.rs` | `crane` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `lantern` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `pilot` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `rig` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `scull` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `shelter` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `skiff` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `vessel` | Scenery | The boat and its crew in their own motion. |
| `opera/rain/boat.rs` | `wake` | Scenery | The boat and its crew in their own motion. |
| `opera/reprise.rs` | `draw` | Scenery | The reprise cast; forwards the mark. |
| `opera/reprise.rs` | `shadow` | Scenery | Shadow puppet crane. |
| `opera/reprise/loom.rs` | `aim` | Guidance | Brackets beside the eye aim the scout. |
| `opera/reprise/loom.rs` | `bobbin` | Primitive | A bobbin. |
| `opera/reprise/loom.rs` | `cradle` | State | The pearl cradle the title names and its bobbins. |
| `opera/reprise/loom.rs` | `draw` | State | The keeper, seam and sash; forwards the mark to the sash and tassel. |
| `opera/reprise/loom.rs` | `leaves` | Primitive | Open loom leaves; colour from the caller. |
| `opera/reprise/loom.rs` | `tassel` | Guidance | The tassel and scout ply; decides the stitch jade from the mark. |
| `opera/reprise/sash.rs` | `draw` | Guidance | The torn or mended sash; the stitch cue lights the seam only while the mark is shown. |
| `opera/sisters.rs` | `Sister::clothes` | Scenery | A sister's clothes. |
| `opera/sisters.rs` | `Sister::fan` | Scenery | A sister's fan. |
| `opera/sisters.rs` | `Sister::head` | State | The singing sister. |
| `opera/sisters.rs` | `draw` | State | The two sisters and the promise they act out. |
| `opera/sisters.rs` | `guest` | State | A sister singing at the last dance; answers with the square. |
| `opera/stage.rs` | `build` | Level art | Baked stage. |
| `opera/stage.rs` | `drape` | Level art | Baked stage. |
| `opera/stage.rs` | `moon` | State | The silk moon lowered by each catch. |
| `opera/stage.rs` | `perform` | Scenery | Stage machinery; forwards the mark. |
| `opera/stage.rs` | `silk` | Guidance | A loop of the course; jade after a catch. Decides the Recall cue from the mark. |
| `opera/wings.rs` | `build` | Level art | Baked wings. |
| `opera/wings.rs` | `chart` | State | The seating chart opened by the secret. |
| `opera/wings.rs` | `draw` | State | The wings and their earned props. |
| `opera/wings.rs` | `fish` | Scenery | Paper fish. |
| `opera/wings.rs` | `glass` | State | Vanes completed by the turns. |
| `opera/wings.rs` | `school` | Scenery | A paper school. |
| `opera/wings.rs` | `score` | State | The prompter's score page. |
| `pageant.rs` | `encounter` | Telegraph | The Ox ceremony and its marks; forwards the mark. |
| `pageant.rs` | `float` | Scenery | The parade float. |
| `pageant.rs` | `parade` | Scenery | The walking Ox in the parade. |
| `pageant/cart.rs` | `CartFace::crane` | Scenery | The parade cart in its own motion. |
| `pageant/cart.rs` | `CartFace::lights` | Scenery | The parade cart in its own motion. |
| `pageant/cart.rs` | `CartFace::screens` | Scenery | The parade cart in its own motion. |
| `pageant/cart.rs` | `CartFace::wheel` | Scenery | The parade cart in its own motion. |
| `pageant/cart.rs` | `carriage` | Scenery | The parade cart in its own motion. |
| `pageant/cart.rs` | `draw` | Scenery | The parade cart in its own motion. |
| `pageant/cart.rs` | `roof` | Scenery | The parade cart in its own motion. |
| `pageant/cut.rs` | `Cut::oval` | Primitive | An oval with fewer facets for the gathered square. |
| `pageant/cut.rs` | `Cut::tube` | Primitive | A tube with fewer facets for the gathered square. |
| `pageant/finale.rs` | `answers` | State | A flower at each of the player's two footfalls. |
| `pageant/finale.rs` | `blossom` | State | One footfall's flower, drawn by answers. |
| `pageant/finale.rs` | `carp` | State | The trusted Wind Carp over the gathered square. |
| `pageant/finale.rs` | `draw` | State | Everyone the player helped, in the act the dance has reached. |
| `pageant/finale.rs` | `paper` | State | Paper lanterns that light and rise as the square joins. |
| `pageant/finale.rs` | `ring` | State | The lit ring the title names; petals and soles fill as steps and answers land. |
| `pageant/finale.rs` | `sole` | Primitive | One footprint; its light comes from the ring. |
| `pageant/marks.rs` | `approach` | Telegraph | The Ox's approach. |
| `pageant/marks.rs` | `bluff` | Telegraph | The false line of the double turn. |
| `pageant/marks.rs` | `brace` | Telegraph | The braced hoof. |
| `pageant/marks.rs` | `charge` | Telegraph | The charge. |
| `pageant/marks.rs` | `committed_lane` | Telegraph | The lane of a committed charge. |
| `pageant/marks.rs` | `contact` | State | Where a sleeve met the bell. |
| `pageant/marks.rs` | `crossing` | Telegraph | The crossed sweep. |
| `pageant/marks.rs` | `cue` | Telegraph | The sweep has begun. |
| `pageant/marks.rs` | `draw` | Telegraph | Ox marks by phase; forwards the mark to the call opening. |
| `pageant/marks.rs` | `invitation` | Guidance | Brackets around the live, loose or crossed bell; decides the call colour from the mark. |
| `pageant/marks.rs` | `leaf` | Primitive | A leaf stroke. |
| `pageant/marks.rs` | `missed` | Telegraph | A missed return. |
| `pageant/marks.rs` | `salute` | Telegraph | The bow. |
| `pageant/marks.rs` | `seal` | State | The two successful stops of the double turn. |
| `pageant/marks.rs` | `stroke` | Primitive | A brush stroke. |
| `pageant/marks.rs` | `sweep` | Telegraph | The sweep. |
| `procession.rs` | `carp` | Scenery | A carp kite. |
| `procession.rs` | `draw` | Scenery | The procession kites. |
| `procession.rs` | `lantern` | Scenery | A procession lantern. |
| `procession.rs` | `paper` | Scenery | One paper lantern; its flame comes from the caller. |
| `resonance.rs` | `Resonance::draw` | Telegraph | Bell Practice marks by phase; forwards the mark. |
| `resonance.rs` | `answer` | State | The answered ring. |
| `resonance.rs` | `brush` | Primitive | A brush cut. |
| `resonance.rs` | `cuffs` | Guidance | Echo of an earned stop at the sleeves. |
| `resonance.rs` | `invitation` | Guidance | Practice brackets around the bell; decides the recall leaves from the mark. |
| `resonance.rs` | `mend` | State | The mended crack after a return. |
| `resonance.rs` | `petal` | Primitive | A petal. |
| `resonance.rs` | `stopped` | Guidance | Echo of an earned stop. |
| `resonance.rs` | `swipe` | State | The sleeve's swipe on a ring. |
| `resonance.rs` | `warning` | Telegraph | The tell before a pulse. |
| `resonance.rs` | `wave` | Telegraph | The travelling wave. |
| `rival/scene.rs` | `bird` | Scenery | The robe's own bird. |
| `rival/scene.rs` | `bodies` | Scenery | The robe and its bird. |
| `rival/scene.rs` | `burst` | State | A catch in gold or a crack in coral. |
| `rival/scene.rs` | `chevron` | Primitive | Shape helper. |
| `rival/scene.rs` | `course` | Telegraph | The robe's next line, painted before it leaves. |
| `rival/scene.rs` | `hoop` | Primitive | Shape helper. |
| `rival/scene.rs` | `lane` | Telegraph | Where the robe will fly beside the Saint's line. |
| `rival/scene.rs` | `light` | Primitive | A lamp post of light on a bird's spot, in the caller's colour. |
| `rival/scene.rs` | `ring` | Guidance | Closes on the mask as the opening nears and shuts in jade while a call would catch. |
| `rival/scene.rs` | `signs` | State | The scout's spot, jade while a call would catch; dispatches the rest. |
| `rival/scene.rs` | `thread` | State | The scout's way home to the mask. |
| `rival/scene.rs` | `warning` | Telegraph | The stretch the robe's bird is about to fly home along. |
| `scene.rs` | `animate` | Scenery | The scene root: the Saint, the ground ring and every district; makes the mark. |
| `scene.rs` | `canal_lotus` | State | A favour already earned, shown as a keepsake. |
| `scene.rs` | `hoop` | Guidance | The live chime stays lit; its pulse calls the next chime. Jade on a rung chime is state. |
| `scene.rs` | `journey_favors` | State | A favour already earned, shown as a keepsake. |
| `scene/breath.rs` | `Stroke::arc` | Scenery | The Saint's breath strokes. |
| `scene/breath.rs` | `Stroke::gather` | Scenery | The Saint's breath strokes. |
| `scene/breath.rs` | `Stroke::quill` | Scenery | The Saint's breath strokes. |
| `scene/breath.rs` | `draw` | Scenery | The Saint's breath strokes. |
| `scene/carp.rs` | `Fish::cheek` | Scenery | The carp body. |
| `scene/carp.rs` | `Fish::fins` | Scenery | The carp body. |
| `scene/carp.rs` | `Fish::scales` | Scenery | The carp body. |
| `scene/carp.rs` | `Fish::wake` | Scenery | The carp body. |
| `scene/carp.rs` | `Fish::web` | Scenery | The carp body. |
| `scene/carp.rs` | `draw` | State | The Wind Carp, its lanterns and pass sparks; forwards the mark. |
| `scene/carp.rs` | `frame` | Guidance | Frame around the live pair of carp lanterns. |
| `scene/carp.rs` | `glide` | Scenery | The carp body away from its canal. |
| `scene/carp.rs` | `lantern` | State | A carp lantern: live or passed. |
| `scene/carp.rs` | `ripple` | Telegraph | Where the carp dives. |
| `scene/carp.rs` | `sparks` | State | A pass flash. |
| `scene/carp.rs` | `swim` | State | The Wind Carp, its lanterns and pass sparks; forwards the mark. |
| `scene/carp/reed.rs` | `draw` | State | The reed once the curve is learned; forwards the mark. |
| `scene/carp/reed.rs` | `lesson` | Guidance | Gold flecks trace where to send the scout while the carp teaches. |
| `scene/exchange.rs` | `draw` | State | The stroke of a group exchange. |
| `scene/exchange.rs` | `starling` | State | The exchanged starling. |
| `scene/favors.rs` | `Swallow::body` | State | A favour already earned, shown as a keepsake. |
| `scene/favors.rs` | `Swallow::flutters` | State | A favour already earned, shown as a keepsake. |
| `scene/favors.rs` | `Swallow::tail` | State | A favour already earned, shown as a keepsake. |
| `scene/favors.rs` | `Swallow::thread` | State | A favour already earned, shown as a keepsake. |
| `scene/favors.rs` | `Swallow::wing` | State | A favour already earned, shown as a keepsake. |
| `scene/favors.rs` | `kite` | State | A favour already earned, shown as a keepsake. |
| `scene/favors.rs` | `lotus` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/fleet.rs` | `cup` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/fleet.rs` | `draw` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/fleet.rs` | `drift` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/fleet.rs` | `flame` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/fleet.rs` | `petals` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/salute.rs` | `bloom` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/salute.rs` | `draw` | State | A favour already earned, shown as a keepsake. |
| `scene/favors/salute.rs` | `lamp` | State | A favour already earned, shown as a keepsake. |
| `scene/flock.rs` | `draw` | State | The groups and the strokes that pick out a sent scout. |
| `scene/flock.rs` | `feint` | Guidance | Feint plumes and slipstream cuts tell which way the scout will bend. |
| `scene/flock/turn.rs` | `draw` | Guidance | Feint plumes and slipstream cuts. |
| `scene/flock/turn.rs` | `plume` | Primitive | A forked pennant. |
| `scene/lantern.rs` | `burst` | State | The scored gate flashes. |
| `scene/lantern.rs` | `draw` | Guidance | Lantern run marks: gate pulse, vane, slips, trail and the seal clock. |
| `scene/lantern.rs` | `lantern` | Guidance | A paper lantern of the course; the glow pulses on the mark's clock, the tassel sways on the run's time. |
| `scene/lantern.rs` | `opening` | Guidance | The live gate lanterns; their glow pulses on the mark's clock while the lanterns sway on the run's own time. |
| `scene/lantern.rs` | `seal` | Guidance | The finish seal; its petals pulse on the mark's clock while its lanterns sway on the run's own time. |
| `scene/lantern.rs` | `slips` | Primitive | Paper slips; colour and strength from the caller. |
| `scene/response.rs` | `Imprints::draw` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `bank` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `current` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `fitting` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `homeward` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `join` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `paper` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `pleat` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `ribbon` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/response.rs` | `sleeve` | State | A response to a crossing the player made. A redraw cannot trigger it. |
| `scene/screen.rs` | `draw` | Scenery | Folding screen behind a fitting. |
| `scene/sleeve.rs` | `brush` | State | The crescent where a sleeve met a hoof. |
| `scene/sleeve.rs` | `draw` | State | The sleeve crescent; forwards the mark to the notches. |
| `scene/sleeve.rs` | `notches` | Guidance | Notches time the Meet step press. |
| `scene/weather.rs` | `draw` | Scenery | Rain and weather. |
| `scene/weather.rs` | `old_letters` | Scenery | The original loose type on the comparison plate. |
| `scene/weather.rs` | `splash` | Scenery | Rain splashes. |
| `scene/weather.rs` | `stitches` | Scenery | Loose letters trace the motion of the three cloak rows. |
| `silk.rs` | `crystal` | Primitive | A crystal bead. |
| `silk.rs` | `filament` | Primitive | A thread, taut or slack as the caller says. |
| `silk.rs` | `spider` | State | A spider; anchored or free. |
| `silk/keeper.rs` | `bead` | Primitive | A faceted bead; colour and glow from the caller. |
| `silk/keeper.rs` | `cradle` | State | The keeper's held pearl. |
| `silk/keeper.rs` | `jewel` | Primitive | A crystal jewel; tint and light from the caller. |
| `silk/keeper.rs` | `keeper` | State | The keeper creature, its own motion and what it holds. |
| `silk/keeper.rs` | `lantern` | State | The keeper creature, its own motion and what it holds. |
| `silk/keeper.rs` | `limbs` | State | The keeper creature, its own motion and what it holds. |
| `silk/keeper.rs` | `mask` | State | The keeper creature, its own motion and what it holds. |
| `wake.rs` | `Burst::feathers` | State | Feathers from a burst. |
| `wake.rs` | `Burst::splash` | State | A splash. |
| `wake.rs` | `Wake::draw` | State | The player's wake. |
| `waters.rs` | `cord` | Primitive | A cord. |
| `waters.rs` | `diamond` | Primitive | A diamond. |
| `waters.rs` | `moon` | Level art | The moon. |
| `waters.rs` | `moving` | Scenery | The Canal's moving cast; retimes and forwards the mark. |
| `waters.rs` | `ripples` | Primitive | Ripple rings. |
| `waters/actors.rs` | `Player::draw` | Scenery | A costumed actor. |
| `waters/actors.rs` | `Player::face` | Scenery | An actor's face. |
| `waters/actors.rs` | `about` | Primitive | Turns and scales a drawn piece around one point. |
| `waters/actors.rs` | `boatman` | State | The ferryman at the last dance; answers with the square. |
| `waters/actors.rs` | `child` | State | The child chasing the paper fish. |
| `waters/actors.rs` | `ferryman` | Scenery | The ferryman. |
| `waters/actors.rs` | `fish_flyer` | State | The child with the mended fish at the last dance. |
| `waters/actors.rs` | `mended_line` | State | The mended fish's crossed line. |
| `waters/actors.rs` | `paper_fish` | State | The paper fish. |
| `waters/eaves.rs` | `marks` | Guidance | Roof balcony tiles, crown chevrons and roof flecks lead the roof pass. |
| `waters/eaves.rs` | `route` | State | The valance a catch has raised, the sign and the earned record. |
| `waters/eaves.rs` | `streamer` | Scenery | A streamer in the wind. |
| `waters/eaves.rs` | `tiles` | Primitive | A row of tile diamonds. |
| `waters/loom.rs` | `aim` | Guidance | Shows the reticle while a sent scout can still catch the post. |
| `waters/loom.rs` | `check` | Guidance | The ring contracting into the Weaver's braced sole; decides its jade cue from the mark. |
| `waters/loom.rs` | `fold` | State | The Weaver's loom: the loose post, the knot; forwards the mark for the check colour. |
| `waters/loom.rs` | `lantern` | State | The Weaver's lantern after release. |
| `waters/loom.rs` | `reticle` | Guidance | Four points aim the scout at the loose post. |
| `waters/loom.rs` | `spider` | State | The Weaver. |
| `waters/loom.rs` | `walk` | Level art | The west walk. |
| `waters/quay.rs` | `bench` | State | The quay bench; lit at the landing and the ticket, and it sways on time. |
| `waters/quay.rs` | `boat` | Scenery | The ferry. |
| `waters/quay.rs` | `crossing` | Scenery | The ferry crossing. |
| `waters/quay.rs` | `lamp_box` | State | The square ferry lamp; lit once the chapter reaches the landing. |
| `waters/quay.rs` | `ticket` | State | The ticket in the boatman's hand. |
| `waters/quay.rs` | `walk` | Level art | The quay walk. |
| `waters/score.rs` | `shadow` | State | The singer's shadow. |
| `waters/score.rs` | `shutter` | State | Shutters open once the song is heard. |
| `wayfinding.rs` | `trail` | Guidance | The silk arc toward the next destination. |
| `wayfinding.rs` | `vane` | Guidance | The turn vane on an opening. |
| `window.rs` | `Live::draw` | Scenery | The frame: clears the moving mesh and hands it to `scene::animate`, which makes the mark. |
