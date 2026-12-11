# 书源图标

[官网原件](https://ikanmh.xyz/static/images/header-logo.png) 的 SHA-256 为 `4501d99402795bca69161e1ffbc6e4150292912732199b3f0cd96cc640170e26`。

截取官网页眉的红印和塔形标记，以透明方形画布居中。原图的印章纹理和字形保留。与旧 32 像素 favicon 相比，新的原件更清晰。

已比对浅、深背景下的实际安装包，在 237 的书源管理列表核对了新版图标和版本。

## Icon Clarity Remediation (2026-12-01)
- Before: `256x256`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 256x256 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.

## Icon Redraw (2026-12-11)
- Before: Soft `512x512` opaque white background with melted ink silhouette and bottom red bleed.
- After: `icon.png` (`512x512` RGB PNG, uniform warm-cream square `#FAF6F0` full-bleed background).
- Method: Extracted the left-side emblem crop from official `header-logo.png` (SHA-256 `4501d99402795bca69161e1ffbc6e4150292912732199b3f0cd96cc640170e26`, excluding right-side `漫小肆` text) and redrew into a vector-crisp vermilion dry-brush ink circle with symmetrical sharp black 3-tier pagoda and zero bottom red bleed; passed `validate-source-icon.py` and light/dark UI preview.
