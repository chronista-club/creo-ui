# creo-ui-gpui

Creo Design System の純 Rust ネイティブ GUI コンポーネント層（バックエンド: [GPUI 0.3](https://gpui.rs)、`Apache-2.0`）。

WebView を使わず、macOS (**Metal + CoreText**) と Windows (**DirectX 11 + DirectWrite**) の双方で単一の W3C Design Tokens (DTCG) SSOT（8 テーマ + 5-tier 論理 px トークン）から一貫したネイティブ UI を描画します。

## 要件・ライセンス境界

- **Rust**: `1.100.1`（edition `2024`、`#![forbid(unsafe_code)]`）
- **License**: `Apache-2.0`。`packages/gpui/deny.toml` により macOS / Windows 両ターゲットで GPL / AGPL / LGPL クレート混入ゼロを機械検証しています（`zed-industries/zed` の GPL 系クレートや `gpui-pre` fork 系は一切使用しません）。

## 使い方

アプリバイナリ側では `creo-ui-gpui`、`gpui`、`gpui_platform` を参照します（macOS で Xcode `MetalToolchain` を入れずに即ビルドする場合は `gpui_platform` に `runtime_shaders` を有効化してください）：

```toml
[dependencies]
creo-ui-gpui = { git = "https://github.com/chronista-club/creo-ui.git" }
gpui = { version = "0.3.0", default-features = false }
gpui_platform = { version = "0.3.0", default-features = false, features = ["font-kit", "runtime_shaders"] }
```

```rust
use creo_ui_gpui::{
    CreoAppThemeExt, CreoButton, CreoButtonVariant, CreoInput, CreoPill, CreoPillVariant,
    CreoSegmented, CreoSurface, CreoThemeId, PresenceDot, PresenceState, SurfaceElevation,
};
use gpui::{App, prelude::*};
use gpui_platform::application;

fn main() {
    application().run(|cx: &mut App| {
        // 8 テーマ初期化 (既定 mint-dark) + OS 視差効果設定同期 + CreoInput キーバインド登録
        cx.init_creo_ui();

        // 任意のタイミングで 8 テーマを切替可能 (例: oldschool-dark)
        cx.set_creo_theme_id(CreoThemeId::OldschoolDark);
    });
}
```

## Phase 1 同梱プリミティブ（8 種）

- **`CreoSurface`** — `Base / Subtle / Emphasis / Card` 面階層 + 5-tier padding
- **`CreoButton`** — `Primary / Secondary / Ghost / Danger` × `S / M / L`（Apple HIG 44px tap target・AccessKit `Role::Button`・focus ring）
- **`CreoInput`** — 日本語 IME（macOS `NSTextInputClient` / Windows `IMM32`）対応単一行入力。UTF-8 ↔ UTF-16 オフセット変換・ブランド色変換下線・**変換中 `Enter` 誤送信防止ガード**内蔵
- **`CreoPill`** — `Neutral / Brand / Success / Warning / Error / Info` × `Pill / Square`
- **`PresenceDot`** — `Online / Grace / Reconnecting / Offline`（`Reconnecting` パルスは `App::reduce_motion` 自動追従）
- **`CreoSegmented`** — 2〜4 択の排他状態セレクタ（`Role::RadioGroup` / `Role::RadioButton`、`cx.listener` 直結の `on_select`）
- **`CreoScrollList`** — `ScrollHandle` 追従・5-tier gap・空状態プレースホルダ付き縦スクロールリスト
- **`CreoAvatar`** — ハンドル / 日本語表示名からのイニシャル自動導出 + `PresenceState` 状態リング

## 検証コマンド

```bash
cd packages/gpui
cargo deny check licenses                  # Mac / Win 両 target のライセンス純度検査
cargo test                                 # 単体テスト (UTF-16 日本語 IME / 8 テーマ / 各計算ロジック)
cargo run --example lobby_spike            # 8 テーマ切替 + 全 8 プリミティブ実機デモウィンドウ
```
