### Wayle 配置 - 天气模块

## 天气模块配置

settings-modules-weather-provider = 数据源
    .description = 天气数据提供商

settings-modules-weather-location = 位置
    .description = 城市名称或“纬度,经度”坐标

settings-modules-weather-units = 温度单位
    .description = 公制（摄氏度）或英制（华氏度）

settings-modules-weather-format = 标签格式
    .description = 格式字符串，支持占位符：{"{{ temp }}"}、{"{{ temp_unit }}"}、{"{{ feels_like }}"}、{"{{ condition }}"}、{"{{ humidity }}"}、{"{{ wind_speed }}"}、{"{{ wind_dir }}"}、{"{{ high }}"}、{"{{ low }}"}

settings-modules-weather-refresh-interval = 刷新间隔
    .description = 轮询间隔（秒）

settings-modules-weather-visual-crossing-key = Visual Crossing 密钥
    .description = Visual Crossing 的 API 密钥。可使用 $VAR_NAME 引用 .env 中的变量

settings-modules-weather-weatherapi-key = WeatherAPI 密钥
    .description = WeatherAPI.com 的 API 密钥。可使用 $VAR_NAME 引用 .env 中的变量

settings-modules-weather-icon-name = 回退图标
    .description = 天气数据不可用时显示的图标

settings-modules-weather-border-show = 显示边框
    .description = 在按钮周围显示边框

settings-modules-weather-border-color = 边框颜色
    .description = 边框配色令牌

settings-modules-weather-icon-show = 显示图标
    .description = 显示模块图标

settings-modules-weather-icon-color = 图标颜色
    .description = 图标前景色

settings-modules-weather-icon-bg-color = 图标背景
    .description = 图标容器背景色

settings-modules-weather-label-show = 显示标签
    .description = 显示温度标签

settings-modules-weather-label-color = 标签颜色
    .description = 标签文字颜色

settings-modules-weather-label-max-length = 标签最大长度
    .description = 截断前的最大字符数

settings-modules-weather-button-bg-color = 按钮背景
    .description = 按钮背景色

settings-modules-weather-right-click = 右键点击
    .description = 右键点击时执行的 Shell 命令

settings-modules-weather-middle-click = 中键点击
    .description = 中键点击时执行的 Shell 命令

settings-modules-weather-scroll-up = 向上滚动
    .description = 向上滚动时执行的 Shell 命令

settings-modules-weather-scroll-down = 向下滚动
    .description = 向下滚动时执行的 Shell 命令

settings-modules-weather-time-format = 时间格式
    .description = 预报时间显示格式

settings-modules-weather-left-click = 左键点击
    .description = 左键点击时的操作

settings-modules-weather-refresh-interval-seconds = 刷新间隔
    .description = 获取天气数据的频率（秒）
