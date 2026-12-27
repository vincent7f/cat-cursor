#!/usr/bin/env python3
"""构建便携版并将全部运行文件打包为单个 zip，方便分享。

用法（在仓库根目录）：
    python scripts/release.py              # 构建 release + 组装 dist/ + 打包 output/dist-YYYYMMDD-HHMMSS.zip
    python scripts/release.py --no-build   # 跳过 cargo build，仅重新组装并打包
    python scripts/release.py --output out.zip
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import zipfile
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
OUTPUT_DIR = ROOT / "output"
EXE_NAME = "cat-cursor.exe"
SKIN_ID = "shiny-emoding"
SKIN_ASSETS = ("skin.json", "sprite.json", "sprite.png")
CONFIG_TEXT = '[skin]\nmanifest = "shiny-emoding/skin.json"\n'
LAUNCHERS = {
    "run-gpu.bat": '@echo off\n"%~dp0cat-cursor.exe" --gpu %*\n',
    "run-software.bat": '@echo off\n"%~dp0cat-cursor.exe" --software %*\n',
}


def find_cargo() -> str:
    cargo_name = "cargo.exe" if os.name == "nt" else "cargo"
    cargo = Path.home() / ".cargo" / "bin" / cargo_name
    if cargo.is_file():
        return str(cargo)
    found = shutil.which("cargo")
    if found:
        return found
    raise FileNotFoundError("未找到 cargo，请安装 Rust 或把 ~/.cargo/bin 加入 PATH")


def build_release() -> None:
    subprocess.run(
        [find_cargo(), "build", "--release", "--locked"],
        cwd=ROOT,
        check=True,
    )


def stage_dist() -> Path:
    exe = ROOT / "target" / "release" / EXE_NAME
    if not exe.is_file():
        raise FileNotFoundError(f"未找到 release 可执行文件：{exe}")

    skin_src = ROOT / "examples" / SKIN_ID
    for name in SKIN_ASSETS:
        asset = skin_src / name
        if not asset.is_file():
            raise FileNotFoundError(f"缺少皮肤资源：{asset}")

    # 只保留本次发布的文件，避免旧文件混入 zip
    if DIST.exists():
        shutil.rmtree(DIST)
    (DIST / SKIN_ID).mkdir(parents=True)
    shutil.copy2(exe, DIST / EXE_NAME)
    (DIST / "config.toml").write_text(CONFIG_TEXT, encoding="utf-8", newline="\n")
    for name, content in LAUNCHERS.items():
        (DIST / name).write_text(content, encoding="ascii", newline="\r\n")
    for name in SKIN_ASSETS:
        shutil.copy2(skin_src / name, DIST / SKIN_ID / name)
    return exe


def pack_zip(output: Path) -> None:
    files = sorted(p for p in DIST.rglob("*") if p.is_file())
    if not files:
        raise RuntimeError("dist/ 为空，无法打包")

    output.parent.mkdir(parents=True, exist_ok=True)
    tmp = output.with_suffix(output.suffix + ".tmp")
    with zipfile.ZipFile(tmp, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for path in files:
            # 固定时间戳，使相同内容总是产出相同 SHA-256
            info = zipfile.ZipInfo(
                path.relative_to(DIST).as_posix(),
                date_time=(1980, 1, 1, 0, 0, 0),
            )
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            zf.writestr(info, path.read_bytes())
    tmp.replace(output)

    digest = hashlib.sha256(output.read_bytes()).hexdigest()
    print(f"已打包：{output}  ({output.stat().st_size:,} bytes)")
    print(f"SHA-256：{digest}")
    print("包含文件：")
    for path in files:
        print(f"  - {path.relative_to(DIST).as_posix()}  ({path.stat().st_size:,} bytes)")


def default_zip_path() -> Path:
    stamp = datetime.now().strftime("%Y%m%d-%H%M%S")
    return OUTPUT_DIR / f"dist-{stamp}.zip"


def main() -> int:
    parser = argparse.ArgumentParser(description="构建并打包便携版 cat-cursor")
    parser.add_argument("--no-build", action="store_true", help="跳过 cargo build --release")
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="输出 zip 路径（默认 output/dist-YYYYMMDD-HHMMSS.zip）",
    )
    args = parser.parse_args()

    if not args.no_build:
        build_release()
    stage_dist()
    pack_zip((args.output or default_zip_path()).resolve())
    return 0


if __name__ == "__main__":
    sys.exit(main())
