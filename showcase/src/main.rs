// v1.0.0 (2026-12-03) main.rs
// Витрина возможностей Rust4ui: живые страницы из JSON, единая тема, без пересборки на каждую правку.
use rust4ui::{
    render_node, strip_json_comments, substitute_vars, IconRegistry, LocaleRegistry, RefResolver,
    RenderCtx, StateRegistry, Theme,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct ShowcaseApp {
    ctx: RenderCtx,
    tree: serde_json::Value,
}

fn load_theme(showcase_dir: &Path) -> Theme {
    let mut theme = Theme::default();
    let path = showcase_dir.join("theme.json");
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => {
            log::error!("Не удалось прочитать {}: {e}", path.display());
            return theme;
        }
    };
    let parsed: serde_json::Value = match serde_json::from_str(&strip_json_comments(&content)) {
        Ok(v) => v,
        Err(e) => {
            log::error!("theme.json невалидный JSON: {e}");
            return theme;
        }
    };
    let Some(obj) = parsed.as_object() else { return theme };

    if let Some(vars) = obj.get("vars").and_then(|v| v.as_object()) {
        for (key, val) in vars {
            theme.vars.insert(key.clone(), val.clone());
        }
    }
    let resolved_vars = theme.vars.clone();
    for val in theme.vars.values_mut() {
        substitute_vars(val, &resolved_vars);
    }
    for (section, attrs) in obj {
        if section == "vars" {
            continue;
        }
        let mut resolved = attrs.clone();
        substitute_vars(&mut resolved, &theme.vars);
        theme.widget.insert(section.clone(), resolved);
    }
    log::info!("Тема витрины загружена ({} секций)", obj.len());
    theme
}

fn load_ui(showcase_dir: &Path, theme: &Theme) -> serde_json::Value {
    let ui_dir = showcase_dir.join("ui");
    let path = ui_dir.join("app.json");
    let content = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("Не удалось прочитать {}: {e}", path.display());
    });
    let root: serde_json::Value =
        serde_json::from_str(&strip_json_comments(&content)).expect("app.json невалидный JSON");
    let mut resolver = RefResolver::new();
    let mut resolved = resolver
        .resolve(&root, &ui_dir)
        .expect("Ошибка резолвинга $ref в showcase/ui");
    substitute_vars(&mut resolved, &theme.vars);
    resolved
}

fn default_state() -> StateRegistry {
    let mut state = StateRegistry::new();
    state.set_string("active_page", "overview".into());
    state.set_string("name", String::new());
    state.set_string("description", String::new());
    state.set_string("password", String::new());
    state.set_string("accent", "#6EA8FE".into());
    state.set_string("status_text", "Готово к работе".into());
    state.set_f64("volume", 60.0);
    state.set_f64("font_size", 14.0);
    state.set_bool("use_gpu", true);
    state.set_bool("auto_start", false);
    state.set_usize("density", 1);
    state.set_usize("selected_device", 0);
    state.set_vec_string(
        "device_list",
        vec![
            "Микрофон (Realtek)".into(),
            "Микрофон (USB)".into(),
            "Линейный вход".into(),
        ],
    );
    state
}

fn register_actions(ctx: &mut RenderCtx) {
    ctx.actions.register("click", |c| {
        let target = c.target.clone();
        c.state
            .set_string("status_text", format!("Нажата кнопка: {target}"));
    });
    ctx.actions.register("greeting", |c| {
        let name = c.state.get_string("name").unwrap_or("").to_string();
        let who = if name.is_empty() { "Друг".to_string() } else { name };
        c.state.set_string("status_text", format!("Привет, {who}!"));
    });
    ctx.actions.register("apply", |c| {
        c.state.set_string("status_text", "Настройки применены".into());
    });
    ctx.actions.register("reset", |c| {
        c.state.set_f64("volume", 60.0);
        c.state.set_f64("font_size", 14.0);
        c.state.set_string("description", String::new());
        c.state.set_string("status_text", "Настройки сброшены".into());
    });
}

impl ShowcaseApp {
    fn new(root: &Path) -> Self {
        let showcase_dir = root.join("showcase");
        let theme = load_theme(&showcase_dir);

        let mut locale = LocaleRegistry::new("ru");
        locale
            .load_file("ru", &root.join("locales").join("ru.json"))
            .expect("Не удалось загрузить locales/ru.json");
        locale
            .load_file("en", &root.join("locales").join("en.json"))
            .expect("Не удалось загрузить locales/en.json");

        let mut ctx = RenderCtx {
            theme,
            state: default_state(),
            actions: rust4ui::ActionRegistry::new(),
            locale,
            icons: IconRegistry::new(),
            inherited: std::collections::HashMap::new(),
            pending_borders: Vec::new(),
            open_popup_id: None,
        };
        register_actions(&mut ctx);

        let tree = load_ui(&showcase_dir, &ctx.theme);
        Self { ctx, tree }
    }
}

fn load_phosphor_font(egui_ctx: &egui::Context, root: &Path) {
    let path = root.join("icons").join("phosphor.ttf");
    match std::fs::read(&path) {
        Ok(data) => {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("phosphor".into(), Arc::new(egui::FontData::from_owned(data)));
            if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                proportional.push("phosphor".into());
            }
            egui_ctx.set_fonts(fonts);
        }
        Err(e) => log::warn!("Phosphor-шрифт не найден ({}): {e}", path.display()),
    }
}

impl eframe::App for ShowcaseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ctx.theme.apply_to_egui(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            render_node(ui, &self.tree, &mut self.ctx);
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
}

fn main() -> eframe::Result<()> {
    rust4ui::logger::init_logger();
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("showcase должен лежать внутри корня проекта")
        .to_path_buf();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rust4ui — витрина возможностей")
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Rust4ui — витрина",
        options,
        Box::new(move |cc| {
            load_phosphor_font(&cc.egui_ctx, &root);
            log::info!("Витрина запущена, корень: {}", root.display());
            Ok(Box::new(ShowcaseApp::new(&root)))
        }),
    )
}
