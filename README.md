# Koma 书源库

这里收录适用于 [Koma](https://github.com/honjow/Koma) 的第三方漫画书源和图片插件。添加订阅后，可以在应用内按需安装和更新。

[查看书源列表](sources/README.md) · [图片插件](#图片插件) · [反馈问题](#反馈问题) · [参与开发](#参与开发)

## 添加书源订阅

1. 打开 Koma 的「浏览」，点右上角的 **＋** 进入「书源管理」。
2. 打开右上角的更多菜单，选择「订阅地址」。首次使用时，请先阅读并确认使用说明。
3. 点右上角的「添加」，粘贴下方任一地址，再点「添加」。名称留空即可。
4. 返回「书源管理」，切换到「可安装」，找到想用的书源并点「安装」。

### 书源订阅地址

以下地址指向同一个书源订阅，**任选一个即可**。如果 GitHub 访问较慢或连接失败，可以改用第三方加速地址。请只添加你信任的地址。

**GitHub 直连**

```text
https://github.com/erosTeam/koma-sources/releases/latest/download/index.json
```

**加速地址一 · GH-Proxy**

```text
https://gh-proxy.org/https://github.com/erosTeam/koma-sources/releases/latest/download/index.json
```

**加速地址二 · GH-Proxy IPv4**

```text
https://v4.gh-proxy.org/https://github.com/erosTeam/koma-sources/releases/latest/download/index.json
```

### 更新与本地安装

- **检查更新**　在「书源管理」下拉刷新，切换到「已安装」查看并更新书源。
- **更换地址**　在「订阅地址」中打开已有订阅的菜单，选择「编辑订阅」，替换地址后保存。
- **本地安装**　从[最新发行版](https://github.com/erosTeam/koma-sources/releases/latest)下载所需的 `.koma` 文件（请勿导入含许可文件的交付 ZIP）。在「书源管理」右上角的更多菜单中选择「本地导入」，可一次选中多个文件。

## 图片插件

图片插件可用于去除漫画横幅等。只想安装书源的用户可以跳过这一步。

在同一个「订阅地址」页面添加以下任一**插件订阅**，然后返回「书源管理」，切换到「图片插件」安装并启用。已有书源订阅请保留。

**GitHub 直连**

```text
https://github.com/erosTeam/koma-sources/releases/download/image-plugins-v1/index.json
```

**加速地址一 · GH-Proxy**

```text
https://gh-proxy.org/https://github.com/erosTeam/koma-sources/releases/download/image-plugins-v1/index.json
```

**加速地址二 · GH-Proxy IPv4**

```text
https://v4.gh-proxy.org/https://github.com/erosTeam/koma-sources/releases/download/image-plugins-v1/index.json
```

可在「设置 → 阅读 → 图片插件」中调整全局开关，或在阅读器的「阅读设置 → 图片插件」中单独设置当前作品。插件只处理符合条件的图片，下载原图和导出普通 CBZ 不受影响。

## 常见问题

**订阅加载失败怎么办？**

检查是否复制了完整地址，末尾应为 `index.json`。加速地址中有两个 `https://`，请完整保留。仍无法加载时，换用同一组中的其他地址。

**添加订阅后找不到书源？**

在「订阅地址」中确认订阅已启用，再到「可安装」查看语言和分级筛选。已安装的书源会显示在「已安装」中。若添加的是图片插件订阅，请切换到「图片插件」。

## 反馈问题

书源打不开、章节缺失、图片加载失败或插件异常，请先[查看已有问题](https://github.com/erosTeam/koma-sources/issues?q=sort%3Aupdated-desc+is%3Aissue+state%3Aopen+)。如果还没有人反馈，请[提交问题](https://github.com/erosTeam/koma-sources/issues/new)，注明书源或插件名称、版本、复现步骤和错误提示。涉及具体作品时，请附上作品名、章节和页码。

请勿公开账号密码、Cookie 或令牌。Koma 应用本身的问题请到 [Koma 项目](https://github.com/honjow/Koma/issues)反馈。

## 参与开发

**编写独立书源**　Koma 主项目维护[书源开发指南](https://github.com/honjow/Koma/blob/master/docs/source-package-sdk.md)、[接口规范](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md)和[离线示例](https://github.com/honjow/Koma/tree/master/examples/offline-source)。

**向本仓库贡献**　请阅读[贡献指南](CONTRIBUTING.md)。本仓库提供 [Rust SDK](sdk/README.md)、[站点适配与打包指南](docs/WRITING_A_SOURCE.md)、[联网示例](sources/example-demo/src/lib.rs)和[图片插件开发指南](image-rules/plugins/README.md)。

## 上游与致谢

多项书源的移植和维护参考了 [Keiyoushi Extensions 源码](https://github.com/keiyoushi/extensions-source)中的站点实现。拷贝漫画书源参考了 [coffee522 的 CopyManga 扩展](https://github.com/coffee522/extensions-copymanga)。感谢上游扩展的原作者、维护者和社区贡献者。

[书源交付归档首卷](https://github.com/erosTeam/koma-sources/releases/tag/source-delivery-archives)及[后续分卷](https://github.com/erosTeam/koma-sources/releases)提供附带许可或署名文件的交付包。各书源的参考版本、许可与素材来源见 [`sources/`](sources/) 下对应目录的 README、`NOTICE`、`LICENSE` 和 `ASSET_SOURCES.md` 等文件。

漫画、图片及相关内容的权利归原权利人所有。
