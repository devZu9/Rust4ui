// v1.0.2 (2026-12-03) label.rs
// Метка измеряет текст (галли). Размер = максимум(минимум, содержимое):
// минимум берётся из width/height узла или темы, без него — по содержимому.
use crate::renderer::{attr_bool, attr_f64, attr_str, resolve_text, RenderCtx};
use crate::widgets::base::{minimum_size, size_at_least};

pub fn render(ui: &mut egui::Ui, node: &serde_json::Value, ctx: &RenderCtx) {
    let raw_text = attr_str(node, "text").unwrap_or("");
    let icon_name = attr_str(node, "icon");
    let text = if let Some(icon) = icon_name.and_then(|n| ctx.icons.resolve(n)) {
        format!("{} {}", icon, resolve_text(raw_text, ctx))
    } else {
        resolve_text(raw_text, ctx)
    };

    let size = attr_f64(node, "size").unwrap_or(13.0);
    let bold = attr_bool(node, "bold").unwrap_or(false);
    let italic = attr_bool(node, "italic").unwrap_or(false);
    let monospace = attr_bool(node, "monospace").unwrap_or(false);
    let wrap = attr_bool(node, "wrap").unwrap_or(true);

    let color_str = attr_str(node, "color");
    let color = color_str
        .and_then(crate::theme::parse_color_hex)
        .unwrap_or(egui::Color32::from_rgb(0xCC, 0xCC, 0xCC));

    let mut rich = egui::RichText::new(text).size(size as f32).color(color);
    if bold {
        rich = rich.strong();
    }
    if italic {
        rich = rich.italics();
    }
    if monospace {
        rich = rich.monospace();
    }

    let minimum = minimum_size(node, ctx, "Label", egui::Vec2::ZERO);
    let wrap_width = if minimum.x > 0.0 {
        minimum.x
    } else {
        ui.available_width().max(60.0)
    };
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
    let reserved = size_at_least(minimum, galley.size());

    let out = crate::widgets::base::widget_paint_custom(
        ui,
        node,
        ctx,
        reserved,
        egui::Sense::hover(),
        true,
    );

    ui.painter().galley(out.inner_rect.left_top(), galley, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_label() {
        let json = serde_json::json!({"type": "Label", "text": "Hello"});
        assert_eq!(attr_str(&json, "text"), Some("Hello"));
        assert_eq!(attr_f64(&json, "size"), None);
        assert!(!attr_bool(&json, "bold").unwrap_or(false));
    }
}
