use super::split_reasoning_chunk;
use test_case::test_case;

#[test_case("thinking", "thinking", 0; "plain text has no trailing newlines")]
#[test_case("thinking ", "thinking ", 0; "trailing space without newline is preserved for word streaming")]
#[test_case("  ", "  ", 0; "whitespace only without newline is preserved")]
#[test_case("step 1\n", "step 1", 1; "one trailing newline")]
#[test_case("step 1\n\n\n", "step 1", 3; "several trailing newlines")]
#[test_case("step 1  \n\n", "step 1", 2; "spaces before trailing newlines")]
#[test_case("step 1\r\n\r\n", "step 1", 2; "crlf trailing newlines")]
#[test_case("\n", "", 1; "single newline")]
#[test_case("\n\n\n", "", 3; "pure newlines")]
#[test_case("  \n\n  \n", "", 3; "pure newlines with spaces")]
#[test_case("step 1\nstep 2", "step 1\nstep 2", 0; "internal newlines remain in content")]
#[test_case("step 1\nstep 2\n\n", "step 1\nstep 2", 2; "internal and trailing newlines")]
#[test_case("思考中\n\n", "思考中", 2; "multibyte with trailing newlines")]
#[test_case("思考中 ", "思考中 ", 0; "multibyte with trailing space")]
#[test_case("🚀\n", "🚀", 1; "emoji with trailing newline")]
#[test_case("", "", 0; "empty text returns empty and zero")]
fn split_reasoning_chunk_strips_and_counts_trailing_newlines(chunk: &str, content: &str, newlines: usize) {
    assert_eq!(split_reasoning_chunk(chunk), (content, newlines));
}
