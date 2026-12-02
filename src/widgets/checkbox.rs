// v1.0.1 (2026-12-03) checkbox.rs
// Флажок: минимум 200×24, но длинная подпись растягивает виджет (текст измеряется).
use crate::renderer::{attr_str, resolve_text, RenderCtx};
use crate::widgets::base::{minimum_size, size_at_least};

pub fn render(ui: &mut egui::Ui, node: &serde_json::Value, ctx: &mut RenderCtx) {
    let binding = match attr_str(node, "binding") {
        Some(key) => key.to_string(),
        None => {
            log::warn!("Checkbox: отсутствует атрибут 'binding'");
            return;
        }
    };

    let raw_text = attr_str(node, "text").unwrap_or("");
    let text = resolve_text(raw_text, ctx);

    let mut checked = ctx.state.get_bool(&binding).unwrap_or(false);

    let minimum = minimum_size(node, ctx, "Checkbox", egui::vec2(200.0, 24.0));
    let text_galley = egui::WidgetText::from(text.as_str()).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        ui.available_width().max(60.0),
        egui::TextStyle::Body,
    );
    let reserved = size_at_least(
        minimum,
        egui::vec2(text_galley.size().x + 26.0, text_galley.size().y.max(18.0)),
    );

    let mut state = ctx.state.clone();

    let (_, _resp) = crate::widgets::base::widget_paint_egui(
        ui, node, ctx,
        reserved, egui::Sense::click(), true,
        |ui| {
            let r = ui.checkbox(&mut checked, text);
            if r.changed() {
                state.set_bool(&binding, checked);
            }
        },
    );
    ctx.state = state;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_checkbox() {
        let json = serde_json::json!({"type": "Checkbox", "binding": "gpu", "text": "GPU"});
        assert_eq!(attr_str(&json, "binding"), Some("gpu"));
    }
}
