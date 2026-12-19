### Wayle 配置 - Hyprland 工作区模块

## Hyprland 工作区模块配置

settings-modules-hyprland-workspaces-min-workspace-count = 最少工作区数
    .description = 最少显示的按钮数量（0 表示仅显示活动或已占用工作区）

settings-modules-hyprland-workspaces-monitor-specific = 仅当前显示器
    .description = 仅显示此显示器上的工作区

settings-modules-hyprland-workspaces-show-special = 显示特殊工作区
    .description = 包含暂存（scratchpad）工作区

settings-modules-hyprland-workspaces-urgent-show = 显示紧急状态
    .description = 对存在紧急窗口的工作区启用脉冲动画

settings-modules-hyprland-workspaces-display-mode = 显示模式
    .description = 每个工作区的标识方式（标签、图标或无）

settings-modules-hyprland-workspaces-label-use-name = 使用名称
    .description = 显示工作区名称而非编号

settings-modules-hyprland-workspaces-numbering = 编号方式
    .description = 工作区编号显示方式（绝对或相对）

settings-modules-hyprland-workspaces-divider = 分隔符
    .description = 工作区标识与应用图标之间的文本

settings-modules-hyprland-workspaces-app-icons-show = 显示应用图标
    .description = 按工作区显示窗口图标

settings-modules-hyprland-workspaces-app-icons-dedupe = 图标去重
    .description = 每个窗口类别仅显示一个图标

settings-modules-hyprland-workspaces-app-icons-fallback = 回退图标
    .description = 未识别应用所使用的图标

settings-modules-hyprland-workspaces-app-icons-empty = 空工作区图标
    .description = 空工作区的占位图标

settings-modules-hyprland-workspaces-icon-gap = 图标间距
    .description = 应用图标之间的间距（rem）

settings-modules-hyprland-workspaces-workspace-padding = 工作区内边距
    .description = 沿状态栏方向的内边距（rem）

settings-modules-hyprland-workspaces-icon-size = 图标大小
    .description = 工作区图标缩放倍率（0.25-3.0）

settings-modules-hyprland-workspaces-label-size = 标签大小
    .description = 工作区标签缩放倍率（0.25-3.0）

settings-modules-hyprland-workspaces-workspace-ignore = 忽略工作区
    .description = 用于隐藏特定工作区名称或编号的通配符模式

settings-modules-hyprland-workspaces-active-indicator = 活动指示样式
    .description = 当前活动工作区的视觉样式

settings-modules-hyprland-workspaces-active-color = 活动颜色
    .description = 当前聚焦工作区图标和标签的颜色

settings-modules-hyprland-workspaces-occupied-color = 已占用颜色
    .description = 已占用工作区图标和标签的颜色

settings-modules-hyprland-workspaces-empty-color = 空闲颜色
    .description = 空工作区图标和标签的颜色

settings-modules-hyprland-workspaces-container-bg-color = 容器背景色
    .description = 工作区容器的背景颜色

settings-modules-hyprland-workspaces-border-show = 显示边框
    .description = 在工作区容器周围显示边框

settings-modules-hyprland-workspaces-border-color = 边框颜色
    .description = 工作区容器的边框颜色

settings-modules-hyprland-workspaces-workspace-map = 工作区映射
    .description = 按工作区自定义图标和颜色

settings-modules-hyprland-workspaces-app-icon-map = 应用图标映射
    .description = 窗口类别/标题到图标的映射规则

settings-modules-hyprland-workspaces-urgent-mode = 紧急提醒模式
    .description = 紧急工作区的高亮方式（按工作区或按应用）


## DisplayMode 枚举项
enum-display-mode-label = 标签
enum-display-mode-icon = 图标
enum-display-mode-none = 无

## ActiveIndicator 枚举项
enum-active-indicator-background = 背景
enum-active-indicator-underline = 下划线
