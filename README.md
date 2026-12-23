# 作品代码登记工具

一个面向影视作品代码登记与下载进度管理的桌面工具。使用 **Tauri v2（Rust）+ React / TypeScript** 全新重写，交付单文件 Windows 可执行程序，零外部运行时依赖、不联网。

## 特性

- **智能录入识别**：粘贴即识别多种排版，实时显示识别模式与查重预览，确认后一次写入
- **业务规则由 Rust 层保证**：大小写判重、下划线规范化、匿名作者号只增不回头、相似代码二次确认、事务写入
- **现代桌面 UI**：14 套明暗主题、语义化配色、列表筛选排序与统计、右键菜单、完整快捷键与统一撤销栈
- **数据安全**：`journal_mode=DELETE`、双表作者索引、删除/恢复/切换库前自动整库备份、原子恢复
- **兼容旧库**：可直接接管已有 `works.db`，首次打开自动补建作者索引，不重复补入已移除的合作者

## 快速开始

### 直接使用打包程序

把 `MovieCodeRecorder.exe` 放到已有 `works.db` 所在目录双击运行即可；若同目录没有数据库，会自动新建。

程序读写 **exe 所在目录** 下的：

| 文件 | 说明 |
| --- | --- |
| `works.db` | SQLite 数据库（作品、作者索引、元数据） |
| `config.txt` | 默认作者、主题、最近使用的数据库等配置 |
| `backups/` | 自动备份与手动备份 |
| `download_tool_错误日志.txt` | 异常日志（仅在出错时生成） |

> 建议把 exe 放在固定目录，并将真实 `works.db` 复制到该目录后再打开；数据库文件请勿提交到 Git 仓库。

### 从源码构建

需要 Node.js 18+、Rust（稳定版）以及 Windows WebView2 运行时。

```bash
# 开发模式（热更新）
npm install
npm run tauri:dev

# 生成单文件 exe（无安装步骤，直接替换根目录 MovieCodeRecorder.exe）
npm run build
cd src-tauri
cargo build --release --features custom-protocol

# 或生成 NSIS 安装包
npm run tauri:build
```

注意：release 构建**必须带 `--features custom-protocol`**，否则 exe 会指向开发服务器地址而显示空白窗口。

### 运行测试

```bash
cd src-tauri
cargo test --lib -- --test-threads=1
```

测试全部在临时目录的独立数据库副本上运行，不会触碰真实数据。

## 录入识别格式

在代码框粘贴内容后，界面会实时给出识别模式与逐条查重预览：

| 模式 | 示例 | 结果 |
| --- | --- | --- |
| 纯代码 | `4805301 4805302` / 逗号或换行分隔 | 使用作者框中的作者（单个匿名号会自动递增） |
| 首行作者 | `甲` 换行 `4805301` 换行 `4805302` | 全部代码归给 `甲` |
| 作者行 + 代码行 | `甲` / `4805301` / `甲` / `4805302` | 重复同名作者行忽略，全部归 `甲`；中途换作者则各自作用于其后的代码 |
| 每行作者 + 代码 | `甲<TAB>4805301` 或 `甲 4805301` | 每行独立归属，支持合作作者 |

下划线统一规范化为 `-`；同批代码自动去重；与库中已有代码仅差 1 位（长度 ≥ 6 且非连续编号）时会弹出二次确认。

## 常用快捷键

| 快捷键 | 功能 |
| --- | --- |
| `Ctrl+Enter`（代码框内） | 查重并写入 |
| `Ctrl+K` | 聚焦关键字筛选框 |
| `Ctrl+N` | 聚焦作者框 |
| `Ctrl+Shift+N` | 分配下一个匿名号 |
| `Ctrl+C` / `Ctrl+Shift+C` | 复制选中代码（默认复制即标记；加 Shift 仅复制不标记） |
| `Ctrl+A` | 全选当前筛选结果 |
| `Space` | 切换选中项「已下载 / 待下载」 |
| `F2` / `F3` / `F4` | 改作者 / 编辑合作者 / 编辑单条作品 |
| `Delete` | 删除选中作品（自动备份，可撤销） |
| `Ctrl+Z` / `Ctrl+Shift+Z` | 撤销上一步 |

## 项目结构

```text
src/                 React 前端界面、主题、API 封装
src-tauri/src/       Rust 后端：数据库、解析、业务状态、备份、剪贴板
src-tauri/capabilities/  Tauri 权限声明
tools/               图标生成、预览与验证辅助脚本
dist/                前端构建产物（被忽略）
verify/              隔离验证目录（被忽略）
```

数据库结构：

- `works(id, code, author, done, created_at, done_at)`，`code` 二进制 UNIQUE
- `work_authors(work_id, author)`，支持合作作者与按作者精确筛选
