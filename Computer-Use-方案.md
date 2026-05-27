# Computer Use 方案研究笔记

## 核心目标

构建一个更高效的 Computer Use 系统：不是把每一步屏幕状态都直接交给大模型，而是在本地先做屏幕变化检测、状态压缩和事件过滤，只在出现有意义变化或需要决策时调用模型。

这个方向适合用于特定软件、固定业务流程、后台系统自动化、网页监控、表单处理、报表导出等场景。对于通用任意 App 操作，它仍然需要大量工程能力支撑。

## 基本工作流

```text
用户目标
  ↓
核心调度模型 / Planner
  ↓
Computer Use 控制器
  ↓
本地屏幕与 UI 状态观察
  ↓
动作执行：点击、输入、滚动、快捷键
  ↓
本地 watcher 判断界面是否有意义变化
  ↓
必要时再次调用模型
```

更推荐的模式不是持续把截图传给模型，而是：

```text
观察 → 本地判断 → 必要时模型决策 → 执行动作 → 再观察
```

## 与 Codex Computer Use 的关系

从外部可见行为看，Codex Computer Use 更像是离散观察机制：

```text
get_app_state()
  → 返回当前窗口截图 + accessibility tree

click / type / scroll / keypress
  → 执行动作

再 get_app_state()
  → 重新观察
```

目前没有公开证据表明它对模型暴露的是持续视频流，也没有证据表明它采用“持续截图、帧差分、有变化才上传模型”的机制。

截图通常会作为视觉输入交给具备视觉能力的主模型，同时结合 accessibility tree 做推理。内部可能有压缩、OCR、UI 元素解析、安全过滤等预处理，但不一定是“先由独立图片识别模型完整转文字，再交给 GPT”。

## 本方案的关键优化

### 1. 本地持续观察，但不持续调用模型

本地 watcher 可以每隔 100-500ms 采集一次屏幕状态：

```text
截图
accessibility tree
当前窗口
焦点元素
鼠标/键盘状态
```

但只有在判断出现“有意义变化”时，才把状态交给模型。

### 2. 使用 pHash / SSIM / diff 判断视觉变化

pHash 适合快速判断两张图是否整体相似：

```text
distance = hamming(phash(frameA), phash(frameB))

distance < 5   基本没变
distance 5-12  小变化
distance > 12  明显变化
```

SSIM 适合判断结构相似度，并生成差异区域：

```text
ssim > 0.995   几乎没变
0.98-0.995     小变化
< 0.98         明显变化
```

推荐组合：

```text
先用 pHash 快速过滤
  ↓
可能有变化时再用 SSIM / pixel diff 定位变化区域
  ↓
过滤噪声区域
  ↓
等待界面稳定
  ↓
触发模型
```

## 忽略无意义小变化

不能只判断“像素是否不同”，因为很多变化不代表 UI 状态变化：

- 光标闪烁
- 系统时钟跳秒
- loading 动画
- 视频或广告
- hover 状态
- 抗锯齿轻微变化

需要结合以下信号：

```text
变化面积
变化位置
变化持续时间
变化周期性
accessibility tree 是否变化
目标元素是否出现或消失
```

### 光标闪烁过滤

光标通常是固定位置、窄竖线、小面积、周期性闪烁。

```text
if diff_box.width <= 3-6 px
and diff_box.height between 10-40 px
and same_location_toggles_repeatedly:
    ignore
```

如果知道当前焦点是输入框，也可以把 caret 附近区域加入临时 mask。

### 时钟过滤

系统菜单栏或固定页面时钟通常位置稳定。

```text
ignore_regions = [
  top_right_menu_bar,
  known_clock_widget_rect
]
```

如果 diff 只发生在这些区域，就忽略。

对于网页内部计时器，可以通过 OCR 或 accessibility tree 找到类似 `12:04`、`00:13`、`3m 21s` 的文本节点，并把对应区域加入临时忽略区。

### loading 动画过滤

loading 动画通常满足：

```text
区域固定
持续变化
accessibility tree 不变
没有新按钮或新文本出现
```

策略：

```text
if same_region_changes_for_many_frames
and accessibility_tree_unchanged
and no_large_layout_change:
    classify_as_animation
    keep waiting or ignore
```

但 loading 结束本身很重要，所以需要等待：

```text
动画停止
或 accessibility tree 发生变化
或目标元素出现
或超时
```

## 推荐触发模型的条件

```text
触发模型 =
  accessibility tree changed
  OR meaningful visual diff area > threshold
  OR target element appeared/disappeared
  OR timeout reached
```

其中 timeout 很重要，否则遇到持续动画或卡住的页面，系统可能永远等待。

## 简化伪代码

```python
while True:
    frame = screenshot()
    tree = accessibility_tree()

    if tree_hash(tree) != last_tree_hash:
        wait_until_stable()
        send_to_model(frame, tree)
        continue

    diff = visual_diff(frame, last_stable_frame)

    meaningful_boxes = []
    for box in diff.boxes:
        if box.area_ratio < 0.001:
            continue
        if box in ignored_regions:
            continue
        if looks_like_caret(box):
            continue
        meaningful_boxes.append(box)

    if total_area(meaningful_boxes) > 0.005:
        wait_until_stable()
        send_to_model(frame, tree)
```

## 推荐系统分层

```text
1. 本地感知层
   screenshot watcher
   accessibility tree watcher
   OCR
   pHash / SSIM / pixel diff
   stable-state detector

2. 操作执行层
   click
   type
   hotkey
   scroll
   drag
   focus window
   wait for element

3. 智能调度层
   router model
   planner model
   verifier model
   task memory
   safety policy
```

## 事件压缩格式示例

不要把每一帧都交给模型，而是先压缩成结构化事件：

```json
{
  "event": "ui_changed",
  "reason": "new_dialog_appeared",
  "changed_regions": [
    {"x": 412, "y": 288, "w": 320, "h": 180}
  ],
  "accessibility_changes": [
    {"type": "button_added", "label": "Confirm"},
    {"type": "text_added", "value": "Export complete"}
  ],
  "stable": true
}
```

模型只在需要决策时读取截图、UI 树和事件摘要。

## 潜在优势

- 屏幕不变时不调用模型，降低 token 和算力成本。
- 页面加载、动画、等待状态由本地 watcher 处理。
- 专用 App 或固定流程可以比通用 Computer Use 更快、更稳。
- 可以把模型调用集中到真正需要判断、规划、异常恢复的时刻。
- 更适合作为“核心模型调度多个专家能力”架构中的一个专家工具。

## 主要难点

- macOS Accessibility 兼容性。
- 多窗口、多显示器、遮挡和焦点切换。
- Retina 缩放与坐标映射。
- 输入法、快捷键、权限弹窗。
- 异常恢复和操作回放。
- 高风险动作确认机制。
- 网页 prompt injection 与恶意 UI 指令防护。
- 针对不同 App 的操作知识和策略库。

## 结论

这个方案有机会在特定任务、特定软件、固定流程中做出比通用 Computer Use 更高效的系统。真正的优势不是持续截图本身，而是：

```text
本地事件压缩
+ 有意义变化检测
+ 专家化操作策略
+ 只让模型处理必要决策
```

如果未来继续研究，建议先从一个固定场景做 MVP，例如自动监控某个网页状态、自动导出后台报表、自动填写固定表单，再逐步抽象成通用 Computer Use 控制器。
