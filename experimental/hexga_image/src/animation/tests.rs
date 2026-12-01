use super::*;

fn ms(ms: float) -> Duration {
    Duration::from_millis(ms)
}

/// Frames `'a'` (100 ms), `'b'` (200 ms), `'c'` (100 ms): 400 ms.
fn abc() -> Animation<char> {
    [('a', 100.), ('b', 200.), ('c', 100.)].into_iter().map(|(v, d)| AnimationFrame::new(v, ms(d))).collect()
}

/// Two 2x2 images of solid colors.
fn two_images() -> ImageAnimation {
    let mut animation = ImageAnimation::new();
    animation.push(Image::from_fn(vec2i(2, 2), |_: Vec2i| ColorU8::RED), ms(100.));
    animation.push(Image::from_fn(vec2i(2, 2), |_: Vec2i| ColorU8::BLUE), ms(200.));
    animation
}

#[test]
fn frame_at_a_time_is_clamped_at_both_ends() {
    let animation = abc();
    assert_eq!(animation.duration(), ms(400.));
    assert_eq!(animation.value_at(ms(-10.)), Some(&'a'));
    assert_eq!(animation.value_at(ms(0.)), Some(&'a'));
    assert_eq!(animation.value_at(ms(99.)), Some(&'a'));
    assert_eq!(animation.value_at(ms(100.)), Some(&'b'));
    assert_eq!(animation.value_at(ms(299.)), Some(&'b'));
    assert_eq!(animation.value_at(ms(300.)), Some(&'c'));
    assert_eq!(animation.value_at(ms(1000.)), Some(&'c'));
    assert_eq!(Animation::<char>::new().value_at(ms(0.)), None);
}

#[test]
fn changing_a_duration_moves_the_next_frames() {
    let mut animation = abc();
    assert!(animation.set_duration(0, ms(300.)));
    assert!(!animation.set_duration(3, ms(1.)));
    assert_eq!(animation.duration(), ms(600.));
    assert_eq!(animation.start_of(1), Some(ms(300.)));
    assert_eq!(animation.value_at(ms(250.)), Some(&'a'));

    // A negative duration is a zero duration: the frame is never shown.
    animation.set_duration(1, ms(-5.));
    assert_eq!(animation.value_at(ms(300.)), Some(&'c'));
    assert_eq!(animation.pop().map(|f| f.value), Some('c'));
    assert_eq!(animation.duration(), ms(300.));
}

#[test]
fn player_loops_or_stays_on_the_last_frame() {
    let animation = abc();
    let mut player = AnimationPlayer::new();
    player.update(ms(450.));
    assert_eq!(player.value(&animation), Some(&'a'));
    assert!(!player.is_finished(&animation));

    let mut once = AnimationPlayer::new().with_repeat(false);
    once.update(ms(450.));
    assert_eq!(once.value(&animation), Some(&'c'));
    assert!(once.is_finished(&animation));

    // Backward, from the start: the end of the animation.
    let mut backward = AnimationPlayer::new().with_speed(-1.);
    backward.update(ms(50.));
    assert_eq!(backward.value(&animation), Some(&'c'));

    let mut paused = AnimationPlayer::new().with_paused(true);
    paused.update(ms(150.));
    assert_eq!(paused.value(&animation), Some(&'a'));
}

#[test]
fn map_keeps_the_durations() {
    let animation = abc().map(|c| c.to_ascii_uppercase());
    assert_eq!(animation.value_at(ms(150.)), Some(&'B'));
    assert_eq!(animation.duration(), ms(400.));
    assert_eq!(animation.map_ref(|c| *c as u32)[2], 'C' as u32);
}

#[test]
fn gif_round_trip_keeps_the_frames_and_their_durations() {
    let animation = two_images();
    let (bytes, extension) = animation.save_to_bytes_with_extension(Some("gif")).unwrap();
    assert_eq!(&*extension, "gif");

    let back = ImageAnimation::load_from_bytes_with_extension(&bytes, Some("gif")).unwrap();
    assert_eq!(back.len(), 2);
    assert_eq!(back.frame(0).unwrap().duration, ms(100.));
    assert_eq!(back.frame(1).unwrap().duration, ms(200.));
    assert_eq!(back, animation);
}

#[test]
fn image_animation_is_saved_as_a_gif_by_default() {
    let (bytes, extension) = two_images().save_to_bytes_with_extension(None).unwrap();
    assert_eq!(&*extension, "gif");
    assert!(bytes.starts_with(b"GIF89a"));
}

#[cfg(feature = "serde")]
#[test]
fn image_animation_is_serialized_as_a_gif_data_url() {
    let animation = two_images();
    let ron = animation.to_ron().unwrap();
    assert!(str::contains(&ron, "data:image/gif;base64,"));
    assert_eq!(ImageAnimation::from_ron(&ron).unwrap(), animation);
}

#[cfg(feature = "serde")]
#[test]
fn animation_is_serialized_as_its_frames() {
    let animation = abc();
    let ron = animation.to_ron().unwrap();
    let back = Animation::<char>::from_ron(&ron).unwrap();
    assert_eq!(back, animation);
    // The cache of the frames ends is rebuilt.
    assert_eq!(back.value_at(ms(350.)), Some(&'c'));
}

#[test]
fn animated_plays_its_own_frames() {
    let mut animated = Animated::new(abc());
    animated.update(ms(150.));
    assert_eq!(animated.value(), Some(&'b'));

    *animated.value_mut().unwrap() = 'B';
    assert_eq!(animated.animation[1], 'B');

    animated.restart();
    assert_eq!(animated.index(), Some(0));
    assert!(!animated.is_finished());
}
