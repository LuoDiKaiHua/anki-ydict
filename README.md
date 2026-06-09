# anki-ydict

一个命令行工具：查询[有道词典](https://dict.youdao.com/)的英文单词，在终端打印释义，并可选地通过 [AnkiConnect](https://foosoft.net/projects/anki-connect/) 把单词制成卡片写入 Anki。

## 功能

- 查询单词的**音标、词性释义、双语例句**，并在终端彩色排版打印
- 支持一次查询**多个单词**
- `--anki` 把查询结果渲染成 HTML 卡片写入指定牌组（Deck）
- `--preview` 写入前先在浏览器中预览卡片（含浅色 / 深色两种效果）
- 通过 AnkiConnect 的批量接口一次性写入多张卡片
- 可配置**重复单词的处理策略**：跳过 / 更新 / 报错 / 允许重复
- 支持 HTTP 代理（`--proxy`，或沿用环境变量中的系统代理）

## 环境要求

- [Rust](https://www.rust-lang.org/)（edition 2024，需 Rust 1.85 及以上）
- 写入 Anki 时还需要：
  - 运行中的 [Anki](https://apps.ankiweb.net/)
  - 已安装 [AnkiConnect](https://ankiweb.net/shared/info/2055492159) 插件
  - 一个名为 **「问答题」** 的笔记类型，包含 **「正面」** 与 **「背面」** 两个字段（笔记类型与字段名可在 `src/render/mod.rs` 中修改）

## 构建

```bash
cargo build --release
```

可执行文件位于 `target/release/anki-ydict`。

## 使用

仅查询并打印（不写入 Anki）：

```bash
anki-ydict hello
anki-ydict hello world example   # 一次查询多个单词
```

查询并写入 Anki：

```bash
anki-ydict --anki --deck 英语单词 hello
anki-ydict --anki -d 英语单词 hello world   # -d 是 --deck 的缩写
```

写入前在浏览器中预览：

```bash
anki-ydict --anki -d 英语单词 --preview hello
```

通过代理查询：

```bash
anki-ydict --proxy http://127.0.0.1:7890 hello
anki-ydict --no-proxy hello   # 忽略 --proxy 及系统代理
```

## 命令行选项

| 选项 | 说明 | 默认值 |
| --- | --- | --- |
| `<words>...` | 待查询的单词，可传多个 | — |
| `--anki` | 查询后将结果写入 Anki | 关闭 |
| `-d`, `--deck <DECK>` | 目标牌组名称（使用 `--anki` 时必填） | — |
| `--host <HOST>` | AnkiConnect 主机 | `localhost` |
| `--port <PORT>` | AnkiConnect 端口 | `8765` |
| `--preview` | 写入前在浏览器中预览并确认 | 关闭 |
| `--conflict <POLICY>` | 重复单词的处理策略，见下表 | `i`（ignore） |
| `--proxy <URL>` | HTTP/HTTPS 代理地址，如 `http://127.0.0.1:7890` | 沿用环境变量 |
| `--no-proxy` | 禁用代理（忽略 `--proxy` 及系统代理） | 关闭 |

### 重复单词处理策略 `--conflict`

当目标牌组中已存在同一单词时：

| 取值 | 别名 | 行为 |
| --- | --- | --- |
| `i` | `ignore` | 跳过，不做改动（默认） |
| `r` | `replace` | 用新内容更新已有卡片 |
| `e` | `error` | 报错并中止 |
| `a` | `allow` | 允许重复，新建卡片 |

## 工作原理

1. 向有道词典 `https://dict.youdao.com/w/eng/<word>` 发起请求，用 XPath 解析返回的 HTML，提取音标、释义和例句；
2. 若发音、释义、例句均为空，则视为「未找到该单词」，不写入 Anki；
3. 使用 [minijinja](https://github.com/mitsuhiko/minijinja) 模板把结果渲染成卡片的正反面 HTML，例句中会高亮目标单词的各种词形变化；
4. 通过 AnkiConnect 校验连接、确保牌组与笔记类型存在，再写入卡片（多个单词使用 `multi` 接口批量写入）。

## 项目结构

```
src/
├── main.rs        命令行入口与参数解析（clap）
├── youdao/        有道词典查询与 HTML 解析
├── render/        卡片 HTML 渲染与浏览器预览（含 CSS）
├── anki_card.rs   将查询结果写入 Anki 的业务逻辑
├── anki/          AnkiConnect 客户端与 API 封装
├── http.rs        HTTP 客户端构建（代理配置）
└── print.rs       终端彩色打印
```

## 许可证

本项目用于个人学习用途。
