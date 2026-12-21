---
title: Kwscope
excerpt: 唤醒词模型的测试台：导入 ONNX bundle，对着麦克风说或打开录音，每次触发直接标在频谱上。
weight: 40
presentation:
  category: 语音 / macOS + Linux + Windows
  command:
    - brew trust --tap soundadam/tap
    - brew install --cask soundadam/tap/kwscope
registry:
  github: soundadam/kwscope
  homebrew: soundadam/tap/kwscope
  docs: https://github.com/soundadam/kwscope#readme
release:
  version: "0.2.0"
  license: Apache-2.0
modules:
  - type: promo
    description: "{title} 是唤醒词模型的测试台。导入一级模型与可选的二级复核器，对着麦克风说话或打开一段 WAV / FLAC 录音，每次触发直接标在频谱上，下方画出逐帧分数。"
    line: "{title} {version} 以 {license} 开源，用 Rust 写成并静态链接 ONNX Runtime，macOS Apple Silicon、Linux 与 Windows 各一个原生可执行文件。"
    actions:
      - label: 文档
        url: "{docs}"
      - label: GitHub
        url: "https://github.com/{github}"

  - type: snapshot
    title: 和训练侧逐帧一致
    body: "{title} 复现训练侧的流式运行时：同样的声学前端、带缓存的逐块前向、同样的检测器与二级读取区间。回归测试拿同一段录音逐帧比对特征、logit 与触发结果。"
    note: "{title} 不内置模型，唤醒权重尚未开源；macOS 需 Apple Silicon 与 13.4 及以上版本。"
    metrics:
      - value: 两级
        label: 一级听词，二级复核
      - value: 逐帧
        label: 与训练侧流式运行时对齐
      - value: "{version}"
        label: "当前版本 · {license}"

  - type: section
    title: 触发标在哪里
    lede: 绿色实底是收下的唤醒，红色虚线框是二级拦下的误报，框上标着二级 logit；下方是一级逐帧分数曲线与阈值线。

  - type: media
    image: triggers.webp
    alt: Kwscope 在 MacBook Pro 上接麦克风：频谱上三段绿色阴影是收下的唤醒，一个红色虚线框是拦下的触发，上方标着二级 logit，下方是一级分数曲线和阈值线
    caption: "{title} {version} 在 MacBook Pro 上接麦克风实测：四次触发，收下三次，二级拦下一次。"

  - type: section
    title: 拖动阈值，即时重判
    lede: 一级分数与二级 logit 都留在内存里。拖动 t1、t2 滑块，已打开的录音立即重判，多出或消失的触发当场标出来。

  - type: section
    title: 实时听，也能批量跑
    lede: 接上麦克风，频谱随声音滚动，触发一出即标；批量跑录音用 `kwscope stream`，不开窗口，每次触发向 stdout 打一行 JSON。
---
