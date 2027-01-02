# XCOMIC 0.1.17（繁體中文 / API zh_hk）

## 书源简介

同时收录日本分页漫画与韩国全彩纵向条漫译作的繁体中文目录，部分章节保留多个发布版本供切换阅读。

## 筛选

仅当宿主同时声明 `source_filter_scope_header_v1`、`source_filter_tristate_v1` 与 `source_filter_fetching_v1` 时，`get_filters` 返回带 `supportsFilterFetching: true` 的基础筛选：排序、内容分级、类型、受众、题材（tristate）、格式（tristate）、包含／排除模式、原作状态、原作语言、最少及最多章节数与年份。宿主以 `args.fetchFilterData: true` 再次调用时，书源 GET `https://xcomic.me/signin`，提取 `script[type="qwik/state"]`，有界解码 Qwik 2 状态，在首个含 `_categorys` 的对象中按原站 `sort` 稳定排序生成 content_rating、type、demographic、不带 type 的题材及 format 动态选项；基础与完整 schema 保持相同字段 ID。动态结果不缓存，网络或解析失败返回结构化错误，由宿主保留基础筛选项并允许重试。缺少任一能力的旧宿主继续获得原有静态 schema；缺少 `source_filter_scope_header_v1` 时仍返回空筛选。列表／搜索将选择映射为 GraphQL `incContentRatings`、`incTypes`、`incDemographics`、`incGenres`、`excGenres` 及包含／排除模式等变量；旧宿主请求形状和旧筛选校验保持。热门和最新以各自原默认排序加载，两个栏目均声明 `supportsFilters: false`。Mihon 的 `zh-Hant` 变体固定译文语言为 `zh_hk`，只让 `all` 变体选译文语言；翻译语言筛选本两源不暴露。原作语言是独立条件。繁中继续使用原 Source ID、Mihon ID 及作品／章节 ID。

## 设置

`DEDUPLICATE_CHAPTERS` 仅在宿主支持章节排除时提供：简中默认开启，沿原 uniqList；繁中默认关闭，沿原 fullList。开启时复用已确认的版本，分别完整读取去重与完整目录，用真实章节 ID 差集隐藏重复条目；与版本筛选的排除项合并，已有章节和阅读进度不删除。每个版本需要额外完整目录请求，超过每页 100 条继续分页。宿主保留本地旧章，单凭去重列表缺项不能证明应隐藏；已有多根请求被拒，使用已支持的独立单根查询。任一分页失败或取消时不发布部分排除；明确旧章和页表恢复以完整目录验证其原身份。旧宿主不提供此设置并维持原查询。

`REMOVE_TITLE_VERSION`（移除作品標題中的版本資訊）默认关闭。显式开启时，列表、搜索和详情的共同标题输出按固定 Keiyoushi `949dea252eb8e867b7b40834a26e13088764ff55` 删除版本标签并 trim；该开关关闭且未配置自定义规则时保持原 JSON 标题逐字输出。清理后通过既有SDK的HTML5实体表解码一次，字面尖括号保持文字，不剥除标签。清理后为空的列表标题沿参考回退到实际作品 ID。设置不改变身份、目录或页面，也不主动改写库内旧标题。

使用成熟 `regex` 的无 std 引擎执行固定表达式；Java负向前瞻的方括号分支改写为等价排除字符类，保留 Java 行终止符边界；`Official` 的大小写匹配保留 Java UnicodeCase 的 I/i/İ/ı。每次列表/详情操作只编译一次，默认关闭不编译。自定义标题正则默认空，只有宿主声明 `source_java_regex_v1` 时才显示和消费；沿参考用 Java/ICU 语法移除匹配内容，再执行既有固定标题清理。规则非法或执行失败时自定义步骤保留原文，已启用的固定清理仍独立执行；旧宿主保留原行为。

## 归属与可用性

详情和目录先 GET `https://xcomic.me/title/{id}`，提取 `script[type="qwik/state"]` 并以有界解析器还原 Qwik 2 状态：作品对象须匹配请求 ID 且含 `comic_ids`；`is_merged=true` 且 `merged_to` 为其他 ID 时按最多 8 跳跟随并检测循环。版本取同状态中 `id` 属于 `comic_ids` 且含 `chaps_normal` 的对象，按上游 `isLive()`（`isPublic != false` 且 `dbStatus` 为空或 `normal`）、`translatedLanguage == zh_hk` 过滤，去重后按版本 ID 排序，并记录章节数与最后公开时间。作品／章节／页 ID 仍保持请求作品 ID 与既有前缀；详情选章节数最多的版本，无可用版本时回退 `comic_ids` 首个，并经 GraphQL `COMIC_NODE_QUERY` 核验版本身份、公开／语言状态和 `title_titleNode` 归属。`https://xcomic.me/title/{id}` 等完整作品链接（`/source/{id}`、`/comic/{id}` 亦可）与 `id:{id}` 查询可返回单个作品；`/source`、`/comic` 先经 GraphQL `comicNode.titleTitleNode.id` 定位标题，URL 主机兼容 `xcomic.me`、`comik.to` 及已停用的 `xcomic.net`、`yona.to`，实际请求只访问 `xcomic.me`。不提供镜像切换，`links source` 仍输出 `/title/{id}`。目录仍要求完整分页总数、进展、唯一身份和归属全部通过，失败不发布截断结果；跨版本同号章节保留不同身份与稳定顺序。页面保留真实原图 URL，权限和 HTTPS 图像校验不变。章节 `publishedAt` 按 `dateCreate ?: datePublic ?: dateModify` 输出非零毫秒时间戳字符串；不写 `updatedAt`，避免覆盖日期优先顺序，目录顺序不变。

标题清理的受控生产 WASM/JDK 对照不代表当前上游 HTTP 或正文可用；原已保全样本只证明其具名范围，当前未验路径继续保留。SDK、App 样式和图标未改变。

## 实现来源

原公开数据合同独立适配自 Apache-2.0 的 Keiyoushi `1319949ca9bc456908196e3ba2d104e94182c5d6`；新增标题偏好及表达式依据固定 `949dea252eb8e867b7b40834a26e13088764ff55`；页面状态筛选、版本发现与章节日期优先顺序同步自固定提交 `57de8bdc4ee2cd81717751d6c7cc4b9fa19045e0`（#22204）与 `3661aacdebca48a0872d58ab339c3a029001d4da`（#22332）。原JSON有界解析来源及许可见 `NOTICE`/`LICENSE`。当前图标沿已采用的192×192双颜色X去底处理；参考扩展资源归属保留，不声称获得站点官方认可或新增高清资源。

`SOURCE_INCLUDE`（收錄的章節版本）仅在Host声明 `source_chapter_exclusions_v1` 时展示/消费，默认空保留原完整目录、请求、标签、ID和相对顺序。显式非空按固定949dea逗号拆分、Kotlin trim与完整Unicode lowercase全等匹配；版本标签复用SDK实体解码和成熟Unicode titlecase，沿参考归一化并为同名不同版本加 `[版本ID]` 区分。基本标签包含同名版本，带后缀标签选择对应版本。源先完成全部原归属/权限/完整分页检查，再返回保留项及实际 `excludedChapterIds`，不把缺失/未加载章当排除。宿主只控制本次可见目录，原Library/下载/读态不删除；显式旧章恢复只返回其合法原身份，页面恢复保持原校验并忽略目录过滤。旧Host即使保存过此字段也保持旧目录。版本筛选格式见schema.description，当前Koma文本设置在输入框下显示完整说明。

`IGNORE_GENRE_BLOCKLIST`（忽略網頁中的類型封鎖清單）默认关闭。列表与搜索共用的browse items/pager请求仅在显式开启时向原select加入 `ignoreGlobalGenres:true`，沿固定参考跳过网页类别黑名单。缺失/关闭保留原请求字节；不更改其它类型/语言/权限筛选、详情/目录/页面或原Web会话。

## 页面状态与上下文

标题页面状态和筛选动态数据仅在当前操作内使用，不作跨操作缓存或持久化；适配器对状态值数量、数组／对象数量、解析深度、字符串和条目长度设置上限，超限或结构／身份不符时返回结构化错误，不 panic、不发布截断结果。HTML 句柄在所有成功和早退路径释放，网络先校验传输、状态与网页挑战后再解析正文。

`source_detail_chapter_context_v1` 允许宿主把成功详情请求的非敏感版本解析带到同一实时事务中紧随其后的章节请求。源仍重新抓取标题页面状态，校验源版本、作品身份、完整有序 `comic_ids`、可用状态与版本标签；全部一致时沿用新鲜版本，缺失或任一不符时回退新鲜页面状态。精确章节恢复从不使用上下文；不添加源侧缓存或持久化。

## 本轮同步验证边界

本轮按固定上游提交与本地源码对照实现动态筛选、页面状态版本发现、章节日期及 URL/ID 查询；两个 crate 均完成 `cargo check --locked --release --target wasm32-unknown-unknown` 并构建候选包，经命令行运行器实网验证：旧宿主静态筛选/搜索、协商宿主 `GET /signin` 的动态筛选（181 项分类生成内容分级/类型/受众/题材/格式选项）、热门列表与 GraphQL 搜索、筛选变量组合、`GET /title/{id}` 详情与样章章节（含 `publishedAt`）、正文页表与图片请求，以及完整作品链接与 `id:` 查询。真机 UI 已核对热门列表、Within The Villainess 详情和阅读器首图。筛选面板与合并链等其余边界未逐个实测。未移植上游多镜像选择（书源固定 `xcomic.me`，仅 URL 查询接受其他主机名）、原生 deeplink 声明和 `all` 多语言变体的翻译语言筛选；`source_http_batch_v1` 版本批量 probe 已随旧 GraphQL 探测路径移除。

## 富设置 v2（source_settings_v2）

`metadata.json` 声明可选 `source_settings_v2`。未协商该特性时 `get_settings` 保持原 v1 输出。v2 保留全部原有开关与默认值（`DEDUPLICATE_CHAPTERS` 仍默认关闭），将 `SOURCE_INCLUDE` 以 `token_list` 的逗号分隔字符串格式无损往返，保留 `REMOVE_TITLE_CUSTOM` 的 Java 正则校验，并只在对应宿主能力存在时提供章节版本或自定义标题字段；新增分组与版本设置摘要。
