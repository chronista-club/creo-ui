# creo-ui-inspector (`creo-inspector`)

> **Agent クイック入口**: 全体地図は [`docs/guide/00-agent-entry.md`](../../docs/guide/00-agent-entry.md)、最新の Editor Mode / 埋め込み・物理機材ガイドは [`docs/guide/creo-inspector.md`](../../docs/guide/creo-inspector.md)、設計正本は [`docs/design/05-creo-inspector.md`](../../docs/design/05-creo-inspector.md) を参照してください。

`creo-ui-gpui` で構築された **埋め込み共通 Inspector ペイン（`InspectorPane`）** および **単体ネイティブ Inspector アプリ（`InspectorView` / `creo-inspector`）** クレートです（`#![forbid(unsafe_code)]`・Rust `1.100.1`）。

## 主な機能

- **最上部 ROOT 固定 `CreoRack` (`InspectRack`)**: `ROTO-CONTROL` ⇄ `AKAI LPD8`（ROTO 不在時は LPD8 自動選択）を最上部に固定し、`[● Live]`（One-Tap Live Sync + `GearBridge` 全経路自動起動）・モノクロ `[⚙]` インライン設定パネル（VP Hub / LNX 1 ライナー選択 / Deck KDL 書き出し）・`1U` 折畳みを統合。
- **KDL × サンドボックス Luau Deck (`deck.rs`)**: `~/.config/creo/decks/<app>.kdl`（無停止ホットリロード）＞ App 同梱 Deck ＞ 自動構成の 3 段階解決。複数ページ Deck 時は下部タブを厳密に **1 タブ = 1 バンク**（Deck ページのみ）とし、物理 ROTO 4 バンクと双方向 1:1:1 同期（`Theme` は右端 `CreoIconName::Palette` ボタンへ配置）。
- **Review 2 層送信先ピッカー (`ReviewTargetCandidate` / `set_review_targets`)**: `(<group>) <short_label>` 表記＋稼働中 Repo グループ／折りたたみ `待機中 (N)` の 2 層スクロールピッカー。既定は `focused == true` に自動追従し、手動送信後は自動復帰して誤爆を防止。
- **0 Idle CPU & Window 単位テーマ**: ホスト Window の `CreoTheme` へ常時追従し、操作・イベント時のみ再描画。

## 埋め込み最小例（`InspectorPane`）

```rust
use creo_ui_inspector::{InspectorPane, InspectorPaneConfig, ReviewTargetCandidate};

let mut pane = InspectorPane::new(
    hub,
    InspectorPaneConfig {
        show_embedded_header: false,
        default_review_lane: Some("agent@vantage-point".into()),
        ..Default::default()
    },
    window,
    cx,
);
pane.set_bundled_deck("vp-app", DECK_KDL, Some(DECK_LUAU.into()), cx);
pane.set_review_targets(candidates, cx);
```

## 起動・検証コマンド

```bash
cd packages/inspector
cargo test --lib --no-default-features     # midi-io 無効ビルド検証
cargo test --lib                           # 全単体テスト（Bank / Deck / Luau / ThemeDesigner / GearBridge）
cargo run --release                        # 単体ウィンドウ起動
```
