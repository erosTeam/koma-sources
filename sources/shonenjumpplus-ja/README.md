# 少年ジャンプ＋

集英社的日文连载和读切服务，提供週刊少年ジャンプ、ジャンプSQ.、ウルトラジャンプ三刊的目录，并可阅读原站匿名公开的正文。图标记录见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

基线为 [ShonenJumpPlus.kt](https://github.com/keiyoushi/extensions-source/tree/90b6e6a905ca186945b21ec0b0be4ca9135b8e69/src/ja/shonenjumpplus) 和 [GigaViewer / ImageInterceptor.kt](https://github.com/keiyoushi/extensions-source/tree/90b6e6a905ca186945b21ec0b0be4ca9135b8e69/lib-multisrc/gigaviewer)。

| 上游行为 | Koma 操作和源内入口 |
|---|---|
| `fetchSeriesPage` | `get_manga_list` 读取连载、读切及完结栏目。今日更新从宿主时钟计算东京星期，只读取对应标题后的列表。读切和完结按原网页顺序用光标续页，跳过专题与站外链接。协商 `source_manga_list_info_v1` 时，栏目卡片优先展示同卡作者和不超过 32 字的原站短标语；缺失时省略，旧宿主输出不变，详情仍使用 GraphQL 的完整简介。 |
| `SEARCH_QUERY`、`SERIES_QUERY` | `search` 和 `get_manga` 使用共享协议查询，校验 GraphQL errors 和字符串 ID。缩图可识别系列时保留系列 ID，原站只给出产品路径时在详情解析系列。 |
| `fetchReadableProducts`、两个可见性开关 | `get_chapters` 按 `totalCount` 分别请求话、卷，Koma resolver 回传 `args.page.cursor`。续页核对前一条记录，原站排序变化会显式失败。锁定与下架分开，默认可见。带章排除能力的新宿主消费隐藏设置。 |
| `getPageList` 和 `ImageInterceptor` | `get_pages` 从 viewer HTML 校验公开话、系列和产品归属，只采用 `main` 页。保持页序，默认 RTL 由宿主消费的 `Manga` 格式标签表达。阅读页用普通桌面请求头取得已验证的 viewer 版型。图片描述从稳定页身份回查公开 viewer，`baku` 通过 `requiredImageDecode.pixels` 传给随包 WASM。 |

[共享模块](../gigaviewer.rs) 持有协议读取和校验。[处理器](../../image-processors/gigaviewer-tiles/src/lib.rs) 按上游 4×4 块坐标转置并原样复制余边。最低 Koma 1.5.5，其他站点适配、购买、登录、统计写入及其他拼块模式均超出此版范围。


## 0.1.7 杂志移植对照

杂志变更参考 [Keiyoushi #21996](https://github.com/keiyoushi/extensions-source/pull/21996)，固定对照提交为 [d02d087d](https://github.com/keiyoushi/extensions-source/commit/d02d087d5c96559e39c7be52c360d594949de213)。上表是既有连载、读切、完结及话卷的移植依据。

| 上游行为 | Koma 操作和源内入口 |
|---|---|
| `ShonenJumpPlus.getFilterOptions`、`fetchMagazineListings` | 浏览页使用 `get_listings` 的「杂志」栏目，`BrowseViewModel.loadMangaListing` 传入 `args.listingId`。源按三刊固定 aggregate ID 请求 `type=magazine&sort_order=desc&offset=0`，以最新一期的封面及期号页链接展示杂志。输入关键词时继续搜索普通作品。 |
| `magazineUpdate`、`fetchMagazineIssues` | `SourceMangaDetailRequest` 把浏览条目的 `mangaId` 传给 `get_manga`，用 `jump:magazine:<aggregate>` 区分三刊与既有作品。详情刷新会更新最新一期的封面与链接。`SourceChapterListResolver` 把 `args.page.cursor` 和可选的 `args.chapterId` 传给 `magazine::chapters`。源按原站顺序处理分期，以全部期号推进偏移，每页重叠一条核对顺序，短页结束。只列仍可匿名阅读的期号，按上游规则省略付费和下架期号，独立于普通章节的两个可见性开关。 |
| `magazineByIssueUrl`、`getPageList` | `SourceChapterPageHydrator` 传入稳定章节 ID，`magazine::pages` 请求相应 `/magazine/<issue>`，用 `data-aggregate-id` 校验归属，再核对 viewer 的期号、路径、类型和匿名公开权限。按原顺序保留有图片的杂志页，包含非 `main` 类型。Koma 从栏目进入杂志，期号链接随条目和章节提供。 |
| `ImageInterceptor` | `ReaderPageSourceAdapter` 将实际 `pageId` 和 URL 交给 `magazine::image_request`。每次按同一期号重新核对权限、页序和图片 URL，继续使用既有的 `wasm_image_v1` 协商与 `baku` 处理器。 |
