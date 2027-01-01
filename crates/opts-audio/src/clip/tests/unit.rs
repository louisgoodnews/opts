//! Unit tests of `opts-audio/src/clip.rs`.

use super::*;

#[test]
fn a_clip_cuts_a_partial_frame_and_reports_its_length() {
    let c = PcmClip::new(vec![0.0; 7], 2, 100);
    assert_eq!(c.frames(), 3);
    assert!((c.seconds() - 0.03).abs() < 1e-6);
}

#[test]
fn the_decoder_yields_every_sample_once_with_the_clips_format() {
    let c = PcmClip::new(vec![0.1, 0.2, 0.3, 0.4], 2, 44100);
    let d = c.decoder();
    assert_eq!(d.channels().get(), 2);
    assert_eq!(d.sample_rate().get(), 44100);
    assert_eq!(d.current_span_len(), Some(4));
    assert_eq!(d.collect::<Vec<_>>(), vec![0.1, 0.2, 0.3, 0.4]);
}

#[test]
fn a_tone_has_the_asked_length_and_fades_at_the_ends() {
    let c = PcmClip::tone(440.0, 0.5, 8000);
    assert_eq!(c.frames(), 4000);
    assert_eq!(c.samples[0], 0.0);
    assert!(c.samples.iter().all(|s| s.abs() <= 0.5));
    assert!(c.samples[2000..2100].iter().any(|s| s.abs() > 0.3));
}
