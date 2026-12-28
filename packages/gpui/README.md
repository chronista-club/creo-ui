# creo-ui-gpui

> **Agent クイック入口**: 全体地図・プラットフォーム横断対応表は [`docs/guide/00-agent-entry.md`](../../docs/guide/00-agent-entry.md)、設計正本は [`docs/design/04-gpui-native-layer.md`](../../docs/design/04-gpui-native-layer.md) を参照してください。

Creo Design System の純 Rust ネイティブ GUI コンポーネント層（バックエンド: [GPUI 0.3](https://gpui.rs)、`Apache-2.0`）。

WebView を使わず、macOS (**Metal + CoreText**) と Windows (**DirectX 11 + DirectWrite**) の双方で単一の W3C Design Tokens (DTCG) SSOT（12 テーマ・5-tier 論理 px トークン・70 種の共有 Phosphor アイコン）から一貫したネイティブ UI を描画します。

## 要件・不変条件

- **Rust**: `1.100.1`（edition `2024`、`#![forbid(unsafe_code)]`）
- **テーマ解決**: 描画時は常に **`cx.creo_theme_for_window(window)`** を使う（単一プロセス複数ウィンドウの個別テーマ対応）。ハードコード hex 色は禁止。
- **License**: `Apache-2.0`。`packages/gpui/deny.toml` により macOS / Windows 両ターゲットで GPL / AGPL / LGPL クレート混入ゼロを機械検証。

## 使い方（最小構成）

```toml
[dependencies]
creo-ui-gpui = { git = "https://github.com/chronista-club/creo-ui.git" }
gpui = { version = "0.3.0", default-features = false }
gpui_platform = { version = "0.3.0", default-features = false, features = ["font-kit", "runtime_shaders"] }
```

```rust
use creo_ui_gpui::{
    CreoAppThemeExt, CreoButton, CreoButtonVariant, CreoEdgeShell, CreoIcon, CreoIconName,
    CreoSurface, CreoThemeId, CreoWindowThemeExt,
};
use gpui::{App, prelude::*};
use gpui_platform::application;

fn main() {
    application().run(|cx: &mut App| {
        cx.init_creo_ui(); // 12 テーマ初期化 + OS Reduced Motion 同期 + 入力キーバインド登録
        cx.set_creo_theme_id(CreoThemeId::MintDark);
    });
}
```

## 提供モジュール・コンポーネント一覧

### 1. 空間骨格（Shells & Racks）
- **`CreoEdgeShell`** — 4 辺エッジ（`up_edge` / `down_edge` / `left_edge` / `right_edge`）＋中央ステージ
- **`CreoTitlebar`** / **`CreoTitlebarButton`** — macOS 信号機インセット・Always-On-Top・Mini Float HUD 対応タイトルバー
- **`shells::pane`** — 2D ペイン分割レイアウト（`PaneLayout` / `Solo` / 記法パーサ）
- **`CreoRack`** / **`RackFaceplate`** / **`InspectRack`** / **`ChannelRack`** / **`LaneRack`** — `1U Faceplate`（`[● Live]`・モノクロ `[⚙]`・`1U` 折畳み・バンク切替）と `ROTO-CONTROL` ⇄ `AKAI LPD8`（感圧パッド + padding 内角丸 `ValueBar`）双方向ラック

### 2. 基本プリミティブ
- **`CreoSurface`** (`Base / Subtle / Emphasis / Card`) / **`CreoScrollList`**
- **`CreoButton`** (`Primary / Secondary / Ghost / Danger` × `S / M / L`)
- **`CreoInput`**（日本語 IME UTF-16 変換・変換中 Enter 誤送信防止） / **`CreoTextarea`** / **`CreoSelectableText`**
- **`CreoSlider`** + **`CreoKnobBadge`**（`compact_strip`・原点マーカー・`Motorized`/`Pickup` 対応）
- **`CreoSwitch`** / **`CreoPillGroup`**（複数レール横断背景ピル滑走・選択ラベル展開・3 拍一時フォーカスカーソル） / **`CreoSegmented`** / **`CreoSelect`**（7 択以上自動ステッパー・狭幅 1 ライナー `.dropdown(open)` 対応）
- **`CreoPill`** / **`CreoAvatar`** / **`PresenceDot`** / **`CreoColorSwatch`**（`#hex` / `rgb()` / `oklch()`）
- **`CreoIcon`**（共有 Phosphor 70 種 `CreoIconName` — `Gear`, `Palette`, `Sliders`, `Devices` 等 + 任意 `Svg::data`）

### 3. Editor Mode & モーション
- **`CreoEditorHost`** / **`CreoInspectableExt::controls(...)`** / **`CreoControlReaderExt::control(&SPEC)`** — ルート要素 1 行でパラメータ登録・2px Pick 青枠・型安全読取り・アプリ同梱 KDL×Luau Deck 配信（`set_deck`）を完結（詳細は [`docs/guide/creo-inspector.md`](../../docs/guide/creo-inspector.md)）
- **`frame`** — `easing`・`spring`（Hooke / 解析遷移行列）・`spatial`（2.5D Depth-Deck・Reduced Motion バイパス）

## 検証コマンド

```bash
cd packages/gpui
cargo deny check licenses                  # Mac / Win 両 target のライセンス純度検査
cargo test --lib                           # 単体テスト（IME / 12 テーマ / 70 アイコン resvg / Rack / Controls）
cargo run --example lobby_spike            # 12 テーマ切替 + 実機デモウィンドウ
```
