use negrous_perunous::game::{events::WaveEvent, session::TICKS_PER_SECOND};
#[test]
fn challenge_pays_once_only_if_unhurt() {
    let mut event = WaveEvent::for_wave(2, 2);
    for _ in 1..15 * TICKS_PER_SECOND {
        assert_eq!(event.advance(false), 0);
    }
    assert_eq!(event.advance(false), 500);
    assert_eq!(event.advance(true), 0);
    let mut interrupted = WaveEvent::for_wave(2, 2);
    assert!(interrupted.interrupt_challenge());
    assert_eq!(interrupted.advance(true), 0);
}
