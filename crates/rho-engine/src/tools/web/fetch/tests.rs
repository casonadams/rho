use super::encoding::*;
use super::pagination::*;
use super::*;
use crate::tools::web::test_server::{CannedResponse, serve_once};
use test_case::test_case;

fn page(text: &str, offset: usize, limit: usize, final_url: &str) -> ToolResult {
    format_page(FormatPageParams {
        text,
        offset,
        limit,
        source_url: "https://example.com",
        final_url,
    })
}

#[test]
fn test_format_page_pagination_clean_lines() {
    let res = page("line 1\nline 2\nline 3\nline 4\nline 5", 2, 2, "https://example.com");
    rho_test_support::assert_mentions(
        &res.content,
        &[
            "line 2\nline 3",
            "[Truncated: 5 lines total. Use offset=4 to continue.]",
        ],
        &["line 1", "line 4", "    2\t"],
    );
}

#[test]
fn test_format_page_reports_final_redirect_url() {
    let res = page("final content", 1, 10, "https://example.com/final");
    assert!(
        res.content
            .starts_with("[Final URL after redirects: https://example.com/final]\n\n")
    );
    assert!(res.content.contains("final content"));
}

#[test_case("", 1, 10, "https://example.com", false, "[Empty content returned from URL]"; "empty content")]
#[test_case(
    "line 1\nline 2\nline 3", 4, 10, "https://example.com", true,
    "Offset 4 is beyond end of content (3 lines total)";
    "an offset past the end is an error naming the total"
)]
#[test_case(
    "line 1\nline 2\nline 3", 2, 1, "https://example.com/final", false,
    "[Final URL after redirects: https://example.com/final]\n\nline 2\n\n[Truncated: 3 lines total. Use offset=3 to continue.]";
    "offsets after a redirect count only content lines"
)]
fn format_page_renders_exactly(
    text: &str,
    offset: usize,
    limit: usize,
    final_url: &str,
    is_error: bool,
    expected: &str,
) {
    let res = page(text, offset, limit, final_url);
    assert_eq!((res.is_error, res.content.as_str()), (is_error, expected));
}

#[test]
fn test_decode_utf16le_bom() {
    let bytes = [0xff, 0xfe, 0x68, 0x00, 0x69, 0x00];
    let text = decode_body(&bytes, "text/plain");
    assert_eq!(text, "hi");
}

#[test]
fn test_decode_utf8_bom() {
    let bytes = [0xef, 0xbb, 0xbf, b'h', b'e', b'l', b'l', b'o'];
    let text = decode_body(&bytes, "text/plain");
    assert_eq!(text, "hello");
}

#[test]
fn test_decode_html_meta_charset() {
    let html = b"<html><head><meta charset=\"windows-1252\"></head><body>caf\xe9</body></html>";
    let text = decode_body(html, "text/html");
    assert!(text.contains("café"));
}

#[test]
fn test_is_pdf_detection() {
    assert!(is_pdf(b"%PDF-1.4\n...", "application/octet-stream"));
    assert!(is_pdf(b"anything", "application/pdf"));
    assert!(!is_pdf(b"<html>...", "text/html"));
}

#[test]
fn test_pagination_byte_limit() {
    let large_line = "x".repeat(50_000);
    let prepared = prepare_lines(&large_line, LINE_MAX_BYTES);
    assert!(prepared.len() > 10);
    let page = page_lines(PageLinesParams {
        lines: &prepared,
        start: 0,
        line_limit: 100,
        byte_limit: PAGE_BYTE_LIMIT,
    });
    assert!(page.content.len() <= PAGE_BYTE_LIMIT);
    assert!(page.consumed < prepared.len());
}

fn fetch_tool() -> WebFetchTool {
    WebFetchTool::new(
        HttpClient::new(true).unwrap(),
        FetchCache::new(60, 4, 1024 * 1024),
        WebFetchConfig {
            timeout_sec: 1,
            max_bytes: 1024,
            pdf_max_bytes: 1024,
            default_limit: 20,
        },
    )
}

fn fetch_args(url: &str) -> WebFetchArgs {
    WebFetchArgs {
        url: url.to_string(),
        offset: None,
        limit: None,
        mode: None,
        format: None,
    }
}

#[test_case("mode", "bogus", "expected one of auto, main, full"; "unknown mode")]
#[test_case("format", "docx", "expected one of html, json, markdown, csv, tsv, xml, rss, atom, pdf"; "unknown format")]
#[tokio::test]
async fn unknown_mode_or_format_is_a_tool_error_naming_the_valid_values(field: &str, value: &str, expected: &str) {
    use crate::tools::engine_tool::EngineTool;
    let tool: &dyn EngineTool = &fetch_tool();
    let args = serde_json::json!({ "url": "http://127.0.0.1:9/", field: value });
    let result = tool.execute(args).await.unwrap();
    assert!(result.is_error);
    assert!(
        result.content.contains("Invalid arguments for web_fetch"),
        "{}",
        result.content
    );
    assert!(result.content.contains(expected), "{}", result.content);
}

#[test_case("mode", "auto"; "mode")]
#[test_case("format", "html"; "format")]
fn the_web_fetch_schema_describes_and_lists_mode_and_format(field: &str, first: &str) {
    use crate::tools::engine_tool::EngineTool;
    let schema = fetch_tool().parameters();
    let property = &schema["properties"][field];
    assert_eq!(property["enum"][0], first, "{property}");
    assert!(
        property["description"].as_str().is_some_and(|text| !text.is_empty()),
        "{property}"
    );
}

#[tokio::test]
async fn test_web_fetch_rejects_credentials_with_explanation() {
    let res = fetch_tool()
        .execute(fetch_args("http://user:pass@example.com"))
        .await
        .unwrap();
    assert!(res.is_error);
    assert!(res.content.contains("credentials"));
}

#[tokio::test]
async fn test_web_fetch_image_returns_error() {
    let (base, _) = serve_once(CannedResponse::new("200 OK", "image/png", "fake")).await;

    let res = fetch_tool()
        .execute(fetch_args(&format!("{base}chart.png")))
        .await
        .unwrap();
    assert!(res.is_error);
    assert!(res.content.contains("cannot be parsed as text"));
}

#[tokio::test]
async fn test_extract_pdf_corrupt_bytes_reports_error() {
    let err = extract::extract_pdf_bytes(b"corrupt-pdf-bytes".to_vec())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("PDF extraction error"));
}
