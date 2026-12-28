//! Outing hints ask for the next input in the local exchange. Standing
//! next to a boat or a planted foot still works when another quest is
//! pinned. The decision lives in guidance; these checks read the strip.
#[cfg(test)]
mod tests {
    use super::super::{FlightKeys, Hud, Session, feedback::letters};
    use crate::flight::Result;
    use cf_gameplay::flight::{
        Input, Species,
        ceremony::Lesson,
        journey::{
            Chapter, Lead, Outing, Place, Progress, lesson,
            opera::{Adjustment, reprise},
            waters::Roof,
        },
    };

    fn trip(place: Place, pin: Lead) -> Session {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            trusted: true,
            finished: true,
            outing: Outing {
                curve: true,
                pin,
                chapter: if place == Place::Opera {
                    Chapter::Audience
                } else {
                    Chapter::Start
                },
                ..Default::default()
            },
            ..Default::default()
        });
        s
    }
    fn read(s: &Session, hud: &mut Hud) -> Result<String> {
        let n = s.night.as_ref().ok_or("missing outing")?;
        hud.vertices.clear();
        hud.strip(|h| {
            h.outing_actions(s, n, s.game.pose, &FlightKeys::new(s));
        });
        Ok(letters(hud, 658. ..720.))
    }

    #[test]
    fn a_wide_cast_in_a_rematch_keeps_the_way_back_after_the_notice_fades() -> Result<()> {
        use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
        let reel = OutingReel::MovingSeam;
        let (mut n, mut g) = reel.start();
        for t in 0..720 {
            let (mut i, invite) = reel.input(t.min(310), &n, &g);
            if i.feint {
                i.yaw = std::f32::consts::FRAC_PI_2;
            }
            n.step(&mut g, i, invite);
        }
        assert_eq!(n.hall.keeper.slip, Some(reprise::Slip::Wide));
        assert!(n.hall.last_result(n.age).is_none());
        assert!(reprise::at_cradle(g.pose) && g.feint_group().is_some());
        let mut s = Session::default();
        s.game = g;
        s.night = Some(n);
        let mut hud = Hud::new()?;
        for pad in [false, true] {
            s.pad = pad;
            assert!(read(&s, &mut hud)?.contains("Recallandretry"));
            let d = crate::flight::guidance::objective(
                &s,
                s.night.as_ref().ok_or("Missing hall")?,
                s.game.pose,
            );
            assert_eq!(d.action, "Bring the scout home");
        }
        Ok(())
    }

    #[test]
    fn an_undecided_wing_asks_for_a_direction_before_release() -> Result<()> {
        let mut h = Hud::new()?;
        let mut s = trip(Place::Aviary, Lead::Story);
        s.travel(
            Input {
                held: true,
                launch: true,
                hover: true,
                feint_held: true,
                ..Input::default()
            },
            false,
            true,
            &mut |_, _, _| {},
        );
        assert!(s.game.feint_group().is_some());
        for pad in [false, true] {
            s.pad = pad;
            let controls = read(&s, &mut h)?;
            assert!(controls.contains("Steertooneside"), "{controls}");
            assert!(!controls.contains("Releasetosend"), "{controls}");
        }
        Ok(())
    }

    #[test]
    fn the_return_wind_has_priority_over_distant_quest_actions() -> Result<()> {
        let mut h = Hud::new()?;
        for pin in [
            Lead::Story,
            Lead::Song,
            Lead::Fish,
            Lead::Weaver,
            Lead::Carp,
        ] {
            let mut s = trip(Place::Canal, pin);
            s.travel(
                Input {
                    held: true,
                    launch: true,
                    ..Input::default()
                },
                false,
                false,
                &mut |_, _, _| {},
            );
            let n = s.night.as_mut().ok_or("missing canal")?;
            n.progress.outing.curve = false;
            n.progress.outing.roof = true;
            n.waters.roof = Roof::Return(12);
            assert!(n.progress.valid());
            let controls = read(&s, &mut h)?;
            assert!(controls.contains("Ridethewind"), "{pin:?} {controls}");
            assert_eq!(s.focus_point(), Some(cf_gameplay::flight::journey::FERRY));
        }
        Ok(())
    }

    #[test]
    fn only_a_bend_that_can_earn_the_lesson_gets_the_call_prompt() -> Result<()> {
        use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
        let mut hud = Hud::new()?;
        for away in [true, false] {
            let reel = OutingReel::RiverBend;
            let (mut n, mut game) = reel.start();
            for t in 0..=290 {
                let (mut input, strike) = reel.input(t, &n, &game);
                if away && t >= 195 {
                    input.yaw = std::f32::consts::PI;
                }
                n.step(&mut game, input, strike);
                if t == 289 {
                    assert!(game.feint_arrived() && n.carp.teaching());
                    let mut s = Session::default();
                    s.enter_scene(n.clone(), game.clone());
                    for pad in [false, true] {
                        s.pad = pad;
                        let hint = read(&s, &mut hud)?;
                        assert_eq!(hint.contains("Callattwojadewings"), !away, "{hint}");
                        assert_eq!(hint.contains("Recallandretry"), away, "{hint}");
                    }
                }
            }
            assert_eq!(n.progress.outing.curve, !away);
        }
        Ok(())
    }

    #[test]
    fn arriving_at_the_glass_with_a_scout_out_teaches_recall_before_retry() -> Result<()> {
        use cf_gameplay::flight::{Flight, journey::Hall};
        let mut h = Hud::new()?;
        for held in [false, true] {
            let mut s = trip(Place::Opera, Lead::Secret);
            s.game = Flight::at(
                Hall::WING.with_y(0.) + glam::Vec3::Z * 4.4,
                0.,
                Place::Opera.court(),
            );
            for t in 0..35 {
                s.travel(
                    Input {
                        launch: t == 0,
                        held: true,
                        movement: glam::Vec2::Y,
                        feint_held: held && t >= 6,
                        ..Input::default()
                    },
                    false,
                    t == 6,
                    &mut |_, _, _| {},
                );
            }
            let n = s.night.as_ref().ok_or("missing hall")?;
            assert!(
                s.game.pose.center().distance(Hall::WING) < 2.6,
                "{:?}",
                s.game.pose
            );
            assert!(!n.hall.sending_to_vanes() && s.game.feint_group().is_some());
            let direction = crate::flight::guidance::objective(&s, n, s.game.pose);
            assert_eq!(direction.action, "Recall and try again");
            for pad in [false, true] {
                s.pad = pad;
                let hints = read(&s, &mut h)?;
                assert!(
                    hints.contains("Recallandretry") && !hints.contains("Holdfeint"),
                    "{hints}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn a_valid_bend_can_be_called_even_after_leaving_the_lamps() -> Result<()> {
        use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
        let mut h = Hud::new()?;
        let reel = OutingReel::RiverBend;
        let (mut n, mut game) = reel.start();
        n.progress.outing.pin = Lead::Carp;
        for t in 0..290 {
            let (input, strike) = reel.input(t, &n, &game);
            n.step(&mut game, input, strike);
        }
        assert!(lesson::ready(&n, &game));
        for _ in 0..100 {
            n.step(
                &mut game,
                Input {
                    held: true,
                    movement: glam::Vec2::Y,
                    ..Input::default()
                },
                false,
            );
            if game.pose.feet.z < -20.5 {
                break;
            }
        }
        assert!(
            game.pose.feet.z < -20.5 && lesson::ready(&n, &game),
            "{:?}",
            game.pose.feet
        );
        let mut s = Session::default();
        s.enter_scene(n, game);
        let controls = read(&s, &mut h)?;
        assert!(controls.contains("Callattwojadewings"), "{controls}");
        let n = s.night.as_ref().ok_or("missing canal")?;
        assert_eq!(s.focus_point(), Some(lesson::reed(n)));
        s.travel(Input::default(), false, false, &mut |_, _, _| {});
        assert!(s.night.as_ref().is_some_and(|n| n.progress.outing.curve));
        Ok(())
    }

    #[test]
    fn the_glass_case_corrects_a_left_turn_and_rearms_a_straight_scout() -> Result<()> {
        use cf_gameplay::flight::{Flight, journey::Hall};
        let mut h = Hud::new()?;
        for held in [false, true] {
            let mut s = trip(Place::Opera, Lead::Secret);
            s.game = Flight::at(Hall::WING.with_y(0.), 0., Place::Opera.court());
            for t in 0..=68 {
                let input = Input {
                    launch: t == 0,
                    held: true,
                    hover: true,
                    movement: glam::Vec2::NEG_X * 0.22 * f32::from(t == 14),
                    feint_held: held && t >= 8,
                    ..Input::default()
                };
                s.travel(input, false, t == 8, &mut |_, _, _| {});
            }
            assert!(s.game.feint_group().is_some());
            assert_eq!(s.game.feint_choice().is_some(), held);
            for pad in [false, true] {
                s.pad = pad;
                let hint = read(&s, &mut h)?;
                let expected = if held { "Steerright" } else { "Recallandretry" };
                assert!(
                    hint.contains(expected) && !hint.contains("Releasetosend"),
                    "{hint}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn a_scout_already_past_the_paper_or_hem_does_not_ask_for_another_send() -> Result<()> {
        use cf_gameplay::flight::{
            Flight,
            journey::{rehearsal::outing::OutingReel, waters::PAPER},
        };
        let mut h = Hud::new()?;
        let mut s = trip(Place::Canal, Lead::Song);
        let start = PAPER.with_y(0.) - glam::Vec3::Z * 5.55;
        s.game = Flight::at(start, 0., Place::Canal.court());
        for t in 0..80 {
            let input = Input {
                launch: t == 0,
                hover: true,
                held: true,
                yaw: std::f32::consts::PI,
                ..Input::default()
            };
            s.travel(input, false, t == 9, &mut |_, _, _| {});
        }
        assert!(s.night.as_ref().is_some_and(|n| n.waters.through_paper()));
        let paper = read(&s, &mut h)?;
        assert!(
            paper.contains("Skimlow") && !paper.contains("Sendpastpaper"),
            "{paper}"
        );
        let reel = OutingReel::AwningWeaver;
        let (mut n, mut game) = reel.start();
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &game);
            n.step(&mut game, input, strike);
            if game.slipping() && n.waters.weaver.through() {
                break;
            }
        }
        assert!(game.slipping() && n.waters.weaver.through());
        s.enter_scene(n, game);
        let hem = read(&s, &mut h)?;
        assert!(
            hem.contains("Callthroughknot") && !hem.contains("Feint"),
            "{hem}"
        );
        Ok(())
    }

    #[test]
    fn the_wind_carries_past_the_carp_before_the_lesson_resumes() -> Result<()> {
        use cf_gameplay::flight::{
            Flight, Impulse, RADIUS,
            journey::{FERRY, lesson, rehearsal::outing::OutingReel, waters::BALCONY},
        };
        use glam::Vec2;
        let mut hud = Hud::new()?;
        for pin in [Lead::Story, Lead::Carp] {
            // Earn trust via the downstream crossing. Launch off the opened
            // tiles and skim the lesson radius above the last pair of lamps.
            let (mut n, g) = OutingReel::RiverBend.start();
            n.progress.outing.pin = pin;
            n.progress.outing.roof = true;
            assert!(n.progress.valid() && n.carp.teaching());
            let tiles = g.court.floor(BALCONY.with_y(15.), RADIUS, 0.);
            let mut s = Session::default();
            s.game = Flight::at(BALCONY.with_y(tiles), 0., g.court);
            s.night = Some(n);
            let mut crossed = false;
            let mut resumed = false;
            for t in 0..150 {
                let input = Input {
                    launch: t == 0,
                    impulse: if t == 0 {
                        Impulse::Launch(1.)
                    } else {
                        Impulse::None
                    },
                    held: true,
                    movement: Vec2::NEG_X,
                    lift: ((5. - s.game.pose.feet.y) * 0.4).clamp(-0.3, 0.),
                    ..Input::default()
                };
                s.travel(input, false, false, &mut |_, _, _| {});
                let n = s.night.as_ref().ok_or("missing canal")?;
                if !n.carp.teaching() {
                    continue;
                }
                assert_eq!(n.progress.outing.pin, pin);
                let riding = matches!(n.waters.roof, Roof::Return(_));
                let (hint, target) = if riding {
                    ("Ridethewind", FERRY)
                } else {
                    ("Holdfeint", lesson::reed(n))
                };
                for pad in [false, true] {
                    s.pad = pad;
                    let controls = read(&s, &mut hud)?;
                    assert!(controls.contains(hint), "{pin:?} {controls}");
                }
                assert_eq!(s.focus_point(), Some(target));
                if !riding {
                    resumed = crossed;
                    break;
                }
                crossed = true;
            }
            assert!(resumed, "the crossing should end inside the lesson radius");
        }
        Ok(())
    }

    #[test]
    fn the_roof_only_prompts_for_a_landing_after_banking_past_the_sign() -> Result<()> {
        let mut h = Hud::new()?;
        let mut s = trip(Place::Canal, Lead::Roof);
        s.travel(
            Input {
                held: true,
                launch: true,
                ..Input::default()
            },
            false,
            false,
            &mut |_, _, _| {},
        );
        for stage in [
            Roof::Idle,
            Roof::Edge(24),
            Roof::Sign(85),
            Roof::Tiles(12),
            Roof::Return(40),
        ] {
            let n = s.night.as_mut().ok_or("missing canal")?;
            n.waters.roof = stage;
            if matches!(stage, Roof::Return(_)) {
                n.progress.outing.roof = true;
                n.progress.outing.pin = Lead::Story;
            }
            let controls = read(&s, &mut h)?;
            assert_eq!(
                controls.contains("Landrunning"),
                matches!(stage, Roof::Tiles(_)),
                "{stage:?} {controls}"
            );
        }
        Ok(())
    }

    #[test]
    fn rope_adjustments_show_only_the_relevant_axis_and_how_to_retry() -> Result<()> {
        use winit::keyboard::KeyCode as Key;
        let mut hud = Hud::new()?;
        let mut s = trip(Place::Opera, Lead::Story);
        assert!(s.keys.bind_key(5, Key::KeyU));
        assert!(s.keys.bind_key(6, Key::KeyG));
        s.travel(
            Input {
                launch: true,
                held: true,
                hover: true,
                ..Input::default()
            },
            false,
            true,
            &mut |_, _, _| {},
        );
        assert!(s.game.feint_group().is_some());
        s.controls.key(Key::AltLeft, true);
        for (adjustment, free, held) in [
            (Adjustment::Low, "UClimb", "Aimhigher"),
            (Adjustment::High, "GDive", "Aimlower"),
        ] {
            s.night.as_mut().ok_or("missing hall")?.hall.setup = Some(adjustment);
            for pad in [false, true] {
                s.pad = pad;
                s.records.free_look = false;
                let strip = read(&s, &mut hud)?;
                assert!(
                    strip.contains(held)
                        && strip.contains("Releasehover")
                        && strip.contains("Recalltoretry"),
                    "{strip}"
                );
            }
            s.pad = false;
            s.records.free_look = true;
            let strip = read(&s, &mut hud)?;
            assert!(
                strip.contains(free) && !strip.contains("U/G") && strip.contains("Recalltoretry"),
                "{strip}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_scout_below_the_high_loop_gets_a_correction_instead_of_pull_now() -> Result<()> {
        use crate::flight::guidance::objective;
        use cf_gameplay::flight::{Flight, journey::Hall};
        let mut hud = Hud::new()?;
        let mut s = trip(Place::Opera, Lead::Story);
        s.game = Flight::at(
            Hall::EAST + glam::vec3(0., -1.02, 2.94),
            0.,
            Place::Opera.court(),
        );
        s.game.groups[2] = Species::Beetle;
        let mut opened = false;
        for t in 0..=143 {
            s.travel(
                Input {
                    launch: t == 0,
                    held: true,
                    hover: true,
                    ..Input::default()
                },
                false,
                t == 100,
                &mut |_, _, _| {},
            );
            let n = s.night.as_ref().ok_or("missing hall")?;
            if !opened && n.hall.aligned {
                opened = true;
                assert_eq!(
                    objective(&s, n, s.game.pose).action,
                    "Recall through the loop"
                );
                assert!(read(&s, &mut hud)?.contains("Pullnow"));
            }
        }
        assert!(opened);
        let n = s.night.as_ref().ok_or("missing hall")?;
        assert!(!n.hall.aligned);
        for pad in [false, true] {
            s.pad = pad;
            let prompt = read(&s, &mut hud)?;
            assert!(
                prompt.contains("Backup")
                    && !prompt.contains("Pullnow")
                    && !prompt.contains("Sendthrough"),
                "{prompt}"
            );
        }
        for _ in 0..140 {
            // Even if a glass miss was posted on the previous tick, the
            // current rope's own correction must win. Subtracting two
            // rounded ages can give a duration slightly smaller than DT.
            let n = s.night.as_mut().ok_or("missing hall")?;
            n.hall.vane_miss = Some(n.age);
            s.travel(Input::default(), false, false, &mut |_, _, _| {});
        }
        assert_eq!(s.notice(), Some("Back up and aim higher"));
        Ok(())
    }
}
