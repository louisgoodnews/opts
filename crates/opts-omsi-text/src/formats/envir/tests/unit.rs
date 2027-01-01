//! Unit tests of `opts-omsi-text/src/formats/envir.rs`.

use super::*;

fn sample() -> String {
    let mut s = String::from("intro text\n[sky_textures]\nTexture\\a.bmp\nTexture\\b.bmp\nTexture\\c.bmp\n[twilight_start_end]\n-18\n10\n");
    for (kw, base) in [("A", 0), ("B", 5), ("C", 10)] {
        s.push_str(&format!("[lightcolor_{kw}]\n"));
        for i in 0..15 {
            s.push_str(&format!("{}\n", (base + i) % 256));
        }
        s.push_str("Alt:\n99\n");
    }
    s
}

#[test]
fn parses_sections() {
    let cfg = EnvirConfig::parse(sample().as_bytes()).unwrap();
    assert_eq!(cfg.sky_textures[2], "Texture\\c.bmp");
    assert_eq!(cfg.twilight, (-18.0, 10.0));
    assert!((cfg.light_a[1][0] - 3.0 / 255.0).abs() < 1e-6);
    assert!((cfg.light_b[0][0] - 5.0 / 255.0).abs() < 1e-6);
}

#[test]
fn interpolates_between_states() {
    let cfg = EnvirConfig::parse(sample().as_bytes()).unwrap();
    let at_sunrise = cfg.light_at(&cfg.light_a, 0.0);
    assert!((at_sunrise[0] - 6.0 / 255.0).abs() < 1e-6);
    let mid = cfg.light_at(&cfg.light_a, -9.0);
    assert!(mid[0] > cfg.light_a[1][0] && mid[0] < cfg.light_a[2][0]);
    assert_eq!(cfg.sky_weights(-30.0), [0.0, 0.0, 1.0]);
    assert_eq!(cfg.sky_weights(0.0), [0.0, 1.0, 0.0]);
    assert_eq!(cfg.sky_weights(45.0), [1.0, 0.0, 0.0]);
}

#[test]
fn rejects_missing_sections() {
    assert!(EnvirConfig::parse(b"[sky_textures]\na\nb\nc\n").is_err());
}
