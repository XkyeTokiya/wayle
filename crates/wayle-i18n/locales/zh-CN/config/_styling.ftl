### Wayle 配置 - 样式设置

## 样式配置

settings-styling-scale = 缩放
    .description = 下拉面板、气泡弹窗和对话框的缩放倍率

settings-styling-rounding = 圆角
    .description = 下拉面板、气泡弹窗和对话框的圆角级别

settings-styling-theme-provider = 配色来源
    .description = 调色板生成来源（wayle、matugen、pywal、wallust）

settings-styling-theming-monitor = 取色显示器
    .description = 用于提取壁纸配色的显示器

## Matugen 配置

settings-styling-matugen-scheme = Matugen 配色方案
    .description = Matugen 生成调色板所用的配色方案类型

settings-styling-matugen-contrast = Matugen 对比度
    .description = Matugen 对比度等级（-1.0 到 1.0）

settings-styling-matugen-source-color = Matugen 源色索引
    .description = Matugen 生成调色板所用的源色索引

settings-styling-matugen-light = Matugen 浅色模式
    .description = 使用 Matugen 生成浅色配色方案

## Wallust 配置

settings-styling-wallust-palette = Wallust 调色板
    .description = Wallust 色彩生成的调色板模式

settings-styling-wallust-saturation = Wallust 饱和度
    .description = Wallust 饱和度覆盖值（0 表示禁用）

settings-styling-wallust-check-contrast = Wallust 检查对比度
    .description = 是否由 Wallust 强制保障颜色间最小对比度

settings-styling-wallust-backend = Wallust 后端
    .description = Wallust 提取颜色所用的图像采样方法

settings-styling-wallust-colorspace = Wallust 色彩空间
    .description = Wallust 选择主色调时使用的色彩空间

settings-styling-wallust-apply-globally = Wallust 全局应用
    .description = 将 Wallust 配色应用到终端和外部工具

## Pywal 配置

settings-styling-pywal-saturation = Pywal 饱和度
    .description = Pywal 色彩饱和度（0.0 到 1.0）

settings-styling-pywal-contrast = Pywal 对比度
    .description = Pywal 最小对比度比例（1.0 到 21.0）

settings-styling-pywal-light = Pywal 浅色模式
    .description = 使用 Pywal 生成浅色配色方案

settings-styling-pywal-apply-globally = Pywal 全局应用
    .description = 将 Pywal 配色应用到终端和外部工具

## 调色板配置

settings-palette-bg = 背景
    .description = 基础背景色（最底层）

settings-palette-surface = 表面
    .description = 卡片和侧边栏背景色

settings-palette-elevated = 抬升面
    .description = 凸起元素背景色

settings-palette-fg = 前景
    .description = 主文本颜色

settings-palette-fg-muted = 次要前景
    .description = 次要文本颜色

settings-palette-primary = 主色
    .description = 交互元素的强调色

settings-palette-red = 红色
    .description = 红色语义色

settings-palette-yellow = 黄色
    .description = 黄色语义色

settings-palette-green = 绿色
    .description = 绿色语义色

settings-palette-blue = 蓝色
    .description = 蓝色语义色


## ThemeProvider 枚举项
enum-theme-provider-wayle = Wayle
enum-theme-provider-matugen = Matugen
enum-theme-provider-pywal = Pywal
enum-theme-provider-wallust = Wallust

## MatugenScheme 枚举项
enum-matugen-scheme-content = Content
enum-matugen-scheme-expressive = Expressive
enum-matugen-scheme-fidelity = Fidelity
enum-matugen-scheme-fruit-salad = Fruit Salad
enum-matugen-scheme-monochrome = 单色（Monochrome）
enum-matugen-scheme-neutral = 中性（Neutral）
enum-matugen-scheme-rainbow = 彩虹（Rainbow）
enum-matugen-scheme-tonal-spot = Tonal Spot
enum-matugen-scheme-vibrant = 鲜艳（Vibrant）

## WallustPalette 枚举项
enum-wallust-palette-dark16 = Dark 16
enum-wallust-palette-dark = Dark
enum-wallust-palette-darkcomp = Darkcomp
enum-wallust-palette-darkcomp16 = Darkcomp16
enum-wallust-palette-harddark = Harddark
enum-wallust-palette-harddark16 = Harddark16
enum-wallust-palette-harddarkcomp = Harddarkcomp
enum-wallust-palette-harddarkcomp16 = Harddarkcomp16
enum-wallust-palette-light = Light
enum-wallust-palette-light16 = Light16
enum-wallust-palette-lightcomp = Lightcomp
enum-wallust-palette-lightcomp16 = Lightcomp16
enum-wallust-palette-softdark = Softdark
enum-wallust-palette-softdark16 = Softdark16
enum-wallust-palette-softdarkcomp = Softdarkcomp
enum-wallust-palette-softdarkcomp16 = Softdarkcomp16
enum-wallust-palette-softlight = Softlight
enum-wallust-palette-softlight16 = Softlight16
enum-wallust-palette-softlightcomp = Softlightcomp
enum-wallust-palette-softlightcomp16 = Softlightcomp16
enum-wallust-palette-ansidark = Ansidark
enum-wallust-palette-ansidark16 = Ansidark16

## WallustBackend 枚举项
enum-wallust-backend-full = Full
enum-wallust-backend-resized = Resized
enum-wallust-backend-wal = Wal
enum-wallust-backend-thumb = Thumb
enum-wallust-backend-fastresize = Fastresize
enum-wallust-backend-kmeans = K-Means

## WallustColorspace 枚举项
enum-wallust-colorspace-lab = Lab
enum-wallust-colorspace-labmixed = Labmixed
enum-wallust-colorspace-lch = Lch
enum-wallust-colorspace-lchmixed = Lchmixed
enum-wallust-colorspace-lchansi = Lchansi

## FontWeightClass 枚举项
enum-font-weight-class-normal = 常规
enum-font-weight-class-medium = 中等
enum-font-weight-class-semibold = 半粗
enum-font-weight-class-bold = 粗体

## RoundingLevel 枚举项
enum-rounding-level-none = 无
enum-rounding-level-sm = 小
enum-rounding-level-md = 中
enum-rounding-level-lg = 大
enum-rounding-level-full = 全圆角
