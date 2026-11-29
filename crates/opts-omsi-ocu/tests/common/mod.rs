//! Synthetic fixtures shared by the `.ocu` tests (ADR-0002: no install content).

/// Joins lines with CRLF, the line end of every installed file.
pub fn crlf(lines: &[&str]) -> Vec<u8> {
    let mut out = String::new();
    for line in lines {
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.into_bytes()
}

/// A synthetic file that uses every keyword shape the installation uses.
pub fn fixture() -> Vec<u8> {
    crlf(&[
        "[valid]",
        "20000101",
        "20991231",
        "[line]",
        "LINE-A",
        "[number_tour]",
        "3010\tTour one",
        "3011\tTour two",
        "[end]",
        "[type_tour]",
        "KIND-X\tTour three",
        "[end]",
        "[types_prefered]",
        "0.9",
        "vehicle\\one.bus",
        "vehicle\\two.bus",
        "[end]",
        "[onlytypes]",
        "vehicle\\three.bus",
        "[end]",
    ])
}
