# 我爱漫画

## 0.1.10 书单、分类与评论复核

新版宿主显示人气榜、新番榜、完结榜、最近更新与漫画分类；分类可按题材、地区及原站互斥的最新／连载中／已完结选项筛选。榜单不使用分类筛选，关键词搜索仍是独立单页。列表摘要只使用当前响应中的话数、作者、状态或榜单简介，不追加详情请求。旧宿主保留原栏目和空筛选面板。

2026-12-11 通过移动版 `/book/mh11732` 和 `/chapter/404172-4211058` 及 `/static/js/comment.js` 核查：作品页内嵌评论，日期只给出 `YYYY-MM-DD`，没有时间或时区，因此保留原站日期而不臆造 UTC；该样本无翻页、章节评论或楼中楼读取入口。脚本只显示需登录的作品评论提交 `/commentadd`，未发现公开回复读取接口。既有 `get_comments` 以 HTML 文本节点读取，实际返回的日期没有 HTML 或 `&nbsp;`。以上是样本和可见脚本范围内的结论，不代表证明站点不存在任何未公开接口。

## 移植前的源码对照

固定参考 [Keiyoushi f1d882a 我爱漫画](https://github.com/keiyoushi/extensions-source/tree/f1d882a93ef34a33dc4f4467753ad5f99eab43f4/src/zh/woaimanhua)。原站同时提供不同的桌面和移动 HTML，源明确请求移动模板。

- 上游 `getPopularManga` 取 `/rank` 的 `#rankList_2`，`getLatestUpdates` 取 `/booklist?tag=全部&area=-1&end=-1&last=1&page=...`；上游空关键词搜索的 `getBookList` 组合 `tag`、`area`、`end`，`last` 与进度互斥。Koma `get_manga_list` 经 `src/browse.rs` 使用相同站点参数；仅新版分类栏目消费筛选，其他栏目不消费，旧版仍走原共享适配器。`/rank` 当前另有 `#rankList_1` 新番榜与 `#rankList_3` 完结榜。
- 上游关键词搜索访问 `/search?keyword=...`，不使用筛选且无翻页；Koma `search` 沿用。上游 `getMangaByUrl` 将站内作品或章节地址解析为作品，Koma 仍走共享实现。列表分页以 `args.page.cursor` 经 SDK `request_page_number` 解析，按原站下一页链接决定后续游标。
- 上游详情取作者、地区、题材、状态、简介和别名；章节逆序且仅最新章取更新日期，锁章保持锁定；页表取章节图片并转 HTTPS。Koma 对应逻辑仍由 `mobile_book_site.rs` 处理，身份、图片及锁章规则不变。作品评论是 Koma 增加的只读能力，不在该上游实现内。
- 筛选及摘要分别由 `source_listing_filter_scope_v1` 与 `source_filter_scope_header_v1`、`source_manga_list_info_v1` 协商；缺少能力时保留旧输出，不提高最低版本。

## 简介与多语言显示

零参 `source_info` 固定使用基准简介，`metadata.localization` 提供多语种文案。
