# Swift の creo-rhythm アダプター

Status: Draft

対象: `tokens/rhythm/presence.json`, `packages/swift/Sources/CreoUI/Rhythm/CreoRhythm.swift`

## 目的と正本

Creo iOS の入力操作を、creo-rhythm と同じ拍・曲線で動かす。mako の裁定は「演出もcreo-rhythmベースアニメーションでいきましょう」。アイコン共通化と同じ Swift package で提供する。

移植元は `anycreative.tech` の commit `c9fc2606e810b07031c7ffb5e9c39df4d36ba28b` にある `src/lib/rhythm/core.ts` の `smoothPresence` / `stepPresence` と `src/lib/tempo.ts`。移植予約は `mem_1Chxvq4vBPGbtzYGYiyAx9`。今回の Swift アダプターは Presence の時間・補間契約だけを扱う。Pulse / PresenceHandoff / Anchor、Solid package の移植・公開は別の作業であり、完了とは扱わない。

テンポと拍数の配布正本は `tokens/rhythm/presence.json`。Web・Rust・Swift は通常の token build で同じ値を生成する。Swift コードへ生成値を複写しない。

## API と挙動

- `CreoRhythm.presence`: 元実装と同じ 82.7 BPM、入場 3.25 拍、退場 2.1 拍。
- `CreoRhythm.interaction`: 入力コントロール用の半拍入場・四分の一拍退場。同じ BPM から時間を導出する。録音・検索・保存の状態変更を拍の境界や演出完了まで遅らせない。
- `duration(entering:)`: 元 `stepPresence` と同じ BPM 下限 10、時間下限 0.01 秒。非有限入力は既定テンポ／最短時間へ戻す。
- `animation(entering:reduceMotion:)`: SwiftUI の `Animation?`。モーション軽減時は `nil`。
- `smoothPresence`: `p²(3−2p)`。Bezier の制御点 `(1/3,0),(2/3,1)` により x(t)=t、y(t)=3t²−2t³ となるため、SwiftUI の timing curve も同じ曲線になる。

```swift
@Environment(\.accessibilityReduceMotion) private var reduceMotion

// 検索/録音の状態は即座に更新し、描画だけを補間する。
content.animation(CreoRhythm.interaction.animation(reduceMotion: reduceMotion), value: mode)
```

SwiftUI の既存補間・中断処理を使用する。Presence 状態機械の完全移植や、入退場中の速度連続性まで保証する API ではない。読み上げ対象やヒット領域を透明な旧ビューに残さず、マイク音量の表示値は実測値のまま扱う。

## 検証

`CreoRhythmTests` が元実装の時間・曲線サンプル、単調性、テンポ変更への追従、操作 preset、モーション軽減、下限を検証する。`mise run ci:swift` に含める。実機の動きの検収は consumer 側で行う。
