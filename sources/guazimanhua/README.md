# 瓜子漫画（Guazimanhua）

## 书源简介

主打中国大陆奇幻、修炼与系统逆袭长篇的中文漫画网（如《一人之下》《斗罗大陆4终极斗罗》《我是大神仙》），并收日韩漫画中文译本。

## 浏览与搜索

人气、今日热门、高分和搜索使用原站 `/category.php`，保留原站的题材、地区、受众及进度筛选。最近更新走 `/update.php?date=all`，沿原站翻页并展示最新章节。新上架与收藏榜分别使用 `/new-comics/` 和 `/top.php?type=fav` 的完整固定列表。

列表直接读取当前页面的作品信息。分类与搜索将原站摘要的首段作者和后续题材分行展示，空作者的作品直接展示题材。原站重复转义的数字字符在显示前解码。新上架显示最新章节、题材和日期，收藏榜显示题材、名次和原站给出的热度。

列表、搜索与详情使用同一套公开封面请求头。旧宿主传入作品 ID 时，同样可走图片接口获取封面，各 CDN 路径不参与判断封面还是正文。

## 详情与章节

Koma 从搜索或列表传入 `guazi:manga:<id>`，源在 `get_manga` 请求 `/comic.php?id=<id>`，返回 `data.manga`。原站把标题从 `div` 改为 `h1`，沿用 `.mobile-comic-title`。按该类读取两种页面，标题确实缺失时仍返回解析错误。[Keiyoushi 对照版本](https://github.com/keiyoushi/extensions-source/blob/19bb42f91ac0fff4836cbc3b183a7eb8b944ec5c/src/zh/guazimanhua/src/eu/kanade/tachiyomi/extension/zh/guazimanhua/Guazimanhua.kt)仍限定旧标签。

标题解析成功后，Koma 再请求 `get_chapters`。源继续从同一详情网页读取完整目录，以原站顺序和已有章节 ID 输出。

## 正文图片

原站阅读页以 `data-reader-images` 标记正文容器，正文页使用带 `data-page` 的 `img.reading-image`。源优先读取该容器，沿 DOM 顺序输出原图和已有页 ID，只在网页没有新容器时使用旧版 `section.reader-images img`。沿用原图域检查和请求头，正文以外的推荐及广告图不纳入页表。主要依据是 2026-12-05 实测章节页面与站内阅读脚本，Keiyoushi 当前实现仍使用旧容器。
