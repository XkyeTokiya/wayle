### Wayle 配置 - 状态聚合模块

## 状态聚合模块配置

settings-modules-status-hub-show-labels = 显示数值标签
    .description = 在图标旁显示百分比和未读通知数量

settings-modules-status-hub-group-divider = 分组分隔线
    .description = 在按需项与常驻项之间显示细竖线分隔

settings-modules-status-hub-icon-scale = 图标缩放
    .description = 状态聚合图标的缩放倍率

settings-modules-status-hub-item-gap = 项目间距
    .description = 可见槽位之间的间距

settings-modules-status-hub-internal-padding = 两端内边距
    .description = 容器两端的内边距

settings-modules-status-hub-network = 网络显示策略
    .description = 控制网络指示器的显示时机

settings-modules-status-hub-microphone = 麦克风显示策略
    .description = 控制麦克风指示器的显示时机

settings-modules-status-hub-bluetooth = 蓝牙显示策略
    .description = 控制蓝牙指示器的显示时机

settings-modules-status-hub-battery = 电量显示策略
    .description = 控制电量指示器的显示时机

settings-modules-status-hub-volume = 音量显示策略
    .description = 控制音量指示器的显示时机

settings-modules-status-hub-notifications = 通知显示策略
    .description = 控制通知指示器的显示时机

settings-modules-status-hub-border-show = 显示边框
    .description = 在容器周围显示边框

settings-modules-status-hub-border-color = 边框颜色
    .description = 边框配色令牌

settings-modules-status-hub-button-bg-color = 背景颜色
    .description = 容器背景色

## 状态聚合显示模式枚举

enum-hub-network-mode-always = 常驻显示
enum-hub-network-mode-when-offline = 全断网时
enum-hub-network-mode-hidden = 隐藏

enum-hub-microphone-mode-always = 常驻显示
enum-hub-microphone-mode-when-active = 被使用时
enum-hub-microphone-mode-hidden = 隐藏

enum-hub-bluetooth-mode-always = 常驻显示
enum-hub-bluetooth-mode-when-connected = 已连设备时
enum-hub-bluetooth-mode-hidden = 隐藏

enum-hub-battery-mode-always = 常驻显示
enum-hub-battery-mode-when-low = 低电/充电时
enum-hub-battery-mode-hidden = 隐藏

enum-hub-volume-mode-always = 常驻显示
enum-hub-volume-mode-when-muted = 静音时
enum-hub-volume-mode-hidden = 隐藏

enum-hub-notification-mode-always = 常驻显示
enum-hub-notification-mode-when-unread = 有未读/勿扰时
enum-hub-notification-mode-hidden = 隐藏
