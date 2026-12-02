// v1.0.1 (2026-12-03) spinner.rs
// Индикатор загрузки: минимум 200×24, длинная подпись растягивает виджет (текст измеряется).
use crate::renderer::{attr_str, resolve_text, RenderCtx};
use crate::widgets::base::{minimum_size, size_at_least};

pub fn render(ui: &mut egui::Ui, node: &serde_json::Value, ctx: &RenderCtx) {
    let text = attr_str(node, "text")
        .map(|t| resolve_text(t, ctx))
        .unwrap_or_default();

    let text_galley = if text.is_empty() {
        None
    } else {
        Some(egui::WidgetText::from(text.as_str()).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            ui.available_width().max(60.0),
            egui::TextStyle::Body,
        ))
    };

    let content = match &text_galley {
        Some(galley) => egui::vec2(18.0 + 8.0 + galley.size().x, galley.size().y.max(18.0)),
        None => egui::vec2(18.0, 18.0),
    };
    let minimum = minimum_size(node, ctx, "Spinner", egui::vec2(200.0, 24.0));
    let reserved = size_at_least(minimum, content);

    let (_, _) = crate::widgets::base::widget_paint_egui(
        ui, node, ctx,
        reserved, egui::Sense::hover(), true,
        |ui| {
            ui.horizontal(|ui| {
                ui.spinner();
                if !text.is_empty() {
                    ui.add_space(8.0);
                    ui.label(&text);
                }
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_spinner() {
        let json = serde_json::json!({"type": "Spinner", "size": 24});
        assert_eq!(crate::renderer::attr_f64(&json, "size"), Some(24.0));
    }
}
