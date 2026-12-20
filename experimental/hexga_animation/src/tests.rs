use super::*;
use crate::prelude::*;
use hexga_easing::Easing;
use hexga_io::FsMemory;
use hexga_utils::{non_empty_stack::NonEmptyStack, non_empty_vec_deque::NonEmptyVecDeque};
use std::collections::BTreeSet;

fn ms(ms: float) -> Duration {
    Duration::from_millis(ms)
}

/// The same durations, with the rounding errors.
#[track_caller]
fn assert_close(left: Duration, right: Duration) {
    assert!((left - right).secs().abs() < 0.0001, "{left:?} != {right:?}");
}

/// Frames `'a'` (100 ms), `'b'` (200 ms), `'c'` (100 ms): 400 ms.
fn abc() -> AnimationModel<char> {
    [('a', 100.), ('b', 200.), ('c', 100.)].into_iter().map(|(v, d)| AnimationFrame::new(v, ms(d))).collect()
}

/// A single value, during `duration` ms.
fn still(value: char, duration: float) -> AnimationModel<char> {
    AnimationModel::from_values([value], ms(duration))
}

fn solid(color: ColorU8) -> Image {
    Image::from_fn(vec2i(2, 2), |_: Vec2i| color)
}

/// Two 2x2 images of solid colors.
fn two_images() -> Gif {
    let mut animation = AnimationModel::new();
    animation.push_value(solid(ColorU8::RED), ms(100.)).push_value(solid(ColorU8::BLUE), ms(200.));
    Gif(animation)
}

/// Runs `f` in a new file system in memory.
fn in_memory<R>(f: impl FnOnce() -> R) -> R {
    Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| f())
}

#[test]
fn value_at_a_time_is_clamped_at_both_ends() {
    let animation = abc();
    assert_eq!(animation.duration(), ms(400.));
    assert_eq!(animation.value_at(ms(-10.)), Some('a'));
    assert_eq!(animation.value_at(ms(0.)), Some('a'));
    assert_eq!(animation.value_at(ms(99.)), Some('a'));
    assert_eq!(animation.value_at(ms(100.)), Some('b'));
    assert_eq!(animation.value_at(ms(299.)), Some('b'));
    assert_eq!(animation.value_at(ms(300.)), Some('c'));
    assert_eq!(animation.value_at(ms(1000.)), Some('c'));
    assert_eq!(AnimationModel::<char>::new().value_at(ms(0.)), None);
}

#[test]
fn changing_a_duration_moves_the_next_frames() {
    let mut animation = abc();
    assert!(animation.set_duration(0, ms(300.)));
    assert!(!animation.set_duration(3, ms(1.)));
    assert_eq!(animation.duration(), ms(600.));
    assert_eq!(animation.start_of(1), Some(ms(300.)));
    assert_eq!(animation.value_at(ms(250.)), Some('a'));

    // A negative duration is a zero duration: the frame is never shown.
    animation.set_duration(1, ms(-5.));
    assert_eq!(animation.value_at(ms(300.)), Some('c'));
    assert_eq!(animation.pop().map(|f| f.value), Some('c'));
    assert_eq!(animation.duration(), ms(300.));
}

#[test]
fn lerp_and_bezier_go_through_the_keyframes() {
    let values = [0., 10., 0., 10.];
    let lerp = AnimationModel::from_values(values, ms(100.)).with_interpolation(Interpolation::LINEAR);
    assert_eq!(lerp.value_at(ms(0.)), Some(0.));
    assert_eq!(lerp.value_at(ms(50.)), Some(5.));
    assert_eq!(lerp.value_at(ms(100.)), Some(10.));

    let bezier = AnimationModel::from_values(values, ms(100.)).with_interpolation(Interpolation::BEZIER);
    for (index, value) in values.into_iter().enumerate() {
        let at = bezier.value_at(ms(100. * index as float)).unwrap();
        assert!((at - value).abs() < 0.001, "{at} at the keyframe {index}");
    }
    // Smooth: it goes past the straight line between the keyframes, toward the next ones
    let middle = bezier.value_at(ms(150.)).unwrap();
    assert!(middle > 0. && middle < 10.);
}

#[test]
fn player_loops_or_stays_on_the_last_frame() {
    let animation = abc();
    let mut player = AnimationPlayer::new();
    player.update(&animation, ms(450.));
    assert_eq!(player.value(&animation), Some('a'));
    assert!(!player.is_finished(&animation));

    let once_animation = abc().with_repeat(false);
    let mut once = AnimationPlayer::new();
    // What goes past the end is not used
    assert_close(once.update(&once_animation, ms(450.)), ms(50.));
    assert_eq!(once.value(&once_animation), Some('c'));
    assert!(once.is_finished(&once_animation));

    // Backward, from the start: the end of the animation.
    let mut backward = AnimationPlayer::new().with_speed(-1.);
    backward.update(&animation, ms(50.));
    assert_eq!(backward.value(&animation), Some('c'));

    let mut paused = AnimationPlayer::new().with_paused(true);
    paused.update(&animation, ms(150.));
    assert_eq!(paused.value(&animation), Some('a'));
}

#[test]
fn map_keeps_the_durations() {
    let animation = abc().map(|c| c.to_ascii_uppercase());
    assert_eq!(animation.value_at(ms(150.)), Some('B'));
    assert_eq!(animation.duration(), ms(400.));
    assert_eq!(animation.map_ref(|c| *c as u32)[2], 'C' as u32);
}

#[test]
fn animation_plays_its_model() {
    let mut animation = Animation::new(abc());
    animation.update(ms(150.));
    assert_eq!(animation.value(), Some('b'));
    animation.restart();
    assert_eq!(animation.value(), Some('a'));
    assert!(!animation.is_finished());

    // A shared model
    let shared = Rc::new(abc());
    let mut first = Animation::new(shared.clone());
    let second = Animation::new(shared);
    first.update(ms(350.));
    assert_eq!((first.value(), second.value()), (Some('c'), Some('a')));
}

#[test]
fn a_stack_is_interrupted_then_continues() {
    let mut stack = NonEmptyStack::new(Animation::new(abc()));
    stack.update(ms(150.));
    stack.push(Animation::new(still('x', 100.).with_repeat(false)));
    assert_eq!(stack.value(), Some('x'));
    // The interruption ends after 100 ms: the 50 ms left go to the animation below
    stack.update(ms(150.));
    assert_eq!(stack.len(), 1);
    assert_eq!(stack.value(), Some('b'));
}

#[test]
fn a_queue_plays_one_after_the_other() {
    let mut queue = NonEmptyVecDeque::new(Animation::new(still('x', 100.).with_repeat(false)));
    queue.push(Animation::new(still('y', 100.).with_repeat(false)));
    queue.push(Animation::new(abc()));
    queue.update(ms(250.));
    assert_eq!(queue.len(), 1);
    // 50 ms in `abc`
    assert_eq!(queue.value(), Some('a'));
}

#[test]
fn crossfade_blends_to_the_next_animation() {
    let value = |value: float| Animation::new(AnimationModel::from_values([value], ms(1000.)));
    let mut animation = Crossfade::new(value(0.)).with_easing(Easing::Linear);
    animation.transition_to(value(10.), ms(200.));
    animation.update(ms(50.));
    assert_eq!(animation.value(), Some(2.5));
    animation.update(ms(200.));
    assert!(!animation.is_transitioning());
    assert_eq!(animation.value(), Some(10.));
}

/// `jump`: `start` (once), then `loop` repeating. `blink`: `a` or `b`.
fn pack() -> Animations<AnimationModel<char>> {
    Animations::new()
        .with("idle", still('i', 100.))
        .with("start", still('s', 100.))
        .with("loop", AnimationModel::from_values(['1', '2'], ms(100.)))
        .with("jump", AnimationNode::sequence(["start", "loop"]))
        .with("a", still('a', 100.))
        .with("b", still('b', 100.))
        .with("blink", AnimationNode::random([("a", 1.), ("b", 1.)]))
        .with("end", still('e', 100.).with_repeat(false))
        .with_default("idle")
}

#[test]
fn pack_starts_with_the_default_animation() {
    let mut animation = AnimationPack::from(pack());
    assert_eq!(animation.current_animation(), Some("idle"));
    assert_eq!(animation.value(), Some('i'));
    animation.update(ms(1000.));
    assert_eq!(animation.value(), Some('i'));
}

#[test]
fn pack_sequence_keeps_on_repeating_the_last_one() {
    let mut animation = AnimationPack::from(pack());
    animation.play("jump");
    assert_eq!(animation.value(), Some('s'));
    animation.update(ms(150.));
    assert_eq!(animation.value(), Some('1'));
    animation.update(ms(100.));
    assert_eq!(animation.value(), Some('2'));
    // `loop` repeats
    animation.update(ms(200.));
    assert_eq!(animation.value(), Some('2'));
    animation.update(ms(100.));
    assert_eq!(animation.value(), Some('1'));
    assert!(!animation.is_finished());
}

#[test]
fn pack_random_picks_again_each_cycle() {
    let mut animation = Animation::with_player(pack(), AnimationsPlayer::with_seed(7));
    animation.play("blink");
    let mut seen = BTreeSet::new();
    for _ in 0..64 {
        seen.insert(animation.value().unwrap());
        animation.update(ms(100.));
    }
    assert_eq!(seen, BTreeSet::from(['a', 'b']));
}

#[test]
fn pack_finishes_with_a_model_that_does_not_repeat() {
    let mut animation = AnimationPack::from(pack());
    animation.play("end");
    assert_close(animation.update(ms(130.)), ms(30.));
    assert!(animation.is_finished());
    assert_eq!(animation.value(), Some('e'));
}

#[test]
fn pack_transition_plays_before_the_animation() {
    let pack = pack().with_transition(Some("idle"), Some("jump"), "a").with_transition(None, Some("jump"), "b");
    // The most specific one
    assert_eq!(pack.transition(Some("idle"), "jump"), Some(0));
    assert_eq!(pack.transition(Some("blink"), "jump"), Some(1));
    assert_eq!(pack.transition(Some("idle"), "blink"), None);

    let mut animation = AnimationPack::from(pack);
    animation.transition_to("jump");
    assert_eq!(animation.current_animation(), Some("jump"));
    assert_eq!(animation.value(), Some('a'));
    // Calling it again doesn't restart it
    animation.update(ms(50.));
    animation.transition_to("jump");
    animation.update(ms(60.));
    assert_eq!(animation.value(), Some('s'));
    assert!(!animation.player.is_transitioning());
}

#[test]
fn pack_calendar_picks_the_first_period_of_now() {
    let pack = pack().with("sky", AnimationNode::calendar([("12-25", "a"), ("always", "b")]));
    let mut animation = AnimationPack::from(pack);
    animation.play("sky");
    let xmas = Calendar.is_now("12-25");
    assert_eq!(animation.value(), Some(if xmas { 'a' } else { 'b' }));
}

#[test]
fn pack_without_the_animation_shows_nothing() {
    let mut animation = AnimationPack::from(pack().with("loop_forever", AnimationNode::name("loop_forever")));
    animation.play("missing");
    assert_eq!(animation.value(), None);
    assert!(animation.is_finished());
    // An animation made of itself
    animation.play("loop_forever");
    assert_eq!(animation.value(), None);
}

#[test]
fn gif_round_trip_keeps_the_frames_their_durations_and_the_repeat() {
    let gif = two_images();
    let (bytes, extension) = gif.save_to_bytes_with_extension(Some("gif")).unwrap();
    assert_eq!(&*extension, "gif");

    let back = Gif::load_from_bytes_with_extension(&bytes, Some("gif")).unwrap();
    assert_eq!(back.len(), 2);
    assert_eq!(back.frames()[0].duration, ms(100.));
    assert_eq!(back.frames()[1].duration, ms(200.));
    assert_eq!(back, gif);

    let once = Gif(two_images().0.with_repeat(false));
    let (bytes, _) = once.save_to_bytes_with_extension(Some("gif")).unwrap();
    assert!(!Gif::load_from_bytes_with_extension(&bytes, Some("gif")).unwrap().repeat());
}

/// Also the ones that are not exact as floats: 0.12 s is not written 0.11 s.
#[test]
fn gif_durations_are_rounded_to_the_hundredth_of_a_second() {
    for millis in [20., 70., 80., 120., 140., 330., 1010.] {
        let mut animation = AnimationModel::new();
        animation.push_value(solid(ColorU8::RED), Duration::from_secs(millis / 1000.));
        let (bytes, _) = Gif(animation).save_to_bytes_with_extension(Some("gif")).unwrap();
        let back = Gif::load_from_bytes_with_extension(&bytes, Some("gif")).unwrap();
        assert_eq!(back.frames()[0].duration, ms(millis), "{millis} ms");
    }
}

#[test]
fn gif_is_saved_as_a_gif_by_default() {
    let (bytes, extension) = two_images().save_to_bytes_with_extension(None).unwrap();
    assert_eq!(&*extension, "gif");
    assert!(bytes.starts_with(b"GIF89a"));
}

#[cfg(feature = "serde")]
#[test]
fn gif_is_serialized_as_a_data_url() {
    let gif = two_images();
    let ron = gif.to_ron().unwrap();
    assert!(str::contains(&ron, "data:image/gif;base64,"));
    assert_eq!(Gif::from_ron(&ron).unwrap(), gif);
}

#[cfg(feature = "serde")]
#[test]
fn animation_model_is_serialized_as_its_frames() {
    let animation = abc();
    let ron = animation.to_ron().unwrap();
    let back = AnimationModel::<char>::from_ron(&ron).unwrap();
    assert_eq!(back, animation);
    // The cache of the frames ends is rebuilt.
    assert_eq!(back.value_at(ms(350.)), Some('c'));

    let animation = AnimationModel::from_values([1., 2.], ms(100.)).with_interpolation(Interpolation::BEZIER).with_repeat(false);
    let ron = animation.to_ron().unwrap();
    assert!(str::contains(&ron, "bezier") && str::contains(&ron, "repeat"));
    assert_eq!(AnimationModel::<float, Interpolation>::from_ron(&ron).unwrap(), animation);
}

#[cfg(feature = "serde")]
#[test]
fn pack_is_serialized_with_names_and_composed_nodes() {
    let pack = pack().with_transition(None, Some("jump"), "a");
    let ron = pack.to_ron().unwrap();
    assert!(str::contains(&ron, "sequence"), "{ron}");
    assert!(str::contains(&ron, "random"), "{ron}");
    assert_eq!(Animations::<AnimationModel<char>>::from_ron(&ron).unwrap(), pack);

    // Written by hand
    let ron = r#"(
        default: "main",
        animations: {
            "main": calendar([("night", "dark"), "light"]),
            "blink": random([("a", 3.0), "b"]),
            "dark": model((frames: [(value: 'd', duration: 0.1)])),
            "light": (frames: [(value: 'l', duration: 0.1)]),
        },
        transitions: [(to: "main", play: sequence(["blink", "dark"]))],
    )"#;
    let pack = Animations::<AnimationModel<char>>::from_ron(ron).unwrap();
    assert_eq!(pack.default_name(), Some("main"));
    assert!(matches!(pack.get("dark"), Some(AnimationNode::Model(_))));
    assert!(matches!(pack.get("light"), Some(AnimationNode::Model(_))));
    let Some(AnimationNode::Random(blink)) = pack.get("blink") else { panic!() };
    assert_eq!((blink[0].weight, blink[1].weight), (3., 1.));
    let Some(AnimationNode::Calendar(main)) = pack.get("main") else { panic!() };
    assert_eq!(main[1].period, Period::Always);
    assert_eq!(pack.transitions()[0].from, None);
}

#[cfg(feature = "serde")]
#[test]
fn pack_folder_round_trip() {
    in_memory(|| {
        two_images().save_to_fs_at("slime/idle.gif").unwrap();
        two_images().save_to_fs_at("slime/xmas/idle.gif").unwrap();
        Gif(two_images().0.with_repeat(false)).save_to_fs_at("slime/jump.gif").unwrap();
        Fs.write_bytes_at("slime/notes.txt", b"not an animation").unwrap();
        Fs.write_bytes_at(
            "slime/animations.ron",
            br#"(default: "main", animations: { "main": calendar([("xmas", "xmas/idle"), "idle"]) })"#,
        )
        .unwrap();
        Fs.write_bytes_at("slime/xmas/animations.ron", br#"(animations: { "party": sequence(["idle", "/idle", "/jump"]) })"#)
            .unwrap();

        let pack = Animations::<Gif>::load("slime").unwrap();
        assert_eq!(pack.names().collect::<Vec<_>>(), ["idle", "jump", "main", "xmas/idle", "xmas/party"]);
        assert_eq!(pack.default_name(), Some("main"));
        assert_eq!(pack.file_of("xmas/idle"), Some(Path::new("xmas/idle.gif")));
        // The names of a sub folder: its own ones first, `/` for the root
        let Some(AnimationNode::Sequence(party)) = pack.get("xmas/party") else { panic!() };
        let names: Vec<_> = party.iter().map(|node| if let AnimationNode::Name(name) = node { name.as_str() } else { "" }).collect();
        assert_eq!(names, ["xmas/idle", "idle", "jump"]);

        // Saved back the same way
        pack.save_folder("copy").unwrap();
        assert!(Fs.read_bytes_at("copy/jump.gif").unwrap().starts_with(b"GIF89a"));
        let xmas = String::from_utf8(Fs.read_bytes_at("copy/xmas/animations.ron").unwrap().into_owned()).unwrap();
        assert!(str::contains(&xmas, "party") && str::contains(&xmas, "/idle"), "{xmas}");
        let copy = Animations::<Gif>::load("copy").unwrap();
        assert_eq!(copy, pack);
        assert!(!copy.get("jump").map(|node| matches!(node, AnimationNode::Model(gif) if gif.repeat())).unwrap());
    });
}

#[cfg(feature = "serde")]
#[test]
fn pack_folder_as_an_asset() {
    in_memory(|| {
        two_images().save_to_fs_at("bat/fly.gif").unwrap();
        let mut animation = Animation::<Asset<Animations<Gif>>, AnimationsPlayer>::load("bat").unwrap();
        assert_eq!(animation.current_animation(), Some("fly"));
        assert_eq!(animation.value(), Some(solid(ColorU8::RED)));
        animation.update(ms(150.));
        assert_eq!(animation.value(), Some(solid(ColorU8::BLUE)));
    });
}

#[test]
fn pack_folder_with_two_files_of_the_same_animation_fails() {
    in_memory(|| {
        two_images().save_to_fs_at("bad/idle.gif").unwrap();
        two_images().save_to_fs_at("bad/idle.ron").unwrap();
        // A data file and a gif: the data file is the animation
        assert!(Animations::<Gif>::load("bad").is_ok());
        two_images().save_to_fs_at("bad/idle.json").unwrap();
        assert!(Animations::<Gif>::load("bad").is_err());
    });
}

#[test]
fn ping_pong_plays_forward_then_backward_without_repeating_the_ends() {
    // a(100) b(200) c(100) b(200)
    let animation = abc().with_ping_pong(true);
    assert_eq!(animation.duration(), ms(600.));
    for (time, value) in [(0., 'a'), (150., 'b'), (350., 'c'), (450., 'b'), (599., 'b')] {
        assert_eq!(animation.value_at(ms(time)), Some(value), "at {time}");
    }
    assert_eq!(animation.index_at(ms(450.)), Some(1));

    // Without repeating, it comes back to the first frame.
    let once = abc().with_ping_pong(true).with_repeat(false);
    assert_close(once.duration(), ms(700.));
    assert_eq!(once.value_at(ms(650.)), Some('a'));

    let lerp = AnimationModel::from_values([0., 10., 20.], ms(100.)).with_interpolation(Interpolation::LINEAR).with_ping_pong(true);
    assert_close(lerp.duration(), ms(400.));
    for (time, value) in [(50., 5.), (200., 20.), (250., 15.), (350., 5.)] {
        assert!((lerp.value_at(ms(time)).unwrap() - value).abs() < 0.001, "at {time}");
    }
    // A single frame has nothing to reverse.
    assert_eq!(still('a', 100.).with_ping_pong(true).duration(), ms(100.));
}

/// Through a binary format, which can't guess what comes next, and through a format made to be read.
#[cfg(feature = "serde")]
#[track_caller]
fn round_trip<M>(pack: &Animations<M>)
where
    M: Serialize + for<'de> Deserialize<'de> + PartialEq + Debug,
{
    let bytes = postcard::to_stdvec(pack).unwrap();
    assert_eq!(&postcard::from_bytes::<Animations<M>>(&bytes).unwrap(), pack, "binary");
    let text = pack.to_ron().unwrap();
    assert_eq!(&Animations::<M>::from_ron(&text).unwrap(), pack, "{text}");
}

#[cfg(feature = "serde")]
#[test]
fn packs_go_through_a_binary_format() {
    round_trip(&pack());
    round_trip(&Animations::<AnimationModel<char>>::new());

    // Every kind of node, with the values that are left out of the formats made to be read, and the other ones.
    let full = Animations::new()
        .with("idle", still('i', 100.))
        .with("walk", abc().with_repeat(false).with_ping_pong(true))
        .with("alias", "idle")
        .with("sequence", AnimationNode::sequence(["idle", "walk"]))
        .with("random", AnimationNode::random([("idle", 3.), ("walk", 1.)]))
        .with("calendar", AnimationNode::calendar([("xmas", "walk"), ("always", "idle")]))
        .with_default("sequence")
        .with_transition(Some("idle"), None, still('t', 50.))
        .with_transition(None, Some("walk"), "alias");
    round_trip(&full);

    // Models that write their interpolation, or not; and models saved as files.
    let smooth = AnimationModel::from_values([0., 1.], ms(100.)).with_interpolation(Interpolation::BEZIER);
    let step = AnimationModel::from_values([2.], ms(100.)).with_interpolation(Interpolation::STEP);
    round_trip(&Animations::new().with("smooth", smooth).with("step", step));
    round_trip(&Animations::new().with("gif", two_images()));
}
