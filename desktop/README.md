# JAV Scrapy 桌面版

跨平台桌面程序。Rust 负责爬取、磁力、封面和 `filmData.json`，前端重构为影院级暗黑片库与采集工作台。窗口跑在 Tauri 里，不再启动 Node 爬虫进程。

工具链在外接盘上时，先准备环境：

```bash
export RUSTUP_HOME=/Volumes/fanxiang2T/tools/rustup
export CARGO_HOME=/Volumes/fanxiang2T/tools/cargo
export PATH="$CARGO_HOME/bin:/Volumes/fanxiang2T/tools/nodejs/bin:$PATH"
```

## 开发

```bash
cd desktop
export CARGO_TARGET_DIR="$HOME/.cache/jav-scrapy-target"
cargo test
cargo run -p jav-cli -- crawl --help
pnpm install
pnpm --dir ui install
pnpm tauri dev
```

项目在 ExFAT 上时，`target/` 会带出 `._` 旁路文件，Tauri 读取权限文件会失败。上面的 `CARGO_TARGET_DIR` 把编译产物放到本机 APFS。`pnpm tauri dev` 也会默认使用这个目录。

`pnpm tauri dev` 会打开窗口。命令行和窗口用同一套 `jav-core`。

## 打包

```bash
cd desktop
pnpm tauri build
```

应用标识是 `com.raawaa.javscrapy`，产品名是 `JAV Scrapy Launcher`。安装包不包含 Node.js 或 Electron。

## 结果文件

输出目录里的 `filmData.json` 和封面图与旧版兼容。旧目录可以直接在画廊里打开。

仓库根目录的 `src/` 和 `gui/` 仍是原来的 TypeScript / Electron 实现，作为行为对照保留。
