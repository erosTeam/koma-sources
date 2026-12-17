# Koma Rust Source SDK

本仓的 [Rust SDK](src/lib.rs) 为 `#![no_std]` 书源提供受控宿主调用、请求与结果信封、有界 JSON 处理和 WASM 导出。站点路由、身份和设置消费由书源实现。SDK 不保存凭据、会话或图像缓存，也不授予权限。

从[创建与构建](../docs/WRITING_A_SOURCE.md#创建与构建)开始。`koma_source_buffers!` 声明容量，`koma_source_helpers!` 提供读写和 HTTP 解码，`koma_source_exports!` 生成标准操作。目录解析使用[类型化章节接口](../docs/WRITING_A_SOURCE.md#get_chapters)。自定义导出须核实指针、长度、完整输入和回包。`hostHints.network` 不能作为实际联网记录。

## 可组合宿主操作

[HTTP](src/http.rs)、[数据引用](src/body.rs)与[会话](src/session.rs)复用 `http_request`。使用 `http::RequestSpec` 描述方法、请求头、正文和响应类型，调用 `encode` 写入自备缓冲区，再交给 `Client::send`。已有 JSON 请求可用 `Request::from_json`。未加拦截器时 HTTP 错误也可能返回响应，可用 `RequireSuccess` 统一检查状态和传输结果。

以下函数演示如何在已协商 `source_http_body_v1` 与 `source_image_body_v1` 后复制图片。调用方提供已取得的输入引用、足以容纳分块信封的缓冲区和操作输出区。

```rust
use koma_source_sdk::body::{BodyRef, CHUNK_BYTES};

fn copy_image(input: BodyRef, chunk: &mut [u8], wire: &mut [u8], out: &mut [u8])
    -> Result<usize, &'static str>
{
    let mut output = BodyRef::create()?;
    let mut offset = 0;
    while offset < input.len() {
        let size = chunk.len().min(CHUNK_BYTES).min(input.len() - offset);
        if size == 0 { return Err("empty_buffer"); }
        let count = input.read(offset, &mut chunk[..size], wire)?;
        if count == 0 { return Err("invalid_response"); }
        output.write(offset, &chunk[..count], wire)?;
        offset += count;
    }
    input.close()?;
    output.image_result(out)
}
```

请求设置 `response = http::ResponseKind::BodyRef`，成功后以 `response.body_ref()?` 获取输入。参见[完整分块示例](../sources/bilimanga/src/lib.rs)中的 `host-body-example` 特性。引用只在本次调用有效，不能保存到设置、私有状态或交互 checkpoint。只有成功 `get_image_request` 的 `image_result` 可转移所有权，阅读、预载、下载随后进入同一缓存与解码流程。失败或未转移的引用由宿主自动回收，源可提前 close 降低资源占用。

`runtime::Context` 查询实际特性和限制；缺限制字段表示未知。`unix_time_ms/random_bytes` 包装已存在的原生操作。`SessionRef::SourceCookies` 使用源隔离 Cookie jar，`BrowserGrant` 只复用宿主已授权的网页会话；它不自行授予登录权限。`PrivateSession` 包装既有并发初始化 lease、提交、终止和按 versionTag 失效。Ready 的 value_json 是 JSON 字符串 token，解码后再解释站点私有值。

用 [runtime::Context](src/runtime.rs) 查询宿主能力。缺少可选能力时保留兼容路径。若核心功能依赖某项能力，按实际支持的正式宿主声明最低版本。协议和资源限制见 [Koma 运行 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md)。网页请求须单独[协商并授权](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#网页请求)。

## 设置与公共文本

业务操作读取请求顶层 `settings` 快照。获取表单时，`get_settings` 的顶层设置为空，迁移已有值须按[书源设置协议](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#书源设置)读取可选的 `args.settingValues`。禁止使用旧的 `koma_host.get_setting` 或将凭据放入普通设置。

[gallery_titles](src/gallery_titles.rs) 提供固定的去标签算法。`display` 读取 `settings.pref_short_title`，`display_short` 接受显式布尔值。仅在上游标题语义一致时使用。

### 文本解码

- `plain_text::decode_json_content` 解码不含外层引号的 JSON 字符串内容，检查 UTF-8 和 Unicode 代理对，保留空白。
- `plain_text::append_entity_decoded_json_content` 额外解码一次 HTML 实体，将结果作为转义后的 JSON 字符串内容追加。字面尖括号按文本处理。
- `json_utils::append_json_unescaped_then_escaped` 合并合法 UTF-16 代理对后重新转义。遇到孤立代理、无效输入或容量不足时检查失败返回值，放弃不完整的输出。

## 章节 URL

[Chapter](src/chapters.rs) 的 `url` 默认为 `None`，仅在 `Some` 时写入转义后的 URL。该字段不参与章节身份、分组、阅读位置或网络授权。

## 书源文案与调用语言环境

`localization::Catalog` 不需要 `alloc`。采用同一 `metadata.json` 的
`localization: {version:1, defaultLocale:"zh-Hant", messages:{key:{locale:text}}}`；
`source.name`、`source.description`、`source.author`、`authentication.usernameLabel` 和
`authentication.passwordLabel` 是静态显示 key，其他 key 仅由源显式接入已有显示字段。

```rust,ignore
use koma_source_sdk::{localization::Catalog, runtime::Context};
let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))?;
let context = Context::from_request(request.raw_json());
let mut buffer = [0u8; 256];
let label: &str = catalog.text(&context, "settings.quality.name", "Image quality", &mut buffer)?;
// 以 label.as_bytes() 交给原 JSON 转义写出器；字段仍是普通字符串。
```

标准 `Source` trait 的全部 typed 请求及底层 `request::Request` 提供
`raw_json() -> &[u8]`，借用完整原始信封；例如 `get_settings(request: SettingsRequest<'_>)`
内使用 `Context::from_request(request.raw_json())`。不从 `args` 重造信封，也不使用
`raw_contains` 猜语言；沿用原操作签名。

`Context::environment() -> Option<localization::Environment>` 同时核对
`source_localization_v1`、顶层 `environment.version == 1`、合法 `uiLocale` 及
`localeFallbacks`。环境仅限当前请求快照；不猜系统语言、内容语言、UA 或 Accept-Language。
语言标签使用旧名称字段的 ASCII 子集及 63 字符上限；原始候选项先限 16。
环境必须逐项匹配 Host 生成的完整 `uiLocale` 精确→脚本/地区→语言链；
缺项、额外项、重复或乱序均拒绝，不能先去重修复输入。译文 locale 的归一化规则不变。
中文 HK/TW/MO 推 Hant、CN/SG 推 Hans，显式脚本优先。

`Catalog::from_metadata(&[u8]) -> Result<Catalog<'_>, localization::Error>` 借用输入；
`text<'o>(&self, &Context, key:&str, literal:&str, out:&'o mut[u8]) -> Result<&'o str, Error>`
返回调用方缓冲内的完整 UTF-8。已知语言先查其候选，再查目录的明确 defaultLocale 候选，最后
退该字段 literal；无环境仍走 defaultLocale→literal。目录缺失/未知版本不改变旧源。
坏的可选译文跳过；同一 key 超过 16 个原始 locale 项或有大小写别名重复时，该 key 不启用。
名称、作者显示名和认证标签沿原 128 UTF-16 单元、非空、首尾无空白及单行限制；描述保留有效换行和制表符。
其他显示字段仍由源调用方容量和原宿主字段预算约束。

`format<'o>(&self, &Context, key, literal, args:&[Argument<'_>], template:&mut[u8], out:&'o mut[u8])`
同样返回 `Result<&'o str, Error>`。`Argument {name, value: Value::Text/Unsigned/Signed}`
仅替换 `{name}`，`{{`/`}}` 表示字面大括号；缺参数/重复参数/坏模板明确失败。
模板及结果都由调用方提供缓冲，最终容量不足不会产出半个 UTF-8 字符。文本参数仍须通过原 JSON
转义写出；模板不执行 HTML/代码，也不翻译 ID、枚举值、游标、URL、认证声明或网站正文。

打包从同目录生成可选 `presentation:{version:1,defaultLocale?,texts:{role:{locale:text}}}`，
仅投影上述静态角色；认证显示角色只用于已有 credentials descriptor，不能创建认证权限。
同一 name 资源同时生成旧 `localizedNames`，旧映射仍严格校验，冲突打包失败。
仅有旧 `localizedNames` 时保留原字段与原回退；Catalog 未显式提供 `source.name` 时不投影 name 角色，
避免简介等其他文案的默认语言改变旧名称。翻译投影不按 UI 语言改写规范 SourceInfo 或认证对象；
作者仍可随源版本修订固定基准简介。零参 source_info 和 ZIP 的 manifest/WASM/icon 三类成员不变。
可选增强不提高最低宿主版本；未采用 Catalog 的旧源保持原行为。
