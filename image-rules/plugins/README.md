# 图片插件作者指南

接口与资源限制见 [Koma 图片插件 ABI](https://github.com/honjow/Koma/blob/master/docs/image-processing-plugin-abi.md)。插件用 `wasm32-unknown-unknown` 编译，导出线性 `memory`、`koma_image_processor_abi() -> i32`（返回 1）与 `koma_image_process() -> i32`。后者返回 0 保留原图、1 表示完整输出、负数表示失败。参见 [Rust SDK](sdk/src/lib.rs)、[横幅处理器](banner/)和[反色示例](invert/src/lib.rs)。反色示例独立分发，不加入默认目录。

Host 只提供 `koma_image` imports：尺寸、配置长度与读取、紧密、非预乘的 RGBA8888 区域读取（保留 alpha）、一次输出创建、按完整行顺序写入和取消检查。读取及写入成功返回字节数，失败返回 -1；创建成功返回 0。`check_cancel` 非零即停止。返回 1 前必须覆盖输出每一行；0、错误及 trap 均丢弃输出。配置为 `{parameters,settings,context:{application,sourceHint?}}`，最长 4 MiB。单次执行限时 5 秒；模块上限 2 MiB、线性内存上限 8 MiB，单张输入和输出各不超过 256 MiB。

从仓库根目录构建独立的插件 workspace，先安装 Rust 的 wasm32-unknown-unknown 目标：

```sh
RUSTFLAGS='-C link-arg=--max-memory=8388608' cargo build --manifest-path image-rules/plugins/Cargo.toml --target wasm32-unknown-unknown --release --locked
python3 image-rules/generate_plugins.py --output .hermes-artifacts/image-plugins/candidate
```

[插件定义](../plugin-definitions/)下的 JSON 文件各描述一个插件，提供 id、version、meta、processor、parameters 与 application；`parametersFromRule` 可从现有签名定义生成参数。`processor.wasm` 相对定义文件，或用 `--processor id=path` 覆盖；`--definitions`、`--catalog` 和 `--output` 可指定其他位置。生成 schema 2 `image_plugins` 索引、内容寻址 JSON 包及 WASM。用户添加插件订阅后，再从目录选择安装插件；算法由外部 WASM 提供。可参考[水印处理器](watermark/README.md)的样本选择方法。验证时覆盖命中、无匹配、取消和无关页面。对照处理前后的正文边界、透明度和细线，无法确认时保留原图。还须在宿主中检查实际显示。

目录元数据由 [plugin-catalog.json](../plugin-catalog.json) 提供。插件定义可选 `output`，例如 `{"format":"image/jpeg","quality":90}`；格式支持 JPEG、PNG 和 WebP，声明 output 时 quality 为 0–100 整数。未声明时宿主用 PNG 保留透明度。多个处理器依次生效时，由宿主按最后一个有效处理器的输出格式打包结果。`application.sourceHints[].sourceIds` 仅用于旧缓存补查，不限制通用插件的图片来源。

插件启用后按 `application` 声明决定适用范围：`automatic: true` 可独立处理正文图片，`automatic: false` 仅处理书源声明与 `sourceHints` 的 `kind`、`modes` 匹配的图片。`context.application` 由宿主根据适用路径提供 `auto` 或 `source`，并非用户选择的处理模式。

插件定义可选 `settings` 数组，供宿主以共享表单呈现配置。每项使用 `id`、`label` 和 `kind`，`defaultValue` 可选；可选 `description`，数字范围必须提供有限的 `minValue`、`maxValue`、`step`（最大值大于最小值，step 大于 0）；select 和 multiselect 必须提供 `options`（每项含 id 和 label）。支持的 kind 为 `string`、`boolean`、`select`、`multiselect`、`range`；具体表单入口和保存行为由宿主提供。

发布工作流 [image-plugins.yml](../../.github/workflows/image-plugins.yml) 手动启动，使用固定的非 latest `image-plugins-v1` Release；先上传内容寻址的 WASM 和包清单，再更新索引。

默认插件订阅：`https://github.com/erosTeam/koma-sources/releases/download/image-plugins-v1/index.json`。反色开发示例独立订阅：`https://github.com/erosTeam/koma-sources/releases/download/image-plugins-v1/example-index.json`；其 `amount` 为 0–100，默认 100，0 保留原图，100 完全反色，中间值按比例混合，alpha 不变。
