# creo-ui (Rust)

creo-ui Design System tokens for Rust consumers.

単一の W3C Design Tokens (DTCG) から生成された `pub const` 定義 (色 / 余白 / typography / radius / shadow) を `creo_ui::tokens` モジュールとして、また 12 テーマ一式 (`mint-dark` / `sora-*` / `contrast-*` / `oldschool-*` / `tale-*` / `ichimi-*`) を `creo_ui::themes` (`CreoTheme` / `CreoThemeId` / `CreoThemeFamily`) として提供する。
純 Rust ネイティブデスクトップ GUI 向けの GPUI コンポーネント層は隣接の [`packages/gpui` (`creo-ui-gpui`)](../gpui/README.md) を参照。

## インストール

[crates.io (`creo-ui`)](https://crates.io/crates/creo-ui) に公開済み（現行 `0.15.0`）。ローカル開発時は path dependency または git dependency でも参照できる:

```toml
# Cargo.toml (crates.io)
[dependencies]
creo-ui = "0.15"

# Cargo.toml (git 参照の例)
[dependencies]
creo-ui = { git = "https://github.com/chronista-club/creo-ui.git" }

# Cargo.toml (path 参照の例)
[dependencies]
creo-ui = { path = "../creo-ui/packages/rust" }
```

## 使い方

```rust
use creo_ui::tokens;

fn main() {
    // Color は Rgb { r, g, b, a } 構造体 (u8、a は straight alpha。0.8.0 で追加 —
    // scrim 等の translucent token が alpha を保持して届く)
    let brand = tokens::COLOR_BRAND_PRIMARY;
    println!("brand primary = rgba({}, {}, {}, {})", brand.r, brand.g, brand.b, brand.a);

    let scrim = tokens::COLOR_SURFACE_SCRIM;
    assert_eq!(scrim.a, 102); // 40% scrim (旧版は alpha が落ちて不透明だった)

    // Dimension は f32 (論理 px — 下の「dimension token は論理 px」節を参照)
    let md = tokens::SPACING_M;
    assert_eq!(md, 16.0_f32);

    // Typography の family 等は &'static str
    let font = tokens::TYPOGRAPHY_FAMILY_SANS;
    println!("sans = {}", font);
}
```

### dimension token は「論理 px」— 生描画では `Scale` を掛ける

dimension 系 token (`SPACING_*` / `TYPOGRAPHY_*` / `RADIUS_*` 等) の f32 は **論理 px**
です。CSS px / SwiftUI pt と同じ土俵の値で、「同じ数字なら 3 platform で同じ見た目の
大きさになる」が既定の契約です。論理 → 物理の変換は platform ごとに担当が違います:

| platform | 変換の担当 |
|---|---|
| Web | browser (creo-ui は rem で emit、user のフォント設定にも追従) |
| SwiftUI | OS (pt をそのまま渡せばよい) |
| **Rust 生描画 (wgpu / glyphon 等)** | **consumer — `Scale` を掛ける** |

wgpu の surface は物理ピクセルなので、token 値を素で渡すと Retina (2x) で見た目が
半分になります。window の scale factor から `Scale` を作り、描画直前に通してください:

```rust
use creo_ui::{tokens, Scale};

// winit: window.scale_factor() / AppKit: NSView.backingScaleFactor
let scale = Scale::new(2.0);

let font_px = scale.px(tokens::TYPOGRAPHY_SIZE_M); // 16 論理 px → 32 物理 px
let pad_px  = scale.px(tokens::SPACING_M);         // 16 論理 px → 32 物理 px
```

文字だけでなく padding や配置座標など **layout 値も論理で組んで同じ `Scale` を通す**
のが崩れないコツです (文字だけ掛けると余白との釣り合いが壊れます)。glyphon は
`TextArea.scale` に factor を渡す経路もあります。`Scale` に `Default` が無いのは
意図的です — 「黙って 1.0」は掛け忘れ (= Retina で半分サイズ) をそのまま既定化
してしまうため、factor は常に明示します。

### 他ライブラリとの色連携

`Rgb` 構造体に `as_array()` (`[u8; 3]`、alpha は落ちる) / `as_rgba_array()` (`[u8; 4]`) が
生えているので他ライブラリの色型へそのまま渡せる:

```rust
use creo_ui::tokens::COLOR_BRAND_PRIMARY;

// 例: image crate
let pixel = image::Rgb(COLOR_BRAND_PRIMARY.as_array());
```

### KDL テーマパーサー (`features = ["kdl"]`)

既定では zero-dep を保つため opt-in feature になっている。`creo-inspector` 等で
Creo Theme Protocol v1 の `.kdl` をパースしたいときに有効化する:

```toml
creo-ui = { version = "0.12.0", features = ["kdl"] }
```

`ratatui` / `egui` アダプタ feature は未使用のため廃止済み（GUI 層は `creo-ui-gpui` を利用）。

## 提供するトークン

| Category | 命名 | 型 |
|----------|------|----|
| `color.*` | `COLOR_BRAND_PRIMARY`, `COLOR_SEMANTIC_ERROR` 等 | `Rgb { r, g, b, a }` (u8、straight alpha) |
| `spacing.*` | `SPACING_XS`, `SPACING_M` 等 (5 step) | `f32` (px) |
| `margin.*` | `MARGIN_XS`, `MARGIN_M` 等 (5 step) | `f32` (px) |
| `radius.*` | `RADIUS_NONE`, `RADIUS_XS` ... `RADIUS_FULL` (5 step + special) | `f32` |
| `typography.size.*` | `TYPOGRAPHY_SIZE_M` 等 (body text, 5 step) | `f32` (px) |
| `typography.display.*` | `TYPOGRAPHY_DISPLAY_M` 等 (heading, 5 step) | `f32` (px) |
| `layout.gap.*` | `LAYOUT_GAP_SIBLING` 等 (semantic between-ness) | `f32` (px) |
| `layout.target.*` | `LAYOUT_TARGET_TAP` (=44) / `FOCUS` / `HIT` (Apple HIG accessibility) | `f32` (px) |
| `typography.title.*` | `TYPOGRAPHY_TITLE_PAGE` 等 (role-based headings, hero/page/section/subsection/card) | `f32` (px) |
| `typography.body.*` | `TYPOGRAPHY_BODY_DEFAULT` 等 (role-based body, lead/default/emphasis/helper/caption) | `f32` (px) |
| `typography.weight.*` | `TYPOGRAPHY_WEIGHT_REGULAR` 等 | `f32` |
| `typography.family.*` / `shadow.*` | `TYPOGRAPHY_FAMILY_SANS`, `SHADOW_M` 等 | `&'static str` |

全定数は [packages/rust/src/generated/tokens.rs](./src/generated/tokens.rs) で確認できる (Style Dictionary が `bun run build:rust` で自動生成)。

## Build 要件

- **Rust edition 2024** (`rust-version = "1.100.1"`)
- `#![forbid(unsafe_code)]`
- `creo_ui::tokens` は `include!()` で外部 module に取り込まれる設計 (`src/lib.rs:21`)

## License

Apache-2.0 — [LICENSE](https://github.com/chronista-club/creo-ui/blob/main/LICENSE)
