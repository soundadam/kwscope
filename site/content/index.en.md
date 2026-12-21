---
title: Kwscope
excerpt: "A test bench for wake-word models: import ONNX bundles, speak or open a recording, and see each trigger marked on the spectrogram."
weight: 40
presentation:
  category: Speech / macOS + Linux + Windows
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
    description: "{title} is a test bench for keyword-spotting models. Import a stage-one model and an optional stage-two verifier, speak into the microphone or open a WAV or FLAC recording, and inspect every trigger on the spectrogram above the frame-by-frame score."
    line: "{title} {version} is open source under {license}, written in Rust with ONNX Runtime statically linked: one native executable each for Apple silicon macOS, Linux, and Windows."
    actions:
      - label: Docs (Chinese)
        url: "{docs}"
      - label: GitHub
        url: "https://github.com/{github}"

  - type: snapshot
    title: Frame-exact with training
    body: "{title} reproduces the training side's streaming runtime: the same front end, cached chunked forward pass, detector, and stage-two read spans. Regression tests compare features, logits, and triggers frame by frame on a recorded clip."
    note: "{title} ships without models; the wake-word weights are not open yet. macOS requires Apple silicon and macOS 13.4+."
    metrics:
      - value: Two stages
        label: Stage one detects, stage two verifies
      - value: Frame exact
        label: Matches the training streaming runtime
      - value: "{version}"
        label: "Current release · {license}"

  - type: section
    title: Where each trigger lands
    lede: Green shading marks accepted wakes; red dashed boxes mark false alarms caught by stage two, labeled with the stage-two logit. Stage one's frame score and threshold line run underneath.

  - type: media
    image: triggers.webp
    alt: Kwscope on a MacBook Pro listening to the microphone, with three green shaded accepted triggers and one red dashed rejected trigger on the spectrogram, stage-two logits above each, and the stage-one score curve with its threshold line below
    caption: "{title} {version} on a MacBook Pro with a live microphone: four triggers, three accepted, one caught by stage two."

  - type: section
    title: Move a threshold, re-judge at once
    lede: Stage-one scores and stage-two logits stay cached in memory. Drag the t1 or t2 slider and the open recording re-judges immediately, showing which triggers appear or drop out.

  - type: section
    title: Live or batch
    lede: With a microphone active, the spectrogram scrolls and marks triggers as they fire. For batch evaluation, `kwscope stream` runs headless and writes one JSON line per trigger to stdout.
---
