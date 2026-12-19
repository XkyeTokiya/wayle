### Wayle 配置 - 状态栏设置

## 状态栏配置 - 基础设置

settings-bar-layout = 布局
    .description = 按显示器配置状态栏模块排列

settings-bar-scale = 缩放
    .description = 状态栏专属的间距、圆角等元素缩放倍率

settings-bar-inset-edge = 边缘边距
    .description = 状态栏与所贴附屏幕边缘的间距

settings-bar-inset-ends = 两端边距
    .description = 状态栏两端的间距（横向时为左右，纵向时为上下）

settings-bar-padding = 内边距
    .description = 状态栏厚度方向的内边距

settings-bar-padding-ends = 两端内边距
    .description = 状态栏两端的内边距

settings-bar-module-gap = 模块间距
    .description = 状态栏上各模块和分组之间的间距

settings-bar-location = 位置
    .description = 状态栏停靠的屏幕边缘（上、下、左、右）

settings-bar-exclusive = 独占空间
    .description = 为状态栏保留屏幕空间，避免覆盖窗口

settings-bar-layer = 层级
    .description = 状态栏所在的 layer-shell 层级

settings-bar-bg = 背景色
    .description = 状态栏背景颜色

settings-bar-background-opacity = 背景不透明度
    .description = 状态栏背景不透明度（0-100%）

settings-bar-border-location = 边框位置
    .description = 状态栏边框显示的位置

settings-bar-border-width = 边框宽度
    .description = 边框厚度（像素）

settings-bar-border-color = 边框颜色
    .description = 状态栏边框颜色

settings-bar-rounding = 圆角
    .description = 状态栏的圆角级别

settings-bar-shadow-enabled = 阴影
    .description = 为状态栏启用投影阴影

## 状态栏配置 - 按钮/模块设置

settings-bar-button-opacity = 按钮不透明度
    .description = 状态栏按钮的不透明度（0-100%）

settings-bar-button-bg-opacity = 按钮背景不透明度
    .description = 状态栏按钮背景颜色的不透明度（0-100%）

settings-bar-button-icon-size = 按钮图标大小
    .description = 按钮图标尺寸倍率

settings-bar-button-icon-padding = 按钮图标内边距
    .description = 按钮图标周围的内边距，仅对块状前缀和方形图标样式生效。

settings-bar-button-label-size = 按钮文字大小
    .description = 按钮文字尺寸倍率

settings-bar-button-label-weight = 按钮文字字重
    .description = 按钮标签的字体粗细

settings-bar-button-label-padding = 按钮文字内边距
    .description = 按钮标签周围的内边距

settings-bar-button-gap = 按钮图文间距
    .description = 按钮内图标与标签之间的间距

settings-bar-button-icon-position = 按钮图标位置
    .description = 图标相对于标签的位置（前或后）

settings-bar-button-border-location = 按钮边框位置
    .description = 状态栏按钮边框显示的位置

settings-bar-button-border-width = 按钮边框宽度
    .description = 状态栏按钮边框厚度（像素）

## 状态栏配置 - 按钮分组设置

settings-bar-button-group-border-location = 分组边框位置
    .description = 按钮分组边框显示的位置

settings-bar-button-group-border-width = 分组边框宽度
    .description = 按钮分组边框厚度（像素）

settings-bar-button-group-padding = 分组内边距
    .description = 按钮分组内部的内边距

settings-bar-group-module-gap = 分组内模块间距
    .description = 同一分组内各模块之间的间距

settings-bar-button-group-background = 分组背景色
    .description = 按钮分组的背景颜色

settings-bar-button-group-opacity = 分组不透明度
    .description = 按钮分组的不透明度（0-100%）

settings-bar-button-group-border-color = 分组边框颜色
    .description = 按钮分组的边框颜色

## 状态栏配置 - 下拉面板设置

settings-bar-dropdown-size = 下拉面板大小
    .description = 下拉面板的尺寸倍率

settings-bar-dropdown-shadow = 下拉面板阴影
    .description = 为下拉面板启用投影阴影

settings-bar-dropdown-opacity = 下拉面板不透明度
    .description = 下拉面板的不透明度（0-100%）

settings-bar-dropdown-autohide = 自动隐藏下拉面板
    .description = 点击下拉面板外部时自动关闭

settings-bar-dropdown-freeze-label = 冻结标签
    .description = 下拉面板打开期间暂停更新对应状态栏按钮的文字

settings-bar-shadow = 阴影
    .description = 启用投影阴影

settings-bar-button-variant = 按钮样式
    .description = 状态栏按钮的视觉样式

settings-bar-button-rounding = 按钮圆角
    .description = 状态栏按钮的圆角级别

settings-bar-button-group-module-gap = 分组内模块间距
    .description = 同一分组内各模块之间的间距

settings-bar-button-group-rounding = 分组圆角
    .description = 按钮分组的圆角级别

## Location 枚举项
enum-location-top = 顶部
enum-location-bottom = 底部
enum-location-left = 左侧
enum-location-right = 右侧


## ShadowPreset 枚举项
enum-shadow-preset-none = 无
enum-shadow-preset-drop = 投影
enum-shadow-preset-floating = 悬浮

## BorderLocation 枚举项
enum-border-location-none = 无
enum-border-location-top = 顶部
enum-border-location-bottom = 底部
enum-border-location-left = 左侧
enum-border-location-right = 右侧
enum-border-location-all = 全部

## BarButtonVariant 枚举项
enum-bar-button-variant-basic = 基础
enum-bar-button-variant-block-prefix = 块状前缀
enum-bar-button-variant-icon-square = 方形图标

## IconPosition 枚举项
enum-icon-position-start = 前置
enum-icon-position-end = 后置
