# 本仓库的书源适配与打包指南

Koma 主项目制定[书源接口规范](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md)。独立开发可从[制作指南](https://github.com/honjow/Koma/blob/master/docs/source-package-sdk.md)和[离线示例](https://github.com/honjow/Koma/tree/master/examples/offline-source)开始。

本文说明本仓库如何使用 Rust SDK 实现站点适配、验收素材、测试和发布。下文的工程结构、宏、脚本及收录要求只适用于本仓库。

## 站点逻辑与宿主边界

遵循 Koma 主库的[站点规则归属](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#站点规则归属)。站点的占位图、接口结构、业务错误、标题、段落排版及图像还原规则由源维护。禁止依赖 App 按名称、包 ID、版本、域名、路径片段、文件名、私有字段或固定文案识别站点。诊断也不得为单站解析、打印业务响应。

- 占位图只在本源的封面提取处判定，分别验证真实封面、占位图、带查询串的地址和正文图。
- 文字页优先使用 [`source_text_layout_v1`](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#正文与图片)。延迟页按原页表请求的模板返回，旧宿主和更新前保留的页表继续使用原协议。
- 图片还原使用随包处理器。需要解压或保留部分格式时检查 `source_image_input_v1`。反向验证缺少该能力时的行为，以及缓存、下载、旧离线文件不会二次还原。
- 提交前检查同类输入在其他源中仍可用。若确需扩展宿主，先定义与站点无关的输入、限制、失败行为和兼容策略，再更新本仓实现。

## 创建与构建

从仓库根目录运行，准备 Bash、Rust 和 Cargo、jq、Python 3 与 Pillow。下文解包示例还使用 unzip。移植前先做[源码对照](#移植前的源码对照)。

```bash
rustup target add wasm32-unknown-unknown
./build.sh --scaffold mysource
```

[脚手架](../scripts/scaffold-source.sh)接受匹配 `^[a-z][a-z0-9_]*$` 的新名称，生成 crate 和操作骨架，更新根 Cargo.toml 及 [build.sh](../build.sh) 的 `SOURCE_ENTRIES`。维护已有源时跳过创建步骤。

1. 编辑 `sources/mysource/src/lib.rs`，替换占位地址和资料，实现声明的操作。登记行依次为源名、目录名、成人标记和最低 Koma 版本，按实际内容和必需能力核准。
2. 在同目录创建 `metadata.json`。生产源至少提供 `{"homepage":"https://example.org/"}` 中的 homepage，换成核实过的官方 HTTP(S) 前台地址，保留必要路径。不要从详情 URL 推断，也不要填 API 域名。主页不授予访问或会话权限。
3. 按[素材规范](#素材制作与验收)准备图标和来源说明，保留上游许可、署名及移植依据。新增 workspace 成员时先用 Cargo 更新并核对 Cargo.lock，再使用锁定构建。

```bash
cargo check --release --target wasm32-unknown-unknown -p koma_mysource_source
./build.sh --check-registry
./build.sh --source mysource
```

单源构建默认同时构建运行器。单独检查文案可运行 `python3 scripts/check_copy_style.py --source-dir sources/mysource`。输出见[分发](#distribution)，随后[验证成包结果](#testing)。

## 书源声明

`SOURCE_INFO.description` 与本地化的 `source.description` 采用**客观百科陈述体**，用一两句准确事实说明站点的发行主体/作者、载体与语种，以及可核实的代表作品或核心书目特点。只有影响实际可读范围时，才简短交代付费、会员或地区限制。

- 必须交代主语与站点/作者身份，不能以“收录……”“除了……”“以……为主，……”等无主语片段开头。
- **严禁复读书源名称与“XXX是XXXX”定义句**：开篇不得重复书源卡片自身的名称或别名，也不得以“XXX是……”“XXX为……”句式起笔；直接用事实主语定性定位。
- **不得为凑字数删减真实信息或写成小作文**：保留可核实的代表作品、连载年份、版本分列（分话/单行本/番外）、镜像路线、原站评论与读写额度限制；单篇剧情介绍精炼到核心设定即可，避免冗余背景堆砌，也禁止用空泛套话替代实际内容。
- **严禁故事体/煽情宣传文案**：禁止设问句、感叹句、省略号（`？`/`！`/`……`，作品正式标题自带除外），禁止“从……到……”“把……画成/画进……”“在这里”“闹剧”“鸡飞狗跳”“过起日子”等小说腔、导读腔或场景倒装句。
- **严禁功能套话与跨源复读**：禁止“支持浏览/搜索/阅读”“支持阅读原站公开发布的章节”“可读原站公开的章节”“按话追更”“随章节追更”“以原站规则为准”“免费阅读”等无信息量套话。
- **严禁对已通过校验的既有百科描述做无故全仓重写**。合并或构建前必须通过 `python3 scripts/check_copy_style.py`（已接入 `build.sh --check-registry`）。

同一版本的零参 `source_info` 保持固定基准文案，多语言资料从同一文案目录投影。保留旧宿主能读取的固定简介。改动后实际执行最终 WASM 的 `source_info`，核对描述、源 ID 与版本，不能只改未被真实导出使用的常量；源目录 README 的用户备注同步更新。纯文案修订不改变访问权限、账号身份、解析、功能和图标。

| 内容 | 作者维护的位置 |
| --- | --- |
| 包身份、显示和安装版本 | 源的 `SOURCE_INFO`、`metadata.json` 中的显示资料和 `build.sh` 登记项 |
| 网站访问和会话 | 源实现或 `metadata.json` 中的 `requestLimits`、`websitePolicy` 和认证声明 |
| 作品与章节身份 | `metadata.json` 中的 `identity`。已有源的章节旧 ID 规则写成 `identity.chapter` |
| 目录、页表和交互能力 | 源的 WASM 操作及 SDK 类型，按 [Koma 源运行时 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md) 声明 |

`identity.chapter` 沿用原有规则对象，例如
`{"workPrefix":"manga:","chapterPrefix":"chapter:","chapterSeparator":":","titleSeparator":"#"}`。
打包器把它写入已发布客户端认识的 `websitePolicy.chapterIdentity`。
原有写法仍可打包，每个源只声明一份。书源更新后保持作品和章节标识稳定，
确有历史标识变化时使用该规则衔接已有进度和下载。

订阅索引只公开 `mihonSourceIds` 字符串数组，便于未安装时查找原书源。作品、章节与页序转换只读取安装包的规则。

若源可读取 Mihon 扩展所记录的同一目录，在 `identity.mihon` 声明对应的十进制来源编号字符串（`sourceIds`）及 `work` 路径规则。规则去掉站内地址的 `pathPrefix` 与可选 `pathSuffix`，将剩余标识加上 `idPrefix` 与可选 `idSuffix`，交给现有详情接口。若 Mihon 同时记录 `/works/123/` 与 `/works/123/标题`，作品规则可保留 `pathSuffix: "/"` 并声明 `pathTitleAfterId: true`。宿主只取标题前的稳定标识。裸 ID 可用空前缀。固定查询键写进路径前缀，源记录完整地址时可声明固定 HTTPS 前缀。变量部分是普通标识或路径，一些源使用逗号分隔标识。宿主只把转换后的标识传给书源自己的接口。可选 `chapter` 使用同样规则，生成的标识须存在于该作品当前目录。可用 `pathIdSegment` 指定变量路径按斜杠拆分后的稳定标识位置，`0` 指第一段，`-1` 指最后一段。固定前缀为空时，两种带或不带首个斜杠的写法均支持。章节 ID 包含可变页数时，`targetIdSegment` 可声明按冒号拆分后从 0 开始的稳定标识位置。只有确认两端图片顺序一致才设置 `samePageOrder: true`。打包器输出可选字段 `mihonImport`，旧客户端仍通过原操作浏览和阅读。章节地址包含作品 ID 和章节 ID 时，可用固定 `pathWorkIdSeparator` 分隔两者，适用语义见 [Koma 源运行时 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#作品与章节身份)。

站点行为由对应书源实现或声明，宿主按通用合同执行。包内规则与认证授权各有自己的校验，
一条站点声明不会授予访问凭据或跨域会话的权限。

新增能力按 [ABI 扩展与兼容](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#扩展与兼容) 接入。

读取需要最终跳转地址的官方页面时，在 `websitePolicy.responseUrlOrigins` 登记精确 HTTPS origin，协商 `source_http_response_url_v1` 后用无正文 GET 的 `includeResponseUrl` 读取 `responseUrl`。跨域请求仅发送公开请求头。

官网网页登录令牌用 `authentication.webToken` 声明单个存储键、本站 API 和只读身份验证路径。协商 `source_web_token_v1` 后获取私有会话代标识，用 `webTokenGeneration` 发起授权 GET。书源保持站方章节授权规则，不能把账号材料放入页表或设置。

读取原站评论的源在 `metadata.json` 的 `comments` 声明 `version: 1` 及真实支持的 `manga`、`chapter`，用 `koma_source_comments_export!` 导出读取操作。请求、响应、分页及旧版兼容按 [原站评论 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#原站评论)。
其中作品和章节的外部标识归身份约定，网站访问的声明归访问策略。宿主运行时能力沿用
`hostFeatures` 协商。索引展示和安装所需字段由同一份源资料生成。

镜像设置是站点选择，不只是API基址。提供镜像选择的源必须在 `websitePolicy.homepageChoices` 中为同一设置声明每个取值对应的可浏览主页，并让当前镜像同时决定API、公开封面、图片CDN、阅读页和普通WebView入口。任何仍回落到默认域的公开资源都视为镜像未完成；宿主会按该声明打开右上角WebView，未声明时只能回退包默认主页。验证必须在直连网络下分别选择默认站与镜像：WebView应落到所选站点，列表和详情封面应来自所选镜像自己的资源域并完整解码。

发布前按包的最低支持版本验证基本使用路径。当浏览或阅读确实依赖新版能力时，提高源登记的
最低 Koma 版本，包清单和订阅索引由打包器写入同一值。可选扩展按宿主能力启用。
依赖能力的正式宿主尚未发布时，候选包不进入公开索引。

## 网页与图片请求

### 验证页 UA

验证页 UA 由宿主根据 ArkWeb 环境生成。书源不应以普通 HTTP 请求头覆盖验证页 UA。需要原生 UA 时，先核实实际站点行为，再按精确 origin 声明 `websitePolicy.systemWebAgentOrigins`。分别检查验证页、Cookie 以及应用重试原请求的结果。

普通图片请求可显式采用 [image_headers](../sdk/src/image_headers.rs)。按实际来源配置 Referer，分别选择源隔离 Cookie 和获授权网页会话。

### WebView fetch bridge

原生请求被站点拒绝、但验证后的 WebView 会话可读取时，可声明 `websitePolicy.webFetchBridge: true`，沿已有精确同源授权使用隐藏 WebView。旧 `source_web_fetch_bridge_v1` 保留无正文 GET → 200 `bodyText` 的文档回放。

需要表单或二进制数据时，先协商 `source_web_http_v1`，再逐请求显式设置 `webFetch: {version: 1}`。新通道支持 GET、HEAD、POST、PUT、PATCH、DELETE，返回真实 HTTP 状态；GET/HEAD 禁止正文。正文类型、响应类型、预算和引用作用域遵守唯一 [Web HTTP ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#网页请求)。未显式选择本通道的 POST 等仍走原生路径；Web 请求已发出后不得转原生重放。

启用前须在真机验证列表、封面、详情、章节和阅读图片，并按实际依赖声明最低正式 App 版本，不能只声明就发布。

## 素材制作与验收

每个源目录放置且仅放置一个本地图标文件，不能使用符号链接，文件名为 `icon.png`、`icon.jpg`、`icon.jpeg`、`icon.gif`、`icon.webp` 或 `icon.ico`。不得使用漫画封面或占位图。[打包校验](../scripts/validate-source-icon.py)要求图标非空、可解码，文件不超过 1 MiB，总像素不超过 1,048,576。清单的 `icon` 指向包根的实际文件名，索引发布相同字节与扩展名。

素材制作规范：以站点官网或站点正式发布的标识原件为素材。上游扩展的图标只用于
核对站点身份。成品必须是边角完整的正方形，去除任何阴影、额外底板与圆角
蒙版，由 App 负责界面所需的圆角显示。保留官方图案、字形与画面自带的
填色，缺少已核实的原件时保留待验状态。

素材制作与验收流程：选取素材前，主代理和执行子代理各自实际读取本段。
每张图标依次打开官方原件、处理稿和最终可安装包内的实物，在浅色和深色
背景核对真实身份、正方形边界、阴影、蒙版和留白，并在 App 书源列表检查
真实呈现。来源、尺寸、解码及哈希只能辅助检查。保留图案与文字原形，低清
素材只做保持原形的必要恢复。处理依据和前后证据记录在 ASSET_SOURCES.md。
单张返工保留其他已验收稿件。新生产包保留既有来源身份和用户数据。

## 移植前的源码对照

1. 固定上游扩展版本。从入口追到实际请求和结果，列出分类、筛选、搜索、
   分页、目录、阅读、登录和设置，以及默认值、适用条件和停止条件。
2. 在该源 README 按行为记下上游实现、Koma 调用位置与源内消费位置。
   逐项核对请求形状、分支、默认值和结果语义。比如分页要对照宿主传入的
   `args.page.cursor` 与源的实际读取处。通用栏目和提示使用界面语言；
   没有独立首页的参考不能把热门首屏包装成首页。
3. 实现后沿同一调用链复核。删改或适配写明代码位置及依据；漏项标为
   未完成。交付验证沿用项目现行规则。

同一上游框架的不同站点可能对缺失字段有不同解释。按上游入口选择规则，单独核实阅读权限。参见 [Comic Zenon 移植对照](../sources/comiczenon-ja/README.md#移植前的源码对照)。

## Required image processors

When a source must restore encoded responses or rearrange decoded pixels, use
the [source-owned image processor ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#书源随包图片还原-v1).
Declare `requiredImageDecodes: ["wasm_image_v1"]` in `metadata.json` and set
the registry's minimum app version high enough for every required feature.
Define a separate Rust workspace `cdylib` outside
`sources/` and set `wasmBuild.imageProcessorCrate` to its Cargo package
name. Keep its exported library name equal to the default Cargo name. The
standard build compiles it with an 8 MiB guest memory limit, embeds it in
`source.wasm`, and hashes the complete file after embedding. Include the
embedded module in any `wasmBuild.maxBytes` limit.

Use the same `get_image_request` handler for covers and pages. Return optional
`requiredImageDecode` stages in the resolved descriptor and check
`source_required_image_decode_wasm_v1` before emitting them. Verify normal
images, each required stage, and the actual offline download in the host.

## Architecture

宿主调用 WASM 导出，书源通过受控 import 访问 HTTP 或 HTML 解析器。使用 [SDK](../sdk/README.md) 的 `#![no_std]` 骨架时，将操作的 `data` 写到有界缓冲区，由 SDK 包装结果。导出名见[操作与导出名](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#操作与导出名)。

## Template Structure

以[脚手架生成的源码](../scripts/scaffold-source.sh)为准。维护 `SOURCE_INFO` 和 `SOURCE_CAPS`，按声明实现 `run_*`。新建或修改目录解析时，`run_get_chapters` 返回 `ChapterResult<'static>`，标准导出使用 `koma_source_sdk::koma_source_exports!("mysource", typed_chapters);`。

### What the macros provide

After `koma_source_buffers!`, these buffer accessors are available:
- `response_buffer()` — result buffer for writing responses
- `payload_buf()` — `&mut [u8]` for building output JSON
- `http_out()` — `&mut [u8]` where host writes HTTP responses
- `body_buf()` — `&mut [u8]` for decoded body
- `http_req_buf()` — `&mut [u8]` for building HTTP requests
- `scratch_a()`, `scratch_b()` — temporary working buffers
- `payload_slice(len)` — immutable view of payload_buf

After `koma_source_helpers!`, these functions are available:
- `write_error(op, code, msg) -> u32` — write error response
- `write_success_payload(op, len) -> u32` — write success from payload_buf[0..len]
- `read_request(ptr, len) -> Option<&[u8]>` — borrow request bytes, without JSON validation
- `trim_ascii(bytes) -> &[u8]` — trim whitespace
- `decode_json_body(resp) -> Result<usize, FetchError>` — decode the response envelope into body_buf
- `fetch_get(url, referer) -> Result<usize, FetchError>` — HTTP GET + decode in one call

After `koma_source_exports!("name", typed_chapters)`, the standard operation exports are generated. Comments and authentication have separate export macros.

### Strict request and transport boundaries

For new ports, the opt-in SDK source_protocol module validates complete request
syntax and direct selected fields before HTTP. Its direct/raw_string/text helpers
distinguish absent from non-string or duplicate identities (including escaped key
aliases); legacy json_utils extraction helpers do not provide that guarantee.
text reuses plain_text::decode_json_content: decode a JSON search string before
URL encoding it, rather than encoding its literal escape bytes. feature reads
only the actual hostFeatures array. Existing sources are not silently switched.

前台网页验证与健康检查分开验收。健康检查只记录状态，不能在后台弹窗。
对已确认使用 Cloudflare 的网页源，核对列表、搜索或章节实际请求的 HTTPS
站点，在 `web-session-origins.json` 逐项列出可供用户验证的准确来源。
不要从首页推导其他子域，不授权图片 CDN、独立 API 或跳转到的第三方站点。
仅声明来源不会修复被吞掉的错误。自定义 HTTP 映射在转为站点错误前用
`source_protocol::is_web_challenge` 识别宿主明确的挑战，并保留
`challenge_required`。用最终包对照带信号与不带信号的 403，检查无信号
时仍按原拒绝或登录流程处理。正常联网和受控回放均不能代替真实挑战验收。

source_protocol::body preserves HTTP refusal/rate status first, then checks the
Host's top-level ok completion, and reuses decode_json_body_into. For HTTP 403,
only the Host's strict top-level accessSignal:"challenge_required" becomes the
existing challenge_required error; absent or unknown string signals remain
forbidden. Nested fields and body text never promote a denial to a challenge;
duplicate or non-string accessSignal fields are invalid transport data and
return network_error. Other HTTP statuses retain their original mappings.
http::RequireSuccess uses this same policy. A 200 response
whose body transfer failed (ok:false, response_body/network_error) remains a
network error, not a site parse error. Site HTML parsing happens only after a
complete body. This centralizes the direct/duplicate/type checks already used
by strict catalogue sources without changing the legacy SDK helper behavior.

## JSON Request Formats

The table shows only `args`. For the full request see [Testing](#testing).
For a pageable listing the first cursor is `null`; subsequent calls use the
returned cursor unchanged. A source with numbered pages can return a decimal string such as `"2"`.

| Operation | Request JSON |
|-----------|-------------|
| search | `{"query":"one piece","page":{"cursor":null,"limit":20},"filters":{}}` |
| get_manga | `{"mangaId":"manga:slug"}` |
| get_chapters | `{"mangaId":"manga:slug","page":{"cursor":null,"limit":100}}` |
| get_pages | `{"chapterId":"chapter:slug:001"}` |
| get_image_request | `{"pageId":"manga:slug","url":"https://example.org/"}` |
| get_listings | `{}` |
| get_manga_list | `{"listingId":"popular","page":{"cursor":null,"limit":20},"filters":{}}` |
| get_home | `{}` |
| get_filters | `{}` |

Read identities from the actual `args` object. For image requests the App sends the work ID as `pageId` for a cover and the stable page ID for a reader page. When a listing already knows a public cover URL and all its GET headers, include
the complete `cover.headers` in that listing response, as described in the [cover contract](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#封面和图片请求). Use an empty object for public covers without extra headers and omit the field for dynamic authorization. Reuse the listing's mirror or other already known inputs. Do not re-read a
session or fetch a detail page per cover. Keep the old resolver for older hosts
and for covers that actually need a ticket, session, or special transport.

`get_pages` and `get_image_request` may also receive optional `mangaId` and
`mangaUrl`. A bookshelf record without a provider URL uses Koma's internal
`source://<sourceId>/<mangaId>` locator. The App omits it for image requests and
may pass it to `get_pages`; either way, a source must treat any `source://` value
as "no URL" instead of parsing it as a detail page. Validate a detail URL only
when it is a real site URL, and bind identity through `mangaId` when the URL is
absent or internal. Do not fail a request merely because the optional URL is an
internal locator.

## JSON Response Formats

You build response JSON in `payload_buf()` using `write_bytes` and `append_json_escaped`.

### search

```json
{
  "items": [
    {
      "id": "manga:slug",
      "title": "Title",
      "subtitle": "Alt title (optional)",
      "cover": {"kind": "url", "url": "https://example.org/cover.jpg", "headers": {}},
      "authors": ["Author"],
      "status": "ongoing",
      "contentRating": "safe",
      "sourceTags": ["tag1"]
    }
  ],
  "page": {"hasMore": false}
}
```

### 可选列表补充信息 listInfo

每个列表 item 可在协商 `source_manga_list_info_v1` 后带有序 `listInfo`，最多3项：
`{"type":"text","text":"第123话","label":"更新"}`（label可省）或
`{"type":"tags","items":["冒险","奇幻"]}`。均为纯文本，不传HTML或宿主样式。
先分别核对热门、最新、搜索和新增栏目的真实列表回包，确认同卡可用的作者、状态、最新章、
更新日期、评分、热度与题材。优先选用有区分度的真实字段，相同信息只显示一次。
省略可用字段时记录实际原因，如字段含义无法确定或显示上限已满。
作品卡片的元数据优先使用简明文字，例如「8 条回复」和「128 次收藏」。
符号含义明确且更便于扫读时可用单色文本字符，例如 `★ 4.8` 表示评分，
`▤` 表示章节，`◷` 表示更新时间。保留原数值和单位，在实际卡片核对单色字符、
文本分行和省略效果，确保不同信息容易区分。
SDK公开 `list_info::ListInfo` 和 `list_info::append(dst, cursor, request, entries)`；
在当前 item 的闭合花括号前调用。无 feature 时不写字段；协商后显式传空 entries
写 `listInfo:[]`，表示源主动关闭旧字段摘要；不调用helper才表示缺省fallback。
UTF-8按编码字节限制：text512、可选label96、tags1至8条且每tag96。
空白项、无效UTF-8、超限和容量错误拒绝整段optional；helper预检后原子追加，
Err不改已有buffer或cursor，调用方应省略增强并保留原item，而非丢弃正常列表。
原JSONv1及ID/封面/顺序/设置/旧字段保持；只复用当前列表已取到的资料，不增加HTTP。
显示标签和源文本仍由源提供普通 UTF-8 字符串；需要多语言时显式使用下述 Catalog，不从内容语言或 HTTP 请求头猜 UI locale。
宿主对坏optional可容错忽略；不得把它当整个列表无效。可选增强不提高最低App，
发布必须有新的源patch；复用真实列表原件核新实际WASM和无feature旧输出。
缺省摘要复用subtitle、作者/已知状态及明确的内容tags；旧sourceTags可能只是来源标记，
不得默认当题材展示。需要其它内容或顺序时由源返回listInfo；显式空数组关闭自动摘要。

### 可选书源界面文案本地化

SDK 与打包器共用 `metadata.json` 中的文案目录。以下示例为画质设置提供三种译文。

```json
{"localization":{"version":1,"defaultLocale":"zh-Hant","messages":{
  "settings.quality.name":{"zh-Hant":"圖片品質","zh-Hans":"图片质量","en":"Image quality"}
}}}
```

标准 `Source` 的 typed 请求（如 `SettingsRequest`）用 `raw_json()` 取得完整原信封，
在原方法内按显示字段显式调用，不重造 `args` 信封：

```rust
use koma_source_sdk::{localization::Catalog, runtime::Context, source::SourceError};
let context = Context::from_request(request.raw_json());
let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))
    .map_err(|_| SourceError::source_error("invalid localization metadata"))?;
let mut buffer = [0u8; 256];
let label = catalog.text(&context, "settings.quality.name", "Image quality", &mut buffer)
    .map_err(|_| SourceError::source_error("localization output failed"))?;
// label 为缓冲内 &str；用原 JSON 转义写出器写 label.as_bytes()，响应字段仍是普通字符串。
```

Host 同时提供 `source_localization_v1` 与合法 `environment` 时，Context 才读取 UI 语言。
`localeFallbacks` 必须与该语言完整 canonical 链逐项一致，不能缺项、额外、重复或乱序。
Catalog 按精确→保留脚本的地区/脚本→语言候选，再到明确 `defaultLocale` 与字段 literal 回退；
缺环境的旧 Host 仍走 defaultLocale→literal，目录缺失/未知版本走 literal，不猜英语或内容语言。

打包器仅将 `source.name`、`source.description`、`source.author` 及已有 credentials 认证的
`authentication.usernameLabel/passwordLabel` 投影到可选 `presentation.texts` 的
`name/description/author` 及同名认证显示角色，
并由同一 name 资源生成旧 `localizedNames`；冲突打包失败。没有显式 `source.name` 时，旧名称继续
使用原 `localizedNames` 及其回退，不受新增简介默认语言影响。翻译投影不按 UI 语言改写固定
SourceInfo 或认证声明；作者随源版本修订基准简介时应同步译文。无资源沿旧值，不增加 ZIP 附件或 UI/授权权限。每 key 最多16个原始 locale项；名称、作者和认证
译文沿单行128 UTF-16限制，输出仍受调用方缓冲与原字段预算约束。详见 [SDK用法](../sdk/README.md#书源文案与调用语言环境)。

本地化是可选增强，不单独抬最低 App；未接 Catalog 的旧源无需改写。只翻译源自编的显示文案，
不翻译业务 ID、option value、default、scope、游标、URL、正则或网站正文。旧字符串选项在接入前
须显式固定与旧请求一致的 ID/value，保持保存值、默认值、顺序与行为，不递归翻译任意字段。

### get_manga

```json
{
  "manga": {
    "id": "manga:slug",
    "title": "Title",
    "alternateTitles": ["Alt Title"],
    "description": "Description text",
    "cover": {"kind": "url", "url": "https://example.org/cover.jpg", "headers": {}},
    "authors": ["Author"],
    "artists": ["Artist"],
    "status": "ongoing",
    "contentRating": "safe",
    "language": "zh",
    "tags": ["Action", "Comedy"],
    "links": [{"kind": "source", "url": "https://example.org/"}]
  }
}
```

### get_chapters

New sources and changes to an existing chapter parser use the typed SDK export.
The chapter handler returns `ChapterResult`, whose successful value can only be
created through one of these SDK entry points:

- `ChapterResponse::single` for one chapter.
- `ChapterResponse::ordered` for a complete, verified catalog with an explicit
  `ChapterOrder::OldestFirst` or `ChapterOrder::NewestFirst`. It preserves the
  returned array's order and assigns reading positions independently of titles.
- `GroupedChapters` for mixed, paginated, or partially verified catalogs. Each
  `push` requires `ChapterPlacement::InGroup { group, position }` or
  `ChapterPlacement::ManualOnly`. Positions are nonnegative and unique within
  each group and span all catalog pages. Where the provider cannot distinguish
  equal positions, leave those entries manual or split the sequence at the
  ambiguous boundary. Use `ManualOnly` for entries whose
  order cannot be verified and leave manifest `chapterOrder` unset when using
  grouped catalogs.

With `chapter_reading_order_v1` negotiated, an explicit `ManualOnly` serializes
`continuationEligible:false`. Omitting that exclusion would let the host treat
an entirely manual catalog as legacy input and infer unintended neighbors.
Without negotiation, retain the original unextended output; this does not make
ordinary `ChapterResponse::single` entries implicitly manual-only.

Reading positions come from the complete provider catalog with a verified direction,
not from chapter numbers, titles, dates or the App's display reversal. Missing or
repeated display numbers and titles do not make a chapter `ManualOnly`. Preserve
different business IDs; collapse repeated occurrences of the same verified chapter
identity without deleting distinct chapters or editions. Keep positions stable
across catalog pages and App display/filter settings. A source preference that
explicitly changes the catalog sort basis retains its upstream reading semantics.
Separate reading groups only
for actual provider editions or sections; a missing number is not a group boundary.

For sources with custom WASM exports, use
`koma_source_chapter_export!("name", run_get_chapters)` for this operation.
The macro also accepts the source's existing error writer and ABI request reader
to retain structured error information and existing request validation.
Sources using the full export macro can pass the error writer as the third
argument. Existing sources migrate when their chapter parsers change.

Run `cargo check --locked --release --target wasm32-unknown-unknown -p <crate>`
to catch missing placements or a raw success return before building WASM.
Replay a saved provider catalog to check real chapter IDs, display order, and
neighbor transitions, including pagination or mixed sections when present.
The SDK uses the existing JSON ABI and emits explicit reading positions only
when the host advertises `chapter_reading_order_v1`.

```json
{
  "items": [
    {
      "id": "chapter:slug:001",
      "mangaId": "manga:slug",
      "title": "Chapter 1",
      "chapterNumber": "1",
      "volumeNumber": null,
      "language": "zh",
      "publishedAt": null,
      "updatedAt": null,
      "pageCount": 20
    }
  ],
  "page": {"hasMore": false}
}
```

### get_pages

```json
{
  "pages": [
    {
      "id": "page:0",
      "index": 0,
      "image": {"kind": "url", "url": "https://example.org/"}
    }
  ]
}
```

Network images use nested `image.url`.

#### 页表与图片预载

`get_pages` 返回完整、有序的页身份和图片描述。原站的章节接口一次就返回整章图片地址时，直接使用这些地址。需要逐页请求 HTML 或接口才能得出图片地址时，页表只读取提供页数和定位信息的目录文档，将各页解析留到已有的 `get_image_request`。

书源不得在进入阅读器前逐页请求整章来收集图片地址。每次 `get_image_request` 只处理宿主指定的那一页，阅读器按用户设置的页数和网络条件安排预载，下载队列沿用同一逐页解析入口。单页请求失败只影响该页，由宿主负责重试。验收分页源时，用长图集确认入场请求数不会随总页数增长，再阅读首、中、末页核对顺序和完整性。

### get_image_request

```json
{"url": "https://example.org/", "headers": {"Referer": "https://example.org/"}}
```

Declare `image_request: true` when the source must resolve a page URL or supply headers such as Referer.

### get_listings

```json
{"listings": [{"id": "popular", "name": "Popular"}, {"id": "latest", "name": "Latest"}]}
```

### get_manga_list

Same format as search response. Read `args.listingId`, `args.page.cursor` and `args.page.limit`.

## Building JSON Responses

Write only the operation data. The success helper supplies the envelope. This fragment accepts a decoded UTF-8 title and a fixed example ID.

```rust
fn search_result(title_bytes: &[u8]) -> u32 {
    let p = payload_buf();
    let mut c = 0usize;  // cursor

    // Each write_bytes/append_json_escaped returns false on overflow
    let ok = write_bytes(p, &mut c, br#"{"items":[{"id":"manga:1","title":""#)
        && append_json_escaped(p, &mut c, title_bytes)  // escapes " \ etc.
        && write_bytes(p, &mut c, br#"","cover":{"kind":"none"}}],"page":{"hasMore":false}}"#);

    if !ok {
        return write_error("search", "internal_error", "buffer overflow");
    }
    write_success_payload("search", c)
}
```

### Key JSON utilities

| Function | Purpose |
|----------|---------|
| `write_bytes(dst, &mut cursor, src)` | Write raw bytes, advance cursor |
| `append_json_escaped(dst, &mut cursor, src)` | Write bytes with JSON escaping (handles `"`, `\`, control chars) |
| `write_usize(dst, &mut cursor, val)` | Write a number as ASCII digits |
| `write_url_encoded(dst, &mut cursor, src)` | URL-encode bytes |
| `extract_json_string(data, key)` | Find `"key":"value"` in JSON, returns the value bytes |
| `extract_json_number(data, key)` | Find `"key":123` in JSON |
| `JsonArrayIter::new(data, key)` | Iterate `"key":[{...},{...}]` |

## HTTP Requests

[SDK 请求构造器](../sdk/src/lib.rs)返回写入长度，容量不足时返回 `None`。GET 的额外请求头使用键值对。POST 的第三个参数是正文，最后一个才是 Referer。以下片段在脚手架模块中使用，返回解码后的正文长度。

```rust
use koma_source_sdk::{build_get_request, build_post_request, host, source_protocol};

fn fetch(url: &[u8], json: Option<&[u8]>) -> Result<usize, &'static str> {
    let n = match json {
        None => build_get_request(http_req_buf(), url, None, &[(b"Accept", b"text/html")]),
        Some(body) => build_post_request(http_req_buf(), url, body, b"application/json", None),
    }.ok_or("request_overflow")?;
    let len = host::http_request(&http_req_buf()[..n], http_out())
        .map_err(|_| "network_error")?;
    source_protocol::body(&http_out()[..len], body_buf())
}
```

简单 GET 可使用宏提供的 `fetch_get(url, referer)`。需要严格区分验证、拒绝与传输失败时，采用上面的 `source_protocol::body`。二进制响应与分块访问见 [SDK 数据通道](../sdk/README.md#可组合宿主操作)。

## HTML Scraping

将解码后的 HTML 正文交给 `html_parse`。使用上节的 `fetch` 时，成功后取 `&body_buf()[..len]`。选择器返回元素句柄，`html_text` 和 `html_attr` 返回写入字节数。用切片长度提供容量，退出前释放元素和文档。

```rust
fn first_title(html: &[u8], out: &mut [u8]) -> Result<usize, i32> {
    let doc = host::html_parse(html)?;
    let result = host::html_select(doc, b"a.title").and_then(|item| {
        let text = host::html_text(item, out);
        host::html_close(item)?;
        text
    });
    host::html_close(doc)?;
    result
}
```

## Source Settings

在 `SOURCE_CAPS` 启用 `settings`，由 `run_get_settings` 返回表单定义。业务操作从请求顶层 `settings` 读取快照，按类型核实保存值，缺省时使用声明的默认值。`get_settings` 的顶层设置为空，迁移设置时按[设置协议](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#书源设置)读取可选的 `args.settingValues`。不要调用旧的 `host::get_setting`。账号、Cookie 和令牌按[书源登录](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#书源登录)处理。

## Testing

本地运行器支持普通 HTTP 和最多 5 项的串行批量 HTTP；请求组先整体校验，逐项保留 HTTP 结果及顺序。`bodyBase64` 与 `body` 都按 UTF-8 原文发送，字符串 `bodyBase64` 优先，其次为字符串 `body`，不进行 Base64 解码。私有会话仅支持只读本地时钟（clock），其他会话操作和 Java 正则返回 `host_feature_required`，不能据此判书源故障。

批量验证时可设置 `KOMA_COVERAGE_DENIAL_DIR`，由调用方按源 ID 与包 SHA-256 分配独立目录。该选项只保存完整请求身份的 SHA-256 空标记，收到 401、403、429 后抑制同一请求；400 和传输失败不写拒绝标记。目录不可写或头部身份有歧义时停止联网。调用方须在守卫不可用时停止该轮，并将抑制、能力缺失与真正站点样本分开；默认不启用，不改变普通请求行为。

### Individual operations

从本次生成的包提取最终模块，尤其是嵌入图片处理器的源。以下命令在仓库根目录的 Bash 中执行，按实际包名和站点替换版本、关键词及 ID。

```bash
DEV=./target/release/koma-source-dev
PKG=dist/sources/mysource/mysource-0.1.0.koma
mkdir -p .hermes-artifacts
OUT=$(mktemp -d .hermes-artifacts/run.XXXXXX)
WASM="$OUT/source.wasm"
unzip -p "$PKG" source.wasm > "$WASM"
"$DEV" info "$WASM"
SOURCE_ID=$(unzip -p "$PKG" manifest.json | jq -er .id)
run_source() {
  local request
  request=$(jq -cn --arg id "$SOURCE_ID" --arg op "$1" --argjson args "$2" \
    '{type:"request",version:1,sourceId:$id,operation:$op,args:$args,settings:{},hostFeatures:[]}') || return 1
  "$DEV" run --op "$1" --request "$request" "$WASM"
}
run_source search '{"query":"one piece","page":{"cursor":null,"limit":20},"filters":{}}'
run_source get_manga '{"mangaId":"manga:slug"}'
run_source get_chapters '{"mangaId":"manga:slug","page":{"cursor":null,"limit":100}}'
run_source get_pages '{"mangaId":"manga:slug","chapterId":"chapter:slug:001"}'
```

[运行器](../tools/koma-source-dev/src/host.rs)只自动补缺失的 operation。逐步检查错误和返回值，把真实 ID 传给下一步。需要图片解析时再传实际 pageId 和 url。空 hostFeatures 用于检查兼容路径，按实际宿主能力补测协商结果。另核对翻页、空结果、恢复、图片解码及应用内阅读。

`"$DEV" test-all "$WASM"` 使用固定查询和简化请求，可能跳过依赖结果的操作。它不能证明真实请求链可用。可用 `"$DEV" serve "$OUT" --port 3010` 调试该目录中的 WASM。

## Common Pitfalls

- 在 Rust 中用 `"最新".as_bytes()` 表达非 ASCII 文本。动态文本先解码，再按输出用途做 JSON 转义或 URL 编码。
- 检查每次缓冲写入的结果，溢出时返回错误，避免截断 JSON 或悄悄丢弃条目。

### HTTP response format
The host writes a JSON envelope to `http_out`, not a raw HTTP status line or headers:

```json
{"ok":true,"status":200,"bodyText":"response body","networkPerformed":true}
```

`ok` means the transport completed; an HTTP 404 or 503 can also have `ok:true`.
`decode_json_body` / `decode_json_body_into` check HTTP status before decoding
`bodyText`. The official field is `status`; `statusCode` is accepted as a legacy
alias, with `status` taking priority if both are present. HTTP 2xx continues to
body decoding, 404/429/other 4xx/5xx uses the existing `FetchError` categories,
and other status codes (including 3xx) produce `FetchError::Network`; the helper
does not follow redirects or retry. Transport `ok:false` produces an error.
Missing both status fields retains the legacy behavior: `ok:true` decodes the
body, and `ok:false` is a network error. This compatibility case is not proof of
HTTP success.

## Reference Sources

- [example-demo](../sources/example-demo/src/lib.rs) 展示如何使用宏和公开 JSON API，需要联网。
- [HTML 解析](../sources/baozimh/src/lib.rs) 和 [多语言目录](../sources/mangadex/src/lib.rs) 展示真实站点的适配方式。使用前核对各自的上游与许可。

## Distribution

[index.json](https://github.com/erosTeam/koma-sources/releases/latest/download/index.json) 是 Koma 可安装源列表；[catalogue.json](https://github.com/erosTeam/koma-sources/releases/latest/download/catalogue.json) 是生产源目录（含不可安装的候选）。包和图标与索引位于同一发行目录，条目中的 pkg、icon 使用相对路径。

同目录可选的 `repo.json` 使用 `{"meta":{"name":"订阅名","website":"https://项目页"}}` 提供订阅信息；两个字段均可省略，website 为 HTTP(S) 地址。它独立于数组格式的安装索引，旧客户端无需读取即可继续安装和更新。

### Building packages

```bash
./build.sh              # Build production sources
./build.sh --source mysource # Build single source
```

产物 `dist/sources/<name>/<name>-<version>.koma` 包括清单、WASM 和一个根目录图标。作者、简介和分级来自 `SOURCE_INFO`。

### 安装依赖

按主库[安装能力声明](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#安装能力声明)在 `metadata.json` 填写 `requiredHostFeatures` 与 `optionalHostFeatures`。打包工具把两组声明同时投影到索引和包内清单，不从代码字符串推测依赖。

- 迁移时先确认原版本限制覆盖的必要条件均有能力标识。显式填写必需数组后，构建器会为 `wasm_image_v1` 自动补上随包处理器能力。只依赖该处理器可填空数组。按实际格式保留动画、处理压缩输入时，额外声明 `source_image_input_v1`。
- 只有可降级的功能才列入可选数组，仍需在请求里检查 `hostFeatures`。禁止将某次操作的交互状态列为安装前提。
- 最终必需数组非空时，由构建工具统一生成旧客户端的版本保护值。发布前核对该值与首个支持能力检查的稳定版一致。无必需项的源保留 `SOURCE_ENTRIES` 中的最低版本。
- 验收同版本不同能力的宿主，分别检查缺少必需项时保留旧包、缺少可选项时基础功能可用、重启及恢复后声明仍生效。

### 上游同步的发布判断

已发布书源同步上游改动时，**没有明确证据表明新版比当前公开版退化，就按正常流程发布**。原站无法访问、握手失败、限速、需要登录或缺少公开可读样本，都不能单独作为暂缓发布的理由。不得因此扣留单个书源或整批更新。

尽量用相同条件对比新旧版本。原站不可用时，利用已有响应、样本回放或源码对照检查改动，在[工作单](CURRENT_STATUS.md)中分别写明验证结果和未覆盖范围。原站复测可以留到发布后，不得把回放写成原站实测。

若同一份有效响应在旧版能正常解析，新版却丢页、乱序或丢失原有功能，应先修复受影响的书源，其他书源照常发布。构建、包完整性和宿主兼容性检查仍按原要求执行。

### 正式书源库增量发布

[主分支工作流](../.github/workflows/ci.yml)生成完整目录和安装包。[发布脚本](../scripts/publish-source-library.py)在两个发行目录之间轮换，先核验包、图标和日志，再更新索引并切换 latest。客户端使用稳定订阅地址和相对附件路径。不要手工覆盖正在使用的附件。

源目录中的 `LICENSE`、`LICENSE-APACHE-2.0`、`NOTICE` 和 `NOTICE.md` 会随包另存为交付 ZIP，由发布脚本分卷归档。保留适用的许可和署名文件。应用导入使用其中的 `.koma`。

### 发布时保留已发布稳定包

新版依赖未发布的宿主能力时，在 `metadata.json` 中声明 `distribution.available: false` 和具体原因。仅关闭索引可用性无法阻止上传发行附件。保留旧版时，还需在 [release-package-pins.json](../release-package-pins.json) 登记稳定版本、来源、包与图标文件名、SHA-256 和保留原因。

- 双版本轮换的订阅使用 `tag: "active"`。从当前公开发行版读取稳定条目，去掉会随全库更新而重建的 `changelog` 指针，其余字段按键排序、紧凑 UTF-8 JSON 计算 `entrySha256`。整包和图标分别固定 `packageSha256` 与 `iconSha256`。
- 历史固定快照仍可使用 `sources-<commit>` 和完整 `indexSha256` 核验来源。

[主分支发布](../.github/workflows/ci.yml)和[快照发布](../.github/workflows/release.yml)在构建后、上传前均执行以下命令。

```bash
python3 scripts/apply-release-package-pins.py --pins release-package-pins.json --output-dir dist
```

`active` 模式核验稳定条目、包内清单、WASM 和图标。发行目录中的安装索引和目录均指向稳定包，移除候选的上传附件（包括交付 ZIP），本地 `sources/` 保留候选。校验失败时中止发布。发布日志按公开版本生成。普通本地构建不执行此联网步骤。正式宿主发布并验证后，同时移除保留配置和不可用声明。

### 书源更新日志

发布包含用户可感知变化的新版本时，在该书源的 `sources/<name>/changelog.json`
追加对应版本的说明，保留已有版本记录。源 ID 使用 `SOURCE_INFO.id`，版本键使用
对应书源包的三段数字版本号。每条用一句面向用户的纯文本说明，最多 250 个字符。
描述实际变化。测试结论、设备、CI、内部实现与发布过程写在工作记录中。
未单独发行的候选改动合入正式版本，已发布且能核对的记录可以补录。

```json
{
  "sourceId": "com.mysource.koma",
  "releases": {
    "0.1.2": ["修复继续阅读时部分页面无法加载。"],
    "0.1.1": ["增加最近更新栏目。"]
  }
}
```

官方增量发布脚本在稳定包保留步骤之后读取最终 `index.json`，仅收录每个可安装
版本及之前具名版本的记录。日志写入共享的 UTF-8 JSON 附件。索引条目的可选
`changelog` 包含同目录的 `path`、内容 `sha256` 和该源最后一条记录的
`latestVersion`。主脚本先上传并核对日志附件，再上传索引、切换正式发行。相同
内容复用附件，包和图标使用原校验。日志只更新订阅数据，可以在包版本不变时补充。

订阅提供日志时，App 在书源详情显示一个「更新日志」入口，已安装、可更新和可安装
的书源都可查看。点入口才读取，已校验的附件按订阅地址和校验值在 App 本次运行中
复用。日志沿用关于页的版本切换界面，默认打开该条目提供的最新记录，可切换到此前
版本。单次请求的文件上限为 1 MiB。字段缺省的第三方订阅沿用现有安装与更新流程。
远程内容以纯文本显示。
