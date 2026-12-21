### Wayle 配置 - 媒体模块

## 媒体模块配置

settings-modules-media-icon-type = 图标类型
    .description = 图标显示模式（默认、应用图标、旋转唱片、映射应用图标）。旋转唱片因动画会略微增加 CPU 占用

settings-modules-media-player-icons = 播放器图标
    .description = 自定义播放器到图标的映射（通配符模式到图标名）

settings-modules-media-players-ignored = 忽略播放器
    .description = 要排除发现的播放器总线名称模式

settings-modules-media-player-priority = 播放器优先级
    .description = 优先选用的播放器顺序（匹配总线名称的通配符模式）

settings-modules-media-format = 显示格式
    .description = 标签格式，支持占位符：{"{{ title }}"}、{"{{ artist }}"}、{"{{ album }}"}、{"{{ status }}"}、{"{{ status_icon }}"}

settings-modules-media-icon-name = 图标名称
    .description = 默认模式下使用的符号图标名称

settings-modules-media-spinning-disc-icon = 旋转唱片图标
    .description = 旋转唱片模式下显示的图标

settings-modules-media-border-show = 显示边框
    .description = 在按钮周围显示边框

settings-modules-media-border-color = 边框颜色
    .description = 边框配色令牌

settings-modules-media-icon-show = 显示图标
    .description = 显示模块图标

settings-modules-media-icon-color = 图标颜色
    .description = 图标前景色

settings-modules-media-icon-bg-color = 图标背景
    .description = 图标容器背景色

settings-modules-media-label-show = 显示标签
    .description = 显示文本标签

settings-modules-media-label-color = 标签颜色
    .description = 标签文字颜色

settings-modules-media-label-max-length = 标签最大长度
    .description = 截断前的最大字符数

settings-modules-media-button-bg-color = 按钮背景
    .description = 按钮背景色

settings-modules-media-left-click = 左键点击
    .description = 左键点击时的操作

settings-modules-media-right-click = 右键点击
    .description = 右键点击时执行的 Shell 命令

settings-modules-media-middle-click = 中键点击
    .description = 中键点击时执行的 Shell 命令

settings-modules-media-scroll-up = 向上滚动
    .description = 向上滚动时执行的 Shell 命令

settings-modules-media-scroll-down = 向下滚动
    .description = 向下滚动时执行的 Shell 命令


settings-modules-media-visibility-mode = 显示策略
    .description = 控制媒体组件何时在栏上显示（始终显示、无播放器时隐藏、停止/空曲目时隐藏、仅播放时显示）

settings-modules-media-auto-switch-player = 自动切换播放器
    .description = 当其他播放器开始播放或当前播放器停止且无曲目时，自动切换到活跃播放器

settings-modules-media-show-cover-art = 显示封面缩略图
    .description = 在栏上的媒体组件内显示高清方形专辑封面缩略图

settings-modules-media-show-controls = 显示内联控制按钮
    .description = 在栏上显示上一首、播放/暂停、下一首按钮

settings-modules-media-show-progress = 显示进度条
    .description = 在栏上媒体组件底部显示细长播放进度条


## MediaVisibilityMode 枚举项
enum-media-visibility-mode-always = 始终显示
enum-media-visibility-mode-hide-when-no-player = 无播放器时隐藏
enum-media-visibility-mode-hide-when-idle = 停止/无曲目时隐藏
enum-media-visibility-mode-only-when-playing = 仅播放时显示


## MediaIconType 枚举项
enum-media-icon-type-default = 默认
enum-media-icon-type-application = 应用图标
enum-media-icon-type-spinning-disc = 旋转唱片
enum-media-icon-type-application-mapped = 映射应用图标
