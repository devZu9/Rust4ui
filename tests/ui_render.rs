use egui_kittest::kittest::Queryable;
use rust4ui::{RefResolver, RenderCtx, strip_json_comments};
use std::path::Path;

mod ui_helpers;

/// Клик по кнопке вызывает зарегистрированный action и меняет состояние.
#[test]
fn test_click_button_changes_state() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{"type": "Button", "text": "Старт", "action": "start"}"#,
    )
    .unwrap();

    let mut ctx = RenderCtx::new();
    ctx.actions.register("start", |action_ctx| {
        action_ctx.state.set_bool("started", true);
    });

    let mut harness = ui_helpers::harness_for_ctx(node, ctx);
    harness.get_by_label("Старт").click();
    harness.run();

    assert_eq!(
        harness.state().state.get_bool("started"),
        Some(true),
        "клик по кнопке должен вызвать action и изменить состояние"
    );
}

/// Клик по вкладке переключает активную вкладку (state binding).
#[test]
fn test_click_tab_switches_active() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{
            "type": "Tabs",
            "active": "active_tab",
            "children": [
                {"type": "Tab", "id": "one", "title": "Первая", "children": [{"type": "Label", "text": "Содержимое 1"}]},
                {"type": "Tab", "id": "two", "title": "Вторая", "children": [{"type": "Label", "text": "Содержимое 2"}]}
            ]
        }"#,
    )
    .unwrap();

    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    assert_eq!(harness.state().state.get_string("active_tab"), Some("one"));

    harness.get_by_label("Вторая").click();
    harness.run();

    assert_eq!(
        harness.state().state.get_string("active_tab"),
        Some("two"),
        "клик по вкладке должен переключить active_tab"
    );
}

/// Наведение на кнопку рендерится без паники; снимок до/после hover.
#[test]
fn test_button_hover() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{"type": "Button", "text": "Наведи", "padding": [20, 10]}"#,
    )
    .unwrap();

    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();

    let button = harness.get_by_label("Наведи");
    button.hover();
    harness.run();
    harness.snapshot("widget_button_hover");
}

/// Скриншот-эталоны ключевых виджетов.
/// При изменении стиля тест падает с .new.png / .diff.png — эталон обновлять осознанно.
#[test]
fn test_snapshot_button() {
    let node: serde_json::Value = serde_json::from_str(
        r##"{"type": "Button", "text": "Нажми", "padding": [20, 10], "background": "#3366FF"}"##,
    )
    .unwrap();
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    harness.snapshot("widget_button");
}

#[test]
fn test_snapshot_text_field() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{"type": "TextField", "binding": "name", "width": 200}"#,
    )
    .unwrap();
    let mut ctx = RenderCtx::new();
    ctx.state.set_string("name", "Привет мир".into());
    let mut harness = ui_helpers::harness_for_ctx(node, ctx);
    harness.run();
    harness.snapshot("widget_text_field");
}

#[test]
fn test_snapshot_tabs() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{
            "type": "Tabs",
            "active": "active_tab",
            "children": [
                {"type": "Tab", "id": "one", "title": "Первая", "children": [{"type": "Label", "text": "Один"}]},
                {"type": "Tab", "id": "two", "title": "Вторая", "children": [{"type": "Label", "text": "Два"}]}
            ]
        }"#,
    )
    .unwrap();
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    harness.snapshot("widget_tabs");
}

#[test]
fn test_snapshot_window() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{
            "type": "Window",
            "id": "info",
            "title": "Инфо",
            "open": "win_open",
            "default_width": 300,
            "default_height": 150,
            "children": [{"type": "Label", "text": "Содержимое окна"}]
        }"#,
    )
    .unwrap();
    let mut ctx = RenderCtx::new();
    ctx.state.set_bool("win_open", true);
    let mut harness = ui_helpers::harness_for_ctx(node, ctx);
    harness.run();
    harness.snapshot("widget_window");
}

#[test]
fn test_snapshot_color_picker() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{"type": "ColorPicker", "binding": "accent"}"#,
    )
    .unwrap();
    let mut ctx = RenderCtx::new();
    ctx.state.set_string("accent", "#66CCFF".into());
    let mut harness = ui_helpers::harness_for_ctx(node, ctx);
    harness.run();
    harness.snapshot("widget_color_picker");
}

#[test]
fn test_snapshot_slider() {
    let node: serde_json::Value = serde_json::from_str(
        r#"{"type": "Slider", "binding": "volume", "min": 0, "max": 100, "width": 160}"#,
    )
    .unwrap();
    let mut ctx = RenderCtx::new();
    ctx.state.set_f64("volume", 42.0);
    let mut harness = ui_helpers::harness_for_ctx(node, ctx);
    harness.run();
    harness.snapshot("widget_slider");
}

/// Длинный текст Label переносится и увеличивает высоту виджета (не обрезается).
#[test]
fn test_label_wraps_and_grows() {
    let text = "Длинная метка, которая обязана перенестись на несколько строк при узкой ширине и не обрезаться снизу.";
    let node = serde_json::json!({"type": "Label", "text": text, "width": 160});
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    let height = harness.get_by_label(text).rect().height();
    assert!(
        height > 24.0,
        "метка должна занимать больше одной строки, высота: {height}"
    );
}

/// Длинный текст Caption переносится и увеличивает высоту виджета (не обрезается).
#[test]
fn test_caption_wraps_and_grows() {
    let text = "Длинная подпись, которая обязана перенестись на несколько строк при узкой ширине и не обрезаться снизу.";
    let node = serde_json::json!({"type": "Caption", "text": text, "width": 160});
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    let height = harness.get_by_label(text).rect().height();
    assert!(
        height > 24.0,
        "подпись должна занимать больше одной строки, высота: {height}"
    );
}

/// Минимум-ширина держится, даже если текст короче (width = минимум).
#[test]
fn test_label_minimum_width_holds() {
    let node = serde_json::json!({"type": "Label", "text": "ОК", "width": 240});
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    let width = harness
        .get_all_by_label("ОК")
        .map(|n| n.rect().width())
        .fold(0.0f32, f32::max);
    assert!(width >= 239.0, "ширина должна держать минимум 240, получено: {width}");
}

/// Длинная подпись флажка растягивает виджет больше минимума 200px.
#[test]
fn test_checkbox_grows_with_long_text() {
    let text = "Очень длинная подпись флажка, которая не помещается в двести пикселей";
    let node = serde_json::json!({"type": "Checkbox", "binding": "flag", "text": text});
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    let width = harness
        .get_all_by_label(text)
        .map(|n| n.rect().width())
        .fold(0.0f32, f32::max);
    assert!(width > 200.0, "флажок должен растянуться под текст, ширина: {width}");
}

/// Ссылка с длинной подписью занимает больше старых фиксированных 200px (текст измеряется).
#[test]
fn test_hyperlink_fits_text() {
    let text = "https://github.com/devZu9/Rust4ui/blob/main/docs/decisions/README.md";
    let node = serde_json::json!({"type": "Hyperlink", "url": text, "text": text});
    let mut harness = ui_helpers::harness_for_node(node);
    harness.run();
    let width = harness
        .get_all_by_label(text)
        .map(|node| node.rect().width())
        .fold(0.0f32, f32::max);
    assert!(
        width > 260.0,
        "ссылка должна занимать ширину своего текста, а не 200px, ширина: {width}"
    );
}

/// Полное демо-дерево (demo/ui.json после $ref-резолва) рендерится без паники.
#[test]
fn test_render_demo_tree() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("demo");
    let content = std::fs::read_to_string(base.join("ui.json")).unwrap();
    let root: serde_json::Value =
        serde_json::from_str(&strip_json_comments(&content)).unwrap();

    let mut resolver = RefResolver::new();
    let resolved = resolver.resolve(&root, &base).unwrap();

    let mut harness = ui_helpers::harness_for_node(resolved);
    harness.run();
    harness.snapshot("ui_demo_tree");
}
