// v1.0.1 (2026-12-03) hyperlink.rs
// Ссылка измеряет текст (галли) и занимает реальную ширину/высоту — длинный URL или подпись
// не обрезаются фиксированными 200×20.
use crate::renderer::{attr_str, resolve_text, RenderCtx};

pub fn render(ui: &mut egui::Ui, node: &serde_json::Value, ctx: &RenderCtx) {
    let url = attr_str(node, "url").unwrap_or("");
    let text = attr_str(node, "text")
        .map(|t| resolve_text(t, ctx))
        .unwrap_or_else(|| url.to_string());

    let tooltip = attr_str(node, "tooltip").map(|t| resolve_text(t, ctx));

    let measured = egui::WidgetText::from(text.as_str()).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        ui.available_width().max(60.0),
        egui::TextStyle::Body,
    );
    let size = measured.size();

    let (_, _resp) = crate::widgets::base::widget_paint_egui(
        ui,
        node,
        ctx,
        egui::vec2(size.x + 2.0, size.y + 2.0),
        egui::Sense::click(),
        true,
        |ui| {
            let r = ui.hyperlink_to(text, url);
            if let Some(tip) = &tooltip {
                if !tip.is_empty() {
                    r.on_hover_text(tip.as_str());
                }
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_hyperlink() {
        let json = serde_json::json!({
            "type": "Hyperlink",
            "url": "https://github.com",
            "text": "GitHub"
        });
        assert_eq!(attr_str(&json, "url"), Some("https://github.com"));
    }
}
