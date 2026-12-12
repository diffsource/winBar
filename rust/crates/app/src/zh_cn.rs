//! Simplified Chinese settings and shell text for the shipped Rust build.
//! Loading is lazy: other languages incur no parsing or lookup cost.

use std::collections::HashMap;
use std::sync::LazyLock;

static STRINGS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../localization/zh-CN.json")).unwrap_or_default()
});

pub fn text(english: &str) -> &str {
    STRINGS.get(english).map_or(english, String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_ui_and_falls_back_to_english() {
        assert_eq!(text("Appearance"), "外观");
        assert_eq!(text("Taskbar style"), "任务栏样式");
        assert_eq!(
            text("Untranslated future setting"),
            "Untranslated future setting"
        );
        let names = crate::pages::names(crate::Language::Chinese);
        assert_eq!(names.len(), 14);
        assert_eq!(names[12], "操作");
    }
}
