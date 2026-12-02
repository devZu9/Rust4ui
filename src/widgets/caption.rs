// v1.0.1 (2026-12-03) caption.rs
// Подпись измеряет текст (галли) и занимает реальную высоту — длинный текст переносится,
// а не обрезается фиксированными 200×(size+4).
use crate::renderer::{attr_bool, attr_f64, attr_str, resolve_text, RenderCtx};

pub fn render(ui: &mut egui::Ui, node: &serde_json::Value, ctx: &RenderCtx) {
    let text = attr_str(node, "text")
        .map(|t| resolve_text(t, ctx))
        .unwrap_or_default();

    let color_str = attr_str(node, "color");
    let color = color_str
        .and_then(crate::theme::parse_color_hex)
        .unwrap_or(egui::Color32::from_rgb(0x88, 0x88, 0x88));

    let size = attr_f64(node, "size").unwrap_or(11.0);
    let monospace = attr_bool(node, "monospace").unwrap_or(false);
    let wrap = attr_bool(node, "wrap").unwrap_or(true);

    let mut rich = egui::RichText::new(text).size(size as f32).color(color);
    if monospace {
        rich = rich.monospace();
    }

    let wrap_width = attr_f64(node, "width")
        .map(|w| w as f32)
        .unwrap_or_else(|| ui.available_width().max(60.0));
    let wrap_mode = if wrap {
        egui::TextWrapMode::Wrap
    } else {
        egui::TextWrapMode::Extend
    };

    let galley = egui::WidgetText::from(rich).into_galley(
        ui,
        Some(wrap_mode),
        wrap_width,
        egui::TextStyle::Body,
    );

    let out = crate::widgets::base::widget_paint_custom(
        ui,
        node,
        ctx,
        galley.size(),
        egui::Sense::hover(),
        true,
    );
    ui.painter().galley(out.inner_rect.left_top(), galley, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_caption() {
        let json = serde_json::json!({"type": "Caption", "text": "v1.0"});
        assert_eq!(attr_str(&json, "text"), Some("v1.0"));
    }
}
