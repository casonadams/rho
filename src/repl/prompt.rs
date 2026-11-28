use reedline::{Prompt, PromptEditMode, PromptHistorySearch};
use std::borrow::Cow;

pub(crate) fn try_read_answer<R: std::io::BufRead, W: std::io::Write>(
    reader: &mut R,
    writer: &mut W,
    prompt: &str,
) -> std::io::Result<String> {
    write!(writer, "{prompt}")?;
    writer.flush()?;
    let mut input = String::new();
    reader.read_line(&mut input)?;
    Ok(input)
}

pub(crate) fn prompt_numbered_choice<'a, R: std::io::BufRead, W: std::io::Write>(
    reader: &mut R,
    writer: &mut W,
    heading: &str,
    choices: &'a [String],
) -> Option<&'a str> {
    if choices.is_empty() {
        return None;
    }
    let idx = crate::cli::auth::prompt_select_from(reader, writer, heading, choices).ok()?;
    choices.get(idx).map(String::as_str)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SimplePrompt;

impl Prompt for SimplePrompt {
    fn render_prompt_left(&self) -> Cow<'_, str> {
        Cow::Borrowed("> ")
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_indicator(&self, _prompt_mode: PromptEditMode) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
        Cow::Borrowed(". ")
    }

    fn render_prompt_history_search_indicator(&self, _prompt_search: PromptHistorySearch) -> Cow<'_, str> {
        Cow::Borrowed("search: ")
    }
}
