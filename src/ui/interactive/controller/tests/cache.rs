//! Transcript render cache tests: lazy population and cache lifecycle behavior.

use crate::ui::interactive::{TranscriptItem, TranscriptRenderInput};
use crate::ui::theme::Theme;

#[derive(Clone, Copy)]
enum View {
    Default,
    ToolsExpanded,
    ThinkingHidden,
    ExpandedAndHidden,
}

fn render_input<'a>(item: &'a TranscriptItem, theme: &'a Theme, view: View) -> TranscriptRenderInput<'a> {
    let (tools_expanded, hide_thinking) = match view {
        View::Default => (false, false),
        View::ToolsExpanded => (true, false),
        View::ThinkingHidden => (false, true),
        View::ExpandedAndHidden => (true, true),
    };
    TranscriptRenderInput {
        item,
        theme,
        width: 80,
        tools_expanded,
        hide_thinking,
    }
}

mod lazy {
    use super::{View, render_input};
    use crate::ui::interactive::controller::cache::{RenderSlot, TranscriptRenderCache};
    use crate::ui::interactive::{ToolItem, TranscriptItem};
    use crate::ui::theme::Theme;

    fn sample_tool() -> TranscriptItem {
        TranscriptItem::tool(ToolItem {
            name: "read".into(),
            arguments: serde_json::json!({"path": "src/main.rs"}),
            is_error: false,
            output: "fn main() {\n    println!(\"hello\");\n}".into(),
            output_summary: "3 lines".into(),
            duration_ms: None,
            file_change: None,
        })
    }

    fn render_cached(cache: &mut TranscriptRenderCache, item: &TranscriptItem, theme: &Theme, view: View) -> String {
        cache.get_or_render(0, render_input(item, theme, view)).to_string()
    }

    #[test]
    fn tool_caching_populates_both_standard_and_alternate_lazily() {
        let mut cache = TranscriptRenderCache::new();
        let (tool, theme) = (sample_tool(), Theme::default());

        let collapsed = render_cached(&mut cache, &tool, &theme, View::Default);
        let entry = cache.entry(0).unwrap();
        assert!(entry.standard.is_some() && entry.alternate.is_none());

        let expanded = render_cached(&mut cache, &tool, &theme, View::ToolsExpanded);
        let entry = cache.entry(0).unwrap();
        assert!(entry.standard.is_some() && entry.alternate.is_some() && collapsed != expanded);

        let collapsed_second = render_cached(&mut cache, &tool, &theme, View::Default);
        assert_eq!(collapsed_second, collapsed);

        let expanded_second = render_cached(&mut cache, &tool, &theme, View::ToolsExpanded);
        assert_eq!(expanded_second, expanded);
    }

    #[test]
    fn thinking_caching_populates_both_standard_and_alternate_lazily() {
        let mut cache = TranscriptRenderCache::new();
        let (thinking, theme) = (TranscriptItem::Thinking("internal thoughts".into()), Theme::default());

        let visible = render_cached(&mut cache, &thinking, &theme, View::Default);
        let hidden = render_cached(&mut cache, &thinking, &theme, View::ThinkingHidden);

        assert_ne!(visible, hidden);
        assert!(hidden.contains("Thinking..."));
        assert_eq!(cache.get(0, RenderSlot::Standard), Some(visible.as_str()));
        assert_eq!(cache.get(0, RenderSlot::Alternate), Some(hidden.as_str()));
    }
}

mod lifecycle {
    use super::{View, render_input};
    use crate::ui::interactive::TranscriptItem;
    use crate::ui::interactive::controller::cache::{CachedItemRender, TranscriptRenderCache};
    use crate::ui::theme::Theme;

    #[test]
    fn cache_hit_returns_existing_reference_without_re_rendering() {
        let mut cache = TranscriptRenderCache::new();
        let user_msg = TranscriptItem::UserMessage("hello".into());
        let theme = Theme::default();

        cache.set(0, CachedItemRender::standard("SENTINEL_OUTPUT"));

        let rendered = cache.get_or_render(0, render_input(&user_msg, &theme, View::Default));
        assert_eq!(rendered, "SENTINEL_OUTPUT");
    }

    #[test]
    fn invariant_items_reuse_standard_across_all_flags() {
        let mut cache = TranscriptRenderCache::new();
        let (msg, theme) = (TranscriptItem::UserMessage("user question".into()), Theme::default());

        let first = cache.get_or_render(0, render_input(&msg, &theme, View::Default));
        let first_ptr = first.as_ptr();

        let second = cache.get_or_render(0, render_input(&msg, &theme, View::ExpandedAndHidden));
        assert_eq!(second.as_ptr(), first_ptr);
        assert!(cache.entry(0).unwrap().alternate.is_none());
    }

    #[test]
    fn cache_clear_invalidates_all_entries() {
        let mut cache = TranscriptRenderCache::new();
        let msg = TranscriptItem::UserMessage("testing clear".into());
        let theme = Theme::default();

        cache.get_or_render(0, render_input(&msg, &theme, View::Default));
        assert_eq!(cache.len(), 1);
        assert!(!cache.is_empty());

        cache.clear();
        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn get_or_render_resizes_cache_when_index_is_out_of_bounds() {
        let mut cache = TranscriptRenderCache::new();
        let (msg, theme) = (
            TranscriptItem::UserMessage("sparse index test".into()),
            Theme::default(),
        );

        let rendered = cache.get_or_render(3, render_input(&msg, &theme, View::Default));
        assert!(!rendered.is_empty() && cache.len() == 4);
        for idx in 0..3 {
            assert!(cache.entry(idx).unwrap().standard.is_none());
        }
        assert!(cache.entry(3).unwrap().standard.is_some());
    }
}
