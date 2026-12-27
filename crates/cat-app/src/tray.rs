mod manager;
use crate::config::AppConfig;
use cat_core::i18n::{Language, Locale, current_locale};
use cat_core::{CatCoat, DotMode, GlobalInput, tr_format};
use std::path::PathBuf;
use tracing::{info, warn};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu},
};

/// 启用「异色恶魔叮」皮肤时使用的专属 32×32 托盘图标
const SHINY_EMODING_SKIN_ID: &str = "shiny-emoding";
const SHINY_EMODING_TRAY_ICON: &[u8] =
    include_bytes!("../../../assets/shiny-emoding-icon.png");

/// 来自系统托盘菜单的控制指令
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrayCommand {
    ToggleCat,
    SetDotMode(DotMode),
    SetCoat(CatCoat),
    SetScale(f32),
    SetLanguage(Language),
    Preview(GlobalInput),
    ReloadConfig,
    Quit,
}

fn choice_by_id<T: Copy>(choices: &[(T, CheckMenuItem)], id: &MenuId) -> Option<T> {
    choices
        .iter()
        .find(|(_, item)| item.id() == id)
        .map(|(value, _)| *value)
}

fn check_active<T: PartialEq>(choices: &[(T, CheckMenuItem)], active: T) {
    for (value, item) in choices {
        item.set_checked(*value == active);
    }
}

struct ScaleChoices(Vec<(f32, CheckMenuItem)>);

impl ScaleChoices {
    fn new() -> Self {
        let items = [35, 50, 75, 100, 125, 150, 175, 200, 250, 300]
            .into_iter()
            .map(|percent| {
                let item = CheckMenuItem::new(format!("{percent}%"), true, false, None);
                (percent as f32 / 100.0, item)
            })
            .collect();
        Self(items)
    }

    fn select(&self, active: f32, locale: Locale) -> String {
        check_active(&self.0, active);
        let percent = (active * 10_000.).round() / 100.;
        format!("{} · {percent}%", locale.text("大小", "サイズ", "Size"))
    }
}

// Keep the native handles through language changes. Labels can be translated
// without detaching the menu or invalidating events queued under an old ID.
struct TrayItems {
    toggle_cat: MenuItem,
    loading: MenuItem,
    meow: MenuItem,
    reload: MenuItem,
    quit: MenuItem,
    coats: Vec<(CatCoat, CheckMenuItem)>,
    dots: Vec<(DotMode, CheckMenuItem)>,
    languages: Vec<(Language, CheckMenuItem)>,
    scales: ScaleChoices,
}

impl TrayItems {
    fn new(coat: CatCoat, dot: DotMode) -> Self {
        fn choices<T: PartialEq>(
            values: impl IntoIterator<Item = T>,
            active: T,
        ) -> Vec<(T, CheckMenuItem)> {
            values
                .into_iter()
                .map(|value| {
                    let item = CheckMenuItem::new("", true, value == active, None);
                    (value, item)
                })
                .collect()
        }
        let item = || MenuItem::new("", true, None);
        Self {
            toggle_cat: item(),
            loading: item(),
            meow: item(),
            reload: item(),
            quit: item(),
            coats: choices(CatCoat::ALL, coat),
            dots: choices([DotMode::Off, DotMode::Smart, DotMode::Always], dot),
            languages: choices(Language::ALL, Language::Auto),
            scales: ScaleChoices::new(),
        }
    }

    fn relabel(&self, language: Language, locale: Locale) {
        self.loading
            .set_text(locale.text("加载中", "読み込み中", "Loading"));
        self.meow
            .set_text(locale.text("喵叫（无声）", "鳴く（音声なし）", "Meow (Silent)"));
        self.reload.set_text(locale.text(
            "重新加载配置与皮肤",
            "設定とスキンを再読み込み",
            "Reload Settings and Skins",
        ));
        self.quit
            .set_text(locale.text("退出 CC", "CC を終了", "Quit CC"));

        for (coat, item) in &self.coats {
            item.set_text(coat.localized_name(locale));
        }
        for (mode, item) in &self.dots {
            item.set_text(mode.localized_name(locale));
        }
        for (choice, item) in &self.languages {
            item.set_text(choice.label(locale));
        }
        check_active(&self.languages, language);
    }

    fn set_visible(&self, visible: bool, l: Locale) {
        self.toggle_cat.set_text(if visible {
            l.text("隐藏桌宠", "キャラクターを隠す", "Hide Character")
        } else {
            l.text("显示桌宠", "キャラクターを表示", "Show Character")
        });
    }

    fn command(&self, id: &MenuId) -> Option<TrayCommand> {
        if id == self.toggle_cat.id() {
            Some(TrayCommand::ToggleCat)
        } else if id == self.loading.id() {
            Some(TrayCommand::Preview(GlobalInput::Loading(true)))
        } else if id == self.meow.id() {
            Some(TrayCommand::Preview(GlobalInput::Meow))
        } else if id == self.reload.id() {
            Some(TrayCommand::ReloadConfig)
        } else if id == self.quit.id() {
            Some(TrayCommand::Quit)
        } else {
            choice_by_id(&self.scales.0, id)
                .map(TrayCommand::SetScale)
                .or_else(|| choice_by_id(&self.coats, id).map(TrayCommand::SetCoat))
                .or_else(|| choice_by_id(&self.dots, id).map(TrayCommand::SetDotMode))
                .or_else(|| choice_by_id(&self.languages, id).map(TrayCommand::SetLanguage))
        }
    }
}

pub struct TrayController {
    tray: Option<TrayIcon>,
    manager: manager::Manager,
    items: TrayItems,
    scale_sub: Submenu,
    dot_sub: Submenu,
    language_sub: Submenu,
    visible: bool,
}

fn tooltip(locale: Locale) -> &'static str {
    locale.text(
        "Custom Cursor · 桌面伙伴",
        "Custom Cursor · デスクトップの相棒",
        "Custom Cursor · Desktop companion",
    )
}

impl TrayController {
    fn new(
        initial_coat: CatCoat,
        initial_dot_mode: DotMode,
        initial_scale: f32,
        config: &AppConfig,
    ) -> Self {
        let mut controller = Self {
            tray: None,
            manager: manager::Manager::new(),
            items: TrayItems::new(initial_coat, initial_dot_mode),
            scale_sub: Submenu::new("", true),
            dot_sub: Submenu::new("", true),
            language_sub: Submenu::new("", true),
            visible: config.display.show_cat,
        };
        controller.set_active_language(config.display.language, initial_scale);
        controller.sync_skin(config);
        controller
    }

    pub fn try_new(
        initial_coat: CatCoat,
        initial_dot_mode: DotMode,
        initial_scale: f32,
        config: &AppConfig,
    ) -> Self {
        let mut controller = Self::new(initial_coat, initial_dot_mode, initial_scale, config);
        let menu = controller.build_menu();
        let locale = current_locale();
        controller.tray = match active_tray_icon(initial_coat, config).and_then(|icon| {
            TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip(tooltip(locale))
                .with_icon(icon)
                .build()
                .map_err(|e| e.to_string())
        }) {
            Ok(icon) => {
                info!(
                    coat = initial_coat.id(),
                    "{}",
                    locale.text(
                        "系统托盘图标已创建",
                        "トレイアイコンを作成しました",
                        "Created tray icon"
                    )
                );
                Some(icon)
            }
            Err(err) => {
                warn!(%err, "{}", locale.text(
                    "系统托盘创建失败，应用将继续运行",
                    "トレイアイコンを作成できませんでした。アプリはそのまま動作します",
                    "Could not create the tray icon. The app will keep running.",
                ));
                None
            }
        };
        controller
    }

    fn build_menu(&self) -> Menu {
        let menu = self.manager.root.clone();
        for (_, item) in &self.items.scales.0 {
            let _ = self.scale_sub.append(item);
        }
        for (_, item) in &self.items.dots {
            let _ = self.dot_sub.append(item);
        }
        for (_, item) in &self.items.languages {
            let _ = self.language_sub.append(item);
        }
        let _ = self.manager.tools.append_items(&[
            &self.dot_sub,
            &self.language_sub,
            &PredefinedMenuItem::separator(),
            &self.manager.launch,
            &self.manager.updates,
            &PredefinedMenuItem::separator(),
            &self.items.reload,
            &self.manager.about,
        ]);
        let _ = menu.append_items(&[
            &self.items.toggle_cat,
            &self.manager.installed,
            &self.scale_sub,
            &self.manager.preview,
            &PredefinedMenuItem::separator(),
            &self.manager.market,
            &self.manager.tools,
            &PredefinedMenuItem::separator(),
            &self.items.quit,
        ]);
        menu
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        self.items.set_visible(visible, current_locale());
    }

    pub fn set_active_language(&self, language: Language, scale: f32) {
        let locale = current_locale();
        self.items.relabel(language, locale);
        self.items.set_visible(self.visible, locale);
        self.dot_sub
            .set_text(locale.text("定位圆点", "カーソルの目印", "Pointer Dot"));
        self.language_sub
            .set_text(locale.text("语言 / Language", "言語 / Language", "Language"));
        self.set_active_scale(scale);
        if let Some(tray) = &self.tray {
            let _ = tray.set_tooltip(Some(tooltip(locale)));
        }
    }

    // A read-only configuration still permits an in-memory switch.
    // Keep the active skin, export target and preview list in agreement.
    pub fn use_temporary_coat(&mut self, config: &mut AppConfig, active: CatCoat) {
        config.current = None;
        config.skin.active = format!("builtin:{}", active.id());
        config.skin.preset = active.id().to_owned();
        config.skin.sprite_png.clear();
        self.set_active_coat(active, config);
        self.sync_skin(config);
    }

    pub fn set_active_coat(&self, active: CatCoat, config: &AppConfig) {
        check_active(&self.items.coats, active);
        if let Some(tray) = &self.tray
            && let Ok(icon) = active_tray_icon(active, config)
        {
            let _ = tray.set_icon(Some(icon));
        }
    }

    pub fn set_active_dot_mode(&self, active: DotMode) {
        check_active(&self.items.dots, active);
    }

    pub fn set_active_scale(&self, active: f32) {
        self.scale_sub
            .set_text(self.items.scales.select(active, current_locale()));
    }

    pub fn sync_skin(&mut self, config: &AppConfig) {
        self.manager.refresh(config, &self.items);
    }

    pub fn poll_commands(
        &mut self,
        config: &AppConfig,
        path: &mut Option<PathBuf>,
        world: &mut cat_core::CatWorld,
    ) -> Vec<TrayCommand> {
        let mut commands = Vec::new();
        if let Some(command) = self.manager.poll(config, path) {
            commands.push(command);
        }
        for event in MenuEvent::receiver().try_iter() {
            if let Some(cmd) = self.items.command(&event.id) {
                if let TrayCommand::SetCoat(coat) = cmd {
                    match AppConfig::select(path, &format!("builtin:{}", coat.id())) {
                        Ok(()) => commands.push(TrayCommand::ReloadConfig),
                        Err(e) => {
                            self.manager.error(e);
                            commands.push(cmd);
                        }
                    }
                } else {
                    commands.push(cmd);
                }
            } else {
                match self.manager.handle(&event.id, config, path, world) {
                    Ok(Some(command)) => commands.push(command),
                    Ok(None) => {}
                    Err(e) => {
                        self.manager.error(e);
                        // Restore checkmarks after failed writes or activation.
                        self.manager.needs_refresh = true;
                    }
                }
            }
        }
        if self.manager.needs_refresh {
            self.sync_skin(config);
        }
        commands
    }
}

/// Use the application mark by default, with coat-specific icons for alternate cats.
fn build_cat_tray_icon(coat: CatCoat) -> Result<Icon, String> {
    Icon::from_rgba(tray_pixels(coat), 32, 32).map_err(|e| {
        tr_format!(
            "构造托盘图标失败：{e}",
            "トレイアイコンを作成できませんでした（{e}）",
            "Could not create tray icon ({e})",
        )
    })
}

/// 异色恶魔叮皮肤激活时切换为对应的专属图标，其余皮肤沿用毛色图标。
fn active_tray_icon(coat: CatCoat, config: &AppConfig) -> Result<Icon, String> {
    if config
        .current
        .as_ref()
        .is_some_and(|skin| skin.meta.id == SHINY_EMODING_SKIN_ID)
    {
        let icon = image::load_from_memory(SHINY_EMODING_TRAY_ICON)
            .map_err(|e| e.to_string())?
            .into_rgba8();
        return Icon::from_rgba(icon.as_raw().to_vec(), icon.width(), icon.height())
            .map_err(|e| e.to_string());
    }
    build_cat_tray_icon(coat)
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn app_icon_pixels() -> Vec<u8> {
    tray_pixels(CatCoat::Black)
}

fn tray_pixels(coat: CatCoat) -> Vec<u8> {
    const W: u32 = 32;
    const H: u32 = 32;
    let mut rgba = vec![0u8; (W * H * 4) as usize];

    let mut plot = |gx: i32, gy: i32, color: [u8; 4]| {
        if !(0..16).contains(&gx) || !(0..16).contains(&gy) {
            return;
        }
        for dy in 0..2 {
            for dx in 0..2 {
                let x = (gx * 2 + dx) as u32;
                let y = (gy * 2 + dy) as u32;
                let off = ((y * W + x) * 4) as usize;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    };

    let border = [246, 246, 243, 255];
    let (fur, ear_in, eye_l, eye_r, nose) = match coat {
        CatCoat::MaineCoon | CatCoat::Black => (
            [18, 20, 24, 255],
            [76, 54, 64, 255],
            [234, 183, 60, 255],
            [234, 183, 60, 255],
            [92, 68, 76, 255],
        ),
        CatCoat::Orange => (
            [238, 142, 53, 255],
            [244, 165, 156, 255],
            [29, 13, 4, 255],
            [29, 13, 4, 255],
            [214, 102, 86, 255],
        ),
        CatCoat::Tuxedo => (
            [24, 27, 34, 255],
            [234, 156, 174, 255],
            [154, 226, 98, 255],
            [154, 226, 98, 255],
            [236, 142, 160, 255],
        ),
        CatCoat::Calico => (
            [252, 247, 238, 255],
            [236, 139, 50, 255],
            [30, 20, 10, 255],
            [30, 20, 10, 255],
            [236, 140, 154, 255],
        ),
        CatCoat::Siamese => (
            [243, 231, 211, 255],
            [74, 52, 40, 255],
            [102, 194, 255, 255],
            [102, 194, 255, 255],
            [74, 52, 40, 255],
        ),
        CatCoat::White => (
            [250, 249, 246, 255],
            [247, 168, 184, 255],
            [98, 184, 255, 255],
            [240, 182, 58, 255],
            [245, 154, 176, 255],
        ),
    };

    for y in 4..=13 {
        for x in 2..=13 {
            let edge = x == 2 || x == 13 || y == 13 || (y == 4 && (5..=10).contains(&x));
            plot(x, y, if edge { border } else { fur });
        }
    }
    for &(ex, inner_x) in &[(3, 4), (11, 11)] {
        plot(ex, 2, border);
        plot(ex + 1, 2, border);
        plot(ex - 1, 3, border);
        plot(ex + 2, 3, border);
        plot(ex, 3, fur);
        plot(inner_x, 4, ear_in);
    }
    plot(5, 8, eye_l);
    plot(10, 8, eye_r);
    plot(7, 10, nose);
    plot(8, 10, nose);

    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    // AppKit requires the main thread for NSMenu creation. The standard
    // Rust test runner creates a worker thread for each test.
    #[cfg(not(target_os = "macos"))]
    fn menus(config: &AppConfig) -> (TrayController, Menu) {
        let c = TrayController::new(
            config.resolved_coat(),
            config.resolved_dot_mode(),
            config.cat.scale,
            config,
        );
        let root = c.build_menu();
        (c, root)
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn only_common_actions_live_at_the_root() {
        let (c, root) = menus(&AppConfig::default());
        assert_eq!(root.items().len(), 9, "seven commands and two dividers");
        let ids = root
            .items()
            .iter()
            .map(|row| row.id().clone())
            .collect::<Vec<_>>();
        assert_eq!(ids[0], *c.items.toggle_cat.id());
        assert_eq!(ids[1], *c.manager.installed.id());
        assert_eq!(ids[2], *c.scale_sub.id());
        assert_eq!(ids[3], *c.manager.preview.id());
        assert_eq!(ids[5], *c.manager.market.id());
        assert_eq!(ids[6], *c.manager.tools.id());
        assert_eq!(ids[8], *c.items.quit.id());
        for id in [
            c.language_sub.id(),
            c.dot_sub.id(),
            c.items.reload.id(),
            c.manager.about.id(),
        ] {
            assert!(c.manager.tools.items().iter().any(|row| row.id() == id));
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn skin_previews_are_one_level_deep_and_survive_refresh() {
        let skin = crate::skins::Skin::read(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/galleon-cel"),
        )
        .unwrap();
        let mut config = AppConfig {
            current: Some(skin),
            ..Default::default()
        };
        let (mut c, _root) = menus(&config);
        for _ in 0..2 {
            c.sync_skin(&config);
            let rows = c.manager.preview.items();
            let previews = &config.current.as_ref().unwrap().meta.previews;
            assert_eq!(rows.len(), previews.len() + 3); // divider, Loading, Meow
            for (row, preview) in rows.iter().zip(previews) {
                assert_eq!(row.as_menuitem().unwrap().text(), preview.name());
            }
            assert!(!c.items.coats.iter().any(|(_, item)| item.is_checked()));
        }
        config.current = None;
        c.sync_skin(&config);
        assert_eq!(c.manager.preview.items().len(), 2);
        assert_eq!(
            c.items
                .coats
                .iter()
                .filter(|(_, item)| item.is_checked())
                .count(),
            1
        );
    }

    #[test]
    fn preset_sizes_are_visible_without_opening_a_submenu() {
        let sizes = ScaleChoices::new();
        for locale in [Locale::Zh, Locale::Ja, Locale::En] {
            assert!(sizes.select(0.5, locale).contains("50%"));
            assert_eq!(
                sizes.0.iter().filter(|(_, item)| item.is_checked()).count(),
                1
            );
        }
    }

    #[test]
    fn toggle_shows_the_action_available_in_each_language() {
        let items = TrayItems::new(CatCoat::Black, DotMode::Off);
        for (locale, hide, show) in [
            (Locale::Zh, "隐藏桌宠", "显示桌宠"),
            (Locale::Ja, "キャラクターを隠す", "キャラクターを表示"),
            (Locale::En, "Hide Character", "Show Character"),
        ] {
            items.set_visible(true, locale);
            assert_eq!(items.toggle_cat.text(), hide);
            items.set_visible(false, locale);
            assert_eq!(items.toggle_cat.text(), show);
        }
    }

    #[test]
    fn changing_language_localizes_custom_size_and_preserves_precision() {
        let sizes = ScaleChoices::new();
        assert_eq!(sizes.select(1.375, Locale::Ja), "サイズ · 137.5%");
        assert_eq!(sizes.select(1.375, Locale::En), "Size · 137.5%");
        assert_eq!(sizes.select(1.375, Locale::Zh), "大小 · 137.5%");
    }

    #[test]
    fn relabeling_keeps_commands_and_checked_values() {
        let items = TrayItems::new(CatCoat::MaineCoon, DotMode::Smart);
        items.scales.select(1.25, Locale::Zh);
        let mut commands = vec![
            (items.toggle_cat.id().clone(), TrayCommand::ToggleCat),
            (
                items.loading.id().clone(),
                TrayCommand::Preview(GlobalInput::Loading(true)),
            ),
            (
                items.meow.id().clone(),
                TrayCommand::Preview(GlobalInput::Meow),
            ),
            (items.reload.id().clone(), TrayCommand::ReloadConfig),
            (items.quit.id().clone(), TrayCommand::Quit),
        ];
        for (coat, item) in &items.coats {
            commands.push((item.id().clone(), TrayCommand::SetCoat(*coat)));
        }
        for (mode, item) in &items.dots {
            commands.push((item.id().clone(), TrayCommand::SetDotMode(*mode)));
        }
        for (language, item) in &items.languages {
            commands.push((item.id().clone(), TrayCommand::SetLanguage(*language)));
        }
        for (value, item) in &items.scales.0 {
            commands.push((item.id().clone(), TrayCommand::SetScale(*value)));
        }
        for (choice, locale, system, quit) in [
            (Language::Zh, Locale::Zh, "跟随系统", "退出 CC"),
            (Language::En, Locale::En, "Use System Language", "Quit CC"),
            (Language::Ja, Locale::Ja, "システム設定に従う", "CC を終了"),
            (Language::Auto, Locale::En, "Use System Language", "Quit CC"),
        ] {
            items.relabel(choice, locale);
            assert_eq!(items.quit.text(), quit);
            let languages: Vec<_> = items
                .languages
                .iter()
                .map(|(_, item)| item.text())
                .collect();
            assert_eq!(languages, [system, "简体中文", "日本語", "English"]);
            for (language, item) in &items.languages {
                assert_eq!(item.is_checked(), *language == choice);
            }
            for (coat, item) in &items.coats {
                assert_eq!(item.text(), coat.localized_name(locale));
                assert_eq!(item.is_checked(), *coat == CatCoat::MaineCoon);
            }
            for (mode, item) in &items.dots {
                assert_eq!(item.text(), mode.localized_name(locale));
                assert_eq!(item.is_checked(), *mode == DotMode::Smart);
            }
            for (scale, item) in &items.scales.0 {
                assert_eq!(item.is_checked(), *scale == 1.25);
            }
            for (id, command) in &commands {
                assert_eq!(items.command(id), Some(*command));
            }
        }
    }

    #[test]
    fn brand_is_the_original_black_tray_cat() {
        for language in [Locale::Zh, Locale::En, Locale::Ja] {
            assert!(tooltip(language).starts_with("Custom Cursor"));
        }
        let cat = tray_pixels(CatCoat::Black);
        assert_eq!(cat.len(), 32 * 32 * 4);
        assert_eq!(&cat[0..4], &[0, 0, 0, 0]);
        assert_eq!(app_icon_pixels(), cat);
        assert_eq!(tray_pixels(CatCoat::MaineCoon), cat);
        for data in [
            include_bytes!("../../../assets/custom-cursor.png").as_slice(),
            include_bytes!("../../../pages/mark.png").as_slice(),
            include_bytes!("../../../workshop/site/icon.png").as_slice(),
        ] {
            let icon = image::load_from_memory(data).unwrap().into_rgba8();
            assert_eq!(icon.dimensions(), (32, 32));
            assert_eq!(icon.as_raw(), &cat);
        }
    }

    #[test]
    fn shiny_emoding_uses_its_own_tray_icon() {
        let default = AppConfig::default();
        assert!(active_tray_icon(CatCoat::MaineCoon, &default).is_ok());
        let skin = crate::skins::Skin::read(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/shiny-emoding"),
        )
        .unwrap();
        assert_eq!(skin.meta.id, SHINY_EMODING_SKIN_ID);
        skin.design().unwrap();
        let mut config = AppConfig::default();
        config.current = Some(skin);
        let icon = image::load_from_memory(SHINY_EMODING_TRAY_ICON)
            .unwrap()
            .into_rgba8();
        assert_eq!(icon.dimensions(), (32, 32));
        assert_ne!(icon.as_raw().as_slice(), tray_pixels(CatCoat::MaineCoon));
        assert!(active_tray_icon(CatCoat::MaineCoon, &config).is_ok());
    }

    #[test]
    fn selecting_each_coat_shows_one_checked_item_and_its_icon() {
        let mut icons = std::collections::HashSet::new();
        let menu = TrayItems::new(CatCoat::Black, DotMode::Off);
        menu.relabel(Language::Zh, Locale::Zh);
        let items = menu.coats;
        assert_eq!(items.len(), 7);
        for active in CatCoat::ALL {
            let (_, item) = items
                .iter()
                .find(|(_, item)| item.text() == active.display_name())
                .unwrap();
            let choice = choice_by_id(&items, item.id()).unwrap();
            assert_eq!(choice, active);
            check_active(&items, choice);
            let checked: Vec<_> = items.iter().filter(|(_, item)| item.is_checked()).collect();
            assert_eq!(checked.len(), 1);
            assert_eq!(checked[0].0, active);
            assert_eq!(checked[0].1.text(), active.display_name());
            assert!(build_cat_tray_icon(active).is_ok());
            if active != CatCoat::MaineCoon {
                assert!(
                    icons.insert(tray_pixels(active)),
                    "duplicate icon: {active:?}"
                );
            }
        }
    }

    #[test]
    fn size_choices_send_the_advertised_factor_and_show_custom_values() {
        let sizes = ScaleChoices::new();
        for (label, factor) in [
            ("50%", 0.5),
            ("75%", 0.75),
            ("100%", 1.0),
            ("125%", 1.25),
            ("150%", 1.5),
            ("200%", 2.0),
        ] {
            let (_, item) = sizes.0.iter().find(|(_, i)| i.text() == label).unwrap();
            assert_eq!(choice_by_id(&sizes.0, item.id()), Some(factor));
            sizes.select(factor, Locale::Zh);
            assert!(item.is_checked());
            assert_eq!(sizes.0.iter().filter(|(_, i)| i.is_checked()).count(), 1);
        }
        assert!(sizes.select(1.375, Locale::Zh).contains("137.5%"));
        assert!(!sizes.0.iter().any(|(_, i)| i.is_checked()));
        assert!(!sizes.select(1.0, Locale::Zh).contains("137.5%"));
    }
}
