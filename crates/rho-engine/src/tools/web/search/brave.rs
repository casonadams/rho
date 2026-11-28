use std::sync::LazyLock;

use crate::tools::web::http::BRAVE_CHROME_UA;
use crate::tools::web::search::engine::{EngineRequest, fetch_results_page};
use crate::tools::web::search::query::{recency_param, urlencoding_encode};
use crate::tools::web::search::result::{ResultSelectors, SearchResult, parse_result_blocks};
use crate::tools::web::selector;
use rho_harness_core::args::WebSearchRecency;
use rho_harness_core::error::AppError;

static SELECTORS: LazyLock<ResultSelectors> = LazyLock::new(|| ResultSelectors {
    block: selector(r#"div.snippet[data-type="web"], div.snippet"#),
    title: selector("div.title, a.title, h2"),
    snippet: selector("div.content, p.snippet-description, div.snippet-description"),
});

pub(crate) fn brave_search_url(query: &str, recency: Option<WebSearchRecency>) -> String {
    let tf_param = recency_param(recency, "tf", ["pd", "pw", "pm", "py"]);
    format!(
        "https://search.brave.com/search?q={}&source=web{tf_param}",
        urlencoding_encode(query)
    )
}

pub(crate) async fn search_brave(req: &EngineRequest<'_>) -> Result<Vec<SearchResult>, AppError> {
    let url = brave_search_url(req.query, req.recency);
    let body = fetch_results_page(req, &url, BRAVE_CHROME_UA).await?;
    Ok(parse_brave_html(&body))
}

pub(crate) fn parse_brave_html(html: &str) -> Vec<SearchResult> {
    parse_result_blocks(html, &SELECTORS, |href| href.to_string())
}
