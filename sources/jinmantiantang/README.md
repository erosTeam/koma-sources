# 禁漫天堂 JM

## 列表数据与榜单

[JMcomic3 Flutter 的数据模型](https://github.com/MrYu-JMComic/JMcomic3-flutter/blob/main/lib/basic/entities.dart)定义日榜、周榜、月榜、最多爱心及两级分类。Koma 的 `get_listings` 增加对应入口，`get_manga_list` 使用原 `categories/filter` 接口的 `mv_t`、`mv_w`、`mv_m` 和 `tf` 排序。热门、最近更新、关键词搜索及分类 slug 继续使用既有规则。

列表摘要直接复用回包作者与两级分类，分行展示。列表条目不逐部拉取详情。普通标题直接返回，包含实体或需要 HTML 字符规范化的标题继续使用宿主解析。

## 0.1.19 作品接口超时

上游 `fetchMangaUpdate` 读取 `album`。Koma 的详情、目录及阅读前的章节归属校验都要读取该接口。实测部分线路建立连接后超过 30 秒才返回首字节，因此只将该接口的等待上限从宿主默认 15 秒调到 45 秒。保留上游随机选择 API 主机、传输失败后下次重新选线和每两秒三次请求的限制，不改变图片请求。

## 作品评论的楼内回复

支持楼内回复的宿主按原站主评论分页，显示原站内嵌回复的数量。展开时仅重读该主评论所在的一页，核对作品编号和评论 CID 后读取该楼回复。原站在父帖内提供全部回复，无独立回复游标。原站更新导致该评论移出所在页时，提示重新打开评论列表。旧宿主继续显示原有的平铺评论与回复。

## 0.1.11 作品只读评论

`metadata.comments` 仅声明作品作用域；`comments::get` 经现有 `Context::api` 读取 `forum?mode=all&aid=<作品>&page=<页>`，沿原 API 主机发现、请求限速、令牌和解密链路。参考 JMComic-Crawler-Python `f60b752c771dbc50212a7c9b7929951573c76001` 的 `jm_client_impl.py:1073–1088`、`jm_entity.py:667–760` 与 `jm_toolkit.py:896–930`，不以 Mihon 没有评论入口推断原站没有评论。

读取 `list`、主评论 `total`、稳定 CID、昵称／用户名、HTML正文和 addtime；按主评论每页10条判断续页，不按展开回复后的行数或去重数判断。原返回内嵌的 replys 逐层保留，宿主v1为平面列表，回复正文标明回复对象，保留剧透标记；不增加发言、点赞或账号能力。不支持章节评论，不把作品评论冒充每章独立讨论。

原作品／章／页身份、图像还原与镜像、普通设置及最低App1.4.3不变。未支持评论的旧宿主忽略可选声明。最终 WASM 已完成加密评论、内嵌回复、去重分页与错误分类的受控响应回放。237 从普通源内搜索和详情打开《秘密教学》，最终包首屏12行及两次续页10／11行正常显示，关闭后立即重开仍从首屏读取。最初旧缓存API主机在响应头到达前失败，普通重试沿已有主机失效及发现流程恢复，不将失败视为空评论。


## 0.1.10 簡介與多語言顯示

禁漫天堂（JM）的漫畫與分集圖集，按站內分類及標籤整理。此入口提供匿名公開內容，帳號收藏與簽到請在原站使用。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

书源 ID `com.jmcomic.koma` 对应 `https://18comic.vip`，与 HANMAN18 分开。参考用户指定 Keiyoushi 索引中的 source `6286738698187452081`，扩展版本 1.6.64。行为参考和图标均固定在 [Keiyoushi `de743aed` 的 `zh/jinmantiantang`](https://github.com/keiyoushi/extensions-source/tree/de743aed846da53e00c45ab26ee0e77f7bb4355b/src/zh/jinmantiantang)。0.1.19 最低 Koma 版本为 1.4.3。

| 行为 | 上游与 Koma 实现 |
| --- | --- |
| 匿名列表与检索 | `Jinmantiantang.getPopularManga`、`getLatestUpdates`、`getSearchManga` 对应 `get_manga_list`、`search`。保留热门、最新、ID 和地址直达、文字、分类及标签搜索、原分页。搜索标签由 `get_filters` 从 `/categories` 的标签区读取；旧目录参数继续受理。宿主将所选值交给 `get_manga_list` 或 `search`，源内 `list` 按 API 原样编码分类 slug（包括大小写），默认 `c=0` 对应最新 A 漫。禁漫汉化组按 [官网搜索入口](https://18comic.ink/search/photos?main_tag=0&search_query=%E7%A6%81%E6%BC%AB%E6%B1%89%E5%8C%96%E7%BB%84) 使用站内搜索。保留有合法作品 ID 的空标题条目，由宿主显示原有编号备用标题。 |
| 作品与章节 | `fetchMangaUpdate` 对应 `get_manga`、`get_chapters`。保留原标题实体处理、详情字段、分集标题和顺序。章 ID 包含作品与章节原始身份。正文先验证所属目录，页 ID 使用原始位置，重复位置照常保留。 |
| 正文图片 | 上游 `getPageList` → `ScrambledImageInterceptor`。0.1.20 的 `pages` 保留原位置、页 ID 和 URL，只在 `get_image_request` 校验归属后下发 `wasm_image_v1`。封面、缩略图和章节号小于 220980 的图片不处理。其余由 `image_rows` 沿用 10 条、268850 起 MD5 末位字符码模 10、421926 起模 8 的规则，后两种取余后乘 2 加 2。 |
| 条带与离线 | `ReaderPageSourceAdapter` 解析图片请求，`sourceImageProcessorTask` 调用包内 `reversed-strips` 的 `y\|N`，底部块带余数移到顶部，块内行序不变，高度不足一条时原样复制。下载保存还原结果。旧包页表的 `jm_stripes_v1` 仍由宿主处理，已还原的离线文件按 `requiredImageDecodeResolved` 跳过。 |
| 兼容条件 | 上游按实际字节透传 GIF，包括 gzip 解压后的 GIF，不能按 URL 判断。安装时按必需能力检查，清单数值门槛仅保护旧客户端。需要还原时，`get_pages` 与 `get_image_request` 均要求 `source_required_image_decode_wasm_v1` 和 `source_image_input_v1`，缺一返回不支持。请求描述的 `requiredImageDecode` 同时指定 `autoGzip: true` 和 `skipPixelFormats: ["gif"]`，由宿主先解压再按实际格式判断是否跳过像素处理。 |
| 镜像与限流 | 匿名 API 从上游服务目录取主机。Koma 的每次 WASM 实例复用已有私有会话保存非敏感主机，网络失败按代失效。专属限流按 API origin 共用 3 次/2 秒，普通封面和图片请求不计入 API 窗口。 |
| 账号范围 | 原参考 `/login` 以 multipart 登录，随后同时使用 AVS Cookie 与 JWT。收藏夹及自动或立即签到仍在原站登录使用。Koma 1.2.0 提供私有凭据存储和单一精确 API origin 的授权。JM 的动态 API origin 与响应 AVS Cookie 需要另外支持。现包提供匿名浏览和阅读。 |

请求需要 `source_rate_limit_jm_v1`。需解扰的图片需要 `source_required_image_decode_jm_stripes_v1`。缺少能力时返回明确提示。匿名 API 的传输失败、原站拒绝和已移除作品或章节分别处理。

本地以 73 部真实作品、4842 个目录位置和 9142 个页图位置验证匿名路径。生产解扰算法与 8 张真实条带图的独立还原结果逐像素一致。原图标和许可见 [ASSET_SOURCES.md](ASSET_SOURCES.md)、[LICENSE](LICENSE)、[NOTICE](NOTICE) 和 [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt)。

## Koma 栏目与关键词搜索

`get_filters` 仅展示关键词请求会消费的标签、排序和搜索范围，`search` 把关键词与所选标签送往原站搜索。类型和时间属于目录请求，收藏属于原站账号入口。

## S502 兼容修复

对照 Keiyoushi #21532、#21569 的提供方故障合同。Koma 只在有效对象明确返回空图片数组，或热门接口返回可确认不含限流和挑战信号的 503 时，向事先登记的另一节点请求一次。保留镜像偏好、匿名权限与既有会话。
