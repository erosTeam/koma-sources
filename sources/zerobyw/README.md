# Zerobyw

## 书源简介

面向日漫同好的中文汉化与搬运站，兼收汉化组译作与机翻版单行本及连载（含成人向作品），部分章节须登录账号或持 VIP 资格。

## 0.1.21：目录筛选、摘要与作品评论

固定上游仍为下方 Keiyoushi `5d54f0d02e2a7dbdda08e823de444f7527cc883c`。上游默认“热门”实际请求 `/pc/pc/?page=…` 的上架顺序，搜索使用同一页面的 `keyword`，空关键词筛选分别传 `category_id`、`jindu`、`shuxing`；非空关键词不附带筛选。详情和章节请求 `/pc/details/?kuid=…`，正文使用 `/pc/view/index.php?zjid=…`。本源保留既有 `popular` 栏目 ID、默认地址、搜索路径和 `pc-`／旧站身份；`get_manga_list` 读取 `args.page.cursor`，旧显式域仍请求 `/comic/category/order/hit/page/…`。原有隐藏的 `shuxing` 参数继续接受。

2026-12-08 经代理检查站点目录：实际显示 15 个分类、连载／完结、三种语言、出版社角川、2001–2026 年及上架／人气／收藏的升降序；没有发现独立地区筛选。`get_listings` 在原默认栏目之外提供人气和收藏；`get_filters` 仅在宿主同时声明 `source_listing_filter_scope_v1`、`source_filter_scope_header_v1` 时返回 browse 分类、进度、语言、出版社、年份及排序选项，`get_manga_list` 将选项发送到原站。旧宿主保持空筛选，旧域不使用 PC 筛选。目录第一页、搜索页及筛选页的 `p.manga-card-meta` 是站点自己的章节范围和翻译状态，列表和搜索仅在协商 `source_manga_list_info_v1` 后作为摘要返回，不请求作品详情；卡片没有作者、更新时间或独立状态字段，不能自行推断。

同日匿名访问作品 `10985` 的详情页可见 3 条评论；`/pc/details/index.php?action=get_comments&kuid=10985&page=1` 返回对应 3 条及 `plid`、用户名、正文和时间，第二页为空；另一作品 `8339` 第 1 页有 10 条并返回游标 2，第 2 页为空。网页脚本以每页 10 条加载并在不足 10 条停止，写评论的 `post_comment` 走要求登录的 POST。`get_comments` 仅声明作品作用域，按 `plid` 和原站页序只读该公开接口；本次阅读页样本及评论接口未发现章节独立评论、楼中楼字段或回复入口，故不声明这些能力。旧作品和旧域不借用 PC 评论身份。

源最低宿主版本保持原登记值 `0.1.0`；新增摘要、筛选和评论均由宿主特性协商。实测分类 15、完结、全中文和人气排序组合的前两页均各有 24 条且作品不同；原始旧域请求 `/comic/category/order/hit/page/2` 返回传输 Unexpected EOF，故只确认旧路由未改变，不能声称旧站当前可读。此仓库的根 `Cargo.lock` 由主代理统一同步；本 Worker 使用独立临时锁文件编译及打包，不更改仓库其他目录。

## 0.1.12 候选：旧目录容量与重复身份

固定上游：keiyoushi/extensions-source 5d54f0d02e2a7dbdda08e823de444f7527cc883c，
`src/zh/zerobyw/src/eu/kanade/tachiyomi/extension/zh/zerobyw/Zerobyw.kt`
（blob f5c5d04aa73413d09fc32c1b70470bc6a7923977）。现上游使用 PC 路由；它不提供
旧 `/comic/` 作品与新 `pc-` 身份的映射。现站已接受的完整元数据/游客锁章方案保持。

| 行为 | 已有宿主调用与源消费 | 本轮核对 |
| --- | --- | --- |
| 旧站目录 | get_chapters → 非 pc- 分支 → 原锚点选择器 | 正式0.1.11严格离线反例证实1001条截为1000且Complete；改为读取实际描述符缓冲区内全部条目，超出容量整项失败 |
| 旧目录身份 | 原 chapter:<旧作品ID>:<原路径> | 沿原normalize_chapter_path生成身份，按完整编码路径去重，保留首个原位置；不按标题或编号删条目 |
| 无号/方向 | 原数组、chapterNumber=null | 无号公告等继续保留；旧网站真实方向没有本轮原件，保持unknown，不新增ManualOnly或猜readingOrder |
| 现站目录 | pc_chapters/emit_pc_chapters，PC分支提前返回 | 五部官网真实完整mangaDownloadChapters共97条与正式WASM逐ID/位置一致；本轮不修改该分支 |
| 现站权限 | 原可读锚点、login/vip锁行及get_pages | 保留原业务ID、锁章提示和权限拒绝；不把不带链接的锁章误删 |
| 其它功能 | 列表、搜索、页表、设置、域名和素材 | 保留已接受行为；不改App/SDK或旧作品映射 |

边界输入仅证明实现缺陷与修正，不是旧站真实数据：1001条、重复同ID且同题不同ID、
4097条超过描述符容量均以现有dev runner宿主严格offline replay执行，未请求伪造作品ID。
旧站真实热门入口 `http://www.zerobywgbo2.com/comic/category/order/hit/page/1`
本轮返回传输 Unexpected EOF；不能据此指认CF、登录或站点失效。没有获得真实旧作品ID，
旧目录方向、分页与旧新身份映射仍未验，不用现站五部成功覆盖旧分支未知。

证据位于 Koma `.hvigor/outputs/published-source-order-audit-20261123/youku-investigation/`
的 `zero-legacy/` 与 `noy-zero-followup/zero-provider-order-comparison.json`。
根Cargo.lock版本由主代理中央同步，保护其它WIP；本代理只改该源三文件，不提交推送，
无设备操作。候选构建与真实普通设备验收分别记录。
