### Wayle 配置 - Umbriel 任务栏模块

## Umbriel 任务栏模块配置

settings-modules-umbriel-taskbar-monitor-specific = 仅当前屏幕
    .description = 仅显示当前底栏/顶栏所在显示器上的窗口

settings-modules-umbriel-taskbar-workspace-scope = 工作区范围
    .description = 选择仅显示当前活动工作区还是全部工作区的窗口

settings-modules-umbriel-taskbar-show-minimized = 显示最小化窗口
    .description = 是否在任务栏中保留已最小化的窗口

settings-modules-umbriel-taskbar-display-mode = 显示模式
    .description = 选择每个窗口按钮显示仅图标、图标加标题或仅标题

settings-modules-umbriel-taskbar-label-source = 标签来源
    .description = 显示标题时使用窗口标题还是应用 ID

settings-modules-umbriel-taskbar-label-max-length = 标题最大长度
    .description = 超过该字符数后以省略号截断（0 表示不截断）

settings-modules-umbriel-taskbar-item-gap = 按钮间距
    .description = 相邻窗口按钮之间的间距

settings-modules-umbriel-taskbar-icon-size = 图标缩放
    .description = 任务栏图标的缩放倍率

settings-modules-umbriel-taskbar-label-size = 标题缩放
    .description = 任务栏文字的缩放倍率

settings-modules-umbriel-taskbar-icon-fallback = 兜底图标
    .description = 当应用未匹配任何图标映射时使用的图标名称

settings-modules-umbriel-taskbar-app-icon-map = 应用图标映射
    .description = 按 glob 模式覆盖应用 ID 或标题对应的图标

settings-modules-umbriel-taskbar-middle-click-close = 中键关闭窗口
    .description = 鼠标中键点击任务栏按钮时关闭对应窗口

settings-modules-umbriel-taskbar-active-color = 焦点颜色
    .description = 当前聚焦窗口按钮的强调色

settings-modules-umbriel-taskbar-inactive-color = 非焦点颜色
    .description = 非聚焦窗口按钮的默认颜色

settings-modules-umbriel-taskbar-urgent-color = 紧急颜色
    .description = 紧急提醒窗口按钮的强调色

settings-modules-umbriel-taskbar-container-bg-color = 容器背景色
    .description = 任务栏容器的背景颜色

settings-modules-umbriel-taskbar-border-show = 显示边框
    .description = 在任务栏容器周围显示边框

settings-modules-umbriel-taskbar-border-color = 边框颜色
    .description = 任务栏容器的边框颜色

## Umbriel 任务栏枚举

enum-taskbar-workspace-scope-current = 当前工作区
enum-taskbar-workspace-scope-all = 所有工作区

enum-taskbar-display-mode-icon-only = 仅图标
enum-taskbar-display-mode-icon-and-label = 图标 + 标题
enum-taskbar-display-mode-label-only = 仅标题

enum-taskbar-label-source-title = 窗口标题
enum-taskbar-label-source-app-id = 应用 ID
