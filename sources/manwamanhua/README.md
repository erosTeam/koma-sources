# 漫蛙漫画

## 0.1.11 默认入口与地址页线路选择

对照 [Keiyoushi #22375](https://github.com/keiyoushi/extensions-source/pull/22375)：默认入口由 `manwacn.cc` 更新为上游的 `manwacx.cc`，镜像识别补充 `manwacx.cc`、`manwads.cc` 和 `manwazz.cc`，并支持 `www.manwacx.cc` 等地址页给出的主机。

宿主声明 `source_http_response_url_v1` 时，各网络操作先以 `includeResponseUrl` 请求默认入口的 `/check`，取最终响应主机（`https://主机`）作为本次操作的基础地址；失败时读取 `https://mwmw.cc/` 地址页的 Base64 候选，按 `metadata.json` 的 `responseUrlOrigins` 逐项校验 `/check` 的最终主机，随后回退默认入口。校验非成功、正文不含 `mw`、重定向到未声明来源或非 HTTPS 均不使用该候选。旧宿主继续使用固定默认入口。地址页、校验与 API 请求共用声明的限速主机。

宿主 `responseUrlOrigins` 最多声明 8 个精确 origin，因此无法同时覆盖地址页所有候选项与任意新重定向域名；当前覆盖前五个地址页候选主机及 `www.manwacx.cc`、`manwacx.cc`、`manwacn.cc`。网页会话来源同步到这些实际请求 origin。作品、章节、页 ID、频道与去重设置保持。候选包已用命令行运行器实网核对列表、搜索、详情、章节、页表和图片还原描述；协商路径在该运行器缺少 `responseUrl` 返回时按回退流程完成并验证地址页候选解码顺序，最终重定向主机选择未由真实宿主验证。真机 UI 已核对热门列表、《错撩》详情（167 章）和阅读器首图与图片还原。

## 0.1.1 簡介與多語言顯示

漫蛙漫畫（manwacx.cc）的榜單以韓漫為主，可以找到 BL、GL 和 TL 連載。同一部作品有時會分開列出台版和其他譯本。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

目录和搜索沿用上游的分类与搜索接口及其分页。`get_manga_list → list` 将新作、连载状态、地区和每周更新日发给原站 `/api/cate/`。`search` 仍用 `/api/search` 的标题、作者、标签字段。原有内容频道继续通过源设置选择。详情、章节、相关作品及分页页图沿用官网接口。地址页 `mwmw.cc` 的候选与 `/check` 最终主机选择见 0.1.11 段。保留官网作品数字 ID、章节路径、频道、台版去重及缺图占位过滤。

图片路径以 /en_images/ 开头时，封面和阅读页交给随包字节处理器。作品评论读取官网 /api/comments 的默认时间顺序。

237 调试宿主已从常规浏览入口显示《一拳超人原作版》首章首图。官网同话页表证实首图走加密路径，页面显示 1/17。作品评论面板显示了官网返回的评论。源包要求 Koma 1.5.5 或以上，以使用随包图片还原。

[上游固定模块](https://github.com/keiyoushi/extensions-source/tree/f1d882a93ef34a33dc4f4467753ad5f99eab43f4/src/zh/manwamanhua)

本次版本 0.1.4 的简介参考[站点资料](https://manwacn.cc/)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。 列表和详情复用同一条目状态映射。回包中 1 为连载，0 为完结，与筛选表单所提交的值方向相反。
