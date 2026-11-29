//! The synthetic fixture shared by the tests (ADR-0002: built in code, no install content).

/// A synthetic manifest: a header, a requires block, an uninstall block and a feedback block
/// with no end marker. CRLF ends, with a final line break. Line 9 is `[uninstall]`.
pub fn fixture() -> String {
    concat!(
        "ID=900001\r\n",
        "MAJOR=1\r\n",
        "MINOR=2 \r\n",
        "REVISION=0\r\n",
        "BETA=False\r\n",
        "[requires]\r\n",
        "900002\r\n",
        "[requires_end]\r\n",
        "[uninstall]\r\n",
        "\\Synthetic\\alpha.txt\r\n",
        "\\Synthetic\\beta.txt\r\n",
        "[uninstall_end]\r\n",
        "[feedback]\r\n",
        "Synthetic note\r\n",
    )
    .to_string()
}
