### Wayle 配置 - 通知模块设置

## 通用设置

settings-modules-notifications-blocklist = 屏蔽列表
    .description = 用于匹配被屏蔽应用名称的通配符模式

settings-modules-notifications-icon-source = 图标来源
    .description = 通知图标的解析方式

## 弹窗设置

settings-modules-notifications-popup-position = 弹窗位置
    .description = 通知弹窗出现在屏幕的哪个角落

settings-modules-notifications-popup-max-visible = 最大同时显示数
    .description = 开始堆叠前同时显示的最大弹窗数量

settings-modules-notifications-popup-stacking-order = 堆叠顺序
    .description = 新弹窗出现在现有弹窗的上方还是下方

settings-modules-notifications-popup-margin-x = 水平边距
    .description = 距离屏幕左/右边缘的距离

settings-modules-notifications-popup-margin-y = 垂直边距
    .description = 距离屏幕上/下边缘的距离

settings-modules-notifications-popup-gap = 弹窗间距
    .description = 堆叠通知弹窗之间的间距

settings-modules-notifications-popup-monitor = 弹窗显示器
    .description = 显示弹窗的显示器：“primary”或连接器名称（如“DP-1”）

settings-modules-notifications-popup-layer = 弹窗层级
    .description = 通知弹窗所在的 layer-shell 层级。撕裂模式会将 overlay 降级为 top。

settings-modules-notifications-popup-duration = 自动关闭时间
    .description = 弹窗自动关闭前的显示时长（毫秒）

settings-modules-notifications-popup-hover-pause = 悬停暂停
    .description = 鼠标悬停在弹窗上时暂停自动关闭计时器

settings-modules-notifications-popup-close-behavior = 关闭行为
    .description = 关闭弹窗时的处理方式（忽略或标为已读）

settings-modules-notifications-popup-urgency-bar = 紧急程度色条
    .description = 为达到最低紧急程度的弹窗显示彩色指示条

## 相对时间

notification-popup-time-just-now = 刚刚
notification-popup-time-minutes-ago = { $minutes } 分钟前
notification-popup-time-hours-ago = { $hours } 小时前
