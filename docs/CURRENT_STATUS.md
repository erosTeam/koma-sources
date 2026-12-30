# 书源维护与验证

这里记录站点实现、SDK、图片插件和订阅分发的问题。更新原问题时保留编号，新增问题按当前最大编号顺延。范围按原记录保留，发布、回放、真机实读各自说明。旧编号只作追溯，记录整理不代表重新验证。

## 最近交付（2026-12-13）

| 编号 | 问题 | 验证结果与限制 |
| --- | --- | --- |
| S504 | 迷雾漫画 · 源浏览与作品详情加载失败 | 0.1.16 已正式发布。0.1.17 加入验证自动接续与 `httpProfiles` 详情传输兼容修复，真机《衡山派傳奇》《宝石魔女》详情、章节、阅读首屏与浏览搜索均通过。0.1.17 已随后续提交 `30f37dd6` 正式发布并回读。 |
| S503 | 瓜子漫画 · 作品详情加载失败 | 2026-12-29 [0.1.23 已正式发布](https://github.com/erosTeam/koma-sources/actions/runs/52450805041)。真机从书源搜索进入《转生哥布林有问题吗？》，正式 0.1.22 请求收到 HTTP 200，因原站标题标签由 `div` 改为 `h1`，旧 `get_manga` 报缺标题。0.1.23 按原站保留的标题类名读取，兼容旧标签。真机同入口确认标题、封面、简介和两卷倒序显示，返回搜索结果正常，已移除临时书源与传输包。固定响应回放覆盖新旧标签及缺标题。最终包实网对照三部作品及新旧宿主能力，两版分别返回相同的 2、121、70 章目录及相同页表和图片请求。瓜子目录不预报正页数，页表通过页 ID 标识所属章节。按该契约实网抽验第二卷 170 页，首图返回数据。真机未进入阅读器。 |
| S500 | NHentai.to 中文 · 混合缩略图格式 | [0.1.16 已正式发布](https://github.com/erosTeam/koma-sources/actions/runs/51649750412)，已从公开订阅下载并核对包内身份、版本、SHA-256 与图标。旧包在 11 张 WebP 后遇到 GIF 缩略图，整章页表解析失败。新包对照同一份原站数据返回 12 页，逐页图片请求描述通过，错页、错媒体、未知后缀及格式不符仍拒绝。真机从书架详情进入阅读器确认首屏出图，末页原图单独核对 GIF 文件头与尺寸，尚未核验真机末页动画。 |
| S499 | 90漫画网 · 章序、主线分段与唯一主线首读 | 0.1.8 候选：仅合并《东京食尸鬼re》同一主线的「章节列表」与「连载列表」（177 章连续位置 0–176，保留两个 134 话 `164.html`/`112343.html` 位置 130/131）及独立组；对仅有一个「连载列表」且其余组全为已知番外/其他版本/其他系列的作品，只将主线组标为 `source-catalog`（《进击的巨人》`chapter-list-10` 157 章、《主人公妻子的生存法则》`chapter-list-10` 118 章），不改变分组边界、章节、位置或原详情条目顺序；《暗杀教室》单组不变，连载与卷并存的《亚马逊人比武大会》不改、不猜主线。真实保存 HTML 离线回放：《东京食尸鬼re》179 章、《暗杀教室》194 章、《进击的巨人》204 章（五组 157/44/1/1/1）、《主人公妻子的生存法则》119 章（118+封面插图独立）、《亚马逊人比武大会》11 章（三组原样）；详情上下文复用输出与直接解析逐字节一致，两章 `get_pages` 34/49 页序未变。Koma 真实排序模型 131 项断言通过：《东京食尸鬼re》选章主线过滤后 01→179 升序连续、134 跨段相邻、番外独立占原槽位；《进击的巨人》主线 0卷→139话、其他四组各自序列不跨组续读/预加载（Before the fall 44 章独立），首读由 139话改为 0卷（主线起点）、跳过已读→1卷、主线读尽不落入其他版本；《主人公妻子的生存法则》主线 第01话→外传4、封面插图独立，首读由 外传4 改为主线起点（第01话）；《亚马逊人比武大会》维持 第07卷。旧宿主回放：无 `chapter_reading_order_v1` 特性时输出不含契约字段且 ID/标题/索引/更新时间与原输出一致；旧宿主真实排序源码 d2995ef4a 下带契约仍回退 139话/外传4，d522e73c0 下分别得到 0卷/主线起点（第01话），无契约均保持原回退。`cargo check --locked --release --target wasm32-unknown-unknown -p koma_jiulingmanhua_source`、`cargo test --locked -p koma_source_sdk --doc`、`build.sh --check-registry`、`check_copy_style.py` 通过（仅既有 port_support dead_code 警告；包级 host `cargo test` 因 no_std E0152 不可运行）。候选包已生成于 `.hermes-artifacts/90mh-chapter-order-final-20261224/sources/jiulingmanhua/jiulingmanhua-0.1.8.koma`（209692B，sha256 `2a0009f1b2d64566f46bffa2026f37ef4373ea75f2adb2c4465c26a05f24e4fe`，manifest 版本 0.1.8 且无 chapterOrder；delivery zip sha256 `4d986e15ecc13d4ffd5b2fe24a6102e87aebf683928d2313931cf6e589b9ed21`）。已提交 5b7ddffd 并发布：[run 51543989127](https://github.com/erosTeam/koma-sources/actions/runs/51543989127)，Release `source-library-a`。公开订阅 index.json 中本源为 0.1.8，下载 `jiulingmanhua-0.1.8.koma`（196485B，sha256 `e636fc2fbd6910474547785fb118ddb317a54a484a7d226c43ac1d84fd61a116`）核对索引、实包、manifest 与 source.info 一致；CI Linux 重打包 wasm 与本地候选二进制不同，manifest 相同、保存 HTML 回放目录输出与候选逐项一致。用正式包回放《鬼畜英雄》133 章首读为第1话、《隐语岛》251 章首读为主组1话，详情仍保持原条目顺序最新在前，隐语岛 239→236 等原站倒跳仍保留。未做真实章节图页或真机验证；Koma 工作树保持干净未修改。 |
| S498 | 禁漫天堂 · 列表性能与栏目 | 0.1.21 候选补充日榜、周榜、月榜和最多爱心，列表分行显示作者与两级分类。新旧 WASM 回放 80 条样本，HTML 解析 80 次降至 1 次，列表各一次请求，既有字段、分页和搜索行为一致。真机同入口保留缓存各开三轮。截到首屏封面的检查点上界旧版约 2.0–4.2 秒，新版约 1.9–4.2 秒，未见明确退化，样本不足以证明提速。周榜、月榜和最多爱心正常显示作品及封面，列表作者和分类分别显示。日榜两次为空，原站当时是否有日榜数据未确认。[0.1.21 已发布](https://github.com/erosTeam/koma-sources/actions/runs/51105691613)，公开订阅安装包版本和 SHA-256 校验通过。 |
| S496 | 网页挑战识别与前台验证 | 2026-12-20 对照订阅 418 个源，95 个包调整。91 个补齐已核实站点的网页会话，其中 22 个同时修复挑战信号丢失；另 4 个已授权源修复错误映射。[2774f826 发布成功](https://github.com/erosTeam/koma-sources/actions/runs/50511167885)，从公开订阅回读 95 个更新包，版本、校验和和网页授权均符合预期；另核对 Buon Dua 0.1.8 正式包。95 个更新包及 Buon Dua 分别回放明确挑战、普通拒绝、嵌套及未知信号、404 和 429，只有明确挑战触发验证错误。XArt Hunter 0.1.6、FTV Hunter 0.1.4 与 Buon Dua 0.1.8 真机可加载热门图集和封面；当时未触发真实挑战。IP手札mini! 实网出现挑战。未对所有站点逐一完成真机挑战，不将接入 Cloudflare 视为曾经出现挑战。 |
| S495 | 安装依赖按宿主能力协商 | 2026-12-18 构建时校验必需、可选声明，自动补齐随包图片处理器依赖。禁漫天堂 0.1.20 同包真机对照，旧 1.8.2 阻止导入并保留 0.1.19，支持能力检查的 1.8.2 可导入并读取设置。覆盖切换后版本即时刷新。旧客户端按 1.8.3 保护。[正式发行](https://github.com/erosTeam/koma-sources/actions/runs/50269478261)已完成，公开订阅前后均为 418 项，S493、S494 共 29 个包升版。逐包回读校验 SHA-256、清单版本、图标、宿主依赖及日志版本均通过。禁漫天堂 0.1.20 已替换 0.1.19。 |
| S494 | 禁漫天堂 · 图片还原与发行兼容 | 2026-12-18 0.1.20 候选改用随包处理器。258 组描述和 50 组像素对照通过，原始及 gzip 包裹的 GIF 均保留动画字节。新版宿主无痕实读，抽验同一话的第 1、5、17、35 页，末页返回第 5 页画面一致。动态 GIF 未在真机单独验证。升至 1.8.3 的发行窗口解除旧包固定，保留能力声明。此前用公开 0.1.19 校验索引、目录、日志和待上传附件，未混入候选。稳定条目变动、候选校验失败或附件归属冲突均在写入前中止。 |
| S493 | 文字页布局与占位封面 | 2026-12-18 26 个后记源的新旧包对照，标题、正文和布局一致。动漫屋 0.1.42 仅在本源处理占位封面，再漫画 0.1.23 按延迟页原模板返回吐槽。两源已回放新旧协议。动漫屋真机实读《一等家丁》第 1 回，54 张正文后显示 2 条吐槽，衔接第 2 回。第 390 回实际为付费页，最终包联网与真机均返回付费章节，阅读器提示需在原站购买或解锁，返回第 1 回仍能读图。其余源未逐一真机实读。 |
| S492 | 禁漫天堂 · 作品请求超时 | 2026-12-17 0.1.19 仅将作品接口等待上限调至 45 秒。慢线路 19.16 秒取回 8 章，真机两轮详情与目录刷新成功，续读第 4 话第 19 页出图。线路延迟仍可能波动。 |
| S491 | Mihon 恢复查找原书源 | 2026-12-17 索引保留来源编号供安装前定位。禁漫天堂打包核对编号 6286738698187452081，转换规则只随包分发。 |
| S490 | 漫画1234 · 分类和摘要 | 2026-12-16 0.1.24 实网核对 16 栏前两页和首页推荐 17 本；真机列表显示推荐作者、简介、章节状态和日期，普通卡片仅用原站现有章节，不为补字段逐本请求详情。搜索排除推荐，修复中文关键词翻页。 |
| S489 | 动漫屋 · 分类和摘要 | 2026-12-16 0.1.41 实网 20 栏前两页共 2800 项，搜索两页 43 项已核对封面。真机列表可见作者、章节、完结标记、评分和时间。搜索原站跨页重复保留原顺序。 |
| S488 | Hanime1.me · 网页正常而书源受限 | 2026-12-16 0.1.4 使用移动端文档请求头并声明同源网页会话。仅改传输配置时仍返回 403；补齐文档请求头后同机热门六本与网页标题、顺序相同，最近更新和单章详情可加载。未验证正文。 |
| S487 | HentaiHand · 浏览不触发网页验证 | 2026-12-16 0.1.10 声明同源网页会话、传递挑战请求标识，移除固定桌面 UA。真机自动弹出、验证后收起并通过网页会话取回列表，再次进入正常。另一台首次自动重试仍失败，手动完成后可加载。实站响应回放 18 项，普通 403 和 429 不触发验证。 |
| S486 | 哔哩漫画 · 章节页序和搜索验证 | 2026-12-15 0.1.28 兼容新版排页脚本的取整属性写法。三部六章 104 页与原站脚本执行顺序逐页一致，首尾 12 张含重试可解码。真机第三卷番外前两页已出图，末页及《國王的裁縫師》146 话仍有加载等待，图床存在传输超时。[0.1.28 已发布](https://github.com/erosTeam/koma-sources/actions/runs/49574084922)，公开包 SHA-256 与索引一致，原失败章节返回 5 页。此前 0.1.27 按章节引用选择排页脚本，搜索验证表单兼容不支持 :has 的环境。两部作品四章共 106 页与原站顺序一致，抽样 12 张含重试均解码成功。图床偶有超时，真机及自动验证成功后的结果页未验。[发布检查](https://github.com/erosTeam/koma-sources/actions/runs/49103126428) |
| S485 | 拷贝漫画 · 分类预设与列表摘要 | 0.1.18 增加四个周期榜、日漫、韩漫、美漫、已完结和短篇，保留原有设置、排序和筛选。实网核对 11 个栏目和周榜翻页，发布包摘要、回放和设置对照通过。未做真机界面复测。[发布检查](https://github.com/erosTeam/koma-sources/actions/runs/49100214698) |

## 待处理

| 编号 | 问题 | 验证结果与限制 |
| --- | --- | --- |
| S505 | 色漫网 · 分类关键词筛选 | 0.1.12 已正式发布并公开回读。恢复按分类筛选和空词提交，兼容原站迁移后的详情和目录结构。最终包通过简繁实网、游标与旧宿主回放。真机确认分类与排序组合、作品详情及阅读首屏。 |
| S502 | 上游周检 · 章节、筛选、登录与页链 | S502 已正式发布并逐包回读。公开订阅收录 417 项，本轮升版 25 包，喜漫漫画保留完整目录及原安装身份。东立图片续期、访问防护留项和真机复验见本条实施记录。 |
| S501 | 上游周检 · XCOMIC 等五源 | 177漫画 0.1.11、漫蛙漫画 0.1.11、MangaTaro 0.1.8、XCOMIC 简中 0.1.27／繁中 0.1.29 [已正式发布](https://github.com/erosTeam/koma-sources/actions/runs/51915517193)。包子漫画 0.1.45 的公开包 SHA-256 与发布前一致。正式回读及真机待验范围见时间线。 |
| S497 | 上游周检 · 漫蛙等五源 | 五源已发布，公开订阅包校验通过。漫蛙待原站复测，少年ジャンプ＋待公开期号样本。Mitaku 见 S446。 |
| S329 | 图片插件 · 水印处理 | 白底样本经实测，v5 已发布。与画面或文字重叠、部分缩放样本仍有限制。后续 v6 的算法优化单独提交。 |
| S281 | 素材 · 六个图标 | 已更新五款，未核对深色背景和浏览首页。爱看漫待取得可核对的官方图标。 |
| S199 | 无限动漫 · 空详情 | 原站及浏览器均出现空正文，原因未明。待原链接恢复或取得同作的可核实官方目录。 |
| S173 | 设置 · 与参考扩展的差异 | 原 85 源范围按固定上游版本对照设置、默认值、实际消费和能力导出。包子镜像设置已交付。其余差项和 Noy 登录后内容待核。 |
| S172 | 目录 · 官方中文名 | 已盘点 85 项。两处仍缺官方依据，待取得原站、品牌原件或可追溯的官方存档。 |
| S087 | 目录 · 章节编号 | 七项修正已发布。爱看漫与我的漫畫待取得可读取的真实目录。 |
| S080 | 92漫画 · 网页有目录但无法读取 | 0.1.7 已修复可访问样本。两个官方入口均拒绝的作品待站点恢复。 |
| S069 | 92漫画 · 正文不可读 | 已复现站点拒绝请求，试验已撤回。待正文接口能持续返回完整数据后验证。 |
| S039 | 全库 · 分层覆盖 | 逐源核对功能和缺项仍在进行。MANGA Plus Creators 0.1.7 待验证 Star Guardian 的 64 章包含官网第二页。快看旧预取任务取消及旧版命令行首次失败的原因未证实。 |
| S023 | 目录 · 中文及高使用量候选 | 13 个候选已进入订阅。部分阅读能力、最低版本和真实账号回流仍待验证。 |
| S016 | Komiic · 镜像连接与大图 | 0.1.15 已核对两个镜像和 .cc 阅读。0.1.36 已用隔离会话验证双镜像账号页续期、拒绝和服务异常。自然到期续期及绕开路由代理时的原网络仍待验证。 |

## 待验证

| 编号 | 问题 | 验证结果与限制 |
| --- | --- | --- |
| S417 | 花火漫画 · 目录加载 | 同一作品 70 章及第 7 话前两页已实读。另一次详情 500 可重试恢复。最初的目录故障未复现。 |
| S355 | 目录 · 书源简介 | 已更新 46 个简介和目录说明。优酷新版仍待兼容版本。喜漫和旧漫蛙待有可信原站目录再补。 |
| S343 | 全库 · 章序与续章 | 119 个书源中取得 105 个的 490 份目录，共 56332 章。另核包子混向目录。受账号和站点限制的样本、优酷版本条件仍保留。 |
| S326 | 无限动漫 · 热门与搜索 | 0.1.14 已发布。目录和搜索实测通过，原网络下的超时未由该结果排除。 |
| S282 | 优酷漫画 · 列表访问 | 0.1.7 已发布并核对摘要，热门首屏与搜索已实测，分页待验。 |
| S162 | 漫画屋 · 首页访问与模板 | 0.1.18 验证列表、详情和正文。相邻三回的原站图片异常单列保留。 |
| S056 | 漫画1234网 · 空目录 | 0.1.13 已发布。空目录提示待真机核对。 |
| S055 | HentaiFox 中文 · TLS 连接失败 | 0.1.7 已发布。账号收藏仍待验证。 |
| S053 | 腾讯动漫 · 免费正文与付费提示 | 0.1.4 已发布。免费阅读和付费提示均待真机验证。 |
| S052 | 菇菇四格 · 开章重复加载目录 | 0.1.2 已发布。并发加载效果待真机核对。 |
| S051 | 老夫子 · 站点拒绝访问 | 0.1.2 已发布。原故障及可正常阅读的样本均待真机核对。 |
| S028 | 漫画人 · 游客没有可读章节 | 已发布。站点屏蔽提示及普通阅读待真机核对。 |

## 原记录标记完成，阶段待确认

这四项原有的完成标记与进度页展示不一致。保留已取得的结果，未重新判定状态。

| 编号 | 问题 | 验证结果与限制 |
| --- | --- | --- |
| S416 | 花火漫画 · 额度提示 | 游客和免费额度耗尽均显示明确提示。401 及没有额度标志的 429 保持原语义。 |
| S411 | 分发 · 旧附件清理 | 已按正式索引保留被引用的附件，安装发行中的附件由 1000 减至 760。 |
| S410 | 哔哩漫画 · 图片排序 | 0.1.25 已发布，同一作品两话的阅读顺序已实测。本次与后续脚本改名分别记录。 |
| S409 | 花火漫画 · 长卷大图 | 0.1.5 按窗口请求长卷页表。原长卷第 1、44、196 页已实际显示。 |

## 以往交付

| 编号 | 问题 | 验证结果与限制 |
| --- | --- | --- |
| S447 | 瓜子漫画 · 正文容器 | 0.1.19 同时读取新旧容器，已验证真机正文与发布包实网请求。 |
| S446 | Mitaku · 站点验证 | 0.1.5 已发布，补充全站图集、作者和简介，保留分类与原验证入口。 |
| S360 | 包子漫画 · 渐变页核对 | 原图为正常渐变，撤销异常判断。撤回缺乏依据的 CDN 改写，0.1.32 已验证两章。 |
| S357 | 包子漫画 · 默认站点与镜像 | 0.1.45 已发布，逐个核对 17 个镜像选项。站点实时可达性随网络变化。 |
| S314 | 禁漫天堂 · 分类筛选 | 0.1.9 接受分类使用的合法文本标识，已在真机核对。 |
| S283 | 龙禁漫 · 浏览与正文 | 0.1.2 已发布，第二页域名回退和整页显示已实测。 |
| S273 | 哔哩漫画 · 书架续读 | 0.1.5 忽略内部定位串，保留真实网页地址校验。加入书架后可继续阅读。 |
| S245 | Komiic · 读者榜与推荐 | 0.1.16 已发布，验证榜单分类和月榜续页。 |
| S241 | 嗶哩漫畫 · 封面地址 | 0.1.1 已发布，实测列表与详情两处封面。 |
| S213 | 漫画人 · 普通版图标 | 0.1.7 使用商店普通版原图，列表显示和正式图标已核对。 |
| S212 | 动漫屋 · 图标身份 | 更新为本站标识，显示清晰度和发布图标已核对。 |
| S202 | 漫画160 · 图片请求头 | 封面请求头修正已发布。实测同一列表六幅封面中五幅和正文可见。 |
| S200 | 嗨皮漫画 · 站点不可用 | 已从可安装目录撤下，保留已有安装和数据。站点仍不可用。 |
| S189 | Zero搬运网 · 目录截断 | 核对 32 章、游客可读和锁定章节。登录态正文不在这次范围内。 |
| S188 | Zero搬运网 · 作品地址 | 0.1.6 输出的作品链接可从详情在内外浏览器分别打开。 |
| S187 | AsmHentai · 目录与短标题 | 0.1.3 验证目录 19 部以及短标题保存、重入和清除。 |
| S186 | 东立 · 空白首页 | 0.1.5 的热门首屏作品和封面已实测。 |
| S167 | 東立 · 目录与设置 | 修正目录、设置和地区限制分类，并核对首页。 |
| S163 | 漫画柜 · 普通列表超时 | 0.1.6 回验显示 42 部及真实封面。原超时原因未明。 |
| S161 | 首页 · 栏目重复 | 修正动漫屋、东立、Komiic、嗨皮的重复分区。连接故障单列。 |
| S149 | 創漫繁中 · 缺图 | 旧包缺图经正常更新恢复，未证实正式资源回退。 |
| S145 | 包子漫画 · 同标题章节 | 精确重复项合并后实测目录 206 章，保留旧阅读位置。仅标题相同不能合并。 |
| S143 | 文档 · 安装与订阅 | 梳理安装、编辑、复制和本地导入说明。 |
| S134 | WEBTOON 繁中 · 公开阅读 | 普通阅读样本通过。未覆盖全章、下载或分季话数解析。 |
| S122 | 素材 · 图标质量 | 原范围已确认完成。个别高清素材仍受来源限制。 |
| S112 | 包子漫画 · 列表访问 | 两部作品的详情、强制刷新及一部正文恢复。验证会话另行跟踪。 |
| S099 | 六漫画 · 搜索 | 0.1.5 已通过普通源内搜索复核。 |
| S098 | 3Hentai · 搜索 | 0.1.4 已通过普通搜索复核。 |
| S097 | NHentai.to · 搜索 | 0.1.4 已通过普通入口复核。 |
| S096 | 我是馬克 · 搜索 | 0.1.1 核对搜索和旧格式详情。 |
| S095 | NHentai.xxx · 空页续取 | 0.1.4 普通搜索及空页续取已核对。 |
| S094 | IP手札mini · 搜索 | 0.1.2 已通过普通搜索复核。 |
| S093 | 人2 · 搜索 | 0.1.2 已通过普通搜索复核。 |
| S092 | 輔大猴 · 搜索 | 0.1.2 搜索及续页已验证。 |
| S091 | 綜合口味 · 搜索 | 0.1.2 已通过普通搜索复核。 |
| S062 | 六漫画 · 部分作品无法列出章节 | 0.1.8 已发布，实测目录和首章阅读。 |
| S061 | AsmHentai · 搜索翻页 | 0.1.5 调整翻页地址判定，已验证搜索续页和公开包回放。 |
| S060 | DM5 · 目录不全与停供提示 | 0.1.26 支持新目录，已验证目录、阅读和停供提示。 |
| S059 | 3Hentai · 正文资源标识 | 0.1.6 允许资源册号与作品号不同，已验证正文和公开包回放。 |
| S058 | CManhua · 网页文本长度 | 0.1.7 已验证两部作品的详情、目录和公开包回放。 |
| S057 | CManhua · 零章节 | 0.1.8 已验证明确零章节的提示和公开包回放。 |
| S054 | 爱看漫 · 地区限制 | 0.1.17 已发布。已在真机核对完整榜单的封面。 |
| S050 | Zero 搬运网 · 搜索翻页 | 0.1.10 已发布。已验证第二页显示新作品。 |
| S049 | 漫画柜 · 正文字典进制 | 0.1.8 支持原站实际进制。已核对第 286 话首图和公开包回放。 |
| S048 | NHentai.to · 正文与大量标签 | WebP、PNG 和多标签样本已验证，核对了公开包和实际运行版本。 |
| S047 | Pixiv · 目录条数 | 已核对可见数量与作品总数不同的情况、公开包和实际运行版本。 |
| S046 | WEBTOON · 章节标题表情 | 修正 UTF-16 代理对处理。已实测并核对公开包和实际运行版本。 |
| S045 | 漫画社长 · 目录与空作者 | 0.1.11 已核对正式包、备用镜像和受影响的目录。 |
| S043 | 哔咔 · 图标清晰度 | 0.1.1 已发布，已在真机对照新旧图标。 |
| S040 | 铃兰之剑 · 翻页和多图正文 | 0.1.1 已发布。已核对末页搜索和四页作品的首末图片。 |
| S038 | 我是马克 · 分页与相簿 | 已发布，修复前的失败样本和正常样本均已实测。 |
| S037 | 輔大猴 · 图片版本参数 | 已发布，修复前的失败样本和正常样本均已实测。 |
| S036 | 综合口味 · 正文结构与图片地址 | 已发布，修复前的失败样本和正常样本均已实测。 |
| S035 | MangaBall · 大目录与中文章节 | 已验证大目录、没有中文章节时的提示和公开包。 |
| S034 | 科技大观园 · 多位作者 | 0.1.2 已核对官网目录、两部双作者作品和普通对照。 |
| S033 | 瓜子漫画 · 零章节 | 0.1.5 已验证明确零章节的提示和正常阅读。 |
| S032 | 幻塔 · 多部作品无法加载 | 0.1.2 已发布。本地验证 16 部并实测三类样本。 |
| S030 | Comic Fury · 简介或封面缺省 | 0.1.8 已实测资料不全时的详情和正文。 |
| S029 | GoDa · 章节下架与长章 | 0.1.6 已核对下架提示和 221 页章节的阅读入口。 |
| S026 | 快看 · 正文和付费提示 | 0.1.7 已核对正式包、镜像、回放和真实免费及付费样本。 |
| S025 | 绅士会所 · 标题空行 | 0.1.2 已核对网格首行和长标题换行。 |
| S024 | 拷贝漫画 · 图标视觉大小 | 0.1.3 已核对正式索引、包内图标和实际显示。 |
| S021 | 目录 · 站点身份与名称 | 已完成本轮 85 项对照。HANMAN18 与喵趣已实测并发布。 |
| S018 | CosplayTele · 链接打开详情缺封面 | 已验证两部作品的封面、正式包和镜像。 |
| S017 | Komiic · 续页、最近更新和筛选 | 0.1.13 已实测并核对正式包回放。 |
| S013 | 东立 · 最近更新与搜索 | 0.1.9 已核对翻页、搜索和正式包回放。 |
| S011 | Komiic · 图标留白 | 0.1.14 已发布并核对真机显示。 |
| S004 | 瓜子漫画 · 标题和作者中的 HTML 实体 | 0.1.6 已发布，正式包复验通过。 |

## 其他兼容性和交付记录

下列条目只记当次实际验证的范围。当前版本和逐版变更以各模块更新日志及正式索引为准。

| 范围 | 结果与限制 |
| --- | --- |
| 安装与分发 | 曾读回 96 个条目的 SHA-256，抽验 5 个发布包。归档固定 ZIP 时间、权限和顺序后，抽查新旧包的三份内容一致，新摘要与索引一致。 |
| 目录迁移 | 大备份最初回放识别 2267 部中的 1196 部，涉及禁漫天堂旧地址及拷贝漫画的规则缺口。此为原始基线。 |
| 设置 | XCOMIC 简体和繁体版验证了目录探测分批请求及旧版兼容。85 个书源的完整设置差异按 S173 跟进。 |
| 列表摘要 | 核对龙禁漫、Komiic 的真实列表响应。后续按 133 个唯一标识盘点，四批共 12 个书源进入正式订阅。漫画柜 0.1.18 当次访问失败，保留 0.1.17。静态入口和历史响应只作线索。 |
| 作品及章节评论 | 禁漫天堂、拷贝漫画、漫画柜、東立、腾讯动漫、紳士漫畫、无限动漫、漫本和漫小肆韩漫已交付作品评论，拷贝漫画另验章节评论。哔咔仍待登录后实测。 |
| 网页验证与搜索 | Simply 0.1.10 列表、搜索正常，未自然触发全部挑战。MYCOMIC 0.1.30 实测列表、详情、章节和阅读。哔哩漫画的验证表单及 HTTP 错误分开处理，人工续接的结果不能证明自动验证成功。 |
| HTTP 拦截器 | MYCOMIC 和哔哩漫画先后对照原包与候选，核对宿主导入、普通响应、挑战和 HTTP 错误。哔哩漫画的 `host-body-example` 为验证专用特性，公开构建默认关闭。 |
| 正文地址 | 包子漫画 0.1.36 已实测两个分片的图片选路，0.1.24 验过受控挑战。哔哩漫画 0.1.6 已回放 31 话 950 个位置。迷雾漫画 0.1.15 不再把普通 403 当成挑战，原反馈正文仍待复验。4KHD 0.1.3 已核对回退规则，真实 429 待复现。 |
| 章序 | 瓜子漫画 0.1.9 按原站导航交付章序。包子漫画 0.1.26 实测跨过初始目录边界。MangaDex 英文 0.1.28、简繁体 0.1.15 已回放同组续章及旧版响应。 |
| 兼容条件 | 禁漫天堂 0.1.6 的最低版本为 1.4.3，保留必需的图片还原声明。Komiic 0.1.17 的最低版本为 1.3.0，原网络或账号下的额度错误仍待复验。 |
| 插件与日志 | 包子横幅 v10 验证两张原图的首尾横幅和页尾白线。花火漫画的两条更新日志已上线。 |

## 时间线

### S505 色漫网 · 分类关键词筛选

- 2026-12-31 · 周检对照 README 固定提交 `949dea25`、NOTICE 固定提交 `1319949c` 和 Keiyoushi main `1dea1ccd`。上游 `src/zh/cartoon18` 的 `Cartoon18.kt::fetchFilterData` 在 [`1b72902e`](https://github.com/keiyoushi/extensions-source/commit/1b72902e444897cb2e022e2a32b5ab0add226474) 改为先解析分类链接，再读取已解码的最后一个路径段作为关键词，保留简繁路径。`sources/cartoon18-zh/src/lib.rs::filter_schema` 自 `13b11131` 起只返回排序，既有 `search` 仍可消费空查询附带的 `keyword`，但宿主拿不到分类选项，也无法从该源的空词筛选入口提交。该缺口早于本次 Kotlin 改动。
- 本机分别抓取简繁 `/category`，均为 HTTP 200，各有 74 条分类链接。两页的链接位于 `.app-content` 内，上游沿用的 `div.content a.btn` 两页均未匹配，已抽取的链接按新旧方式解码所得关键词一致。待按原站结构恢复搜索作用域内的动态关键词与空词筛选，保留热门、最新的普通入口和旧宿主兼容。
- 从公开订阅下载 0.1.11，整包 SHA-256 `0f850310f7777e6d6cc1039d27b29dabdba9fcbb6e27cb17311218faa2595844` 与索引一致。用包内 WASM 在本机 CLI 执行 `get_filters`，有筛选能力时，基础和延迟请求均只返回 `sort`，`useSearchForFilters` 为 `false`，简繁一致。空 `hostFeatures` 返回空筛选。未修改书源，未做 Koma 真机或分类搜索实网联调，事项待同步。
- 0.1.12 · 从简繁原站分类页各 74 条链接提取 72 个唯一关键词。按路径段解码一次，保留原站简繁显示名和实际搜索词，例如简体页面的「纯爱」提交「純愛」。宿主按需取得选项，空词可发起分类搜索，热门和最新仍使用各自入口。公开 0.1.11 对实网详情报标题或目录错误，因同一站点结构迁移。0.1.12 识别新旧主内容容器并保留归属校验。
- 最终包通过 wasm32 锁定检查、构建、注册表、文案和分发校验。实抓 HTML 离线回放覆盖两种语言、重复项、转义、错误状态与句柄释放。CLI 实网对比热门、最新、文本搜索，验证空词分类、分类加排序、第二页各 24 项与跨排序、跨语言游标拒绝。简繁均验证详情、目录、49 页和首图请求，首图返回 HTTP 200 AVIF。书源通用矩阵默认使用数字页码并要求目录预报页数，原样运行在此源返回页参数错误。以源实际 ABI 适配临时矩阵后，通过同一作品的实网回放与首图请求。
- Koma 1.8.7 真机从书源管理确认导入的版本为 0.1.12。在色漫网浏览页打开筛选，空查询选「非H」，再叠加「最新」。未筛选热门、仅分类、分类加排序的首屏各九个作品 ID 均与相应 CLI 回放同序，筛选结果和热门首屏无重合。在筛选结果打开《只属于我们的非幻想》，确认详情、章节和阅读器第 1/49 页出图。真机覆盖简体入口，繁体和旧宿主兼容以包内 WASM 回放为准，未验证登录、验证页或全站分类的逐一阅读。
- 真机始终关闭设备同步。验收后重置筛选并读回热门列表，删除临时导入文件并核实原路径无法接收，恢复息屏设置并释放租约。导入前的搜索输入未完整落字，无法据此确认原安装状态，设备保留 0.1.12。
- 0.1.12 由 `0641d4ff9099ffef74f7f98b7078a4d2eb05a1f7` 触发[主分支构建与发布工作流](https://github.com/erosTeam/koma-sources/actions/runs/52816817722)，构建和发布成功，公开发行目录切换至 `source-library-a`。发布前后公开索引均为 417 项，仅色漫网的版本、包路径和整包 SHA-256 发生变化。正式附件 `cartoon18-zh-0.1.12.koma` 的 SHA-256 为 `72686d3676922221daaf878f482adb64a8e3bbf14c6fb612500ff09a39ea9b46`，与索引一致。包内清单身份与版本匹配，包内图标、公开图标和原站图标逐字节一致。
- 共享更新日志附件 SHA-256 为 `815361b0eb92406257f04b7da3262210a7d169c8d4fec2759bfd80c4161bc726`，与索引一致。色漫网 0.1.12 条目与仓库文案一致，既有日志内容完整。正式包内 WASM 再次核实版本、空宿主能力下的空筛选，以及协商后实网加载的 72 个简体分类选项。正式回读使用[公开订阅](https://github.com/erosTeam/koma-sources/releases/latest/download/index.json)。

### S504 迷雾漫画 · 浏览与详情验证

- 2026-12-29，0.1.16 候选在源内识别原站验证文档和登录表单，协商后把原 GET 的验证编号传回宿主，并声明已登录页面的文档就绪条件。旧宿主沿用原路径。原站 `block` 文档仍返回 `forbidden`。
- 最终包通过构建、注册、分发、文案及 WASM 检查。匿名实网 CLI 对照中，旧包与兼容路径返回 `forbidden`，新版协商路径从原站验证文档识别出 `challenge_required`。原版 CLI 无验证编号签发能力，带编号的响应在离线宿主重放中验证。离线同时覆盖登录、普通拒绝、栏目翻页、空搜索、详情、章节、页表与图片请求。实网矩阵停在匿名搜索门槛。
- Koma 1.8.6 真机旧包复现源搜索和作品详情受阻。候选源打开原站验证，点击「完成并重试」后，网页请求桥接取回最近更新和搜索结果。该次文档交接记录为取消。《衡山派傳奇》详情的桥接未取回数据，随后原生 GET 为 403。仅记录公开标记的诊断包确认响应含 `data-mw-kind="block"` 且宿主签发了该请求的编号。同一台真机在 Koma 网页里走原站搜索进入作品，显示标题、封面、简介和 55 章。
- 作品详情与阅读器验收在 0.1.16 阶段未通过（`block` 在 0.1.15 同样存在，非本次退化），源浏览与搜索修复经确认先行发布，详情 `block` 根因与修复另由后续版本跟进。原站登录态须保留，真机匿名浏览未覆盖。
- 0.1.16 已正式发布。候选与发布提交 `dd234c9737729ea264d82c2538a6f73a1dabccb2`（本地实测候选重建整包 SHA-256 为 `721e425f160bf16f52e5219b9284f46a5b780a0320eaf755db38c669fa167b91`），主分支构建与发布工作流 [52493977724](https://github.com/erosTeam/koma-sources/actions/runs/52493977724) 成功，发行目录槽位 `source-library-a`。公开可安装索引 417 项。仅 `com.miwumh.koma` 的版本、整包 SHA-256、包名、`websitePolicy` 与 `optionalHostFeatures` 变化，其余可安装源版本与整包 SHA-256 一致。
- 公开订阅读回 `com.miwumh.koma` 为 `0.1.16`，[正式包](https://github.com/erosTeam/koma-sources/releases/latest/download/miwumh-0.1.16.koma) 236,354 字节，整包 SHA-256 为 `55b1fc7d8fe48a68f874dc29bf81a691a866e3177b0218b13e6a48e1e3464568`，包内清单为 0.1.16；公开图标与包内图标字节一致；公开更新日志附件 SHA-256 与索引一致，含 `0.1.16` 条目。真机已回装公开版 0.1.15 并读回，四个本地传输包已核对移除。
- 2026-12-29 后续排查，0.1.17 测试包改用状态型 GET 验证编号，启用已声明的文档就绪条件。真机同逻辑诊断包完成原站验证后自动关闭半模态并恢复最近更新。Koma 1.8.6 先返回成功的默认网页桥接结果，未消费暂存文档，随后清理这次交接。最终测试包的最近更新与搜索正常，《衡山派傳奇》《宝石魔女》《希格莉德》《渣男的苦衷》的书源详情仍被原站拒绝，阅读器页表未能进入。
- 《衡山派傳奇》的原生 GET 第 0 跳即返回 403。该请求的最终 URL 与普通 WebView 显示的地址均为 `https://miwumh.com/manhwa/15562/`。原站响应为 `block` HTML，公开标题含「无法访问」，无 Cloudflare 挑战头或 `Retry-After`。普通 WebView 在同一登录态显示封面、简介和 55 章。0.1.17 根因已在下述对照矩阵中确定并修复。
- 0.1.17 根因对照与修复：197 按独立版本号逐组导入对照。仅加标准 `Accept`/`Accept-Language`/`Referer` 无效（详情与纯原生搜索仍 403）；仅加官方传输兼容配置 `httpProfiles: [{"origin":"https://miwumh.com","profile":"chrome131_android"}]` 后，详情与原生搜索均返回 HTTP 200（详情约 195 KB / 178 KB）。结论为站点对原生默认传输指纹的兼容拦截。`src/document.rs` 同时保留状态型验证编号使验证完成后自动接续。发布提交为 `30f37dd6cf8504c6fa9f8b570b455acd627b7dd4`（含前一笔验证接续提交），[主分支构建与发布工作流](https://github.com/erosTeam/koma-sources/actions/runs/52520832267) 成功，发行目录槽位 `source-library-b`。
- 0.1.17 构建、注册、分发、文案、WASM 检查和 SDK 测试通过；最终包 WASM 在空能力与协商能力下离线全链回放通过。197 真机导入正式 `0.1.17` 后从书源管理读回版本：最近更新、搜索正常；《衡山派傳奇》详情显示封面、作者、简介与 55 章，《宝石魔女》显示 47 章；进入《衡山派傳奇》第 55 话阅读页，`get_pages` 返回 146 页，页表与正文插画图片请求加载正常。真机保留已验证的 `0.1.17` 和原站登录态，同步保持关闭，临时传输包已核对移除，设备恢复息屏并释放租约。
- 0.1.17 公开订阅逐包回读通过：可安装索引 417 项，仅 `com.miwumh.koma` 的版本、整包 SHA-256、包名与 `websitePolicy` 变化（其余源除共享更新日志聚合文件哈希外一致）。公开包 236,097 字节，整包 SHA-256 为 `541713e1d561a98d7cd56f7e687f799bd70fe9910ba3c726c317cc48f71d5876`，包内清单为 `0.1.17` 且含 `chrome131_android` 的 `httpProfiles`；图标与包内图标一致；公开更新日志附件哈希一致且含 `0.1.16` 与 `0.1.17` 条目。索引 SHA-256 为 `197d0c824ae5d6fea3c7d90ef5459fffb183dac4c17661008df956ecbc97b97b`。未覆盖边界：真机未在清除原站登录态的匿名条件下复测浏览全链路，付费章节按账号权限未逐一展开。
- 以公开版台账提交为基线重建 0.1.17 验证接续候选。构建、注册、分发、文案、WASM 检查及 SDK 测试通过。包内 WASM 离线对照覆盖空能力与协商能力的列表、搜索、详情、目录、页表与普通拒绝。匿名 CLI 协商路径识别 `challenge_required`，实网矩阵停在搜索。
- 同一候选包在真机打开最近更新与搜索，宿主日志分别记录默认网页桥接 HTTP 200。随后打开《衡山派傳奇》，原生 GET 第 0 跳 HTTP 403，原生耗时 646 毫秒，详情操作总耗时 4.77 秒。《宝石魔女》也显示详情访问受限。既有显式网页请求的 403 与普通网页主文档可读并存，站点拒绝条件仍未知。未执行针对拒绝页的传输配置和请求头组合试验。两部作品未进入阅读器，本轮未复现用户可见的验证页，自动关闭仍以此前同逻辑包的真机记录为证。
- 验收结束后回装公开版 0.1.16 并从书源管理读回。两份文件传输已清理，确认同步关闭、亮屏超时已恢复、设备已息屏并释放租约。
- 2026-12-29 对照矩阵定位详情拒绝根因。以继承验证自动接续的包为基线做单变量真机对照：基线详情桥接未取回后原生回退 HTTP 403（`data-mw-kind="block"` 拒绝模板约 20051 字节）；仅加标准 `Accept`/`Accept-Language`/`Referer` 在默认桥接与纯原生下详情仍 403（纯原生搜索同样 403）；仅加 `httpProfiles`（`chrome131_android` 或 `chrome145`）后两部作品详情原生 HTTP 200 并完整解析目录（原生 profile 回退约 1.2–1.5 秒，桥接先 miss 再回退原生约 4.9–5.3 秒）。根因为原站对默认原生传输指纹与网页桥接 `fetch` 的作品页请求返回 `block` 拒绝模板，与登录态无关。
- 0.1.17 正式候选仅新增 `websitePolicy.httpProfiles`（`https://miwumh.com` 使用 `chrome131_android`），保留已验证的 `webFetchBridge: true`、验证就绪选择器、请求头与 `optionalHostFeatures` 不变；版本 `0.1.17` 涵盖验证自动接续与详情加载兼容两项修复。宿主清单校验不要求为 `httpProfiles` 声明专属能力名或提高最低版本。
- 最终 0.1.17 包 235,322 字节，整包 SHA-256 为 `ffb41330caab56625d43f0250c2623c24b04d45fb8876602bf85e792901a26a1`。构建、注册表、分发与文案检查通过。最终包 WASM 离线回放覆盖空 `hostFeatures` 与协商能力的列表、搜索、详情、目录、页表与图片请求全链通过；合成挑战页在协商路径返回带 `challengeRequestId` 的 `challenge_required`，普通 403 `block` 页两条路径均归 `forbidden` 不误触验证。匿名开发机 CLI 沿调用链执行：`info`、`get_listings`、`get_image_request` 成功，空能力正文请求为 `forbidden`，协商路径识别为 `challenge_required`；实网 smoke 同样停在匿名搜索门槛。
- 197 真机导入 0.1.17 并从书源管理读回 `v0.1.17`。最近更新桥接 HTTP 200；搜索与详情打开《衡山派傳奇》（15562，封面、作者、简介、标签与 55 章齐全）和《宝石魔女》（封面、作者、简介、47 章齐全），`get_manga` 与 `get_chapters` 均 completed。《衡山派傳奇》第 55 话进入阅读器后 `get_pages` completed 返回 146 页，首屏与翻页图片 `get_image_request` 均 completed，截图确认第 2 页标题插画实际渲染。验收完成后明确保留已验证的 0.1.17（便于直接使用），原站登录态保留、同步保持关闭、设备临时测试包已清理并读回不存在、亮屏超时恢复且已息屏，租约已释放。0.1.17 尚未推送或发布。

### S503 瓜子漫画 · 正式发布回读

- 2026-12-29 · 候选和正式发布提交均为 `1e51d2aec44129a0e9ff59c854ad09bcea90036c`。主分支构建、发布通过，[发行目录为 source-library-b](https://github.com/erosTeam/koma-sources/releases/tag/source-library-b)。
- 公开安装索引 417 项，完整目录 419 项。仅 `com.guazimanhua.koma` 的书源条目和更新日志正文有变化。其他可安装源的版本和整包校验和一致。索引 SHA-256 为 `160e9ef651f6a63bc79a28acc679dd8b930664fd2c6119e3899ad6feab40e7cd`，完整目录 SHA-256 为 `c889d7631043018929dd2e00d58b58376c15fbf60b7af35f7bf54bf9117c56c4`。
- 从公开订阅下载 [瓜子漫画 0.1.23](https://github.com/erosTeam/koma-sources/releases/latest/download/guazimanhua-0.1.23.koma)，整包 86,133 字节，SHA-256 为 `1d1805fd1e4216e25c77288be8017c378aaa69d13877fa7a235d6ec06f8e9e7d`。包内清单和 `source_info` 均为 0.1.23，包内图标与公开附件字节一致。更新日志附件 SHA-256 与索引一致，0.1.23 条目及旧记录均读回。
- CI 正式包与本地真机候选包的 WASM 字节不同。用正式包沿搜索、详情、章节、页表和图片请求复跑三部作品，空能力和协商能力两条路径的业务响应均与候选一致。

### S502 上游周检 · 章节、筛选、登录与页链同步

- 2026-12-28 · [主分支正式发布](https://github.com/erosTeam/koma-sources/actions/runs/52256287722)成功。提交 `9cdef357` 发布到 `source-library-a`。公开可安装项由 418 变为 417，完整目录 419 项。
  - [公开安装索引](https://github.com/erosTeam/koma-sources/releases/latest/download/index.json) 的 SHA-256 为 `e8c447cd8c3a42e21091f1605f9c5dd77389d55fb5774921e24c57955fb71b41`。[完整目录](https://github.com/erosTeam/koma-sources/releases/latest/download/catalogue.json) 的 SHA-256 为 `96c313d4d6d471f890953ffebb60e446abc6f06a42babe8eb0dcbb3e0a8b35ef`。
  - 下表逐包核对了公开版本、实际整包 SHA-256、包内身份和清单、WASM 文件头及包内与公开图标字节。同步核对了 25 个公开版本的书源更新日志。喜漫漫画在完整目录标记不可安装，既有包身份沿用。
  - 本轮范围以外的可安装书源版本与整包 SHA-256 一致。正式包的真机复验仍按下列路径执行。

| 书源 | 公开版本 | 目录状态 | 整包 SHA-256 |
| --- | --- | --- | --- |
| `3hentai-zh` | 0.1.14 | 可安装 | `dcf8f06c412bcf0b89f4f7bde5f443448a9021f0621a21cbfba67e7c9312824f` |
| `bakamh` | 0.1.9 | 可安装 | `80938152a43c216c24dbe84d29dcac0d0b4fdf6fda265c8ce58e9a8c51a1b33e` |
| `dumanwu` | 0.1.9 | 可安装 | `a68e219df2138b4bfb88432adab7910491f80af7fc28d82cab72109cf38e367b` |
| `favcomic` | 0.1.5 | 目录保留 | `e8002ab0bef51d3d3ffbe3fb4d896faef06de03ca4cdd553cb35e9bc2f34f605` |
| `hentaiclub` | 0.1.15 | 可安装 | `44c3a69f51f00c5ad92e96719f5af1e6ec662d1618c0a971eeef5511e522148c` |
| `jinmantiantang` | 0.1.22 | 可安装 | `bb3d6886fa653ecaf591ed510bd4638a64b74760eebb10c0e3fd348e399da4d5` |
| `magazinepocket-ja` | 0.1.6 | 可安装 | `4361fad5b678cd828c95b7444e3392fc7d94aeacd7a0a15dc765dbdf9f2f0035` |
| `mangaball-zh` | 0.1.17 | 可安装 | `bc688eade416f0f5ea8c326f5b559c8733326c7721aacc9b7a7f54f6937c6b76` |
| `mangareadorg` | 0.1.8 | 可安装 | `924499493ee7c16541618c31146a89cbd4c336b2f27bf43ee2a9b0511b6de22d` |
| `manhuawu` | 0.1.25 | 可安装 | `77310c2db105938064ae7481f73358de31b05c0ceed8beeee789d5b4c680e93b` |
| `mh160` | 0.1.24 | 可安装 | `be388281609c465cf051a3f066bc01918f8e6d70be654592f8f802ea91b738ba` |
| `rumanhua` | 0.1.9 | 可安装 | `d996b18ed17ea04220321034b81788a809c4127f8c2feb68f35284433e1f4b17` |
| `sixmh` | 0.1.18 | 可安装 | `1909bc74ae91005f1931160ef46d2690e567c914370a5ba7cae5c425cb141c44` |
| `terrahistoricus` | 0.1.17 | 可安装 | `97afec196c7acd91e2bc18126f1bd0348e2aa017266861fdc13611a312e701ca` |
| `tongli` | 0.1.22 | 可安装 | `95eb8742d246f8213abc2086a7ef210ab7ac93f8b59d0000b82164cd9816c727` |
| `vomic` | 0.1.4 | 可安装 | `abfdd8f40914705926c323c1dfde5206fcbc7ee507a444780dfffd07bc855bcf` |
| `webtoons` | 0.1.20 | 可安装 | `70ce889dc31913084e4e9ead65e5178f6219593509f331e919ba0f62642010a7` |
| `webtoons-de` | 0.1.8 | 可安装 | `e6800a71f95089fb18d48f558d3d723b735fb17cc58c1b1a3fd017206fb0eb6b` |
| `webtoons-es` | 0.1.8 | 可安装 | `2f51cf15c6e44fc9abd51efd76511d76a9b68f44158b0b5d6e2f7f1b4a9ea24d` |
| `webtoons-fr` | 0.1.8 | 可安装 | `9151dbd24cdc5f3e08f1bcd691b04539ae8d6eb8db75e36dd3ee70c040ec7009` |
| `webtoons-id` | 0.1.8 | 可安装 | `36b22767aaf0fc1f98c62806f754d7c3cf5b41a5dadb756825b0f61d18ad2702` |
| `webtoons-th` | 0.1.8 | 可安装 | `a1b23693d2ed79324749c9fd1e4d03766721dba8d6165b799307318163ba1c99` |
| `webtoons-zh-hant` | 0.1.25 | 可安装 | `0b10a6b55320bb68a8cec81b6eebfa01894c096c428af06b241968c8c9025288` |
| `weebcentral-en` | 0.1.8 | 可安装 | `e4adaf9e76f8a747715fac58108fb511584f69dcffaf7d73447b436bc96eb61b` |
| `yiqiqimanhua` | 0.1.12 | 可安装 | `2fbdf313b01509dfa446ad1a44491c80823005fc3f1b3fa9fc7f9df38630ab52` |
| `zaimanhua` | 0.1.24 | 可安装 | `4904039467165631f1da51f97c557a68253867ec506724d23ae09190319f824d` |

- 2026-12-28 · 依据实际发布基线 `fe4b8610`、周检台账 `90484d7b` 与冻结上游 `b7e8d357` 产出隔离候选。以下为实施结果，后附周检时的原始依据。3Hentai 的公开索引实际为 0.1.12，周检所列 0.1.13 是本仓原 Cargo 版本。候选 0.1.14 的 Cargo、清单、索引及零参信息一致。
  - `ab177ff5` · MangaBall 中文 0.1.17、泰拉记事社 0.1.17、喜漫漫画 0.1.5。MangaBall 旧站作品和章节网页均返回跳往新域的 301，保留按关键词和已保存 ID 访问，最终包回放新域列表、详情、目录、页表、图片及评论。匿名实网搜索和列表遇到 403。泰拉对照公开两主题列表及详情，辅助查询最多两次，明确拒绝、限流或取消时停止。无法确认主题时继续使用旧作品网页入口；旧平铺请求有效。两主题实网外链正确，旧入口对 Talos-II 作品回首页。新旧包对照同一章均返回 61 页，首屏页 ID 和图片解析一致。喜漫按 S200 做目录级撤下，候选安装索引无该源，完整目录保留原版本和身份。
  - `d90aed17` · 177 漫画 0.1.12、WeebCentral 0.1.8、Baka 0.1.9、MangaRead 0.1.8、漫画屋 0.1.25、六漫画 0.1.18。177 仅热门使用合并列表，回放保留 latest 和空词入口及数字游标。WeebCentral 跨游标共用全目录显示章号，显式标题偏好生效。Madara 两源回放真实格式的旧标识与占位行。漫画屋及六漫画只认可已识别推荐空态或明确空态；正常单页、未知模板和验证码分别回放。匿名原站抽检中 177、漫画屋返回 403，六漫画域名未解析。
  - `e6d0e40a` · WEBTOON 英文 0.1.20、繁中 0.1.25、德／西／法／印尼／泰语各 0.1.8。最终包回放双角色、仅画师、Canvas、连载图标及英文旧式明确状态词，保留七个包各自的身份。英文两条作品详情的本机匿名对照均返回 404。相关作品、音乐和章缩略图沿用本轮既定范围。
  - `32a0d669` · 绅士会所 0.1.15、漫画160 0.1.24、读漫画与如漫画各 0.1.9、マガポケ 0.1.6、东立 0.1.22、3Hentai 0.1.14、vomic 0.1.4、再漫画 0.1.24、禁漫天堂 0.1.22。回放新旧公开页面结构、站点原有请求、署名与筛选、合成账号响应、供方拒绝与镜像回退。再漫画采用固定上游 DTO 合同，未取得两章名字段实际不同的原站样本；同输入的章节 ID、readingOrder 与 chapterNumber 完全一致。マガポケ仅更新匿名客户端 ID 和普通分隔符。禁漫目录 503 回退仅在宿主提供响应头且无拒绝标记或 `Retry-After` 时启用，旧宿主保留原错误；页表区分空图节点、已移除章节与可直接阅读的响应。
  - 独立留项 · HiveToons 继续采用已有普通拒绝、限流、传输失败和服务错误分支，旧包回放确认不会因 HTTP 拒绝发附加请求；防护 Cookie 保留原状。六漫画受保护页表维持原实现，本轮无独立的公开字符串样本。东立已有授权图片签发沿用原实现，缺可验证的有效期字段、稳定路径和到期后续期样本。漫画160 的 HTTP 415 重试属于宿主。
  - 验收 · 核对变更包的 Cargo、WASM、发布索引与目录、旧版身份、原图标字节和整包 SHA-256；执行最终包 `info` 和空 `hostFeatures` 栏目入口，并用同条件回放变更路径。通用 CLI 矩阵要求章节声明正 `pageCount`，泰拉原有目录返回空值，已改用真实目录 ID 逐步执行页表和图片解析验收。真机复验重点为 MangaBall 旧书签和阅读恢复、泰拉两主题作品分享、目录续页与筛选、WEBTOON 署名、vomic 合法账号登录，以及东立已有授权图片缓存过期后重新进入阅读。候选留在隔离分支。
- 2026-12-28 · 对照各源 README／NOTICE 固定提交与上游 main `b7e8d357`（上次周检终点 `450dc063`，上游本轮拉取时 main HEAD 未再前进）。既核对 `450dc063..b7e8d357` 本周增量，也补审各源 pin→HEAD 之间未同步的非批量定向修复（过滤跨源大批量模型/构造器迁移与图标提交，逐提交核对非构造器夹带改动）。以下除单独注明本机 CLI 实网抽检外，均为本机源码对照，部分附纯逻辑/合成 HTML 离线脚本验证；未修改任何书源实现、未构建或回放 WASM 包、未做原站接口复测或真机 UI 验证，全部待实施，不得视为已修复。
- 177漫画（现 0.1.11）[#22509](https://github.com/keiyoushi/extensions-source/pull/22509)（`983a6a7d`）· `src/zh/yiqiqimanhua/YiqiqiManhua.kt`：`getPopularMangaList` 由读取最新文章页侧栏 `#hot_post_widget li` 改为 `allPostsUrl(page)`（`/?cat=30,24,32,36,37,35` 及 `/page/{n}` 附 `cat` 的全站六分类分页列表，约 40 条/页，沿用 `.entry-title a`、`.gp-grid-cover img` 与 `a.next.page-numbers`）；站点重建后首页每分类仅 8 篇，上游关闭 `supportsLatest`；`listUrl` 去掉尾部空段使分类与后续页不带尾斜杠；空词且分类为全部时也改走 `allPostsUrl`。Koma `sources/yiqiqimanhua/src/lib.rs:212-226` `popular()` 仍请求 `/wp/v2/posts` 后 `require("#hot_post_widget")`（原站移除该节点时整次热门失败）且恒返回无下一页；`:86-109` 栏目 `popular` 仍标 `supportsPaging:false`、`latest` 仍走首页；`:259-273` 分类与 `page/{n}` 仍拼尾斜杠（多一次重定向）。保留 `manga:{postId}`/`chapter:{postId}` 身份与 #22186 已发布的选择器、封面 `src` 回退；下架或调整 `latest` 栏目时须兼容宿主已保存的 `listingId="latest"`（映射到全站列表而非报错）。仅源码对照与 URL 拼接离线核对，未实网访问原站。
- 再漫画（现 0.1.23）[#22594](https://github.com/keiyoushi/extensions-source/pull/22594)（`07c07d63`）· `src/zh/zaimanhua` `ZaimanhuaDto.kt` `ChapterDto`／`toSChapterInternal`：章节显示名改为 `(chapter_name?.ifBlank { null } ?: chapter_title).trim().formatChapterName()`（`Common.kt` 的 `formatChapterName` 把整串形如 `12`／`连载版12` 匹配为 `第12话` 等，非数字标题保留原文）；只改 `name`，章节 `id`（`chapter_id`）与目录顺序不变。Koma `sources/zaimanhua/src/lib.rs:960-963` 只取 `chapter_title` 原文（未 trim、未格式化），`explicit_chapter_number`（`:803-820`）只认 `第?整数[话話]`，纯数字章名会少算章号且显示未规范化文本。保留 `{manga_id}/{chapter_id}` 章节身份、`chapter_order`／`provider_chapter_order` 阅读位置与分组、`scanlator` 及 PC 二次请求快照规则；`chapterNumber` 不要把「卷」号当话号填入。同步时必须连 `formatChapterName` 与空白回退一起做并用真实响应样本回放。本机已用 Python 做 12 组名称/章号离线组合验证，但本机无线上 `chapter_name` 与 `chapter_title` 真实样本，二者内容差异方向尚未由原站响应证实。`altTitles`、`stats`、`readingMode` 因当前宿主不读取或 ABI 不承载而不同步。
- 东立（现 0.1.21）[#22573](https://github.com/keiyoushi/extensions-source/pull/22573)（`50349da8`）· `src/zh/tongli` `Tongli.kt`、`TongliDto.kt`（README 固定 blob 即该提交父版本）：
  - 过期图片链接续期（主项）：上游对图片主机 `tongli-ebook-cdn.azureedge.net` 的 HTTP 403 拦截后重新请求 `GET /Comic/sas/{chapterId}`，按 URL path（不含 query 签名）匹配换发新链接重试（带 4 分钟同章缓存）。Koma `sources/tongli/src/lib.rs:1017-1035` `run_get_image_request` 原样回传页表旧 URL；宿主图片下载把 403 视为终态失败、重试闭包固定旧 URL，重进页面重调 `get_image_request` 仍拿到同一过期链接，过期页无法恢复。建议在 `get_image_request` 内先按 SAS URL 过期参数判断（未过期零额外请求，过期或临期才重取 `/Comic/sas/{chapterId}` 并同 path 匹配换发），**不得每图无条件刷新**（每次都会附带 Firebase 匿名注册与 SAS 请求，长章易触发限流），也不要依赖 WASM 全局变量做跨调用缓存（ABI 不保证跨调用共享内存），不改 `page.id`，保留 `Errors[].Code == 3166` 的 `region_restricted` 语义。真实 `ImageURL` 的 SAS 参数名与路径段结构实施前须用原站响应样本核实。
  - 详情作画者拆分（主项）：上游按 `isArtist()`（`Title` 为 `漫畫`/`作畫`/`繪`，或 `Title` 为空且作者列表存在 `原作`/`原案`）拆出 `artists`，其余进 `author`。Koma `lib.rs:742-745,670-702` `artists` 恒为 `[]`，作画者混在 `authors` 中且带 `Title：` 前缀；宿主详情消费 `authors` 与 `artists`。同步时需明确 `authors` 是否一并去掉 `Title：` 前缀（上游改为纯姓名列表）。`Grade18` 对应详情 `contentRating` 仅作可选次项（若做用宿主识别的值如 `adult`，不要写上游枚举名 `Adults`）。
  - 验证与排除：源码对照并追踪了宿主 `ReaderPageSourceAdapter.ets` 图片请求/重试链，未做原站回放。上游「无封面 `null` 不崩」Koma 已因空值回退 `""` 免疫；`contentAccess` 替代 `🔒 ` 前缀不能照搬（宿主不读 `contentAccess`，README 明确保留 `🔒 ` 锁标与 `ManualOnly`）；邮箱登录 key 修复属 Koma 明确不接邮箱登录的范围；`IsUpcoming` 与原数组 index 顺序保持 Koma 既定规则。
- 漫画屋（现 0.1.24）与六漫画（现 0.1.17）· MCCMS [#22530](https://github.com/keiyoushi/extensions-source/pull/22530)（`b2fba27c`）· `lib-multisrc/mccms` `MCCMSWeb.kt::parseListing`：无结果搜索页会展示推荐作品且没有分页器，上游遇到 `#Pagination, .NewPages` 缺失时直接返回空 `MangasPage`（不再 `!!` 崩溃或把推荐卡片当搜索结果返回）。
  - 漫画屋 `sources/manhuawu`：上游子类 `Manhuawu` 直接继承 `MCCMSWeb.parseListing`（固定参考 `10f06eb8`）。Koma `sources/manhuawu/src/lib.rs:915-923` 桌面模板非空词搜索时，0 卡片即报 `listing structure missing`，若有推荐 `.common-comic-item` 卡片则进入 `desktop_list_has_more`（`:818-822` 强制 `#Pagination, .NewPages`/`a.on`/`a.end`），空结果页会报 `parse_error` 或误含推荐卡。建议仅对 `search=true` 桌面分支在无分页器时返回空 `items` 与 `hasMore:false`。保留 `#code-div` 验证拒绝、`search=false` 栏目严格分页校验、`empty query` 边界、`mh:<slug>:0`/`ch:<完整 href>` 身份与 `chapterOrder`（关联已交付 S162，原编号不改）。已做源码对照与合成 HTML 分支离线验证，未实网复测。
  - 六漫画 `sources/sixmh`：上游 `SixMH` 同样继承 `MCCMSWeb.parseListing`。Koma `sources/sixmh/src/lib.rs:759,776-779` 强制要求 `#Pagination, .NewPages` 且分页 `<a>` 不少于 2 个，即便已匹配「没有找到相关漫画」空态文案或无分页空页也会报 `source_error`（README 0.1.5 的 `zzqxv987654321` 实测仅覆盖有分页器的空结果页）。建议对非筛选关键词搜索在无分页器（且排除验证码页）或分页不足且空态明确时返回空列表。保留验证码拒绝、`MOBILE_UA` 搜索头、筛选作用域边界与裸数字作品/章路径身份。已做源码对照与合成 HTML 离线验证。
- 六漫画（现 0.1.17）[#21400](https://github.com/keiyoushi/extensions-source/pull/21400)（`14e22396`）· `MCCMSConfig.kt` 新增 `encryptedPageList` 解密与 `src/zh/sixmh` 切换：`SixMH` 删除本地 Crypto，改用 `MCCMSConfig(encryptedPageList = true)`，其 `decryptParams` 先用 `"\"$literal\"".parseAs<String>()` 把 JS/JSON 字符串字面量反转义（处理部分站点的 `\/`、`\u002b`）再做 Base64 与 AES-128-CBC（前 16 字节 IV、固定 key）解密。Koma `sources/sixmh/src/lib.rs:1043-1076` `literal()` 能取出含反斜杠原文，但 `:1171-1174` 直接对原始字节严格 `base64_decode`，遇到 `\/` 或 `\u002b` 必报 `invalid base64`（最终 `source_error`），页表失败。源内 `:336` 起已有 JSON 字符串反转义函数可复用；AES key/IV 与上游一致。保留反转义后结果与旧无转义样本逐字节一致。本机已用 Python 对比含 `\/`、`\u002b` 样本（当前解码失败、上游逻辑解码成功）及无转义样本（两边一致），未做原站回放。可与上一条 sixmh 空结果修复合并为一次版本步进。
- 漫画160（现 0.1.23）[#22532](https://github.com/keiyoushi/extensions-source/pull/22532)（`e20d8073`）· 上游迁到新共享主题 `lib-multisrc/qtcms`（`QTcms.kt`、`src/zh/mh160` `Mh160.kt`）：
  - 书源侧可同步项：① `QTcms.coverUrl()` 对列表、搜索与详情封面做 `substringBefore("@!")`（去掉图片服务器裁剪后缀取原尺寸封面；上游 `getPageList` 未对页图做此处理），Koma `sources/mh160/src/lib.rs:943,1026` 封面 URL 未去 `@!`；② `Mh160.parseDetails` 作者改读 `meta[property=og:novel:author]`（应对站点桌面/移动模板交替返回）、状态选择器去掉 `p.` 前缀改为 `.works-info-tc` 下「状态」项、题材新增读 `og:novel:category`，Koma `lib.rs:1034-1068` 作者无 `og:novel:author` 兜底、状态写死 `p.works-info-tc span`、`tags` 硬编码 `[]`（`:1053`）。建议按不减少现有结果的加法/兜底同步：作者 meta 作兜底、状态放宽为 `.works-info-tc span`（保留 Rust 文本过滤「状态」）、`tags` 补读 `og:novel:category`（空则保持 `[]`）。保留 S202 的 `Referer`/`Origin` 图片请求头、`mihon` 作品/章节身份（`mh160:`、`mh160ch:` 与 URL 均与上游迁移后一致）、DOM 原序与 `newest_first`、117 项筛选与首屏合同，不照搬上游 `text()` 整段当标题或无「第」字猜章号/卷号逻辑。仅源码对照与 URL 编码离线核对，未实网回放。
  - 宿主依赖缺口（不由书源侧违规实现）：上游 `QTcms.kt` 新增 `retryRefused` 拦截器，对 HTTP **415** 延迟 500/1000/1500ms 最多重试 3 次（注释说明图片主机常先拒绝前几次请求、稍后接受同一请求，PR 正文亦称主题会重问被拒页图）。Koma 宿主图片重试白名单（`ReaderPageSourceAdapter.ets` 的 `recoverableDownloadImageFailure` 为 `[408,429,500,502,503,504]`，`CoverImageRetryPolicy.ets` 亦不含 415）遇到 415 直接失败，`websitePolicy.imageQueryFallbacks` 也不支持 415；而 ABI 禁止书源在 `get_pages`/`get_image_request` 中预下载图片。此项需宿主通用图片重试策略或通用声明能力支持（只记在此，未修改宿主仓，也不把历史 403/404 故障改口归因于 415）；书源侧在能力落地前保持描述返回、不预下载。
- WeebCentral（现 0.1.7）[#21891](https://github.com/keiyoushi/extensions-source/pull/21891)（`468d347a`）· `src/en/weebcentral` `WeebCentral.kt`：
  - 混季章号（主项）：上游把 `useIndexing` 由逐行 `seasonRegex.find(it) != null` 改为对全部章名只算一次 `names.any { ... }`（`seasonRegex` 同时加 `\b` 词边界防 `Chapters 12` 误匹配），`useIndexing` 为真时全目录章号统一用 `(chapters.size - index)`。Koma `sources/weebcentral-en/src/lib.rs:417-437` 仍对每章单独判 `season` 并在「目录序号」与 `chapter N` 解析两套章号间逐行切换，混命名作品出现章号重复与倒挂。离线 Python 复现：新到旧目录 `["Chapter 3","Season 1 Chapter 2","Season 1 Chapter 1","Chapter 2","Chapter 1"]` 当前输出 `chapterNumber=[3,4,3,2,1]`（升序重排后顺序错乱），全目录统一后输出 `[5,4,3,2,1]`。实施时必须在跨游标完整 `catalog` 构建后、`skip(start)` 分页切片之前预计算一次 `use_indexing`（本源有 960 KiB 游标分页，按页重算会使第 2 页编号体系断裂）；为假时保留 Koma 现有 `chapter N` 十进制回退，Koma 现有分词 season 判定已无 `\b` 问题可保留。严格不动章 ID（`weeb-ch:{seriesUlid}:{chapterUlid}`）、`InGroup` position/`readingOrder` 与组名 `chapters`、`publishedAt`、`scanlator` 及游标机制。
  - 标题清理一致性（同 PR）：`cleanTitleIfNeeded` 补到搜索/列表卡片；Koma 详情（`lib.rs:223-228`）已在 `pref_clean_title=true` 时调用 `clean_title`（默认 `false`），但 `listing()`（`lib.rs:180`）未应用该设置。同步后在 `listing` 按同一条件调用既有 `clean_title`（默认 false 输出不变），简介内 Related Series 链接文字保持原文（上游也未改简介内链接，且 README 明确不建独立相关列表）。仅源码对照与离线脚本验证，未做 WASM 回放或原站实测。
- Webtoons 七源（`sources/webtoons` 0.1.19、`webtoons_zh_hant` 0.1.24、`webtoons-de`/`webtoons-es`/`webtoons-fr`/`webtoons-id`/`webtoons-th` 各 0.1.7，七者为互相独立的 crate，需逐个修改）· [#22409](https://github.com/keiyoushi/extensions-source/pull/22409)（`0e9b498b`）· `src/all/webtoons` `Webtoons.kt::fetchMangaDetails` 及新增 `getRelatedMangaList`：
  - 作者/画师角色分离（同步项）：上游改为从 `.ly_creator_in > p.by` 与相邻元素配对取得 `(role, name)`，按 `ART_ROLES`（各语种作画角色词）拆出 `artists`，其余进 `authors`，两者空时互备回退（无角色块时回退 `.author_area .author`）。Koma en `sources/webtoons/src/lib.rs:826-834,884-891` 只输出 `authors` 且不输出 `artists`；`webtoons_zh_hant`（`src/lib.rs:1088-1108,1133`）与 de/es/fr/id/th（如 `webtoons-de/src/lib.rs:1294-1314,1338`）取 `.author_area` 全文本、`artists` 硬编码 `[]`，且 `zh_hant`/`de` 等对按钮后缀不符有 `Err` 硬失败路径会把整个详情打挂。宿主详情消费 `authors`/`artists`。注意宿主 HTML ABI 没有 `nextElementSibling` 导入，需用标准 CSS `.detail_header .ly_creator_in > *` 取有序直接元素子节点后按 `i`/`i+1` 相邻配对（不要照搬 jsoup `:contains`/`:has`，可选节点也不要裸 `?`），输出宿主消费的 `authors`/`artists` 数组。
  - 详情连载状态（同步项）：上游改用 `#_asideDetail` 内 `.txt_ico_up` → `ongoing`、`.txt_ico_completed` → `completed`（否则 `unknown`）替代文本关键字。Koma en `lib.rs:853-866` 仍在 `p.day_info` 文本上做 `UP`/`END` 裸子串匹配（无词边界易误伤英文单词子串），属 #22409 直接行为更新；其余 6 源详情 `status` 目前硬编码 `"unknown"`（属 pin 时既有缺口而非 #22409 新引入回归，可同批补齐并在记录中区分）。只改详情 `status`，不动列表卡 `status` 与身份。
  - `relatedManga`（ABI 支持的增量增强，非现有功能退化，是否随本轮一并做由实现方取舍）：上游新增 `supportsRelatedMangas = true` 与 `getRelatedMangaList`，取非 `/canvas/` 作品详情页的 `.detail_other a`（「You may also like」），标题用 `.title, .subj`，封面 `?type=a92` 改 `?type=q90`。Koma 7 源详情均已抓取并持有同一详情 HTML（可直接复用，零额外详情请求），当前未输出 `relatedManga`；宿主 `source_related_manga_v1` 支持 `data.manga.relatedManga`（宿主自动去重去本作并截前 100 项）。若同步必须：仅在 `hostFeatures` 含 `source_related_manga_v1` 时输出；卡片 `id` 复用各源列表作品 ID 构造函数（保证点击后 `get_manga` 可打开、不改各源 `mihon` 与作品前缀）；封面规范化且只对该列表替换尺寸参数；单卡解析失败或非本站链接跳过，整体异常只省略 `relatedManga` 而不使详情失败；不进 `requiredHostFeatures`、不抬最低 App 版本。
  - 其余 #22409 字段与既有项判定：`banner`、`stats`（views/followers）、`originalLanguage` 宿主均不读取；`contentRating` 本轮建议保留现状不混值域（详情 `contentRating` 在宿主主要作书架智能分类原值标签，上游 `everyone`/`teen` 与仓内 `safe`/`nsfw` 值域不同，且各源 README 不预发年龄同意 cookie）；作品 `url` 去 `readingLanguageCode` Koma 的 `id` 与 `links` 本就不含该参数（章节 viewer 的 `readingLanguageCode` 合同保留）。Webtoons #21184/#21236 空词筛选不同步：`webtoons`/`webtoons_zh_hant` README 明确固定 `949dea25` 与空词边界，de/es/fr/id/th 的 pin `c09b1744` 已含二者且已按 README 映射为 `get_listings` 栏目。页音乐（`110e98d6` 等）与章节缩略图（#21873）因宿主 ABI 无音乐页/`hasMusic`/`thumbnail` 字段不同步（Koma 本就无 ` ♫` 后缀）。本轮仅源码对照，未做 HTML 回放或原站实测。
- Baka／Madara 目录修复 [#21581](https://github.com/keiyoushi/extensions-source/pull/21581)（`1b7f0378`）· `lib-multisrc/madara` `MadaraBase.kt::chapterFromElement`：新增跳过 `href.trim()` 以 `#` 或 `javascript:` 开头的占位行（锁定未购章常链到 `#`，`abs:href` 会把它解析成作品页自身变成假章节），`parseChapterList` 用 `mapNotNull` 逐行跳过。
  - `sources/bakamh`（现 0.1.8）：`src/lib.rs:805-831` 对 `href="#"` 或空 `href` 经绝对化后 host 与末段 slug 校验会通过（slug 变成作品 slug），`:851` 产出 `chapter:{id}:{作品slug}` 假章，阅读路由拼成不存在的作品子路径，同时 `:826-831` 因 fragment/query 非空把 `verified` 置 false 使整部作品从 `bakamh-main` 有序组降级为 `ManualOnly`。修复应在置 `verified` 之前对 trim 后为空、以 `#` 或 `javascript:` 开头的 `href` 直接 `continue`；保留 `verified_flat_catalogue` 其它严格条件、跨作品混入降级保护、`chapter:{id}:{slug}` ID 与 `ManualOnly` 回退。
  - `sources/mangareadorg`（现 0.1.7）：上游 `MangaReadOrg` 为 `MangaAjax` 目录并走 `chapterFromElement`（pin 到 HEAD 该文件未变）。Koma `src/protocol.rs:333-342` 用 `url(&a.attr("href")?)?`（`Url::parse` 且要求 https 绝对地址）直接 `?` 传播错误，遇到 `href="#"`、`javascript:` 或根相对路径会让**整个 `get_chapters` 报 `invalid_request`**（免费章节也全部读不到），也不支持相对链接。修复建议用源内已有的绝对化 `abs()` 支持相对 href，跳过空/`#`/`javascript:` 行，单行解析失败或不属于 `manga/{mid}/` 时逐行 `continue` 而非中断整表，过滤后再赋连续 `order`；保留 `work=slug`、`chapter=slug/chapter` 身份、`InGroup` main 顺序和 README:22 实测的带尾斜杠根路径图片 Referer（不改）。
  - 验证：两者均为源码对照 + 离线 URL/slug 解析脚本复现，未做 WASM 或原站 HTML 回放。
- Baka（现 0.1.8）· [#22241](https://github.com/keiyoushi/extensions-source/pull/22241)（`e251d169`）与 [#21527](https://github.com/keiyoushi/extensions-source/pull/21527)（`442bda5d`）· `lib-multisrc/madara`：
  - 成人筛选修正（#22241，`Madara.kt` `addFilters`／`Filters.kt`）：`manga_adult_content` 对成人作品值为 `"yes"`、非成人可能字段缺失或值为空/`"no"`，旧的 `not exists`（隐藏成人）会漏掉有字段但值为非 `yes` 的非成人作品，`exists`（仅成人）会把非成人空值作品混入；上游改为仅成人 `value=yes, compare=LIKE`，隐藏成人用 OR 分支组合 `NOT EXISTS` 与 `NOT LIKE yes`（可用命名槽位避免键位冲突）。Koma `sources/bakamh/src/filters.rs:151-159` 仍发 `"0"→not exists`、`"1"→exists`。该项只在用户于搜索筛选显式选成人选项时生效（默认全部不变），保留 `scope:"search"`、`useSearchForFilters:false`、两路标题/别名搜索与 `manga:<id>` 去重；**不要**把该改法套到 `mangareadorg`（其 `!=yes` 排除成人为 README:15 实测站点特例）。
  - 状态筛选与登录提示（#21527，`MadaraBase.kt`）：① 上游 `statusFilterOptions` 增加 `upcoming`（上游 Bakamh 中文标签「即将推出」，这是发给站点的搜索状态筛选值而非 Koma 作品 `status` 输出枚举），Koma `filters.rs:15-20` `STATUS` 只有 4 项且白名单按 `STATUS` 校验，补 `("upcoming", "即将推出")` 即可（`mangareadorg` 状态筛选精简 3 项为有意边界不加）；② 上游在无 `#chapter-protector-data` 且普通解析页列表为空、存在 `.content-blocked.login-required` 时抛登录提示而非普通空页，Koma `sources/bakamh/src/reader.rs:181-183` 在 `images.is_empty()` 时一律返回 `chapter_unavailable`（源内 `:141` 对 `.mkjp-ea-lock` 已有带文案 `PageError` 先例），可在空页分支识别该选择器给出明确登录提示（保留加密页表优先与图片 URL 校验；错误码沿用现有 `auth_required` 文案路径或带提示的 `chapter_unavailable` 由实施按宿主登录契约核对）。
  - 验证：源码对照与离线 POST 参数拼接核对，未做原站验证。Madara 本周 #22416（`MadaraNoAjax` 分页/RSS）不适用于走 `madara_load_more` 的这两个 Koma 源；#21815 `wp-manga-get-chapters` 为其它站点 opt-in 模式；`?post_type=wp-manga&p=` 改动因 Koma `document_text.rs` 写死单查询参数且有 `bakamh.com` 数字入口 403/WebHTTP 历史边界，本轮不建议顺带改。`miwumh.com` 已有独立源 `sources/miwumh`（无 Keiyoushi pin、独立身份与登录会话），不在 `bakamh` 上改域名。
- `sources/vomic`（现 0.1.3）· [#21961](https://github.com/keiyoushi/extensions-source/pull/21961)（`b445ebf8`）· `src/zh/vomic` `SignInterceptor.kt` 与 `Dto.kt`：签名参数由仅 query 改为 `queryParams + bodyParams()`（把 POST JSON body 解析为字符串 map 并入，body 同名键覆盖 query，过滤空字符串值后按 key 字典序拼 `key=value&...`），修复无 query 的登录接口签名校验失败（closes #21925）；`LoginResult` 要求 `code == 200 && token != null` 才接受 token。Koma README:17 明确支持账号登录（非无登录源），但 `sources/vomic/src/lib.rs:137-146` `signature(url, timestamp)` 只收集 `url.query_pairs()`，`request_api`（`:183-200`）先算 `s` 签名再单独发 JSON body；登录 `session.rs:101-106` POST `/login` 的 `identity`/`password` 不参与签名，且 `session.rs:106` 未检查业务 `code==200` 只取 `token` 字段。登录签名不被服务端接受会直接导致登录失败，影响游客返回 HTTP 401 需登录的章节阅读。同步时在保留 GET 无 body 签名不变的前提下把 JSON body 字符串键值并入签名参数表，并补 `code==200` 与非空 token 校验。保留私有会话存储、版本标签乐观锁与 `session::refresh` 单飞机制；上游删 `Chapter.sort` 字段不跟（Koma 用 `sort` 判组顺序，`:414-440`）。附带可补 `lib.rs:310-318` `link_id` 支持 `/chapter/{mangaId}/...` 取作品数字 ID（身份仍数字 ID）。本机已用 Python 复刻签名算法离线验证：GET query 签名与上游逐字节一致，登录 body 合入前后签名不同；未做真实账号或原站请求。
- 绅士会所 `sources/hentaiclub`（现 0.1.14）· [#21559](https://github.com/keiyoushi/extensions-source/pull/21559)（`b2b8ed07`）· `src/zh/hentaiclub` `HentaiClub.kt`：三处 DOM 选择器适配站点新结构——列表卡片链接由 `a.item-link` 改为 `a.tile[href]`（仍取 `href`，容器 `div.item`、标题 `.item-link-text`、列表图 `img.item-img` `data-original` 回退 `src` 未变）；详情封面由 `div.post-item[data-src]` 改为 `img.post-item-img[data-original]` 取 `data-original`；页表由 `div.post-item[data-src]` 取 `data-src` 改为 `.content a.gallery-item[href]` 取 `href`。Koma `src/lib.rs:274` 仍 `required("a.item-link")`（新 DOM 下整页列表/搜索/分类报 `parse_error`）、`:333-334` 详情封面仍找 `div.post-item[data-src]`（封面静默丢失）、`:377,386` 页表仍找 `div.post-item[data-src]` 取 `data-src`（匹配为空时报 `chapter_unavailable`，把有图章节误报成「图集网页没有提供图片」）。保留 `hentaiclub:<path>`／`hentaiclub-read:<path>`／`hentaiclub-page:<path>:<i>` 身份、页序与重复图保留、24 项分页阈值及现有图片请求校验。本机已用 Python 合成新旧结构 DOM 离线回放（新结构下当前三处分别复现失败、上游选择器取回正确值），未访问原站实页。
- マガポケ `sources/magazinepocket-ja`（现 0.1.5）· [#21680](https://github.com/keiyoushi/extensions-source/pull/21680)（`d85d61c7`）· `src/ja/magazinepocket` `MagazinePocket.kt`：站点要求 `/episode/list` 与 `/web/episode/viewer` 携带 `X-Manga-Client-Id` 头（未登录为 `"0"`，登录为账号 user_id），公共请求头 `configureHeaders` 增加 `X-Manga-Is-Crawler: false`，且 `title_id_list`、`genre_id_list`、`episode_id_list` 拼接统一从 `joinToString()`（默认 `", "` 带空格）改为 `joinToString(",")`（上游 `/episode/list` 另按 50 个 ID 分块请求，见 `MagazinePocket.kt:158-167`）。Koma `src/lib.rs:107-110` `api()` 公共头只有 `X-Manga-Platform` 与 `X-Manga-Hash`，没有 `X-Manga-Is-Crawler`，`/episode/list`（`:506-510`）与 `/web/episode/viewer`（`:609-614`）均无 `X-Manga-Client-Id`；`episode_id_list`（`:501-505`）、`genre_id_list`（`:280`）、`title_id_list`（`:338`）均用 `", "` 拼接——由于 `X-Manga-Hash` 由同一参数值算出（源内 `hash_param(key, value)` 与上游公式一致），空格差异会同时改变 POST form/URL 参数和签名哈希。同步边界：纯匿名源直接固定 `X-Manga-Client-Id: "0"`（与上游未登录路径完全等价，无需像上游多发一次 `/account` 请求，且不给 `/title/list` 等不加该头的端点乱加），不把它放进 `X-Manga-Hash` 参数表；`X-Manga-Is-Crawler: "false"` 加公共头；三处列表拼接改 `","`（form/URL 与 hash 共用同一字符串），保留 `{n:05}` 补零与 Koma `CHAPTER_LIMIT = 32` 游标分批（≤50 不冲突）及锁定话规则。本机已做源码对照与 hash/form 分隔符离线核对，未请求原站接口。
- MangaBall 中文 `sources/mangaball-zh`（现 0.1.16）· [#21667](https://github.com/keiyoushi/extensions-source/pull/21667)（`2fd04d3b`）· `src/all/mangaball`：规范 `baseUrl` 从 `https://mangaball.com` 改为 `https://mangaball.net`，`LEGACY_HOST` 改为 `"mangaball.com"`（`.net` 成为规范域、`.com` 降级为兼容旧链入口）。**本机已做 CLI 实网 HEAD 抽检（2026-12-28）**：`https://mangaball.com/` 返回 HTTP 301 跳转到 `https://mangaball.net/`，`https://mangaball.net/` 返回 HTTP 200。Koma `src/lib.rs:16` `BASE` 仍是 `https://mangaball.com`，API、列表、详情、章表、页表与评论请求及 `Referer`/`Origin`（`:424,1291`）、详情 `links`（`:844`）均绑在 `.com`（POST 经 301 跳转存在被改写成 GET 或丢正文的跨域重定向风险）；`web-session-origins.json` 仅为 `["https://mangaball.com"]`、`metadata.json` `homepage` 也为 `.com`，切到新域时若漏改 `web-session-origins.json` 会导致网页验证会话授权与请求 origin 不一致。同步需把 `BASE`、Referer/Origin、`links`、`web-session-origins.json` 与 `metadata.json` `homepage`、README 规范域说明一起切到 `https://mangaball.net`（保持 origin 精确一致）。保留作品 `mb:<hex>`、章节 `mbc:...` 身份（按 ID 请求不受域名切换影响）、严格字段校验与畸形项报错（#21667 的 DTO 可空放宽属 README:11 明确保留的严格边界）、CDN 白名单与无 URL 导入边界。除上述 HEAD 抽检外未做 POST 接口或真机验证。
- 禁漫天堂 `sources/jinmantiantang`（现 0.1.21）· [#21532](https://github.com/keiyoushi/extensions-source/pull/21532)（`49954292`）与 [#21569](https://github.com/keiyoushi/extensions-source/pull/21569)（`b3bebebe`）· `src/zh/jinmantiantang/Jinmantiantang.kt`：
  - 空图节点重试（#21569）：`/comic_read` 返回的 `data` 为对象但 `images` 为空数组时，换一台 `FALLBACK_SERVERS` 中其它主机仅本次请求重试一次（不改全局 `apiHost`；PR 给出真实样本章节 `1493552` 在一节点返回 200 但 `images` 为空、换 `www.cdngwc.net` 取得 106 页）；`data` 为非对象（如已移除章节 `data: []`）保持原行为不换主机。Koma `src/lib.rs:770-786` 在 `images` 为空时直接返回 `chapter_unavailable`（内置 4 台 `FALLBACK` 与上游一致），没有当次换节点重试。同步时只对 `data` 为对象且 `images` 空触发一次换 host 重试，`data` 空数组绝不换；重试仍空保持 Koma 既有 `chapter_unavailable` 语义与 `album`/页归属校验。
  - 目录单节点 503 重试（#21532）：公共 `GET /categories/filter` 遇到 HTTP 503 且非 Cloudflare 挑战、无 `Retry-After` 时，换另一台 `FALLBACK_SERVERS` 主机重试一次（最多一次）。Koma `Context::api`（`:298-322`）仅在 `network_error` 时使私有会话缓存 host 失效供下次重选，当次直接失败；HTTP 500–599 在 `source_protocol::body` 中统一折叠为 `server_error` 使源内拿不到精确 503。实施时须先读 envelope 原始 `status==503`（如 `source_protocol::direct`），排除 `accessSignal:"challenge_required"` 挑战响应；`Retry-After` 头需可选协商 `source_http_headers_v1` 读取（未协商时的降级策略需注释说明并保证严格单次有界重试）。重试仅本次换 host、不写回缓存主 host，并复用同一套 `Token`/`Tokenparam` 头使 `metadata.json` 的 `perOrigin` `requestLimits` 在目标节点独立限速窗口内生效。既有 S492（仅 `/album` 超时 45 秒）与 S498（榜单与摘要）均未覆盖这两项；README:11 的「传输失败后下次重新选线」是 pin 时对旧机制的描述而非拒绝当次恢复的决定。本轮仅源码对照（未注入受控响应回放、未实网复现单节点故障）。
- `sources/hivetoons`（现 0.1.7）· Iken [#22198](https://github.com/keiyoushi/extensions-source/pull/22198)（`e5f3d0ad`）· `lib-multisrc/iken` `Iken.kt::configureClient`：站点前置 shield（`vShield` cookie）对无 cookie 的原生请求直接返回 HTTP 403 而非浏览器跳转挑战，导致空 cookie jar 的新装实例整源 403 不可用；上游新增拦截器在 403 且 jar 中无 `vShield` 时先 `GET baseUrl` 一次让响应 Set-Cookie 种下 cookie（无需执行 JS），再重试原请求一次（首页请求不再递归触发重试，上游在模拟器空 jar 实测修复前 Latest 403、修复后列表与 29 页章正常）。Koma README:9 对应上游入口 `src/en/hivescans`（`HiveScans : Iken()`，pin `8d597e1b`），Koma 改用当前 SSR 页面协议。`sources/hivetoons/src/port_support.rs:39-58` 请求信封不带 `"session":"source"`（无源私有 cookie jar），HTTP 403 直接经 `source_protocol::body` 变为普通 `forbidden`，普通 403 不会唤起网页验证也不重试。同步建议：协商 `source_http_cookie_session_v1` 后请求带 `session:"source"`（宿主默认提供该 feature，无需加 `requiredHostFeatures` 或抬最低版本 `1.5.5`）；在 `source_protocol::body` 之前先读 envelope `status==403` 时做一次有界恢复：`GET https://hivetoons.org/`（带 `session:"source"`）→ 带 `session:"source"` 重试原请求一次 → 把结果交回 `source_protocol::body`（仍失败则按原错误返回，绝不循环）；非 403 不拉首页，未协商旧宿主保持原路径。不要把无感 shield 403 用 `wantChallengeRequestId` 变成手动验证弹窗。保留匿名 SSR、不绕付费、`slug#id`／`slug/cid#id` 身份与 `img[alt*=' Page '][src]` 页表过滤（上游提交标题中的 `.comic-images-wrapper` 页表选择器属于 `chapterPagesFromHtml=true` 分支，上游 `HiveScans` 未开启该分支，故选择器部分无需同步）。已完成源码对照与离线状态机终止性模拟，未访问原站。
- `sources/dumanwu` 与 `sources/rumanhua`（现各 0.1.8，共享 `sources/mmlook.rs`，仅这两源引用该共享文件）· MMLook [#21509](https://github.com/keiyoushi/extensions-source/pull/21509)（`9f70fabf`）· `lib-multisrc/mmlook` `MMLook.kt`：`SChapter.fullUrl()` 由 `"$baseUrl/$url.html"`（移动站）改为 `"$desktopUrl/$url.html"`（桌面站），修复 issue #14411 移动阅读页取图失败；目录接口本来就在桌面详情页与 `/morechapter`，`.readerContainer[data-id]` 与 10 个固定 key XOR 解密逻辑未变（key 表与 Koma `mmlook.rs:352-355` 完全一致）。Koma 共享实现 `sources/mmlook.rs:305` `pages()` 仍拼 `self.mobile`（`http://m.dumanwu1.com`、`http://m.rumanhua2.com`）阅读页 HTML，仍走上游已替换的旧入口。同步时把 `pages()` 阅读页 URL 改用 `self.desktop`，且**必须保留 `http://`**（两站证书主机名不匹配，README 明确使用公开 HTTP 入口，不能照抄上游 `https://` 或关闭 TLS 校验）。章节 `id` 为 `<slug>/<id>` 不含 host、页 ID 与阅读进度均不变；目录、`links`（继续用 `self.mobile`，与上游 `getMangaUrl` 一致）、`rumanhua` 移动页评论上下文与解密 key 不动。改动后两个包需一起升版，并更新两源 README 中「移动端阅读页」的说明。#21509 附带的可空卡片属性与未知 `span` 字段宽容 Koma 已具备；同主题 `178fd627` 把「更新时间」搬进宿主不读的 `extraInfo` 不同步（Koma 已放在 `description`）。仅源码对照与离线 URL/身份核对，未请求原站阅读页。
- 3Hentai 中文 `sources/3hentai-zh`（现 0.1.13）· [#21491](https://github.com/keiyoushi/extensions-source/pull/21491)（`05f21647`）与 [#21459](https://github.com/keiyoushi/extensions-source/pull/21459)（`a59f4963`）· `src/all/hentai3`（README 固定 `Hentai3`/`Filters` 并声明筛选规则「沿参考」，最晚参考 `8947c372` 早于这两个提交；属映射漏配补审出的上游扩展）：
  - 筛选字段名与查询串拼接（#21491，`Hentai3Filters.kt`／`Hentai3.kt::combineQuery`）：上游字段 type 改为 `tag`（Tags/Male/Female 三者均为 `tag`）、`character`、`group`、`pages`（`series`/`artist` 不变），`pages` 与 `added` 的值不加单引号（上游注释说明站点把带引号页数当纯文本匹配，且上游固定用 `q=pages:>0`），排除前缀 `-` 只加一次（`text` 已 `removePrefix("-")`），各 term 列表以单空格连接，且非全语言源隐藏 `Languages` 筛选（`showLanguage = searchLang.isEmpty()`）。Koma `src/lib.rs:765-784` `filter_terms` 仍用 `tags`/`characters`/`groups`/`page`，且 `page` 分支（`:777`）未像普通分支那样 `strip_prefix("-")`（输入 `-20` 产出 `-page:-20`）且末尾漏写分隔空格（多值连写产出如 `page:>20-page:-30` 粘连串）；同时 `run_get_filters`（`:1304-1306`）仍提供 `languages` 文本筛选，而 `search_inner`（`:942`）固定追加 `language%3Achinese`，用户填写语言筛选会产生两个冲突 `language:` 条件。同步后须用合成响应回放核对 `validate_filter_next`（`:806-823`）对新查询串与原站 next 链接的比较兼容，并处理已保存旧 `languages` 草稿值不再拼出冲突条件。保留固定 `language:chinese` 与性别标记规则。
  - 卡片解析容错（#21491）：上游 `popularMangaFromElement` 改为 `.title` 缺失时 `mapNotNull` 跳过该单卡、封面 `.cover img` `getImage()`（`data-src` 为空回退 `src`）且允许空封面，避免单张缺标题或缺懒加载属性的卡片抛错导致整页列表/搜索失败（PR 正文记录了整页失败现象）。Koma `lib.rs:880-889` 与 `:1011-1020` 遇到无 `div.title`、空标题、缺 `img[data-src]` 或封面文件名不等于 `thumb.jpg` 都直接 `return Err` 拖垮整页。同步边界：无标题卡跳过；封面支持 `data-src` 回退 `src`、缺图时省略封面（或跳过该卡），**非白名单/非法图片 URL 绝不原样下发**（复用 `asset()` 白名单校验）；源内相关作品卡已有类似容错先例（`:695-733`），页表 `pages()` 严格页数/顺序规则完全不动。
  - `full_title=false` 短标题（#21459、#21491）：上游 `SHORT_TITLE_REGEX` 支持一层嵌套方括号，`full_title=false` 时去掉括号标签后若为空串则回退原标题（修 #21448 空标题）。Koma `lib.rs:666-674` 调共享 `sdk/src/gallery_titles.rs::display_short` 只删到首个 `]`（嵌套括号残留）且无空回退。保留 Koma README 明确固定的 `full_title` 默认 `true`（上游默认 `false` 不改），仅在 `3hentai-zh` 源内对显式 `full_title=false` 路径实现新逻辑，不要直接改共享 `display_short` 影响另外 4 个调用源。`default_popular_sort` 默认改 `popular-7d` 不同步（Koma 默认热门排序属 README 既定边界）；Favorites、`id:` 搜索、`extraInfo` 不纳入。本机已做源码对照与离线字符串构造复现，未做 WASM 回放或原站测试。
- 泰拉记事社 `sources/terrahistoricus`（现 0.1.16）· [#19873](https://github.com/keiyoushi/extensions-source/pull/19873)（`89a2a650`，2026-10-13，晚于 README pin `5b95ccc4`）· `src/zh/terrahistoricus` `TerraHistoricus.kt::getMangaUrl`／`getMangaUpdate`：官网作品网页地址改为按主题前缀路由 `$baseUrl/$topicKey/comic/${cid}`（`topicKey` 为 `terra-historicus` 或 `talos-ii-historicus`，`memo` 缺失时 `findTopicKey` 依次查 `/api/comic?topicKey=...` 列表匹配 `cid`，找不到回退 `terra-historicus`）。Koma `src/lib.rs:649-653` 详情 `links` 固定拼 `BASE_URL + "/comic/" + cid`（无主题前缀），但源内同时收录两主题作品（当前公开 API 实测 Terra 22 部、Talos-II 6 部），宿主以 `kind:"source"` 的 `links` 作为 WebView、分享与外部浏览器链接。**本机已做 CLI 实网抽检（2026-12-28，GET 跟随重定向）**：Talos-II 作品 `6251` 访问 Koma 当前链接 `https://comic.hypergryph.com/comic/6251` 被重定向回站点首页 `https://comic.hypergryph.com/`（200 首页而非作品页），而新路由 `https://comic.hypergryph.com/talos-ii-historicus/comic/6251` 正常停留在作品地址（200）；Terra 作品 `3114` 旧链接 `/comic/3114` 则会正常重定向到 `/terra-historicus/comic/3114`。即旧 `links` 对 Talos-II 作品打开网页必回首页。同步只改 `get_manga` 输出 `links` 为带正确 `topicKey` 的地址（可按上游 `findTopicKey` 顺序匹配 `cid` 或复用已知列表归属，找不到回退 `terra-historicus`）；作品 `id`（`cid`）、详情 API `/api/comic/{cid}`、章节 `id`、分组与顺序全部不动（Koma 章节模型无网页 URL 字段，不硬加 `getChapterUrl`）。上游图片签名过期刷新部分不同步：Koma 页表 `image.url` 用永久定位符 `page?pageNum=n`，`get_image_request` 每次实时解析最新 `data.url`，架构已规避过期链接。除上述链接抽检与 API 公开目录计数外，未做包构建或真机验证。
- 喜漫漫画 `sources/favcomic`（现 0.1.5）· 上游 [#21686](https://github.com/keiyoushi/extensions-source/pull/21686)（`f7dd6dee`「Remove dead sources」）· README:8 固定上游 `src/zh/favcomic`（`f1d882a9`），上游按 keiyoushi-monitor 持续失败记录（`www.favcomic.com`「no DNS, mirrors parked or down」，自 2026-11-19 失败）在该 PR 中整目录删除 `src/zh/favcomic`（已核实上游 HEAD tree 中无此目录）。Koma `metadata.json` 未设 `distribution.available: false`，仍进入公开可安装 `index.json`（`build.sh:960` 只过滤 `available` 条目），README 也已自述四个镜像目录均未能加载。**本机已做 CLI 实网只读抽检（2026-12-28）**：`https://www.favcomic.com/` 返回 HTTP 200 但页面 `<title>` 为「关于仿冒网站的郑重声明 - 喜漫漫画」且无任何 `href` 链接（非漫画目录页）；`www.favcomic.xyz` 与 `www.favcomic.cc` 连接 10 秒超时，`www.favcomic.net` 443 端口连接拒绝。建议按 **S200**（嗨皮漫画 `happymh`）既有撤下方式在 `sources/favcomic/metadata.json` 设置 `"distribution": {"available": false, "reason": "upstream unavailable"}`（`build.sh:792` 会写入 `catalogue.json` 的 `available:false`，`build.sh:960` 生成 `index.json` 时剔除，而源码与归档保留给已有安装用户），把喜漫从公开可安装目录撤下并交叉引用 S355（简介待可信目录）与 S200 先例，保留已有用户的书架和阅读数据，不删除源目录或包身份。验证层级为本机 CLI 抽检与配置/构建脚本源码核对，尚未改配置、构建分发或检查正式订阅回读。
- 本轮已核对但**无需同步**的主要项（记录以免下轮重复翻案，验证均为源码对照与必要的离线逻辑脚本）：
  - 宿主字段消费边界（对照 Koma `MangaDetailModels.ets`、`SourceModels.ets`、`SourceChapterRow.ets`、`SourceChapterPageHydrator.ets` 实测）：宿主详情目前**不读取** `alternateTitles`/`altTitles`（尽管仓内制作指南 `get_manga` 示例含该键，宿主 ArkTS 解析未实现）、`rating`（评分分数）、`stats`、`extraInfo`、`banner`、`originalLanguage`/`language`（作品级），也不读 `trackers`/`externalLinks` 独立列表；章节不读 `thumbnail`、`note`、`contentAccess` 或 `locked`；正文页仅 `url`/`text`/`text_request` 三种 kind；作品 `status` 只映射 `ongoing`/`completed`/`hiatus`/`cancelled`（其余归 `unknown`）。因此上游 12-25 前后把简介内元数据搬到 `extraInfo`/`altTitles`/`rating`/`contentAccess` 的系列提交（MangaDex #22403/#21801、NamiComi #22392、GalleryAdults `2413c79f`、Iken `7f79727e`、MMLook `178fd627`、DM5 `ca96bbf1`、Manga18 `61682597` 等）**不能照搬把内容从 `description` 移走或删 `🔒 ` 锁前缀**，否则会造成可见信息丢失或锁标识消失。
  - MangaDex 三源：#22403 除上述宿主不读字段外，`contentRating` 字符串、`chapterNumber`、API `tags` 名称 Koma 已输出；#21457 的 AuthorFilter、默认分级放宽到 `erotica`（上游 `contentRatingLevel` 默认 `erotica`）、`preferredTitle` 三选及 `contentAccess` 预拦截受 README 明确边界约束（归既有 S173 口径，不随周检改默认）；#21801 把主标题并入 `altTitles` 宿主不可见，且上游同 PR 把可选首卷封面「解析失败回退原封面」收窄为解析失败抛错——Koma README:19 明确保留回退，反而应保留 Koma 现状。`relatedManga` 对 MangaDex 属未接入的新增增强（与既有筛选/边界不同），本轮未列为必需同步。
  - NamiComi 17 源：#22392 非纯构造器改动（读 WebView 登录 token 做二次 `/gating/check` 得出 `Unlocked`、1 分钟共享 token 缓存与 402 重查、详情多发 `statistics`/`rating` 两个未设 `ensureSuccess=false` 的请求），全部撞上 17 源 README 明示的纯匿名、无 token 回退边界或宿主不读字段；匿名可见集离线核对一致。保留 `🔒 ` 前缀与完整 `gating map` 布尔严格校验。
  - GlobalComix 15 源：#22348（`64ad913b`）修的 `titleToSlug(title)` 把非 ASCII 标题压成 `-` 导致 `/read/-` 错误，在 Koma 15 源不存在——14 源详情按数字 ID 走 `/comics/{id}` 并用 API `url`/`slug` 校验 `links`，`globalcomix-zh-hans` 用 API 返回的真实 `slug` 固化进作品 ID 走 `/read/{slug}`，均不由标题推导 slug。
  - Hiveworks #22311（`391eab78`，搜索默认改抓 5 个列表、修 Extra Lists 丢 query、Originals `by` 子串截断与斜杠 `%2F`）：上游是 `hiveworkscomics.com` 聚合源，Koma **没有移植该聚合源**（全仓 `src/` 无 `comicblock`/`originalsblock` 聚合选择器，无对应 `mihon` sourceId）；文档中提及 `Hiveworks.kt` 的 25 个源全部是各作者/作品第一方独立适配并在本站本地搜索，不存在上述聚合缺陷，17 个候选源及额外 8 个引用源均无需同步。
  - MCCMS 其余映射源（`bikamanhua`、`tibiucomics`、`manhuamanga`、`miaoqu`）：#22530 对它们无影响（`bikamanhua`/`tibiucomics` 走 `MCCMS` JSON API 或自有搜索且已返回空列表；`manhuamanga`/`miaoqu` 上游子类 override `parseListing` 未被改），Koma 当前对空容器/无分页空态已按各自 README 合同返回空列表；上游动态桌面 UA 替换固定 Firefox UA 与 `pcHeaders` 变化无退化证据，保留各源实测 UA。`masonry` 的 #21207 grid API 已在各 Hunter 源 pin `8d597e1b` 内且 Koma 已实现。
  - Iken 的 #22216／#22153（`chapterPagesFromHtml` 仅 Vortex/Azora/Nyx 开启，`HiveScans` 未开）与 GalleryAdults #20720（`bcb5d554`：四个上游中文子类 `supportAdvancedSearch=false`、`useBasicSearch=true`，288 组筛选路由离线穷举 0 差异；Koma 各源均保留 `lang=chinese`/中文旗标过滤）对对应 Koma 源均无需同步。
  - 其它 pin 后定向提交核对：`xipimanhua` #21774（防缓存时间戳 `_` 参数已于 12-10 提交 `dfc40a95` 同步）；`bilimanga` #21600/#21682 页序（S410、S486 已用原站脚本等价算法发布实测，上游 #21600 的错误固定公式未采用）；`comicabc` #21333（0.1.14 已独立适配 `cu-card` 并发布，S326）；`baozimh` #21504 BannerChecker（缩放居中横幅已由 Koma 独立横幅插件的缩放/自适应裁剪覆盖，S360 边界保留）；`b293ef54` UA helper（`tencentcomics`、`jisumanhua` 固定 UA 分工不变）；`nhentaito-zh` #21437（Koma 无空词丢 `exclude` 缺陷，`min_pages`/`max_pages` 超 README 固定筛选范围）；`hanabimanga` #21505（上游改原生 App Supabase 签名图床接口与原生设置页登录对话框，Koma 走官网 `/api/reader/` 30 页窗口与宿主 Web 会话登录，不同链路）；`manhuagui` #21358（Koma 已固定 `/comic/{id}/` 尾斜杠）；`mangaxiaosi-zh` #20849（`总榜` 已覆盖，`mxs13.cc` 与 URL 搜索属固定双镜像/文字搜索边界）；`mangabz` #20671（镜像链接映射已覆盖，HTTP 明文镜像超 HTTPS origin 声明边界）；`hentaihand-zh`（`1319949` pin 后仅负缓存内存优化与 `extraInfo`，无行为差异）；`terrahistoricus` #20719（`subtitle:null` Koma 宽松提取已免疫）；`simplyhentai-zh` #20917（URL 打开/deeplink 为新增入口，现有搜索/详情正常且 `future.deeplink:false`，不列必需同步）；`xkcd-zh` #20930（纯 Mihon 文字图 TTF 资源，Koma 无合成文本页）；`olympusscanlation` #22072（已在 S497 发布 0.1.8）；`S054` 爱看漫 `og:novel:category` 详情 `tags` 仍在原条目时间线跟踪，本轮不重复建项。
### S501 上游周检 · 筛选、版本、图片与域名

- 2026-12-26 · [主分支正式发布](https://github.com/erosTeam/koma-sources/actions/runs/51915517193)成功。提交 `dacd88fc` 发布到 `source-library-b`。公开订阅前后均为 418 项，只有下表前五包变更版本与整包 SHA-256。公开索引 SHA-256 为 `8422c6feca5eb349af70e94ff23861f6d3e83bdd51164308348bb33bf424b29f`。六包的索引校验和、包内 ID 和版本、WASM 文件头、包内与订阅图标字节均已核对。漫蛙和 MangaTaro 的可选能力声明与索引一致，最低 App 均为 1.5.5，无新增必需能力。两源补声明后的包及 CI 重打包均未重新上机。

| 书源 | 公开版本 | 整包 SHA-256 |
| --- | --- | --- |
| 177漫画 | 0.1.11 | `f03e524a542de32ec0134cd8ed042e7dbfa972ea09f0097f1df2c5e161bb222c` |
| 漫蛙漫画 | 0.1.11 | `27da4d7e38bd1529bd9c95352ec7b404b19754e54433d10b914ff6fb7681941f` |
| MangaTaro | 0.1.8 | `2044b7352cd8a7f2ac6db745c241361803a37629558d8b956a2ba240dfa4f6c5` |
| XCOMIC 简中 | 0.1.27 | `bcf0fd143852d6c881bb1e76ccc7598afc967bb7acc5d5f82b45d59b903dfbaf` |
| XCOMIC 繁中 | 0.1.29 | `923c2b573cbdbe65030d084c27053e3ecdb549b8ea0f0a991daf347a8fb360bd` |
| 包子漫画 | 0.1.45 | `80ef04a7f251e3b59081af82b4e6d46c9497c76c98c23de7369df744fa82167c` |

- 2026-12-26 · 发布前拆分。对与送测留档哈希一致的包子 0.1.46 和公开索引 SHA-256 匹配的 0.1.45 传入同一条带 `w640` 的合成页图 URL，`hostFeatures` 为空。旧包将 `s1.baozicdn.com` 改写至 `s1.baozimh.com`，宿主 404 规则能还原原始 URL；候选改成 `static-tw.baozimh.com` 并删掉 `w640`，两条旧规则均不匹配，宿主只替换主机也无法补回该路径段。另用同一合成 App 章页与确定性结果回放从公开主线重建的 0.1.45 和送测 0.1.46。原首图线路模拟传输失败、第一备选返回 404、第二备选返回 200 时，旧包只探测首图三次，将同分片同目录两页切至可用节点，其他页不变；候选零探测，保留页表 URL，读图时统一走 `static-tw`。两包四页的身份与顺序一致。历史提交 `af329bc0` 和包子 README 的 0.1.10 段有真实故障及旧选路成功记录。本轮真机首图只覆盖 `static-tw` 成功样本。已从本次发布提交排除包子 0.1.46，原候选留在原分支 `0084f21b`。
- 2026-12-26 · 最终包能力声明。漫蛙增加可选 `source_http_response_url_v1`，MangaTaro 增加可选 `source_filter_scope_header_v1`、`source_filter_fetching_v1`。两源的包内清单和安装索引一致，最低 App 仍为 1.5.5，无新增必需能力。macOS arm64 使用 rustup stable Rust/Cargo 1.96.1 锁定构建，补声明前两包的 WASM 与送测留档逐字节一致。补声明后，两包整包哈希均改变。漫蛙的 WASM 字节一致，离线执行确认空能力用默认入口，协商后使用允许的最终跳转地址。MangaTaro 将 metadata 内嵌进 WASM，字节因此改变，同一输入下声明前后的列表、旧版筛选、协商筛选及动态拉取、章表和图片请求七组结果及请求轨迹一致。用原站筛选响应和合成删除章样本补验，删除章与非媒体章被跳过；原站删除章仍无实测样本。既有 Date 回放保持原断言，补齐宿主时钟不可用和 `chapter_type: "media"` 夹具后通过。
- 2026-12-26 · 交付版检查。177、XCOMIC 简中与繁中三包的整包哈希与送测留档一致。177 合成卡片回放覆盖两种封面来源、数值作品 ID 和翻页；XCOMIC 双源用保存的 `/signin` 响应核对协商筛选，同时确认空能力返回旧版筛选。注册表和文案检查覆盖 419 源，六个目标版本的 WASM 类型检查、构建及分发校验通过，SDK 文档测试和包子选路四项独立单测通过。真机记录仍限下列送测版本，两个补声明后的整包未重新导入。漫蛙真实宿主的重定向主机确认、XCOMIC 合并链与超限／异常状态、繁中真机筛选以及各包最低版本真机复测仍待验证。
- 2026-12-26 · 同步候选：177漫画 0.1.11、包子漫画 0.1.46、漫蛙漫画 0.1.11、MangaTaro 0.1.8、XCOMIC 简中 0.1.27／繁中 0.1.29。`./build.sh --check-registry`（419 源）、`check_copy_style.py`、`cargo check --locked --release --target wasm32-unknown-unknown` 与 `node scripts/test_source_dist.mjs`（6 包）通过。以下 CLI 均为最终候选包在开发运行器的实网抽检，不是真机或发布验收。
- 177漫画：CLI 核对栏目、最新列表首屏（新选择器与封面）、搜索、详情、章节和页表。
- 包子漫画：CLI 核对搜索、详情和章节；正文页表实网请求返回 403 权限拒绝，本轮未取得有效页表样张；`get_image_request` 以候选 WASM 验证正文页改走 `static-tw.baozimh.com`、去除首个 `w640`、保留查询串与片段且封面不变。原 URL 失败回退未在宿主实现，已有 `imageUrlFallbacks` 保持。
- 漫蛙漫画：CLI 核对列表、搜索、详情、章节、页表和加密图描述；协商 `source_http_response_url_v1` 路径在开发运行器缺少 `responseUrl` 时完成默认 `/check`、读取 `mwmw.cc` 地址页并解码五个候选的尝试顺序后回退默认入口；真实宿主重定向最终主机选择未验证。
- MangaTaro：CLI 核对旧宿主静态筛选与搜索、协商宿主动态 `/browse` 筛选（年份 100、状态 3、题材 400 个选项）、默认 `/auth/search`（上限 50，含百分号编码 slug）、带筛选 browse、`?p=` 详情、One Piece 英文目录三页完整分页及 Date 令牌、正文页表和图片请求。已删除章节过滤未被实网样本命中；动态筛选失败后的宿主重试路径未逐一验证。
- XCOMIC 双源：CLI 核对旧宿主静态筛选与搜索、`/signin` 动态筛选（181 分类生成内容分级/类型/受众/题材/格式选项）、热门与 GraphQL 搜索及新筛选变量组合、`/title/{id}` 页面状态详情、样章目录（含 `publishedAt`）、正文页表和图片请求、完整作品链接与 `id:` 查询；合并链、超限状态、异常页面与真实宿主 HTML 解析未单独实测。
- 2026-12-26 · 真机 UI 实测：Koma 1.8.6 本地导入六个候选包，在书源管理已安装列表确认实际版本（177漫画 0.1.11、包子漫画 0.1.46、漫蛙漫画 0.1.11、MangaTaro 0.1.8、XCOMIC 简中 0.1.27／繁中 0.1.29），导入前回读哈希与构建产物一致。177漫画：最新列表封面、首个作品详情、单章与阅读器首图。包子漫画：热门列表、《大奉打更人》详情（713 章）与阅读器首图（`static-tw` 图片在 App 内实际显示，返回后源状态显示图片加载正常）。漫蛙漫画：热门列表、《错撩》详情（167 章）与阅读器首图。MangaTaro：热门列表、One Piece 详情（1208 章）、阅读器首图、搜索页与筛选面板（含“关键词搜索时应用筛选”开关和年份动态选项）；真机搜索输入中文无结果，英文搜索结果仅由 CLI 验证。XCOMIC 简中：热门列表、中文搜索“秘密”、筛选面板与内容分级动态选项、Secret Lady 详情和阅读器首图。XCOMIC 繁中：热门列表、Within The Villainess 详情和阅读器首图。真机未复验：漫蛙协商路径的真实宿主重定向最终主机选择、包子漫画原 URL 失败回退（未实现）、MangaTaro 已删除章节样本、XCOMIC 合并链与异常页面、XCOMIC 繁中筛选面板。清理与恢复：删除六个临时导入包并逐路径回读确认不存在；清除六条测试阅读历史与进度，保留原有历史；恢复屏幕超时 10000ms、休眠并释放租约；候选源保留安装，云同步保持关闭。
- 2026-12-26 · 对照各源 README／NOTICE 固定提交与本周上游 `450dc063`（上次周检 `d02d087d`）。以下均为本机源码对照，未做原站、CLI 或真机验证，待同步。
- XCOMIC [#22204](https://github.com/keiyoushi/extensions-source/pull/22204) · `src/all/xcomic` 的 `XCOMIC.kt`、`Filters.kt`、`QwikState.kt` 改为从 `/signin` 页面 `qwik/state` 的 `_categorys` 动态读取内容分级、类型、受众、题材和格式筛选，并从 `/title/{id}` 页面状态读取公开版本；`fetchTitle` 跟随 `merged_to`，详情选用章节数最多的版本。Koma `sources/xcomic-zh/src/lib.rs` 和 `sources/xcomic-zh-hant/src/lib.rs` 的 `run_get_filters`、`list` 仍硬编码筛选（没有 `incContentRatings`/`incTypes`/`incDemographics` 等变量），版本发现仍用 `resolve`/`probe_batches` 逐版本请求 GraphQL `get_comicNode`，`copy_title` 遇到 merged 作品直接报错。保留现有作品/章节身份、版本筛选和排序。另 [#22332](https://github.com/keiyoushi/extensions-source/pull/22332) 把章节日期优先改为 `dateCreate ?: datePublic ?: dateModify`，Koma 章节输出当前不含日期字段。
- MangaTaro [#22273](https://github.com/keiyoushi/extensions-source/pull/22273) · `lib-multisrc/mangataro` 的 `MangaTaro.kt`、`Dto.kt`、`Filters.kt` 改为从 `/browse` 页面读取年份/状态/标签筛选项，新增“Apply filters to Text Search”开关（默认关闭），默认有词搜索走 `POST /auth/search`（上限 50）；详情改走 HTML 页面，`getMangaUpdate` 用 `?p={id}` 短链，不再要求 slug 一致；章节 DTO 的 `url` 改为 `JsonPrimitive` 并新增 `chapter_type`，`isReadable` 只保留 `url` 为字符串且 `media` 的章节。Koma `sources/mangataro-en/src/lib.rs` 的 `run_get_filters` 仍是静态筛选，`list` 始终走 `/wp-json/manga/v1/load`，`detail` 用 WP REST 且要求 slug 匹配，`run_get_chapters` 直接把 `row["url"]` 当字符串解析、没有 `chapter_type` 过滤，遇到已删除章节（`url=false`）会报 `parse_error`。保留现有章节身份和英文语言过滤。
- 包子漫画 [#22378](https://github.com/keiyoushi/extensions-source/pull/22378) · `src/zh/baozimanhua` 的 `Baozi.kt::getImageRequest` 把图片主机改为 `static-tw.baozimh.com` 并移除路径中的 `w640` 段，原 URL 作为回退；`ImageFallbackInterceptor` 在请求异常或非成功响应时回退原 URL，且 `static-tw.baozimh.com` 不再走 `/scomic` 的 404 到 `baozicdn` 回退。Koma `sources/baozimh/src/lib.rs::run_modify_image_request` 仍只把 `s1/s2.baozicdn.com/scomic/` 改写为 `s1/s2.baozimh.com/scomic/`（且仅 `page:` 页面），未切到 `static-tw`、未去 `w640`，也没有原 URL 回退。保留现有封面、镜像、页 ID 与有界 CDN 选路。
- 漫蛙漫画 [#22375](https://github.com/keiyoushi/extensions-source/pull/22375) · `src/zh/manwamanhua/build.gradle.kts` 默认入口改为 `https://manwacx.cc`，并在 deeplink 与 `MIRROR_HOSTS` 加入 `manwacx.cc`；`ManwaManhua.kt::fetchBaseUrls` 改为用 `/check` 响应的 `response.request.url.host` 返回 `https://$host`，跟随重定向后的域名，避免列出的域名跳到当前域名后把 API POST 当成 GET。Koma `sources/manwamanhua/src/lib.rs` 固定 `WEB = https://manwacn.cc`，`MIRRORS` 不含 `manwacx.cc`，且没有地址页 live 探测；`list` 的镜像 URL 输入依赖该列表。保留现有作品/章节 ID、频道与去重设置；同步时需补 `manwacx.cc` 入口/识别与重定向后的 live host 处理。
- 177漫画 [#22186](https://github.com/keiyoushi/extensions-source/pull/22186) · `src/zh/yiqiqimanhua/YiqiqiManhua.kt::getPostList` 把列表/搜索卡片选择器由 `.grid-title a`、`figure img` 改为 `.entry-title a`、`.gp-grid-cover img`；`postManga` 的封面在缩略图 URL 没有 `src` 查询参数时回退整张图片 URL。Koma `sources/yiqiqimanhua/src/lib.rs::browse` 仍用 `.grid-title a[href]` 和 `figure img`，`card` 只在存在 `src` 参数时取封面（缺失则无封面）；`popular` 的 `.new-title a` 选择器与上游一致。保留现有作品/章节 ID、分页和站内链接检测。

### S497 上游周检 · 章节、封面和目录

- 2026-12-22 · 漫蛙 0.1.6、Olympus 0.1.8、嬉皮漫画 0.1.12、少年ジャンプ＋ 0.1.7、咚漫 0.1.17 [发布成功](https://github.com/erosTeam/koma-sources/actions/runs/51013498944)。从公开订阅下载核对版本、包内标识、SHA-256 和图标均一致。原站及真机验证范围见下条。
- 2026-12-22 · 同步至本地候选，统一构建并核对包与索引。漫蛙 0.1.6 的三段样本由 2 张补齐至 6 张，缺段、循环、跨站和限速均中止，图源选项按站点隔离。未从原站取得有效章节，待复测。Olympus 0.1.8 回放通过相对、跨域及空封面。嬉皮 0.1.12 回放原站 50 章，身份与顺序不变，另验证中文、小数和无编号标题。咚漫 0.1.17 原站详情返回单题材，多题材用替换样本验证。少年ジャンプ＋ 0.1.7 核对三刊入口与目录，原站返回 663、188、12 期，均无匿名可读期号，公开期号正文以合成样本回放。普通连载实测 20 页。未真机验收，未发布。
- 2026-12-21 · 对照各源 README／NOTICE 固定提交、上周上游 `f8ef75b4` 和本周 `d02d087d`。以下均为本机源码对照，未做原站或真机验证，待同步。
- 漫蛙 [#22048](https://github.com/keiyoushi/extensions-source/pull/22048) · `src/zh/manwa/Manwa.kt` 逐页跟随 `.chapter-page-nav a` 的“下一页”，并从 `.img-hosts > a` 读取图源。Koma `sources/manwa/src/lib.rs::pages` 只读取首个文档，分段章节会缺后续图片，固定图源选项可能过期。保留现有镜像与章节身份。
- Olympus Scanlation [#22072](https://github.com/keiyoushi/extensions-source/pull/22072) · `src/es/olympusscanlation/Dto.kt` 与 `OlympusScanlation.kt` 按站点基址补全相对封面。Koma `sources/olympusscanlation/src/protocol.rs::as_item` 和 `runtime.rs::item` 原样传入 cover，列表和详情可能缺图。Koma 已按数字 ID 重新查询 slug，未认定存在相同刷新 404。
- 嬉皮漫画 [#22080](https://github.com/keiyoushi/extensions-source/pull/22080) · `src/zh/xipimanhua/Dto.kt` 从标题识别小数和中文章号。`sources/xipimanhua/src/lib.rs` 只填位置与日期，按编号排序缺少源提供的章号。应保留 hid、原顺序及无编号章节。
- 少年ジャンプ＋ [#21996](https://github.com/keiyoushi/extensions-source/pull/21996) · `ShonenJumpPlus.kt` 和共享 `GigaViewer.kt`、`Dto.kt` 新增週刊少年ジャンプ、ジャンプSQ.、ウルトラジャンプ三刊与分期目录。`sources/shonenjumpplus-ja/src/lib.rs` 未接入杂志集合和期号路径。
- 咚漫 [DongmanManhua.kt](https://github.com/keiyoushi/extensions-source/commit/c3c4d81c2ee6efaa68de5c9b1ce1852c24e50dad) · 上游按空格拆分详情 .genre。`sources/dongmanmanhua/src/lib.rs` 列表摘要把整段当成单项，详情没有输出题材，需分开核对。

### S446 Mitaku

- 2026-12-22 · Mitaku 0.1.5 [发布成功](https://github.com/erosTeam/koma-sources/actions/runs/51013498944)。从公开订阅下载核对版本、包内标识、SHA-256 和图标均一致。原站及真机验证范围见下条。
- 2026-12-22 · 0.1.5 候选默认读取全站图集，保留三个分类。原站响应回放验证详情作者、简介和列表入口。未真机验收，未发布。
- 2026-12-21 · [#22098](https://github.com/keiyoushi/extensions-source/pull/22098) 的 `src/all/mitaku/Mitaku.kt` 从分类改为全站 /page/{n}，并读取详情 Cosplayer 与介绍。`sources/mitaku/src/protocol.rs` 默认仍限 ero-cosplay，详情作者与介绍为空。已有 og:image，不重复登记封面。待补全站入口并保留现有分类。仅本机源码对照，未实测。

### S054 爱看漫

- 2026-12-14 · 上游周检，详情题材待同步。原参考 `1319949c` 的 `Ikmmh.kt` 读取 `og:cartoon:category`，当前上游改读 `og:novel:category`，并按 [Keiyoushi #21940](https://github.com/keiyoushi/extensions-source/pull/21940) 逐项输出题材。Koma 0.1.17 的 `sources/ikmmh-zh/src/lib.rs` 详情未返回 `tags`，因此原站有题材的作品在 Koma 详情缺少这组标签。用两份 12 月 11 日原站详情回放正式包，原站分别有 2 和 5 个题材，包均未返回标签。本轮三个公开详情的直连请求均返回地区限制，真机未复测。页表令牌和榜单封面沿用已交付结果。

## 怎么验证

- 在本仓运行 `node scripts/test_source_dist.mjs`，核对 `dist/index.json`、归档内容和索引中的图标。用 `KOMA_SOURCES_DIST` 指向包含索引及包文件的其他目录。
- 构建命令行工具和候选包后，运行 `node scripts/run_source_cli_matrix_smoke.mjs` 实际访问站点。可用 `KOMA_SOURCE_DEV` 指定工具，用 `KOMA_SOURCE_CLI_MATRIX` 限定样本。记录实测章节、页表和图片请求的范围，不能据此认定真机阅读通过。
- 分层核查已有书源时，对照固定版本的 Mihon 或 Keiyoushi 实现，核实设置、默认值、消费位置、能力声明和导出。仅取得参考文件或通过静态检查不能判定完整。
