// v1.0.1 (2026-12-03) radio_group.rs
// Группа переключателей: минимум 200×24, длинные подписи растягивают виджет (текст измеряется).
use crate::renderer::{attr_str, resolve_text, RenderCtx};
use crate::widgets::base::{minimum_size, size_at_least};

pub fn render(ui: &mut egui::Ui, node: &serde_json::Value, ctx: &mut RenderCtx) {
    let binding = match attr_str(node, "binding") {
        Some(key) => key.to_string(),
        None => return,
    };

    let direction = attr_str(node, "direction").unwrap_or("vertical");

    let mut selected = ctx.state.get_usize(&binding).unwrap_or(0usize);
    let options: Vec<(usize, String)> = match node.get("options").and_then(|v| v.as_array()) {
        Some(arr) => arr
            .iter()
            .filter_map(|opt| {
                let val = opt.get("value").and_then(|v| v.as_u64())? as usize;
                let label = opt
                    .get("text")
                    .and_then(|v| v.as_str())
                    .map(|t| resolve_text(t, ctx))
                    .unwrap_or_default();
                Some((val, label))
            })
            .collect(),
        None => return,
    };

    let mut max_text_width: f32 = 0.0;
    let mut line_height: f32 = 18.0;
    for (_, label) in &options {
        let galley = egui::WidgetText::from(label.as_str()).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            ui.available_width().max(60.0),
            egui::TextStyle::Body,
        );
        max_text_width = max_text_width.max(galley.size().x);
        line_height = line_height.max(galley.size().y);
    }

    let count = options.len().max(1) as f32;
    let content = if direction == "horizontal" {
        egui::vec2(max_text_width + 26.0, line_height)
    } else {
        egui::vec2(max_text_width + 26.0, line_height * count + 4.0 * (count - 1.0))
    };
    let minimum = minimum_size(node, ctx, "RadioGroup", egui::vec2(200.0, 24.0));
    let reserved = size_at_least(minimum, content);

    let (_, _) = crate::widgets::base::widget_paint_egui(
        ui, node, ctx,
        reserved, egui::Sense::hover(), true,
        |ui| {
            for (val, label) in &options {
                let is_current = selected == *val;
                if direction == "horizontal" {
                    if ui.selectable_label(is_current, label).clicked() {
                        selected = *val;
                    }
                } else {
                    if ui.radio_value(&mut selected, *val, label.as_str()).clicked() {
                        selected = *val;
                    }
                }
            }
        },
    );

    ctx.state.set_usize(&binding, selected);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_radio() {
        let json = serde_json::json!({
            "type": "RadioGroup",
            "binding": "theme",
            "options": [
                {"value": 0, "text": "Dark"},
                {"value": 1, "text": "Light"}
            ]
        });
        assert_eq!(attr_str(&json, "binding"), Some("theme"));
    }
}
