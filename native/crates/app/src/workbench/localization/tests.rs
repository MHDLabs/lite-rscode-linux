use serde_json::json;

use super::*;

#[test]
fn display_language_restart_dialog_uses_the_language_pack_templates() {
    let _pack = crate::nls::test_pack::set(json!({
        "vs/workbench/services/localization/electron-browser/localeService": {
            "restartDisplayLanguageMessage1": "要重新啟動 {0} 以切換到 {1} 嗎?",
            "restartDisplayLanguageDetail1": "若要將顯示語言變更為 {0}，{1} 必須重新啟動。",
        },
    }));
    let (message, detail) = restart_dialog_text("English");
    assert_eq!(message, "要重新啟動 Lite RSCode 以切換到 English 嗎?");
    assert_eq!(detail, "若要將顯示語言變更為 English，Lite RSCode 必須重新啟動。");
}
