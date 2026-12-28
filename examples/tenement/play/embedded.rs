//! Preserve district boundaries and recorded orders across Git checkout styles.

use std::{borrow::Cow, sync::LazyLock};

/// Keep non-newline bytes significant for both maps and exact trace comparisons.
fn canonical(text: &str) -> Cow<'_, str> {
    if text.contains("\r\n") {
        Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// Return one borrowed map per operation, e.g. the tenement followed by Wash Day.
pub(super) fn sections() -> impl Iterator<Item = &'static str> {
    static MAPS: LazyLock<Cow<'static, str>> =
        LazyLock::new(|| canonical(include_str!("sections")));
    MAPS.split("\n\n")
}

/// Read the workshop's reference output, including its final line feed.
///
/// For example, dropping the last newline makes a recorded trace differ.
pub(super) fn inference_trace() -> Cow<'static, str> {
    canonical(include_str!("../../../tools/preview/inference.trace"))
}

#[cfg(test)]
mod tests {
    //! Guard the blank lines between districts and significant trace bytes.
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::unix("lift\n\nstair\n", "lift\n\nstair\n")]
    #[case::windows("lift\r\n\r\nstair\r\n", "lift\n\nstair\n")]
    #[case::mixed("lift\n\r\nstair\r\n", "lift\n\nstair\n")]
    #[case::no_terminator("lift\r\n\r\nstair", "lift\n\nstair")]
    #[case::significant_bytes("lift \r\n\r\nst\rair\r", "lift \n\nst\rair\r")]
    fn checkout_preserves_records(#[case] source: &str, #[case] expected: &str) {
        let actual = canonical(source);
        assert_eq!(actual, expected, "only CRLF pairs may change");
        assert_eq!(actual.split("\n\n").count(), 2, "one blank map separator");
    }
}
