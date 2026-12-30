//! Supply embedded campaign maps and the reference inference trace to the game.
//! Normalize checkout-specific CRLF pairs before the district loader splits maps
//! or the trace verifier compares bytes; preserve every other source byte.

use std::{borrow::Cow, sync::LazyLock};

/// Keep non-newline bytes significant for both maps and exact trace comparisons.
fn canonical(text: &str) -> Cow<'_, str> {
    if text.contains("\r\n") {
        Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// Split a source into stable operation records, e.g. two CRLF maps stay two maps.
pub(super) fn sections_from(text: &str) -> Vec<Cow<'_, str>> {
    match canonical(text) {
        Cow::Borrowed(source) => source.split("\n\n").map(Cow::Borrowed).collect(),
        Cow::Owned(source) => source
            .split("\n\n")
            .map(|section| Cow::Owned(section.to_owned()))
            .collect(),
    }
}

/// Return one borrowed map per operation, e.g. the tenement followed by Wash Day.
pub(super) fn sections() -> impl Iterator<Item = &'static str> {
    static MAPS: LazyLock<Vec<Cow<'static, str>>> =
        LazyLock::new(|| sections_from(include_str!("sections")));
    MAPS.iter().map(Cow::as_ref)
}

/// Compare exact trace bytes after normalizing only the reference's CRLF pairs.
fn trace_matches(actual: &[u8], source: &str) -> bool { actual == canonical(source).as_bytes() }

/// Check the workshop reference, including its final line feed.
/// For example, dropping the last newline makes a recorded trace differ.
pub(super) fn inference_trace_matches(actual: &[u8]) -> bool {
    trace_matches(
        actual,
        include_str!("../../../tools/preview/inference.trace"),
    )
}

#[cfg(test)]
mod tests {
    //! Guard the blank lines between districts and significant trace bytes.
    use proptest::prelude::*;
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
        let records = sections_from(source);
        assert_eq!(records.len(), 2, "one blank map separator");
        let (first, second) = expected.split_once("\n\n").expect("separator");
        assert_eq!(
            records.first().map(Cow::as_ref),
            Some(first),
            "keep the first map intact"
        );
        assert_eq!(
            records.get(1).map(Cow::as_ref),
            Some(second),
            "keep the second map and its final newline intact"
        );
        assert!(
            trace_matches(expected.as_bytes(), source),
            "the inference verifier must accept normalized reference bytes"
        );
        let mut changed = expected.as_bytes().to_vec();
        changed.push(b'!');
        assert!(
            !trace_matches(&changed, source),
            "a changed final byte must fail trace verification"
        );
    }

    #[test]
    fn preserve_a_lone_carriage_return_before_a_pair() {
        assert_eq!(
            canonical("\r\r\n"),
            "\r\n",
            "only consume the original pair"
        );
    }

    proptest! {
        #[test]
        fn normalization_replaces_each_original_pair_once(
            parts in prop::collection::vec(
                prop_oneof![Just("\r\n".to_owned()), Just("\r".to_owned()), Just("\n".to_owned()), any::<String>()],
                0..32,
            ),
        ) {
            let source = parts.concat();
            let expected = source.replace("\r\n", "\n");
            let normalized = canonical(&source);
            prop_assert_eq!(normalized.as_ref(), expected.as_str());
        }
    }
}
