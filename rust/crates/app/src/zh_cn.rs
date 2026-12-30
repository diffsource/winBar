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

/// Keep unknown Windows errors verbatim so a user can still report the diagnostic.
pub fn error(english: &str) -> String {
    if let Some(path) = english
        .strip_prefix("The previous Holm installation is still at ")
        .and_then(|path| path.strip_suffix('.'))
    {
        return format!("之前的 Holm 安装仍保留在 {path}。请从该位置手动恢复。");
    }
    let translated = text(english);
    if translated == english {
        format!("系统错误（{english}）")
    } else {
        translated.to_string()
    }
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
        assert_eq!(names.len(), crate::pages::count());
        assert_eq!(names[6], "应用程序文件夹");
        assert_eq!(names[13], "操作");
    }

    #[test]
    fn dynamic_status_keeps_inserted_values_and_translates_known_errors() {
        let version = "v1.18.0";
        let english = format!("Update {version} is ready.");
        let chinese = format!("更新 {version} 已准备就绪。");
        assert_eq!(
            crate::pages::text_dynamic(
                crate::Language::Chinese,
                &english,
                &english,
                &english,
                &chinese,
            ),
            chinese
        );
        assert_eq!(error("Release ZIP is missing."), "缺少更新压缩包。");
    }
}
