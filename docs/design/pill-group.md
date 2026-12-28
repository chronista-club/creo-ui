# Pill Group — 複数レール横断ピル滑走 & Rhythm 3 拍一時フォーカスカーソル

> **Status**: Active（2026-12-28）
> **Related**: [Principal Layout](principal-layout.md)、[Rhythm](rhythm.md)、[Swift Rhythm](swift-rhythm.md)、[04. GPUI Native Layer](04-gpui-native-layer.md)
> **Action**: `mem_1CiTM9DpcDHoMEKt9qsE4Q`
> **対象**: `packages/core/src/components/pill-group.css`, `packages/core/src/controls/{CUPillGroup.tsx,pill-group-attrs.ts}`, `packages/swift/Sources/CreoUI/Components/CUPillGroup.swift`, `packages/gpui/src/primitives/pill_group.rs`, `apps/site/src/pages/Components/PillGroup.tsx`

## 目的

Creo Memories WebUI の `topEdge`（`MetaHudBar`）で確立された **「単一の浮遊背景ピルが複数カプセルレールをまたいで滑走し、選択項目のみラベルを展開する」** ナビゲーション／スイッチャ体験を、Web（SolidJS 2.0 + CSS）・Apple（SwiftUI）・Rust（GPUI 0.3）の 3 プラットフォーム共通標準コンポーネント（`CUPillGroup` / `.creo-pill-group` / `CreoPillGroup`）として提供する。

## 主要な設計判断

### 1. `Segmented` とは独立した `PillGroup` としての分離
- `.creo-segmented`（`CreoSegmented`）は単一トラック内の排他ラジオボタン群（`role="radiogroup"`）に徹する。
- `PillGroup` は以下の振る舞いを第一級で扱う：
  1. **複数レール横断滑走（Cross-Rail Synchro Glide）**: 主フロー群とショートカット群など複数の `role="group"` カプセルレールに分かれていても、単一の背景インジケータピルがレール間の隙間を飛び越えて滑走する（1 レール単体利用も可能）。
  2. **動的ラベル展開とライブ座標追従**: `labelDisplay="active"`（Swift/GPUI: `activeOnly`）では、アイコンを持つ非選択項目をアイコン単体＋ホバーツールチップに折りたたみ、選択項目のみラベルを展開する。滑走中（`280ms`, `1 - (1 - t)^3.4`）も毎フレーム目標ボタンの実測矩形を追従するため、ラベル伸縮による幅変化にピルが正確に吸い付く。
  3. **42% 時点での遅延インク反転（Synchro Ink Flip）**: 背景ピルがターゲット項目へ重なる約 `42%`（`~118ms`）まで文字・アイコン色の反転（`data-ink="active"`）を遅らせ、移動途中の背景抜けによる視認性低下を防ぐ（`prefers-reduced-motion` 有効時および未選択 `null` からの点灯時は即時反転）。
  4. **未選択状態（`null / nil / None`）の許容**: `allowDeselect` 有効時は選択中項目の再クリックでピルがフェードアウトし、モーダル的ショートカット群やゲート画面遷移と自然に噛み合う。

### 2. `creo-ui-rhythm` パッケージ依存ゼロの「Rhythm 3 拍一時フォーカスカーソル枠」
- キーボード（Web / Swift / GPUI: `← / → / ↑ / ↓ / Home / End / Space / Enter` および `Tab` フォーカス流入）で項目を移動・選択した際、標準フォーカス枠が永続的に残り続けると、すでに点灯しているピルと二重枠になって視覚ノイズになる。
- そこでキーボードフォーカス枠を **「一時カーソル」** として扱い、キー操作のたびに再トリガーされ **Rhythm 3 拍（既定 `82.7 BPM` で `3 × 60 / 82.7 ≈ 2.18s`）かけて透明へ減衰消滅する** 仕様とした。
- **外部パッケージ依存ゼロの実現方法**: DTCG SSOT（`tokens/rhythm/presence.json`）から既に全プラットフォームへ生成されている共通テンポトークンを直接参照する：
  - **Web (`pill-group.css`)**: `calc(var(--_pill-group__cursor-beats, 3) * 60s / var(--rhythm-tempo-bpm, 82.7))`（下流アプリが `@chronista-club/creo-ui-rhythm` 等で `--rhythm-tempo-bpm` を上書きしていれば自動的にそのテンポへ同期する）。
  - **Swift (`CUPillGroup.swift`)**: `CreoUITokens.rhythmTempoBpm`（`82.7`）から `(3.0 * 60.0) / bpm` を算出し、`CustomAnimation` で同一の `1 - (1 - t)^3.4` 滑走曲線を駆動する。なお `Tab` / 方向フォーカス巡回は Web（roving `tabindex="0"/-1`）・GPUI（`FocusHandle::tab_stop`）では単一 roving stop とし、Apple SwiftUI では tvOS Siri Remote・Full Keyboard Access とのネイティブ整合のため `@FocusState` と標準 Focus Engine に委譲する。
  - **Rust GPUI (`pill_group.rs`)**: zero-dep `creo_ui::tokens::RHYTHM_TEMPO_BPM`（`82.7_f32`）から `(3.0 * 60_000.0) / bpm` を算出し、減衰完了後は `request_animation_frame()` を止めてアイドル CPU 0% に戻る（滑走・`FocusHandle` キャッシュは `(WindowId, ElementId)` キーのため、同一 `Window` 内の各 `CreoPillGroup` には一意の `id` を渡す契約とする）。

## やってはいけない

- **`@chronista-club/creo-ui` から `@chronista-club/creo-ui-rhythm` や `@chronista-club/creo-ui-frame` へランタイム依存を張る**: 循環依存・バンドル肥大を招くため禁止。BPM は `tokens.css` の `--rhythm-tempo-bpm` を CSS `calc()` で直接読む。
- **マウスクリック時に一時カーソル枠を点灯させる**: ポインタ操作（`pointerdown` / マウス押下）では余分な外枠を出さず、キーボード操作（`ArrowLeft/Right/Up/Down`, `Home/End`, `Space/Enter`, `Tab` フォーカス流入）時のみ一時カーソル枠を点灯させる。
- **`focus()` 呼び出しと手動パルス発火の二重反転**: キーボード移動ハンドラ内で `el.focus()` とカーソル再トリガーを両方呼ぶ際は、`focus` イベント側での二重発火を抑止して確実に `@keyframes` の `a ⇄ b` 切替が 1 回だけ起きるように保つ。

## Status log

- 2026-12-28: `mem_1CiTM9DpcDHoMEKt9qsE4Q` として Web（`.creo-pill-group` + Solid `CUPillGroup`）・Swift（`CUPillGroup`）・GPUI（`CreoPillGroup`）・Doc サイト（`/components/pill-group`）を同時実装。
