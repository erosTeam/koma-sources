# 拷贝漫画

## 簡介與多語言顯示

拷貝漫畫的繁體中文漫畫書庫，保留各作品原站分組的分話目錄，可切換簡體顯示書目文字。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

固定参考为 coffee522/extensions-copymanga 的 Apache-2.0 commit
655896cce1dd8a235c10d4c9d4b370d7f265c651；已读全部六个 Kotlin 源文件、
build 定义与许可证。Koma 的 Rust/WASM 版本通过正式书源订阅分发。没有复制缺乏明确许可的 APK/smali，也没有复制 Aidoku/Homo。
0.1.19 合并同步 coffee522 的 `650efd454b037da9193f9395d5e431bb5007c443`
（v1.6.13，`CopyManga.kt`、`CopyMangaWebChapters.kt`、`CopyMangaWebPayload.kt`、
`CopyMangaHtml.kt`）与 Keiyoushi `src/zh/kaobeimanhua`（`Kaobeimanhua.kt`，Apache-2.0）。
原站公开网页阅读器在 HTML `<script>` 中下发 AES 参数并本地解密；本源自同一公开网页请求
按上游网页前端同样方式读取并本地解密，仅使用公开免登录内容。归属见 NOTICE。

上游同步对照（0.1.19）：

| 上游实现与请求形状 | Koma 调用位置 | 源内消费位置 |
| --- | --- | --- |
| Keiyoushi API `platform: 1`、`version: 2026.10.16`，优先 API `comic2` / 分组目录 / `chapter2` | `get_manga`、`get_chapters`、`get_pages` | `Context::http`（API `Version` 头升至 `2026.10.16`）与 `operations.rs` 原 API 分支 |
| Keiyoushi `getPageList`：桌面页 `/comic/{slug}/chapter/{cid}`，HTML 不带 API 头，取 `var cct` 与 `var contentKey`，前 16 字节为 IV、其余 hex 密文 AES-128-CBC(PKCS7) 解密得 URL 数组 | `get_pages` 在 API 失败、状态非 200（含 210/521/403）、`words`/`contents` 长度不符或页数 ≤5 时回退 | `src/web.rs::web_pages`、`src/crypto.rs::decrypt_web_payload` |
| coffee `CopyMangaWebChapters`：详情 HTML 取 `ccz` 与 `#dnt[value]`，带 `dnts` 与 `Accept: application/json` 请求非 `/api/v3` 的 `/comicdetail/{slug}/chapters`；校验 `build.path_word`、`count == chapters.length`、UUID 格式与全局唯一，`default` 组优先、组内倒序、非默认组标题 `组名：章节名` | `get_chapters` 在 `comic2` 或分组目录 API 失败（含 210/521）时回退 | `src/web.rs::web_chapters` / `parse_catalog`（与 API 目录同一 ID、`url`、`mangaId`、`index` 生成逻辑） |
| coffee `CopyMangaHtml.parseCopyMangaDetails`：`.comicParticulars-title` 内标题、`data-src` 封面、作者链接、状态与题材、`.intro` 简介 | `get_manga`、`search`/`get_manga_list` URL 导入在 `comic2` 失败时回退 | `src/web.rs::web_detail_comic` 输出与 API `comic` 同形 JSON，复用 `operations.rs::comic` |
| coffee `mangaPage` 521 镜像回退思路 | `search`、`get_manga_list` API 失败 | `operations.rs::list_api` 在其余已声明 API 镜像间有限重试（最多 3 个其他镜像），普通目录可回退既有 `/comics` HTML 解析 |

回退请求有界：详情与页表网页候选最多 2 个（当前选中 web 域、`https://www.copy20.com` 去重），
目录网页候选同样最多 2 个（每个候选仅详情 HTML 与目录 JSON 各 1 次）；API 详情/目录只请求当前
选中 API 域一次，失败即回退网页。网页候选顺序不无限重试，API 成功且页数 >5 时不发网页请求。
目录导出自 0.1.19 起按仓库规范迁移到 `GroupedChapters` typed 导出：保留原 `id`/`mangaId`/`title`/`url`/`index`
与 `default` 优先、组内倒序，协商 `chapter_reading_order_v1` 时按各提供方组内 oldest-first 位置输出
`readingGroup`/`readingOrder`。原站临时限制期 `/comicdetail` 可能返回 `code: 200` 但各组 `count: 0` 的
空目录，本源识别为空目录并返回明确稍后重试提示，不把 0 章当作真实目录展示。

已实现参考的热门推荐、最新偏好、关键词搜索、排行频道、地区/状态/题材及四种排序，
21 条分页、动态题材、四个 API/Web 域名对、URL 导入、详情、所有分组的完整目录分页，
以及原 words/contents 稳定排序后的完整原图页表。默认繁体；简体转换使用原依赖
com.luhuiguo:chinese-utils:1.0 的完整原始 simp.txt / simplified.txt，Rust 独立实现
最长词组优先转换。原 Java Converter 的整张 20902 字符表、全部 549 词组与边界输入
已和实际 WASM 比较，未用小字表冒充完整转换。两份资源字节未改，归属见 NOTICE、LICENSE。

默认域对为 api.mangacopy.com / www.mangacopy.com；另有 copy3000、copy4000、copy5000 对。
`domain` 设置沿用 API 地址字符串取值，旧三个取值不变，新增 `https://api.copy5000.com`。
作品、章节与页 ID 规则保持 `copymanga:{slug}`、`copymanga-read:{slug}:{uuid}` 与
`copymanga-page:{slug}:{cid}:{index}` 不变。
旧网页抓取成功的 copy4000.com 无 www 地址不是当前参考默认 API 已可用的证明。
HTML 列表只解析 `.exemptComicList .exemptComic-box` 的受限数据 literal，包含单/双引号、
标识键、布尔/空值和转义；不执行网页 eval、函数或任意 JavaScript。

必要宿主适配与差异：
- Koma 没有 Mihon Sort.Selection，采用四值 select 表达完全相同的两种排序乘升降方向。
- 作品分级未由网页逐作提供，保持 unknown；包的成人许可边界不把每作强标成人或安全。
- 章节上传日用现 dateUpload ABI，保原参考 +08:00 的日期语义。完整分组按原 JSON
  成员顺序处理，default 优先、组内逆序；没有用有序字典按字母重排分组。
- 原 zip/mapNotNull 会截断长度不等的页对或忽略坏图行。遵守 Koma 已采用的不丢页边界，
  这类响应整次返回解析失败；有效重复图片保留各自位置和 PageID。
- 无效的旧 latest 偏好按原 allowedValue 回退；明确的搜索筛选输入保持严格类型/取值校验。
- `search/comic` 的关键词请求与目录分支分离，不消费目录题材、地区或榜单字段。
  `get_filters` 返回空列表，最新栏目的原有设置和旧请求的目录分支仍由现有逻辑处理。

宿主适配：
- API 访问要求 `source_http_copymanga_api_v1` 或 `source_http_profiles_v1`（对应已声明的四个
  `httpProfiles` `fresh_http11` `/api/v3/` 域；新增 `api.copy5000.com` 同步登记）。
  未声明 API 能力时列表/搜索 API 分支仍返回 unsupported；详情、目录、页表可直接走网页回退路径。
  实测 API `comic2`/分组目录/`chapter2` 在 `Version` 为 `2025.11.21` 或 `2026.10.16` 时均可返回
  HTTP 210，因此 210 不只依赖升级 `Version` 解决，详情/目录/页表回退为必需路径。
- “最新模式”沿公共设置表单切换排行与普通排序、地区、状态、题材的可见性。
  User-Agent 的空白输入在保存前拒绝，旧空值由 getter 回退到原默认值。
- 作品的原站链接跟随已保存域名；标题栏普通网页入口的动态映射须经宿主正常入口验证。

0.1.18 在 get_listings 保留最新、热门的 ID 和顺序。get_manga_list 的最新仍完整读取 latest_*（含旧版排序与 latest_top），热门仍用 recs。新增榜单只共用榜单频道，地区和状态预设按更新时间倒序，均经 browse 走原目录或排行请求，不修改最新设置。关键词搜索及筛选协议不变。

支持 source_manga_list_info_v1 时，作品卡片按原站实际返回独立显示作者、状态、更新日期、人气和题材。榜单名次取外层 sort，不以分页位置推算，不增加详情请求。

正式工作区使用原 ABI 编译参数、大小优化和 LTO。图片 URL 中唯一的分辨率正则只
编入它使用的 Unicode 大小写和十进制数字类别，表达式及替换规则保持一致。
安装包在打包前检查实际 WASM 是否超过 Native 1 MiB 上限。最低 App 为 Koma 1.4.1。

0.1.1 区分作品封面和章节页图的请求身份。封面沿用站点原图片请求头，保留已有正文身份校验。

## 富设置 v2（source_settings_v2）

`metadata.json` 声明可选 `source_settings_v2` 与 `source_settings_context_v1`。宿主未协商 `source_settings_v2` 时 `get_settings` 与当前 v1 表单一致；`source_settings_context_v1` 只在宿主协商后用于读取已保存设置的显示语言。v2 保留全部原设置键、选项值、默认值、非空校验与条件显示规则，仅增加「设置 → 线路与外观 / 最新列表」分组、榜单状态卡和一般最新提示；`latest_ranking` 的 `visibleWhen` 与原表单一致，不改变保存值或请求语义。
