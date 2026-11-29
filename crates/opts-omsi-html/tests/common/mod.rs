//! Fixture builders shared by the reader tests. All input is built in code (ADR-0002).

/// A synthetic page: a doctype, a title with doubled whitespace, a meta and a style element, a
/// script whose text looks like markup, a comment, three body children and a void element. CRLF
/// line ends, as the installed files have.
pub fn fixture() -> Vec<u8> {
    concat!(
        "<!DOCTYPE html>\r\n",
        "<html lang=\"en\">\r\n",
        "<head><meta charset=\"utf-8\"><title>  Synthetic\r\n   Title </title>",
        "<style>p > b { color: red; }</style></head>\r\n",
        "<body>\r\n",
        "<!-- a comment with <p> inside -->\r\n",
        "<script>if (a < b) { document.write(\"</div>\"); }</script>\r\n",
        "<p class=\"x\">First <b>bold</b><br> line.</p>\r\n",
        "<div>Second</div>\r\n",
        "</body>\r\n",
        "</html>"
    )
    .as_bytes()
    .to_vec()
}
