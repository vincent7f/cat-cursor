//! Keep networking and package validation off the overlay's event loop.
use super::*;
use crate::{
    config::AppConfig,
    desktop,
    skins::{self, Result},
    update, workshop,
};
use cat_core::CatWorld;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
struct Preferences {
    auto_update: bool,
    skin_updates: bool,
}

enum Done {
    Status(String),
    Catalog(Vec<workshop::Entry>),
    Library(String),
    Switched(String),
    Code(String),
}

#[derive(Clone)]
enum Action {
    Local(String),
    Preview(usize),
    Download(usize),
    Folder,
    Import,
    Export,
    Login,
    Logout,
    Publish(String),
    Web,
    Browse,
    UpdateSkins,
    UpdateApp,
    About,
}

// Only pending operations and recent results need space in the root menu.
#[derive(Default)]
enum Notice {
    #[default]
    Hidden,
    Pending,
    Until(Instant),
}

pub struct Manager {
    pub root: Menu,
    pub needs_refresh: bool,
    pub market: Submenu,
    pub tools: Submenu,
    pub installed: Submenu,
    pub preview: Submenu,
    files: Submenu,
    pub updates: Submenu,
    pub about: MenuItem,
    status: MenuItem,
    notice: Notice,
    pub launch: CheckMenuItem,
    automatic: CheckMenuItem,
    automatic_skins: CheckMenuItem,
    actions: Vec<(MenuId, Action)>,
    catalog: Vec<workshop::Entry>,
    background: Vec<MenuItem>,
    job: Option<Receiver<Result<Done>>>,
    next_check: Instant,
    prefs: Preferences,
    approval: Option<String>,
}

fn skin_title(config: &AppConfig, l: Locale) -> String {
    let name = if let Some(s) = &config.current {
        &s.meta.name
    } else if !config.skin.sprite_png.trim().is_empty() {
        l.text("自定义", "カスタム", "Custom")
    } else {
        config.resolved_coat().localized_name(l)
    };
    let prefix = l.text("皮肤", "スキン", "Skin");
    if name.chars().count() > 24 {
        format!("{prefix} · {}…", name.chars().take(23).collect::<String>())
    } else {
        format!("{prefix} · {name}")
    }
}

fn common_previews<'a>(
    previews: &[skins::Preview],
    items: &'a TrayItems,
) -> impl Iterator<Item = &'a MenuItem> {
    [
        (skins::Action::Loading, &items.loading),
        (skins::Action::Meow, &items.meow),
    ]
    .into_iter()
    .filter_map(move |(event, item)| {
        let named = previews
            .iter()
            .any(|p| matches!(p, skins::Preview::Event { event: e, .. } if *e == event));
        (!named).then_some(item)
    })
}

impl Manager {
    pub fn new() -> Self {
        let submenu = || Submenu::new("", true);
        let check = || CheckMenuItem::new("", true, false, None);
        let prefs = skins::home()
            .ok()
            .and_then(|home| fs::read(home.join("preferences.json")).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            root: Menu::new(),
            needs_refresh: false,
            market: submenu(),
            tools: submenu(),
            installed: submenu(),
            preview: submenu(),
            files: submenu(),
            updates: submenu(),
            about: MenuItem::new("", true, None),
            status: MenuItem::new("", false, None),
            notice: Notice::Hidden,
            launch: check(),
            automatic: check(),
            automatic_skins: check(),
            actions: vec![],
            catalog: vec![],
            background: vec![],
            job: None,
            next_check: Instant::now(),
            prefs,
            approval: None,
        }
    }

    pub fn refresh(&mut self, config: &AppConfig, items: &TrayItems) {
        self.needs_refresh = false;
        let l = current_locale();
        self.actions.clear();
        self.background.clear();
        for menu in [
            &self.market,
            &self.updates,
            &self.installed,
            &self.preview,
            &self.files,
        ] {
            for index in (0..menu.items().len()).rev() {
                menu.remove_at(index);
            }
        }
        self.actions.push((self.about.id().clone(), Action::About));
        self.about.set_text(format!(
            "{} {} ↗",
            l.text("关于 CC", "CC について", "About CC"),
            env!("CARGO_PKG_VERSION")
        ));
        self.tools.set_text(l.text("设置", "設定", "Settings"));
        self.launch
            .set_text(l.text("登录时启动", "ログイン時に起動", "Start at Login"));
        self.launch.set_checked(desktop::login_enabled());
        self.updates
            .set_text(l.text("更新", "アップデート", "Updates"));
        self.automatic
            .set_text(l.text("自动更新 CC", "CC を自動更新", "Update CC Automatically"));
        self.automatic.set_checked(self.prefs.auto_update);
        self.automatic_skins.set_text(l.text(
            "自动更新工坊皮肤",
            "ワークショップのスキンを自動更新",
            "Update Workshop Skins Automatically",
        ));
        self.automatic_skins.set_checked(self.prefs.skin_updates);
        let _ = self.updates.append_items(&[
            &self.automatic,
            &self.automatic_skins,
            &PredefinedMenuItem::separator(),
        ]);
        let home = skins::home().ok();
        let installed = home.as_deref().map(skins::list).unwrap_or_default();
        let user = home.as_deref().and_then(workshop::username);
        self.skin_choices(config, items, &installed, l);
        self.previews(config, items, l);
        let updates = self.updates.clone();
        self.add(
            &updates,
            l.text(
                "检查并安装 CC 更新",
                "CC の更新を確認してインストール",
                "Check and Install CC Update",
            ),
            Action::UpdateApp,
        );
        self.add(
            &updates,
            l.text(
                "更新已安装的工坊皮肤",
                "インストール済みスキンを更新",
                "Update Installed Workshop Skins",
            ),
            Action::UpdateSkins,
        );
        self.workshop(config, user, &installed, l);
    }

    fn add(&mut self, menu: &Submenu, title: &str, action: Action) {
        let item = MenuItem::new(title, true, None);
        if matches!(
            action,
            Action::Download(_)
                | Action::Browse
                | Action::Import
                | Action::Export
                | Action::Login
                | Action::Publish(_)
                | Action::UpdateSkins
                | Action::UpdateApp
        ) {
            item.set_enabled(self.job.is_none());
            self.background.push(item.clone());
        }
        self.actions.push((item.id().clone(), action));
        let _ = menu.append(&item);
    }

    fn skin_choices(
        &mut self,
        config: &AppConfig,
        items: &TrayItems,
        installed: &BTreeMap<String, skins::Skin>,
        l: Locale,
    ) {
        let current = config.current.as_ref();
        let menu = self.installed.clone();
        menu.set_text(skin_title(config, l));
        // [skin].manifest 指向的皮肤不一定安装在皮肤库里。即使当前选了
        // 其它桌宠，也把它作为可点击条目列出，保证随时能切回来。
        let configured = config
            .current
            .as_ref()
            .or(config.configured.as_ref())
            .filter(|s| !installed.values().any(|local| local.dir == s.dir));
        // Names are author supplied. Keep the usual list short and only
        // qualify ambiguous names, including collisions with built-in coats.
        let mut names = BTreeMap::new();
        for name in installed
            .values()
            .map(|s| s.meta.name.as_str())
            .chain(configured.map(|s| s.meta.name.as_str()))
            .chain(items.coats.iter().map(|(coat, _)| coat.localized_name(l)))
        {
            *names.entry(name).or_insert(0usize) += 1;
        }
        if let Some(s) = configured {
            let name = &s.meta.name;
            let title = if names[name.as_str()] > 1 {
                format!("{name} · {}", s.meta.id)
            } else {
                name.clone()
            };
            let checked = current.is_some_and(|c| c.dir == s.dir);
            let item = CheckMenuItem::new(title, true, checked, None);
            // 清空 active 让重载后重新采用 manifest 中的皮肤。
            self.actions
                .push((item.id().clone(), Action::Local(String::new())));
            let _ = menu.append(&item);
        }
        for (id, s) in installed {
            let checked = current.is_some_and(|c| c.dir == s.dir);
            let name = &s.meta.name;
            let title = if names[name.as_str()] > 1 {
                format!("{name} · {id}")
            } else {
                name.clone()
            };
            let item = CheckMenuItem::new(title, true, checked, None);
            self.actions
                .push((item.id().clone(), Action::Local(id.clone())));
            let _ = menu.append(&item);
        }
        if !installed.is_empty() || current.is_some() || configured.is_some() {
            let _ = menu.append(&PredefinedMenuItem::separator());
        }
        let builtin = current.is_none() && config.skin.sprite_png.trim().is_empty();
        for (coat, item) in &items.coats {
            item.set_checked(builtin && *coat == config.resolved_coat());
            let _ = menu.append(item);
        }
        let _ = menu.append(&PredefinedMenuItem::separator());
        let files = self.files.clone();
        files.set_text(l.text(
            "导入与导出",
            "インポートとエクスポート",
            "Import and Export",
        ));
        self.add(
            &files,
            l.text(
                "打开导入文件夹",
                "取り込みフォルダを開く",
                "Open Import Folder",
            ),
            Action::Folder,
        );
        self.add(
            &files,
            l.text(
                "安装文件夹中的皮肤",
                "フォルダからインストール",
                "Install Skins from Folder",
            ),
            Action::Import,
        );
        if let Some(s) = current {
            let _ = files.append(&PredefinedMenuItem::separator());
            let mode = match s.meta.mode {
                skins::Mode::Cel => "3D",
                skins::Mode::Sprite => "2D",
            };
            let _ = files.append(&MenuItem::new(
                format!("{mode} · v{}", s.meta.version),
                false,
                None,
            ));
            self.add(
                &files,
                l.text(
                    "导出当前皮肤",
                    "現在のスキンを書き出す",
                    "Export Current Skin",
                ),
                Action::Export,
            );
        }
        let _ = menu.append(&files);
        // 配置里有可解析的 manifest 时，上面已经用皮肤名列出了切回入口；
        // 只有拿不到名字（manifest 为空或损坏）时才退回通用恢复项。
        if !config.skin.active.is_empty() && configured.is_none() {
            self.add(
                &menu,
                l.text(
                    "恢复配置文件中的皮肤",
                    "設定ファイルのスキンに戻す",
                    "Use Configured Skin",
                ),
                Action::Local(String::new()),
            );
        }
    }

    fn previews(&mut self, config: &AppConfig, items: &TrayItems, l: Locale) {
        let menu = self.preview.clone();
        menu.set_text(l.text("预览动作", "動きをプレビュー", "Preview"));
        let previews = config
            .current
            .as_ref()
            .map_or(&[][..], |s| &s.meta.previews);
        for (i, p) in previews.iter().enumerate() {
            self.add(&menu, p.name(), Action::Preview(i));
        }
        let mut common = common_previews(previews, items).peekable();
        if !previews.is_empty() && common.peek().is_some() {
            let _ = menu.append(&PredefinedMenuItem::separator());
        }
        for item in common {
            let _ = menu.append(item);
        }
    }

    fn workshop(
        &mut self,
        config: &AppConfig,
        user: Option<String>,
        installed: &BTreeMap<String, skins::Skin>,
        l: Locale,
    ) {
        let menu = self.market.clone();
        menu.set_text(l.text("创意工坊", "ワークショップ", "Workshop"));
        self.add(
            &menu,
            l.text(
                "浏览、评分与评论 ↗",
                "閲覧・評価・コメント ↗",
                "Browse, Rate and Comment ↗",
            ),
            Action::Web,
        );
        self.add(
            &menu,
            l.text(
                "刷新下载列表",
                "ダウンロード一覧を更新",
                "Refresh Downloads",
            ),
            Action::Browse,
        );
        let _ = menu.append(&PredefinedMenuItem::separator());
        if self.approval.is_some() {
            self.add(
                &menu,
                l.text(
                    "取消登录猫尾",
                    "猫尾へのログインをキャンセル",
                    "Cancel Neko Tail sign-in",
                ),
                Action::Logout,
            );
        } else if let Some(name) = user {
            if config.current.is_some() {
                self.add(
                    &menu,
                    &format!(
                        "{} · {name}",
                        l.text("发布当前皮肤", "現在のスキンを公開", "Publish Current Skin")
                    ),
                    Action::Publish(name.clone()),
                );
            }
            self.add(
                &menu,
                &format!("{} · {name}", workshop::logout_label(l)),
                Action::Logout,
            );
        } else {
            self.add(&menu, workshop::login_label(l), Action::Login);
        }
        if !self.catalog.is_empty() {
            let _ = menu.append(&PredefinedMenuItem::separator());
        }
        for i in 0..self.catalog.len() {
            let e = &self.catalog[i];
            let local = installed.get(&e.id);
            let label = e.label();
            if local.is_some_and(|s| !e.same_author(s)) {
                let conflict = l.text(
                    "同名本地皮肤",
                    "別の作者またはローカル",
                    "Different author or local skin",
                );
                let _ = menu.append(&MenuItem::new(format!("{conflict} · {label}"), false, None));
            } else if local.is_none_or(|s| s.meta.version < e.version) {
                self.add(&menu, &format!("↓ {label}"), Action::Download(i));
            } else {
                let _ = menu.append(&MenuItem::new(format!("✓ {label}"), false, None));
            }
        }
    }

    fn notify(&mut self, text: impl AsRef<str>, notice: Notice) {
        self.status.set_text(text);
        if matches!(self.notice, Notice::Hidden) {
            // Keep the last divider and Quit in their usual positions.
            let _ = self
                .root
                .insert(&self.status, self.root.items().len().saturating_sub(2));
        }
        self.notice = notice;
    }
    fn result(&mut self, text: impl AsRef<str>) {
        self.notify(
            text,
            Notice::Until(Instant::now() + Duration::from_secs(15)),
        );
    }
    fn expire(&mut self, now: Instant) {
        if matches!(self.notice, Notice::Until(deadline) if now >= deadline) {
            let _ = self.root.remove(&self.status);
            self.notice = Notice::Hidden;
        }
    }

    fn start(
        &mut self,
        work: impl FnOnce(PathBuf, &mpsc::Sender<Result<Done>>) -> Result<Done> + Send + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        for item in &self.background {
            item.set_enabled(false);
        }
        self.notify(
            current_locale().text("CC 处理中…", "CC 処理中…", "CC working…"),
            Notice::Pending,
        );
        std::thread::spawn(move || {
            let result = skins::home().and_then(|home| work(home, &tx));
            let _ = tx.send(result);
        });
    }

    pub fn error(&mut self, e: impl std::fmt::Display) {
        warn!(%e,"CC");
        self.result(format!(
            "CC · {}",
            e.to_string()
                .chars()
                .filter(|c| !c.is_control())
                .take(88)
                .collect::<String>()
        ));
    }

    fn activate(path: &mut Option<PathBuf>, id: &str) -> Result<TrayCommand> {
        AppConfig::select(path, id)?;
        Ok(TrayCommand::ReloadConfig)
    }

    pub fn poll(&mut self, config: &AppConfig, path: &mut Option<PathBuf>) -> Option<TrayCommand> {
        if !matches!(self.notice, Notice::Hidden) {
            self.expire(Instant::now());
        }
        let l = current_locale();
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok(Ok(Done::Code(code))) => {
                    self.notify(workshop::verification_message(l, &code), Notice::Pending);
                    self.approval = Some(code);
                    self.needs_refresh = true;
                }
                Ok(result) => {
                    self.job = None;
                    self.approval = None;
                    self.result(l.text("CC · 完成", "CC · 完了", "CC · Done"));
                    match result {
                        Ok(Done::Catalog(items)) => self.catalog = items,
                        Ok(Done::Status(msg)) => self.result(msg),
                        Ok(Done::Switched(id)) => match Self::activate(path, &id) {
                            Ok(cmd) => return Some(cmd),
                            Err(e) => self.error(e),
                        },
                        Ok(Done::Library(msg)) => {
                            self.result(msg);
                            if config.current.is_some() {
                                return Some(TrayCommand::ReloadConfig);
                            }
                        }
                        Ok(Done::Code(_)) => {}
                        Err(e) => self.error(e),
                    }
                    self.needs_refresh = true;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    self.approval = None;
                    self.error(l.text("任务已停止", "処理が停止しました", "Task stopped"));
                    self.needs_refresh = true;
                }
            }
        } else if Instant::now() >= self.next_check {
            self.next_check = Instant::now() + Duration::from_secs(24 * 3600);
            let prefs = self.prefs;
            if prefs.auto_update || prefs.skin_updates {
                self.start(move |home, _| run_updates(&home, prefs));
            }
        }
        None
    }

    pub fn handle(
        &mut self,
        id: &MenuId,
        config: &AppConfig,
        path: &mut Option<PathBuf>,
        world: &mut CatWorld,
    ) -> Result<Option<TrayCommand>> {
        if id == self.launch.id() {
            if let Err(e) = desktop::set_login(self.launch.is_checked(), path.as_deref()) {
                self.launch.set_checked(desktop::login_enabled());
                return Err(e);
            }
        } else if id == self.automatic.id() || id == self.automatic_skins.id() {
            let prefs = Preferences {
                auto_update: self.automatic.is_checked(),
                skin_updates: self.automatic_skins.is_checked(),
            };
            skins::write_atomic(
                &skins::home()?.join("preferences.json"),
                &serde_json::to_vec(&prefs)?,
            )?;
            self.prefs = prefs;
            self.next_check = Instant::now();
        } else if let Some((_, action)) = self.actions.iter().find(|(m, _)| m == id) {
            let skin = || {
                config.current.clone().ok_or_else(|| {
                    current_locale().text(
                        "请先选择皮肤",
                        "スキンを選んでください",
                        "Select a skin first",
                    )
                })
            };
            match action.clone() {
                Action::Local(id) => {
                    return Ok(Some(Self::activate(path, &id)?));
                }
                Action::Preview(i) => {
                    if let Some(p) = skin()?.meta.previews.get(i) {
                        p.show(world);
                    }
                }
                Action::Browse => self.start(|_, _| Ok(Done::Catalog(workshop::catalog()?))),
                Action::Download(i) => {
                    let e = self.catalog[i].clone();
                    self.start(move |root, _| {
                        Ok(Done::Switched(workshop::get(&root, &e)?.meta.id))
                    });
                }
                Action::Web => {
                    desktop::open(std::ffi::OsStr::new(&workshop::web_url(current_locale())))?
                }
                Action::About => desktop::open(std::ffi::OsStr::new(workshop::ABOUT))?,
                Action::Login => self.start(|root, tx| {
                    let name = workshop::login(&root, |code| {
                        let _ = tx.send(Ok(Done::Code(code.into())));
                    })?;
                    Ok(Done::Status(workshop::account_message(
                        current_locale(),
                        &name,
                    )))
                }),
                Action::Logout => {
                    workshop::logout(&skins::home()?)?;
                    let l = current_locale();
                    if self.approval.take().is_some() {
                        self.job = None;
                        self.result(l.text(
                            "已取消登录猫尾",
                            "猫尾へのログインをキャンセルしました",
                            "Neko Tail sign-in cancelled",
                        ));
                    } else {
                        self.result(l.text(
                            "已退出猫尾账号",
                            "猫尾アカウントからログアウトしました",
                            "Signed out of your Neko Tail account",
                        ));
                    }
                    self.needs_refresh = true;
                }
                Action::Folder => {
                    let inbox = skins::home()?.join("inbox");
                    fs::create_dir_all(&inbox)?;
                    desktop::open(inbox.as_os_str())?;
                }
                Action::Import => self.start(|root, _| import(&root)),
                Action::Export => {
                    let s = skin()?;
                    self.start(move |root, _| {
                        let file = skins::export(&root, &s)?;
                        desktop::open(root.join("exports").as_os_str())?;
                        Ok(Done::Status(
                            file.file_name().unwrap().to_string_lossy().into_owned(),
                        ))
                    });
                }
                Action::Publish(author) => {
                    let s = skin()?;
                    self.start(move |root, _| {
                        workshop::publish(&root, &s, Some(&author))?;
                        Ok(Done::Status(format!(
                            "✓ {} {}",
                            s.meta.name, s.meta.version
                        )))
                    });
                }
                Action::UpdateApp => self.start(move |root, _| {
                    run_updates(
                        &root,
                        Preferences {
                            auto_update: true,
                            skin_updates: false,
                        },
                    )
                }),
                Action::UpdateSkins => self.start(move |root, _| {
                    run_updates(
                        &root,
                        Preferences {
                            auto_update: false,
                            skin_updates: true,
                        },
                    )
                }),
            }
        }
        Ok(None)
    }
}

fn import(root: &Path) -> Result<Done> {
    let inbox = root.join("inbox");
    fs::create_dir_all(&inbox)?;
    let (mut count, mut skipped, mut failed) = (0, 0, 0);
    for file in fs::read_dir(&inbox)? {
        let path = file?.path();
        if path.extension().is_some_and(|ext| ext == "ccskin") {
            match skins::import_newer(root, &path) {
                Ok(true) => count += 1,
                Ok(false) => skipped += 1,
                Err(err) => {
                    warn!(file=%path.display(), %err, "Could not import skin");
                    failed += 1;
                }
            }
        }
    }
    let l = current_locale();
    let msg = format!(
        "{} {count} · {} {skipped} · {} {failed}",
        l.text("已导入", "インポート済み", "Imported"),
        l.text("已跳过", "スキップ", "Skipped"),
        l.text("失败", "失敗", "Failed")
    );
    Ok(if count > 0 {
        Done::Library(msg)
    } else {
        Done::Status(msg)
    })
}

fn run_updates(root: &Path, prefs: Preferences) -> Result<Done> {
    let l = current_locale();
    let mut msg = vec![];
    let mut changed = false;
    if prefs.skin_updates {
        match workshop::update(root) {
            Ok(n) => {
                changed = n > 0;
                msg.push(format!(
                    "{} {n}",
                    l.text("皮肤更新", "更新スキン", "Skins updated")
                ));
            }
            Err(e) => msg.push(e.to_string()),
        }
    }
    if prefs.auto_update {
        msg.push(match update::check(true)? {
            Some(v) => format!(
                "CC {v} · {}",
                l.text("重启后生效", "再起動後に有効", "Restart to apply")
            ),
            None => l
                .text("CC 已是最新版", "CC は最新です", "CC is up to date")
                .to_string(),
        });
    }
    let result = msg.join(" · ");
    Ok(if changed {
        Done::Library(result)
    } else {
        Done::Status(result)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_title_follows_the_active_design_in_all_languages() {
        let mut config = AppConfig::default();
        for l in [Locale::Zh, Locale::Ja, Locale::En] {
            assert!(skin_title(&config, l).ends_with(CatCoat::MaineCoon.localized_name(l)));
        }
        config.skin.preset = "black".into();
        assert_eq!(skin_title(&config, Locale::En), "Skin · Black Cat");
        config.skin.sprite_png = "local.png".into();
        assert_eq!(skin_title(&config, Locale::En), "Skin · Custom");
        config.current = Some(
            skins::Skin::read(
                &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/galleon-cel"),
            )
            .unwrap(),
        );
        assert_eq!(skin_title(&config, Locale::Zh), "皮肤 · ガレヲン · 土龙 3D");
        config.current.as_mut().unwrap().meta.name = "岛".repeat(50);
        assert_eq!(
            skin_title(&config, Locale::Ja),
            format!("スキン · {}…", "岛".repeat(23))
        );
    }

    #[test]
    fn common_previews_skip_events_already_named_by_the_skin() {
        let items = TrayItems::new(CatCoat::Black, DotMode::Off);
        let previews = [
            skins::Preview::Event {
                name: "Speak".into(),
                event: skins::Action::Meow,
            },
            skins::Preview::Event {
                name: "Wait".into(),
                event: skins::Action::Loading,
            },
        ];
        assert_eq!(common_previews(&[], &items).count(), 2);
        let other = common_previews(&previews[..1], &items).next().unwrap();
        assert_eq!(other.id(), items.loading.id());
        assert_eq!(common_previews(&previews, &items).count(), 0);
    }

    #[test]
    fn configured_manifest_skin_stays_clickable_after_switching_pets() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.toml");
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/shiny-emoding/skin.json");
        fs::write(
            &config_path,
            format!("[skin]\nmanifest = '{}'\n", manifest.display()),
        )
        .unwrap();
        let mut active = Some(config_path.clone());
        AppConfig::select(&mut active, "builtin:black").unwrap();
        let (config, _) = AppConfig::load(Some(&config_path));
        assert!(config.current.is_none());

        let items = TrayItems::new(CatCoat::Black, DotMode::Off);
        let mut manager = Manager::new();
        manager.refresh(&config, &items);
        let item = manager
            .installed
            .items()
            .iter()
            .filter_map(|row| row.as_check_menuitem())
            .find(|item| item.text() == "异色恶魔叮（洛克王国：世界）")
            .expect("configured manifest skin should be listed")
            .clone();
        assert!(item.is_enabled(), "entry must be clickable");
        assert!(!item.is_checked());

        let mut world = CatWorld::new(config.to_physics_params());
        let mut path = Some(config_path.clone());
        let command = manager
            .handle(item.id(), &config, &mut path, &mut world)
            .unwrap();
        assert!(matches!(command, Some(TrayCommand::ReloadConfig)));
        let (restored, _) = AppConfig::load(Some(&config_path));
        assert_eq!(
            restored.current.as_ref().map(|s| s.meta.id.as_str()),
            Some("shiny-emoding")
        );
    }

    #[test]
    fn inbox_import_can_be_repeated_and_bad_files_do_not_block_new_skins() {
        let root = tempfile::tempdir().unwrap();
        let inbox = root.path().join("inbox");
        fs::create_dir(&inbox).unwrap();
        fs::write(inbox.join("broken.ccskin"), "broken").unwrap();
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        for (index, id) in ["galleon", "galleon-cel"].into_iter().enumerate() {
            let skin = skins::Skin::read(&examples.join(id)).unwrap();
            fs::write(inbox.join(format!("{id}.ccskin")), skin.pack().unwrap()).unwrap();
            assert!(matches!(import(root.path()).unwrap(), Done::Library(_)));
            assert_eq!(skins::list(root.path()).len(), index + 1);
        }
        assert!(matches!(import(root.path()).unwrap(), Done::Status(_)));
        assert_eq!(fs::read_dir(inbox).unwrap().count(), 3);
    }
}
