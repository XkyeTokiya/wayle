### Wayle 配置 - Cava 频谱模块

## 音频处理

settings-modules-cava-bars = 频谱柱数量
    .description = 频率条的数量

settings-modules-cava-framerate = 帧率
    .description = 可视化更新频率（帧/秒）

settings-modules-cava-stereo = 立体声
    .description = 将频谱条分为左右声道

settings-modules-cava-noise-reduction = 降噪强度
    .description = 降噪滤波强度（0.0 快速/噪点多，1.0 平滑/响应慢）

settings-modules-cava-monstercat = Monstercat 平滑
    .description = 相邻频谱条之间的平滑衰减（0.0 表示关闭）

settings-modules-cava-waves = 波浪平滑
    .description = 波浪式平滑计数（0 表示关闭）

settings-modules-cava-low-cutoff = 低频截止
    .description = 低频截止频率（Hz）

settings-modules-cava-high-cutoff = 高频截止
    .description = 高频截止频率（Hz）

settings-modules-cava-input = 输入后端
    .description = 音频捕获后端

settings-modules-cava-source = 音频源
    .description = 音频源标识符（设为“auto”以自动选择）

## 可视化

settings-modules-cava-style = 样式
    .description = 可视化渲染样式（柱状、波浪或峰值）

settings-modules-cava-direction = 方向
    .description = 频谱条相对边缘的生长方向

settings-modules-cava-color = 颜色
    .description = 可视化颜色

settings-modules-cava-bar-width = 柱宽
    .description = 每根频率条的宽度（像素）

settings-modules-cava-bar-gap = 柱间距
    .description = 频率条之间的间距（像素）

## 容器

settings-modules-cava-internal-padding = 内部边距
    .description = 可视化组件两端的内边距（rem）

settings-modules-cava-button-bg-color = 背景颜色
    .description = 模块背景色

settings-modules-cava-border-show = 显示边框
    .description = 在可视化组件周围显示边框

settings-modules-cava-border-color = 边框颜色
    .description = 边框配色令牌

settings-modules-cava-left-click = 左键点击
    .description = 左键点击时的操作

settings-modules-cava-right-click = 右键点击
    .description = 右键点击时的操作

settings-modules-cava-middle-click = 中键点击
    .description = 中键点击时的操作

settings-modules-cava-scroll-up = 向上滚动
    .description = 向上滚动时的操作

settings-modules-cava-scroll-down = 向下滚动
    .description = 向下滚动时的操作


## CavaStyle 枚举项
enum-cava-style-bars = 柱状
enum-cava-style-wave = 波浪
enum-cava-style-peaks = 峰值

## CavaDirection 枚举项
enum-cava-direction-normal = 正向
enum-cava-direction-reverse = 反向
enum-cava-direction-mirror = 镜像
