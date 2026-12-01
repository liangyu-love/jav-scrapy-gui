# JAV Studio（Rust + Tauri 桌面版）

跨平台桌面程序与原生 CLI。Rust 核心（`jav-core`）负责高并发抓取、429 限流自恢复、防屏蔽镜像、封面下载与 `filmData.json` 原子持久化；桌面端基于 Tauri 2 + 现代暗黑/浅色双主题流媒体界面，不再依赖 Node.js 或 Electron 运行时。

## 核心特性

- **傻瓜式采集与增量续抓**：支持 `--skip-existing`（自动跳过本地已有作品）、`--start-page`、`--codes` 批量番号直达清单、`--sort hot` 热度优先抓取、演员专属主页自动识别、有码/无码分区切换（`--uncensored`）以及仅抓中文字幕（`--sub-only`）。
- **片库管理与流畅浏览**：实时「边抓边看」、48 卡片渐进懒渲染、人物/番号系列即时联想检索、星标收藏 / 已看 / 已推状态持久化、多选批量操作、删除（可选清理本地封面）与 **一键补全缺失封面**（`jav repair-posters`）。
- **下载器直推**：内置 Rust 原生 **qBittorrent WebUI** 与 **Aria2 JSON-RPC** 推送客户端，支持连接测试与单条/批量直推。
- **桌面原生体验**：系统托盘常驻、关闭窗口最小化到托盘继续后台抓取、任务完成系统桌面通知、多片库历史切换与抓取历史一键回填。

## 本地开发

工具链若安装在外接盘上，可直接运行根目录脚本（自动配置 `CARGO_TARGET_DIR` 到本地缓存目录以避开 ExFAT `._*` 旁路文件）：

```bash
pnpm tauri:dev
```

或进入 `desktop/` 手动执行：

```bash
cd desktop
cargo test --workspace
cargo run -p jav-cli -- crawl --help
cargo run -p jav-cli -- repair-posters --help
pnpm install
pnpm --dir ui install
pnpm tauri dev
```

## 打包与跨平台发布

本地构建安装包：

```bash
cd desktop
pnpm tauri build
```

GitHub Actions 已配置自动构建与发布工作流：
- `.github/workflows/ci.yml`：Push / PR 自动运行 Rust 全工作区测试与前端构建检查。
- `.github/workflows/desktop-release.yml`：推送 `desktop-v*` 标签（或手动 `workflow_dispatch`）自动编译 macOS (Apple Silicon + Intel)、Windows、Linux 安装包并生成 Draft Release。

应用标识为 `com.raawaa.javscrapy`，输出目录中的 `filmData.json` 与封面图完全兼容旧版目录；根目录的 `src/` 与 `gui/` 仍作为旧版 TypeScript / Electron 对照保留。
