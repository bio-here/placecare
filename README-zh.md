# <img src="assets/mark.svg" width="52" height="52" align="absmiddle" alt=""> placecare

[Bio-Here](https://github.com/bio-here/bio-here) · [项目手册](https://bio-here.github.io/zh/project/placecare) · [下载](https://github.com/bio-here/placecare/releases) · [crates.io](https://crates.io/crates/placecare) · [Rust API](https://docs.rs/placecare) · [English](README.md)

placecare 是基于 [PLACE 归档](https://dbarchive.biosciencedbc.jp/en/place/data-3.html) 的本地命令行工具和 Rust 库，无须上传文件或连接在线数据库。[数据说明](PLACE-DATA.md)记录了快照来源和再分发条件。

## 构建与离线核对

本说明对应 **placecare 2.0.0**。用 `placecare --version` 检查本机版本。沿用 1.1.0 的脚本前请阅读[升级说明](CHANGELOG.md)。

安装 Rust 后，首次构建时在项目目录联网执行一次 `cargo fetch --locked`。依赖缓存完成后，可以离线执行以下命令：

```shell
cargo build --locked --offline
cargo run --locked --offline -- --data-info
cargo run --locked --offline -- query --help
cargo run --locked --offline -- query --input-text=-300CORE
cargo run --locked --offline -- query -a -s S000001
cargo test --locked --offline
```

两次查询返回同一条记录。以连字符开头的 ID 请用 `--input-text=` 传入。可用 `cargo install --path . --locked` 安装本地源码版本；已发布版本见 [crates.io](https://crates.io/crates/placecare) 和 [GitHub Releases](https://github.com/bio-here/placecare/releases)。

## 命令行约定

`query` 和 `search` 都必须在 `-i/--input`（文件）与 `-s`（非空直接输入，长选项分别为 `--input-text` 和 `--input-seq`）中选一个。无参数、缺少输入或选项冲突均报用法错误。空文件表示空批次，结果为零字节。

`query` 默认按 ID 精确查询（`-q/--id`），可改用 `-a/--ac` 按登录号查询，两种方式互斥且区分大小写。UTF-8 文件每行一个键，不去除首尾空格，不跳过空行，保留顺序及重复项。命中时每行三个制表符分隔的字段，标签依次是 `ID:`、`Accession:`、`Description:`。未命中也是结果：如第一项未命中则输出 `No result found<No.0>`（序号从 0 开始），读写正常时退出码为 0。

| 参数 | 输出位置 |
| --- | --- |
| 不指定或仅 `-p/--print` | 只打印到 stdout |
| 仅 `-w/--write` | 只写文件，stdout 为空 |
| `-p -w` | 先写文件，再将完全相同的字节打印到 stdout |
| `-o/--outfile PATH` | 必须同时指定 `-w`，否则报用法错误 |

`-w` 不带 `-o` 时，在工作目录新建 `output_query.txt`（query）或 `output.txt`（search）。为兼容旧版，**显式指定已有目录时，两条命令均写该目录下的 `output.txt`**。其他情况请提供文件路径，缺失的父目录会自动创建。如需目录模式，请先建好目录。

先写同目录临时文件，刷新并同步成功后再以不覆盖方式移到目标路径。不会覆盖输入或其他已有文件。用法或读写失败时返回非零状态，诊断发往 stderr。文件写入失败时不打印结果；若文件已经写好而 stdout 失败，不回滚文件。

**开发版变化：** 两条命令生成报告后，会先检查最终文件名，再创建临时文件。已有文件或指向不存在目标的符号链接都会阻止写入。即使其他进程在预检后才创建目标文件，最后一步也不会覆盖它。

## 输出格式与旧版差异

- 默认打印、默认按 ID 查询及 `-p -w` 同时输出均已生效。stdout 不再混入输入回显、调试或成功提示；不额外附加空白行或行尾分隔符。
- `search` 非空批次先按记录输出 `ID:` 和 `Count:` 摘要（包括零计数），然后整批共用**一行**明细表头，不再逐条重复。整份报告不是一张规则的 TSV 表。明细九列依次为 **Query ID、Query Start、Query End、Query Direction、Element ID、Element Length、Element Sequence、Element Accession、Element Description**。以制表符分隔，不加引号、不转义。旧版第九列后多一个制表符，按分隔符拆分时会得到多余的第十列。
- 坐标未改变。对 ASCII 输入，两个方向均以原输入为参照，使用**从 1 开始、左闭右开**的区间 `[Query Start, Query End)`。起点包含，终点不包含，终点最大可为输入长度 + 1。终点减起点等于 Element Length。方向 `1` 表示 `+`，`0` 表示 `-`。手工示例 `[1, 4)` 覆盖位置 1 至 3。注意这与 `query` 从 0 开始的未命中序号不同。

## Rust 接口

将本库作为依赖后，以下示例只查询内嵌的公开元数据：

```rust
use placecare::place_search::Search;

let rows = Search::query_elements_by_id(&["-300CORE", "not-a-key"]);
assert_eq!(rows[0].as_ref().unwrap().ac, "S000001");
assert!(rows[1].is_none());
let rows = Search::query_elements_by_ac(&["S000001"]);
assert_eq!(rows[0].as_ref().unwrap().id, "-300CORE");
```

两个方法均返回 `Vec<Option<placecare::place_desc::SeqDesc>>`。CLI 只选取三个字段；`SeqDesc` 自身的 `Display` 仍输出 12 列表头和数据行。`placecare::io::RecordDesc` 新增 `try_from_file`、`try_from_reader`、`try_from_records` 和 `try_from_string`，均返回 `std::io::Result<Vec<RecordDesc>>`。旧 `from_*` 方法仍会在错误时 panic。`Search::search_elements` 现在遇到首个错误即返回，不再把部分成功当作全部成功。

## 如何引用 placecare

Lau, Z. (2026). *placecare* (Version 2.0.0) [Computer software]. Bio-Here. [发行版 v2.0.0](https://github.com/bio-here/placecare/releases/tag/v2.0.0)。

可用[引用文件](CITATION.cff)或[下载 BibTeX](https://bio-here.github.io/zh/citation#placecare)。使用 PLACE 数据时，请另引 [PLACE 论文](https://doi.org/10.1093/nar/27.1.297)，并记录 `placecare --data-info` 输出的源文件摘要。

# 协议

- 软件代码：[MIT](LICENSE)。
- PLACE 原文及内嵌的派生数据库：[CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/)。再分发请保留署名，详见[数据说明](PLACE-DATA.md)。

从当前源码构建的程序可用 `placecare --data-info` 离线查看数据出处、校验值和许可。旧版二进制可能不支持此选项。

> PLACE © National Institute of Agrobiological Sciences licensed under CC Attribution-Share Alike 2.1 Japan
