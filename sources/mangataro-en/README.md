# MangaTaro

英语日漫、韩漫与国漫书库，包含 One Piece、Gachiakuta 等，按题材、类型与连载状态分类。最低 Koma 1.5.5。小说不在本源范围内。

## 移植前的源码对照与适配

固定上游 [Keiyoushi 149ce333a 的 MangaTaro](https://github.com/keiyoushi/extensions-source/tree/149ce333a7a089e88177ad24e888e41c008f11c5/lib-multisrc/mangataro) 与 [英文入口](https://github.com/keiyoushi/extensions-source/tree/149ce333a7a089e88177ad24e888e41c008f11c5/src/all/mangataro)，实际阅读 `MangaTaro.kt`、`Dto.kt`、`Filters.kt`。另对照官网 browse/detail 的正式 JS 和 JSON 响应，不能因为 multisrc 名称推断普通 WordPress 或 Madara 协议。

| 行为 | 上游与原站 | Koma 调用与消费 |
| --- | --- | --- |
| 热门、最新 | POST `/wp-json/manga/v1/load`，`popular_desc`/`post_desc`，24 条一批。数组筛选值本身是 JSON 字符串。 | `get_manga_list → list → api`；`args.page.cursor` 为 1 起页码，原始返回不足 24 条停止；跳过 Novel，按作品 ID 去重。 |
| 搜索、筛选 | `/browse` 页面 `button.year-btn`、`button.status-btn`、`button.genre-btn` 的 `data-value` 与文本提供年份、状态、题材选项；`SearchWithFilters`（Apply filters to Text Search）默认关闭。有词搜索且未勾选时 POST `/auth/search`（`limit: 50`、单页、过滤 Novel）；其余走 `/wp-json/manga/v1/load`，题材按 Any/All 设置 `genreMatchMode`。 | 宿主声明 `source_filter_scope_header_v1` 与 `source_filter_fetching_v1` 时，`get_filters` 先返回静态基础项及未加载选项的动态字段（`status`、`year`、`genre`），`args.fetchFilterData: true` 再读取 `/browse`；获取或解析失败返回结构化错误，由宿主保留基础 schema 并在下次打开时重试。动态 schema 的 `genre` 为 multiselect，兼容旧请求的单值字符串；保留原有 id `genre`/`type`/`status`/`sort`。`search → list` 消费 `searchWithFilters`、`year`、`tagMatch`（兼容 `genreMatchMode`）及既有筛选；旧宿主继续使用原静态 schema 与 browse 搜索。 |
| 详情 | `GET /manga/{slug}` 或 `?p={id}` 短链解析 HTML：`body[data-manga-id]`、`link[rel=canonical]` 的 slug、`h1`、`h1 + p` 别名、`img[alt^='Cover for']`、`Author & Artist` 作者、`span.capitalize` 状态、`#description-content-tab` 及相邻节点、`a[href*='/tag/']`；`type == "Novel"` 返回不支持。 | `get_manga → detail` 用 `?p={id}` 读取 HTML 并校验 `data-manga-id` 与请求 ID；不再要求 canonical slug 与请求 slug 相同。作品 ID 固定为请求的 `manga:{id}:{slug}` 保持书架稳定，`url` 使用 canonical slug 的站内地址。映射 title、alternateTitles、description、cover、authors、status、tags；评分、统计、extraInfo、originalLanguage 等 Koma ABI 未承载字段不输出。原站无封面占位地址返回 kind=none，不访问外部占位图服务。 |
| 全量章节 | `/auth/manga-chapters`；`offset/limit=500/order=DESC`，`has_more` 决定结束；章节 `url` 为字符串且 `chapter_type == "media"` 才可读，删除章节的 `url` 为 false。时间令牌取服务器时钟。 | typed `get_chapters → chapter_page`；先从无令牌响应的 Date 取当前 GMT，兼容宿主字符串数组与开发工具单字符串（头名不区分大小写，取首个非空字符串并去除两端空白），缺失、空值或错误类型不回退设备时钟；构造与官网相同的 MD5 前16位令牌。跳过不可读/已删除章节而非因非字符串 `url` 报解析错误；累计原始条数推进 offset，仅去重相同章节地址，保留不同 ID/译者，仅收录英文。章节 ID 仍以请求作品 slug 为前缀，兼容站点 slug 变化下的既有身份；存在分组时为无组章节写零宽空格 `\u200B`。`date` 的 `N seconds/minutes/hours/days/weeks/months/years ago` 在宿主提供时钟时解析为 `updatedAt` 毫秒，缺失或无法解析时不编造。原站仅空白的章节副标题按缺省处理，不送入空 HTML 解析，章节记录保留。完整倒序交给 `ChapterResponse::ordered`，不按标题数值重排。 |
| 正文 | `/auth/chapter-content?chapter_id=` 的 images 数组。 | `get_pages → pages`；只接受 `mangataro.yachts/storage/chapters/` 的真实图，去除重复地址，不扫描整个页面 img，因此不混入 favicon、广告或推荐。图片与封面请求通过页图 headers / `get_image_request` 统一附 `Referer: https://mangataro.org/`。 |
| 统计、登录、设置 | 上游额外 POST 阅读计数、提供部分用户组配置、支持网页相关作品列表。 | 不上报计数，不接账号或组源，settings 为空，无独立首页；不影响匿名目录与图片。上游相关作品列表尚未接入，不消费 `source_related_manga_v1`。 |

保持原站 DESC 全目录的顺序、章节稳定 ID 和英文范围是兼容边界；不能因重复章号删除不同版本，也不能在请求失败时提前结束并把残缺目录当成功。改变这些行为须有原站实测依据或用户明确决定。

## 验证

逐项结果见本地 `dist/wave-9/verification.json`，包括超过 500 条目录的翻页、筛选、搜索与真实页图解码。App 列表和真机普通阅读路径受本次不触碰 Koma 的约束，保留待验。

响应头兼容回归通过 `tests/test_date_header.py` 直接执行最终 WASM 的 `get_chapters`，检查固定服务器 Date 的字符串/数组形式都生成相同令牌，并覆盖空值、错误类型及无效日期。运行方式：`python3 sources/mangataro-en/tests/test_date_header.py --package dist/wave-9/sources/mangataro-en/mangataro-en-0.1.0.koma`（需要 Python wasmtime）。

本次版本 0.1.1 的简介参考[站点资料](https://mangataro.org/lists)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。

本次同步对照固定提交 `149ce333a`。本地候选包经命令行运行器实网验证旧宿主静态筛选、协商宿主的动态 `/browse` 筛选读取、默认 `/auth/search` 搜索与带筛选 browse 搜索、`?p=` 详情、完整英文章节分页（含 Date 令牌）及单章正文页表与图片请求。真机 UI 已核对热门列表、One Piece 详情（1208 章）、阅读器首图、搜索页与筛选面板动态年份选项；真机搜索输入中文无结果，英文搜索结果路径仅由命令行验证。
