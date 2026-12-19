### Wayle 配置 - Niri 工作区模块

## Niri 工作区模块配置

settings-modules-niri-workspaces-min-workspace-count = 最少工作区数
    .description = 始终显示至该序号的数字命名工作区，即使为空

settings-modules-niri-workspaces-monitor-specific = 仅当前显示器
    .description = 仅显示此显示器上的工作区

settings-modules-niri-workspaces-hide-trailing-empty = 隐藏末尾空工作区
    .description = 隐藏 Niri 在每个输出末尾自动创建的空工作区

settings-modules-niri-workspaces-display-mode = 显示模式
    .description = 每个工作区的标识方式（标签、图标或无）

settings-modules-niri-workspaces-label-strategy = 标签策略
    .description = 如何组合工作区名称与序号作为标签

settings-modules-niri-workspaces-divider = 分隔符
    .description = 工作区标识与应用图标之间的文本

settings-modules-niri-workspaces-urgent-show = 显示紧急状态
    .description = 对存在紧急窗口的工作区启用脉冲动画

settings-modules-niri-workspaces-urgent-mode = 紧急提醒模式
    .description = 对整个工作区或仅对紧急应用图标启用脉冲动画

settings-modules-niri-workspaces-app-icons-show = 显示应用图标
    .description = 按工作区显示窗口图标

settings-modules-niri-workspaces-app-icons-dedupe = 图标去重
    .description = 每个 app_id 仅显示一个图标，而非每个窗口一个

settings-modules-niri-workspaces-app-icons-fallback = 回退图标
    .description = 未匹配到 app-icon-map 的窗口所使用的图标

settings-modules-niri-workspaces-app-icons-empty = 空工作区图标
    .description = 工作区无应用窗口时显示的图标

settings-modules-niri-workspaces-icon-gap = 图标间距
    .description = 应用图标之间的间距

settings-modules-niri-workspaces-workspace-padding = 工作区内边距
    .description = 沿状态栏方向的内边距

settings-modules-niri-workspaces-icon-size = 图标大小
    .description = 工作区图标缩放倍率（0.25-3.0）

settings-modules-niri-workspaces-label-size = 标签大小
    .description = 工作区标签缩放倍率（0.25-3.0）

settings-modules-niri-workspaces-workspace-ignore = 忽略工作区
    .description = 匹配名称、序号或 ID 的通配符模式

settings-modules-niri-workspaces-active-indicator = 活动指示样式
    .description = 当前活动工作区的视觉样式

settings-modules-niri-workspaces-active-color = 活动颜色
    .description = 当前活动工作区图标和标签的颜色

settings-modules-niri-workspaces-occupied-color = 已占用颜色
    .description = 已占用工作区图标和标签的颜色

settings-modules-niri-workspaces-empty-color = 空闲颜色
    .description = 空工作区图标和标签的颜色

settings-modules-niri-workspaces-container-bg-color = 容器背景色
    .description = 工作区容器的背景颜色

settings-modules-niri-workspaces-border-show = 显示边框
    .description = 在工作区容器周围显示边框

settings-modules-niri-workspaces-border-color = 边框颜色
    .description = 工作区容器的边框颜色

settings-modules-niri-workspaces-workspace-map = 工作区映射
    .description = 按名称或 ID 自定义工作区图标和颜色

settings-modules-niri-workspaces-app-icon-map = 应用图标映射
    .description = 窗口 app_id 或标题到图标的映射规则

settings-modules-niri-workspaces-left-click = 左键点击
    .description = 左键点击时的操作

settings-modules-niri-workspaces-middle-click = 中键点击
    .description = 中键点击时的操作

settings-modules-niri-workspaces-right-click = 右键点击
    .description = 右键点击时的操作

settings-modules-niri-workspaces-scroll-up = 向上滚动
    .description = 向上滚动时的操作

settings-modules-niri-workspaces-scroll-down = 向下滚动
    .description = 向下滚动时的操作


## LabelStrategy 枚举项
enum-label-strategy-index = 序号
enum-label-strategy-name-or-index = 名称或序号
enum-label-strategy-name-only = 仅名称
enum-label-strategy-index-and-name = 序号与名称
