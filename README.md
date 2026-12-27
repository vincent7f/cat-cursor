# <img src="assets/custom-cursor.png" width="32" height="32" alt=""> Custom Cursor (CC)

[简体中文](README.md) · [日本語](README.ja.md) · [English](README.en.md)

[官网](https://cc.neko-tail.wang/) · [创意工坊](https://cc.neko-tail.wang/workshop/?lang=zh) · [介绍与试玩](https://neko-tail.wang/projects/cat-cursor/) · [仓库中的网页](pages/)

<p align="center"><img src="assets/shaoye.png" width="130" alt="默认皮肤，歪着头的缅因猫少爷"></p>

**移动光标，看看少爷怎么追。** 第一次启动 CC，陪你的是一只银灰虎斑缅因猫。轻挪鼠标，他会先用眼睛看。把光标甩远一点，他才迈开步子，拐弯时还会抄近路。

CC 在桌面上方绘制角色，保留系统光标。点击、拖动和滚动照常交给下方的应用。你也可以换上别人分享的皮肤，或给自己的角色设计外形、性格和动作。

[官网](https://cc.neko-tail.wang/)演示的是[三渲二土龙「ガレヲン」](examples/galleon-cel/)。在源码目录用 `cat-cursor --config examples/galleon-cel/config.toml` 试试这款皮肤。她会慢慢追着光标走，用爪子拨动浮岛，睡前再把岛拢到胸前。

另外附带[异色恶魔叮](examples/shiny-emoding/)（参考《洛克王国：世界》异色形态）：粉白渐变身体、蓝紫内耳与箭头尾，拥有坏笑、双击飞扑、恶作剧气泡等动作，启用该皮肤时系统托盘图标也会同步切换。运行 `cat-cursor --config examples/shiny-emoding/config.toml` 试用，或用 `cat-cursor --install-skin exports/shiny-emoding-1.0.0.ccskin` 安装。

## 安装和启动

从 [Git 发布页](https://git.neko-tail.wang/aria/cat-cursor/releases) 或 [GitHub Releases](https://github.com/enorsona/cat-cursor/releases) 下载对应平台的压缩包。解压到想长期使用的文件夹，在该目录运行程序。

| 系统 | 压缩包后缀 | 启动方式 |
| --- | --- | --- |
| macOS，Apple 芯片 | `macos-arm64.tar.gz` | 在终端运行 `./cat-cursor` |
| Windows x64 | `windows-x86_64.zip` | 双击 `cat-cursor.exe` |
| Linux x86_64，Hyprland | `linux-x86_64.tar.gz` | 在 Hyprland 会话中运行 `./cat-cursor` |

本文介绍当前源码。下载版的功能以对应版本的发布说明为准。项目改名后，程序名和配置目录仍保留 `cat-cursor`。下文的命令假设程序已在 `PATH` 中，直接在解压目录使用时，把 `cat-cursor` 换成 `./cat-cursor` 或 PowerShell 的 `.\cat-cursor.exe`。

Windows 下双击或开机自启动时，CC 默认不打开终端。需要排错时，先从托盘退出 CC，再在解压目录的 PowerShell 中运行 `.\cat-cursor.exe --debug` 查看详细日志。下次正常启动时会恢复静默。

## 和少爷玩一会儿

从菜单栏或系统托盘打开 CC。已有配置会保留原来的选择，在「皮肤」里选「缅因猫（少爷）」即可切换回来。用「大小」调到 35%～300%，用「预览动作」试试无声的喵叫。

| 鼠标操作 | 少爷的反应 |
| --- | --- |
| 左键 | 伸出左爪拍光标 |
| 右键或 Ctrl + 左键 | 伸出右爪拍光标 |
| 按下滚轮 | 跳起来，用两只前爪一起拍下 |
| 按住左键拖动 | 伸爪去抓，松开后继续追 |
| 纵向或横向滚动 | 随滚动方向翻滚，按住 Ctrl 时不翻滚 |
| 来回摇动 | 小幅摇动时转圈冒爱心，快速大幅甩动时翻个跟头 |

速度会随距离和心情变化，追赶和拖动都受皮肤设定的速度上限约束。停住光标后，少爷会先用后脚探一探，再慢慢退到一旁，给悬停提示留出位置。再等一会儿，他就会趴下睡着。在 macOS 上，他可以走过相邻屏幕的接缝。

在 Hyprland 下，点击和滚轮反应需要相应 evdev 设备的读取权限。若只能看到角色跟随移动，先检查指针设备权限。

## 换皮肤和分享作品

[创意工坊](https://cc.neko-tail.wang/workshop/?lang=zh) 可直接浏览和下载。官网、工坊和 CC 都支持简体中文、日语和英语。

- **从工坊安装时**，选择「创意工坊 → 刷新下载列表」，点击带 ↓ 的皮肤，再从「皮肤」切换角色。这样安装的皮肤可以跟随原作者更新。
- **导入文件时**，选择「皮肤 → 导入与导出 → 打开导入文件夹」，放入 `.ccskin`，再选「安装文件夹中的皮肤」。工坊更新不会覆盖同 ID 的本地作品。
- 在皮肤详情页用[猫尾账号](https://user.neko-tail.wang/)登录后，就能**评分和评论**。你可以打 1～5 星、修改评分、发表评论或删除自己的评论。
- **发布自己的皮肤前**，选择「创意工坊 → 登录猫尾」，核对 CC 与浏览器中的 8 位码。确认是自己发起的请求且代码一致后再授权。切换到自己的作品后选「发布当前皮肤」。只有首次发布该 ID 的账号能更新它。只想分享文件时，用「导出当前皮肤」即可，无需登录。

联网功能需要 `curl`。从内网工坊迁移后请重新登录。可在[工坊账户页](https://cc.neko-tail.wang/workshop/account?lang=zh)撤销桌面端授权。

## 让 AI 帮你做角色

把[角色制作指南](CHARACTER.md)交给 AI，告诉它你想要什么样的伙伴。

> 做一只发条小麻雀。慢走时一跳一跳，离光标远了就飞过去。左键啄一下，双击后兴奋地扑两次翅膀，停下来就把头藏进翅膀里。给我皮肤源目录和可以导入的 .ccskin 文件。

在 `skin.json` 里设定尺寸、定位点、预览动作和慢步、快步、跑步、倒退速度。逐帧动画用 `sprite.png` 和 `sprite.json`，需要多角度转身时用三渲二的 `model.json`。两种模式都能用 `behavior` 规则把输入、心情、触发概率和连续动作组合起来。

在仓库根目录用[小行星示例](examples/orbit)试一遍验证和导出流程。导出只生成本地文件，命令会打印保存路径。

```sh
cat-cursor --validate-skin examples/orbit
cat-cursor --share-skin examples/orbit
```

## 常用设置

「设置 → 语言 / Language」可即时切换界面语言。登录时启动、自动更新 CC、自动更新工坊皮肤默认都关闭，可以分别开启。自动更新在启动时和此后每 24 小时检查一次，程序更新重启后生效。

CC 优先读取 `--config` 指定的文件，其次是工作目录的 `config.toml`，最后是用户配置。macOS 和 Linux 的路径是 `~/.config/cat-cursor/config.toml`，Windows 是 `%APPDATA%\cat-cursor\config.toml`。

下面的配置让少爷以 85% 大小出现，界面语言跟随系统。安装的皮肤可以在 `[skin_scales]` 下按 ID 单独设置大小。手动编辑后选「设置 → 重新加载配置与皮肤」。更多选项见[配置示例](config.example.toml)。

```toml
[display]
language = "auto"

[skin]
active = "builtin:maine_coon"

[cat]
scale = 0.85
```

## 从源码构建和测试

从 [Git](https://git.neko-tail.wang/aria/cat-cursor) 或 [GitHub](https://github.com/enorsona/cat-cursor) 获取源码。安装支持 Rust 2024 的稳定版工具链，在仓库根目录运行以下命令。Windows 下用 `.\target\release\cat-cursor.exe` 启动。

```sh
cargo test --workspace --locked
cargo build --release --locked
./target/release/cat-cursor
```

每次发布用一条命令构建便携版并把全部运行文件（可执行文件、配置、启动脚本、异色恶魔叮皮肤资源）打成 `output/` 下单个带时间戳的 `dist-YYYYMMDD-HHMMSS.zip`：

```sh
python scripts/release.py
```

Windows 便携包提供两种渲染模式（默认自动探测，也可在 `config.toml` 的 `[display]` 下设 `renderer = "auto" | "gpu" | "software"`）：

- `run-gpu.bat` / `cat-cursor.exe --gpu`：GPU 透明叠加渲染；GPU 或驱动不支持时直接报错退出。
- `run-software.bat` / `cat-cursor.exe --software`：完全不初始化 GPU，改用 Windows 分层位图 + 软件光栅化，适合无独立显卡、远程桌面、虚拟机或显卡驱动较旧的机器。
- `cat-cursor.exe --software --debug`：软件模式下显示控制台日志排错。

[cat-core](crates/cat-core) 负责追逐和行为，[cat-render](crates/cat-render) 绘制角色，[cat-app](crates/cat-app) 接入系统和工坊。服务端的部署和测试见[工坊说明](workshop/README.md)。

## 许可与致谢

[MIT](LICENSE)

感谢 **bitan_paul** 的 [Cat Cursor 原始演示](https://cat-cursor-xi.vercel.app/) 带来的创作灵感。
