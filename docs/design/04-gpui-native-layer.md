# 04. GPUI ネイティブ GUI コンポーネント層 (`creo-ui-gpui`)

> **Status**: Active（Status log 参照）
> **Related**: [Theme System](theme-system.md)、[Support Tiers](support-tiers.md)、[Editor Link](editor-link.md)
> **対象**: `transforms/config.rust.ts`, `packages/rust/src/{lib.rs,generated/themes.rs}`, `packages/gpui/**`

## 目的

WebView を介さない純 Rust ネイティブデスクトップアプリ（初回消費者: `chronista-hub` の Unison QUIC ロビー、続く消費者: Windows メインの GFP）向けに、crates.io 公開の **`gpui 0.3`（Apache-2.0、単体リポジトリ `zed-industries/gpui`）** をバックエンドとした Creo Design System コンポーネント層 **`creo-ui-gpui`** を提供する。

同時に、既存の `packages/rust`（`creo-ui` クレート）に Swift `Themes.swift` と完全対称な **8 テーマ生成（`CreoTheme` / `CreoThemeId` / `CreoThemeFamily`、`oldschool-dark` 含む）** を追加し、手書き色定数を一切増やさず W3C DTCG SSOT から全プラットフォームへ 8 テーマを供給する。

## アーキテクチャ（2 クレート分離）

```mermaid
flowchart TD
    DTCG["tokens/**/*.json (W3C DTCG SSOT)"] --> SD["Style Dictionary v4 (transforms/config.rust.ts)"]
    SD --> TOK["packages/rust/src/generated/tokens.rs (mint-dark flat 定数)"]
    SD --> THM["packages/rust/src/generated/themes.rs (8 theme CreoTheme + CreoThemeId + CreoThemeFamily)"]
    TOK --> RUST["packages/rust (creo-ui crate: zero-dep, #![forbid(unsafe_code)], rust-version 1.100.1)"]
    THM --> RUST
    RUST --> GPUI["packages/gpui (creo-ui-gpui crate: gpui 0.3.0, #![forbid(unsafe_code)], Apache-2.0, rust-version 1.100.1)"]
    GPUI --> APP["Consumer Desktop App (chronista-hub / GFP + gpui_platform Metal / DirectX 11)"]
```

### 責務の境界

1. **`packages/rust` (`creo-ui`)**:
   - zero-dependency・`#![forbid(unsafe_code)]`・`rust-version = "1.100.1"`。
   - TUI（`ratatui`）や軽量 immediate-mode（`egui`）消費者を GPUI の依存ツリー（約 570 クレート）から隔離する。
2. **`packages/gpui` (`creo-ui-gpui`)**:
   - 公式 `gpui = { version = "0.3.0", default-features = false }` 直上の薄いネイティブプリミティブ層（`#![forbid(unsafe_code)]`、`rust-version = "1.100.1"`）。
   - OS ウィンドウ起動ランナーである `gpui_platform` はアプリバイナリ（または `dev-dependencies` の examples）側のみが依存し、コンポーネント層自体は OS ランナーから疎結合に保つ。

## データモデルと主要設計

### 1. DTCG SSOT ブリッジと論理 px 契約 (`theme.rs`)

- **色変換**: `creo_ui::tokens::Rgb`（8-bit straight alpha）→ `gpui::Rgba` / `gpui::Hsla`（scrim 40%/50% や focus halo 18% の alpha を無損失保持）。
- **寸法変換**: 生 `wgpu` 描画では `creo_ui::Scale` で物理 px へ変換する必要があったが、**`gpui::Pixels` (`gpui::px(f32)`) は CSS `px` / SwiftUI `pt` と同じ論理 px**（GPUI がラスタライズ時に `window.scale_factor()` 倍する）であるため、`logical_px(tokens::SPACING_M)` で 1:1 直結する。
- **テーマ & グローバルフォント注入**: `CreoThemeGlobal`（GPUI `Global`）にアクティブな `CreoThemeId`・`CreoTheme`・Window 単位のテーマオーバーライド `window_themes: HashMap<WindowId, WindowThemeOverride>`・`reduced_motion_override: Option<bool>`・`ui_font_family: Option<SharedString>`・`mono_font_family: Option<SharedString>` を保持。全プリミティブ・シェルは `cx.creo_theme_for_window(window)` で Window 個別テーマを優先解決（未設定時は `App` 既定テーマへフォールバック）し、`init_creo_theme()` で `on_window_closed` の自動クリーンアップを登録することで、単一プロセス複数ウィンドウの別テーマ同時描画（`mem_1Ci5EnpX4dgzpSAiLJeLo2`）とリーク防止を両立する。`CreoWindowThemeExt`（`window.creo_theme(cx)` / `window.set_creo_theme_id(id, cx)` 等）も提供する。`set_creo_font_families` は空白指定を `None` に正規化し、変更時のみ `refresh_windows()` を発火する（冪等呼び出しガード）。`resolve_creo_mono_font` は OS 標準等幅 + CJK / Symbol / Emoji の `FontFallbacks` を付与し、`CreoEdgeShell` および全プリミティブへ一貫反映する。`cx.init_creo_ui()` 1 行でテーマ初期化・OS 視差効果同期・`CreoInput` / `CreoSelectableText` / `CreoTextarea` キーバインド登録が完了する。

### 2. OS 視差効果（Reduced Motion）と AccessKit (`theme.rs`, 各 primitive)

- `gpui 0.3.0` は `App::reduce_motion()` を内蔵し、`AnimationExt::with_animation` 等を自動で単一静止フレームに固定するが、`gpui_platform_* 0.3.0` 自体は起動時に OS 設定を読んでいない。
- `creo-ui-gpui` の `system_prefers_reduced_motion()` が **`unsafe` コードゼロ（`#![forbid(unsafe_code)]` 維持）** で両 OS の設定を取得し `cx.set_reduce_motion(...)` に同期する：
  - **macOS**: `objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()`
  - **Windows**: `!windows::UI::ViewManagement::UISettings::new()?.AnimationsEnabled()?`（Win32 `SPI_GETCLIENTAREAANIMATION` と連動する WinRT 標準 API）
- インタラクティブ部品は AccessKit 0.24 の `Role`（`Button`, `RadioGroup`, `RadioButton`, `List`, `Image`, `Status`）と `aria_label` / `aria_toggled` / `tab_stop` を標準付与する。

### 3. 日本語 IME 対応 (`primitives/input.rs`)

- GPUI の `EntityInputHandler`（macOS `NSTextInputClient` / Windows Win32 `IMM32` ブリッジ）を実装。
- `Simplicity` 原則に従い、ウィンドウ非依存の純粋状態機械 `InputBuffer`（data + calculations）と GPUI `Entity` / `Element` 描画接着層 `CreoInput`（actions）に分離：
  - UTF-8 ↔ UTF-16 双方向オフセット変換（サロゲートペア絵文字・ZWJ 結合文字対応）
  - 未確定文字列 `marked_range` への `theme.brand_primary` 下線描画と IME 候補窓座標 `bounds_for_range` 応答
  - **日本語変換中の `Enter` 誤送信防止ガード（`InputBuffer::can_submit()`）**: `marked_range.is_some()` の間は `Submit` アクションを発火させず、IME 確定完了後の `Enter` のみ `on_submit` を呼ぶ。

### 4. プリミティブ一覧（16 種）

| プリミティブ | 対応 Web / Swift 部品 | 主な用途・特徴 |
|---|---|---|
| `CreoSurface` | `.creo-card` / surface tokens | `Base / Subtle / Emphasis / Card` 面階層と 5-tier padding |
| `CreoButton` | `CUButton` / `CreoButton` | `Primary / Secondary / Ghost / Danger` × `S / M / L`、HIG 44px tap target |
| `CreoInput` | `.creo-input` / `CreoTextField` | 単一行テキスト入力・日本語 IME・変換中 Enter 誤送信防止 |
| `CreoPill` | `.creo-badge` / `CreoBadge` | `Neutral / Brand / Success / Warning / Error / Info` × `Pill / Square` |
| `CreoPillGroup` | `CUPillGroup` / `CUPillGroup` | 複数レール横断背景ピル滑走（280ms + 42% インク反転）・選択ラベル展開・`RHYTHM_TEMPO_BPM` 連動 3 拍一時フォーカスカーソル枠（[`pill-group.md`](pill-group.md)） |
| `CreoSegmented` | `.creo-segmented` | 2〜4 択の状態切替（ロビーの扉 `消灯 / 自分のみ / 指定公開 / 全体公開` 等） |
| `CreoScrollList` | scrollable list | `ScrollHandle` 追従・5-tier gap・空状態テキスト付きスクロールリスト |
| `CreoAvatar` | `.creo-avatar` / `CreoAvatar` | ハンドル/日本語名からのイニシャル自動導出＋`PresenceState` 状態リング |
| `PresenceDot` | status indicator | `Online / Grace / Reconnecting / Offline`（`Reconnecting` は reduced-motion 対応パルス） |
| `CreoSlider` + `CreoKnobBadge` | range slider + MIDI badge | 連続・step 丸め数値調整、サブピクセル連続ストリップ表示（`compact_strip` + `initial_value` 原点マーカー＆図と地コントラスト + `ground_key`）、矢印キー（Shift 10 倍）・リセット `↺`・物理ノブ `1..=8` 番号バッジ（待機＝控えめ枠／捕捉中＝ブランド点灯） |
| `CreoSwitch` | `.creo-switch` / `CreoSwitch` | `S / M` ピル型トグルスイッチ（`Role::Switch`、Space / Enter キー対応） |
| `CreoSelect` | `.creo-select` | 任意個数の選択肢チップ（7 択以上は `◀ (i/N) ▶` コンパクトステッパーへ自動切替、`.dropdown(open)` 指定時は狭幅 Peek で非選択項目をドロップダウン内へ隠す 1 ライナー `[選択値 ▾]` モード、ROTO ロータリー段数バッジ対応） |
| `CreoColorSwatch` | color swatch | CSS `#hex`・`rgb()`・`oklch()` を純 Rust で sRGB プレビュー変換するカラースウォッチ |
| `CreoIcon` | `@chronista-club/creo-ui-icons` / `Image(systemName:)` | 公式 Phosphor Icons (`@phosphor-icons/core`, MIT) 256×256 SVG 69 種 (`fill="#000000"`) + 任意バイト列 `Svg::data` ベクタ描画・`Xs..Xl`/`Custom`・`CreoTheme` 着色 |
| `CreoSelectableText` | `.creo-text` (selectable) | 読み取り専用複数行折り返しテキスト・ドラッグ範囲選択・ダブルクリック単語選択・ストリーミング追記時選択維持・`Cmd+C` コピー |
| `CreoTextarea` | `.creo-textarea` | 複数行折り返し入力・日本語 IME・確定単位 Undo/Redo（上限 100 件）・`EnterSubmits` / `NewlineOnEnter` 切替・縦自動スクロール |

### 5. GPUI Editor Link Surface クライアント (`CreoEditorHost` / `editor_host.rs`)

- **責務分離**: ウィンドウ非依存の純粋状態機械 `EditorHostCore`（フィールド登録・数値クランプ／`step` スナップ・型検証・`readonly-text` 保護・`reset`・`select_node`・`oklch()`/`#hex` 色解決）と、GPUI `Entity` 接着層 `CreoEditorHost`（+ `CreoEditorHostGlobal` / `CreoAppEditorExt`）および 2px 選択枠ヘルパー `apply_editor_outline` に分離する。
- **ゼロ Tokio・TLS 依存の軽量 WS ワーカー**: `std::thread` + `std::net::TcpStream` + `tungstenite`（`default-features = false, features = ["handshake"]`）で実装し、`cargo deny check licenses`（Mac/Win 8 ライセンス境界）を維持する。
- **ループバック限定 & macOS Dual-Stack 接続**: `ws://127.0.0.1` / `ws://localhost` / `ws://[::1]` のみ許可し、非ループバックホストを拒否する。`localhost` / `127.0.0.1` は `[::1]:<port>` → `127.0.0.1:<port>` の順（400ms タイムアウト）で試行し、IPv6 / IPv4 どちらで待ち受ける `vp-daemon` / `creo-inspector` にも確実に接続する。
- **ゼロ遅延イベント駆動**: `async-channel` 経由で WS 受信イベントを `CreoEditorHost` の `cx.spawn(async move |this_weak, cx| { while let Ok(ev) = rx.recv().await { ... } })` へ直接配送し、ポーリングタイマー無しで `on_change` 発火と `cx.notify()` / `cx.refresh_windows()` を行う。`Drop` 時は `WsControl::Shutdown` により再接続待機中も即座にスレッドを終了する。
- **Physical Control Shape 契約 & 1 行 View Mixin (`controls.rs`, `mem_1Ci5qip7DjFcXFq2uomTGr`)**:
  - View 側から宣言する物理操作プリミティブを 3 種（`Knob` 連続/双極 `center_detent`/段付き `steps`、`Fader` ストローク、`Button` `Toggle`/`Trigger`）＋ 2 表示属性（`MiniLcd` ASCII 12 文字 SSOT `derive_mini_lcd_label` + `format_mini_lcd_value`、`ControlColor` `Rgb` / セマンティック色 + X-Touch 8 色 / 単色 LED 量子化）に限定。
  - `CreoInspectableExt::controls(node_id, label, &[ControlDef], window, cx)`（別名 `.inspectable(...)`）をコンポーネントのルート要素に 1 行差し込むだけで、(1) `CreoEditorHost` への冪等・差分登録（`window.defer` 経由で re-entrant 借用ゼロ、ネストツリー再帰更新・共有 Global フィールド保護付き）、(2) `Live + Pick` 時の 2px 青枠ハイライトとクリック `SelectNode` 自動配線（`apply_editor_outline_styled` 共有）、(3) `CreoControlReaderExt::control(&SPEC)` による型安全・clamp 済み現在値読み取りを完結させる。
  - アプリ同梱の KDL Deck（＋任意の Luau 紐付けスクリプト）を `CreoEditorHost::set_deck(kdl, luau, cx)`（Web 版は `installLink(host, { deck: { kdl, luau } })`）で `SurfaceOutbound::Deck` として配信でき、`creo-ui-inspector` 側でローカル `~/.config/creo/decks/<app>.kdl` が未配置のときの初期卓としてそのまま機能する。

### 6. 大枠 Shell 骨格 (`shells`: `CreoEdgeShell` & `CreoTitlebar`)

- **Principal Layout 5-region Edge Ring (`CreoEdgeShell` + `Region` / `EdgeRegion` / `CornerRegion`)**: Web 版 `packages/core/src/shells/`（`CUEdgeShell.tsx`, `regions.ts`）と対になる 5 領域コンテナ（`up_edge` / `left_edge` / `center` / `right_edge` / `down_edge`）。未指定の edge は要素自体を生成せず 0px に畳まれ、中段行は `min_w_0`・`min_h_0`・`overflow_hidden` で内部スクロール領域の吹き出しを防止する。
- **統合デスクトップタイトルバー (`CreoTitlebar` / `CreoTitlebarButton` / `creo_titlebar_options`)**:
  - **macOS**: `creo_titlebar_options(title)` が `appears_transparent: true`（`FullSizeContentView`）と `traffic_light_position: Some(point(px(12.0), px(10.0)))` を返し、`gpui_platform_macos` の `container_height = 14px + 2 * 10px = 34px`（`CREO_TITLEBAR_HEIGHT_PX`）で信号機ボタンを垂直中央に揃える。通常ウィンドウ時は左インセット `76px` を自動確保し、フルスクリーン時は `12px` へ自動で詰める（`titlebar_left_inset_px`）。
  - **Windows / Linux**: `appears_transparent: false, traffic_light_position: None` で OS ネイティブの右上 `— □ ✕` キャプションバーを維持しつつ、下段に左右 `12px` インセットの統合トップバーを描画する。
  - **ドラッグ領域とボタンクリック分離**: バー全体に `WindowControlArea::Drag` を付与しつつ、`CreoTitlebarButton`（`26×26px`, 角丸 `6px`, `active: bool` ブランド強調）側で `.occlude()`（`HitboxBehavior::BlockMouse`）および左 `on_mouse_down` 伝播抑止を行い、ボタンクリックがウィンドウドラッグ判定に吸われない構造を保証する。
- **並列分割ペイン (`shells::pane`: `PaneLayout` / `CreoPane` / `CreoPaneContainer`)**:
  - `@creo-ui/layout` の `"s1 | s2/s3"` トポロジ表記と `attention: BTreeMap<String, f32>` 重みモデルを `serde::{Serialize, Deserialize}` 対応の Rust API（`PaneStructure` / `PaneColumn` / `PaneLayout`）として吸収。列幅は列内最大値・行高は列内合計正規化で解決し、`adjust_column_pair` / `adjust_row_pair` は直交軸の比率を不変に保つ。
  - `CreoPane` は単一表示時は静かな地（Ground）に溶け込み、複数並列表示時のみ `brand_primary` 枠＋2px 上部アクセントでフォーカスを視認可能にする。`CreoPaneContainer` は `flex_basis(0)` + `flex_grow` でスプリッタ幅を含めオーバーフローせず配置し、ドラッグ開始とダブルクリック均等化を分離して通知する。

### 7. 空間モーション & 物理スプリング (`frame`: `easing` / `spring` / `spatial`)

- **Easing カーブ群 (`frame::easing`)**: `ease_linear`, `ease_out_quad`, `ease_in_out_quad`, `ease_out_cubic`, `ease_in_out_cubic`, `ease_out_quart`, `ease_out_expo` および safeguarded Newton-Raphson + 二分法フォールバック内蔵の `CubicBezier`（`CREO_SPATIAL` `(0.2, 0.8, 0.2, 1.0)` / `STANDARD` / `DECELERATE` / `ACCELERATE` / `IN_OUT`）。`NaN`・範囲外入力でもパニックせず `[0.0, 1.0]` 端点一致を保証する。
- **物理スプリング (`frame::spring`)**: Hooke の法則に基づく `SpringConfig`（`SNAPPY` / `GENTLE` / `BOUNCY` / `CRITICALLY_DAMPED`）に、`gpui::Animation::with_easing` 直結の `settling_duration()`（`80ms..=1200ms`）・`eval_normalized(t)`・`to_animation()`・`lerp_clamped01` と、リアルタイム目標値変更に無条件安定な解析状態遷移行列 `exp(A * dt)` で追従する `SpringState::step` の両モードを備える（`gpui::SpringConfig` との `From` 相互変換にも対応）。
- **2.5D Depth-Deck & Edge Peek (`frame::spatial`)**: 文字を滲ませない非リフロー `position: relative` オフセット + 不透明度補間（`DeckDirection` / `deck_direction` / `CreoSpatialExt` / `CreoMotionExt` / `CreoMotionTokens`）。`cx.creo_reduced_motion()` が `true` の場合は `with_animation` を完全にバイパスして最終状態の要素を即座に返す。

### 8. `CreoRack` — Peek 縦横マウント機材ラック基盤 (`rack.rs`, `mem_1Ci6sRf7Vx9ZK1wmCiFmwk` / `mem_1Ci6sZzM7RkmacKCTiUMgM`)

- **空間容器 `CreoRack` と共通 `1U Faceplate` (`RackFaceplate`, `CREO_RACK_1U_HEIGHT_PX = 28px`)**:
  - 左右の縦 Peek（`RackOrientation::Vertical` = 1-Bay 縦積み）にも下・ワイド Peek（`RackOrientation::Horizontal` = Multi-Bay 横並び）にもマウントできる共通ラック筐体。
  - 各ラックユニット上端の `1U Faceplate` は機材名・ホスト注入ドメインタグ（`role_label`: VP では `"INSPECT"` / `"LANE"`、音楽アプリでは `"TRACK"` 等）・Bank 切替・`RackLinkState`（または対話型 `[● Live / ○ Standby]` One-Tap Live Sync トグル `live_toggle`）・単色 Phosphor `⚙` 設定トグル（`settings_open` / `on_toggle_settings`、開いた時だけラック内側に `settings_panel` を展開）・`1U Folded` 折畳みトグル（折畳み時も 8 スロットの稼働 LED ドットが点灯）を備える。実機 LNX 接続時はモーター・LED・パッドが双方向同期し、USB 未接続時も画面上でそのままマウス操作可能な仮想コントローラとして動作する。
- **系統 ① `InspectRack`（別名 `TuneRack` — 即座の微調整：`ROTO Rack` ⇄ `LPD8 Rack` 同型 8 スロット投影 & 感圧 Touch パッド UI）**:
  - `8 × [Knob + RGB Button/Pad + 12文字 Mini LCD + Accent Color + pad_touch/touch_active + value_bar_linked + highlighted]`（`InspectSlotSpec`）の単一データモデルを共有し、据え置き **ROTO-CONTROL**（`InspectRackVariant::Roto`：各スロットを `[上: 連続 min/max 値 `norm` 連動アクセントバー（中央デテント時は中央 50% 起点のバイポーラバー `ValueBarPaintElement`）＋12文字名＋現在値の Mini OLED LCD] ＋ [中: ロータリーノブ] ＋ [下: 動作明示 `RESET`/`ON`/`OFF`/`TRIG`/`NEXT` RGB プッシュボタン]` の一体カプセル GUI グループとして `2×4` または `1×8` で描画）と、モバイル **AKAI LPD8 mk2**（`InspectRackVariant::Lpd8`：`[左: 2×4 感圧フル RGB パッド（動作ラベル＆押下時 `%` 読み出し）] ＋ [右: 2×4 Q-Link ノブ（上端連続値連動バー `ValueBarPaintElement` 付き）＋外付け液晶 HUD]`）を 1 クリックで相互切替できる。
  - `InspectRack::on_slot_hover(&(slot, hovered))` および `InspectSlotSpec::highlighted(bool)` により、物理・画面スロットと下段コントロール行の双方向因果ハイライトをアプリ横断の共通表現型として提供する。
  - `LPD8 Rack` の `2×4` RGB パッドは Touch 値（`pad_touch: 0.0..=1.0`, `touch_active: bool`）を考慮した連続感圧 UI（下から立ち上がる圧力ゲージ `PadPressurePaintElement`・枠線/発光強度スケール・`P1..P8` 横の等幅 `%` 読み出し）を備え、`InspectRack::on_slot_touch`（マウス押下＆上下ドラッグで連続圧力変調・リリース時に `0.0` 通知、`on_slot_button` と共存）で仮想タッチ操作と実機 Velocity / Aftertouch を双方向同期できる（`mem_1Ci71XBszkapFcQQoVs8Ah`）。
- **系統 ② `ChannelRack`（別名 `LaneRack` / `TrackRack` — 8ch コントロール：`nanoKONTROL2`）**:
  - `[左: Transport クラスタ（LANE/TRACK ◀ ▶、SESSION/MARKER CYC・SET・◀ ▶、◀◀ ▶▶ ■ ▶ ●）] ＋ [右: 8ch ストリップ（#1..#8 見出し＋ノブ＋S/M/R 色付き LED ボタン＋縦フェーダー）]` を提供し、`ChannelRackLabels::vp_lane()`（VP `#1..#8` Lane & Session Control）と `ChannelRackLabels::audio_track()`（音楽アプリの 8ch Track Control）をラベル注入で切り替えられる。

## ライセンス境界と機械検査 (`packages/gpui/deny.toml`)

- `zed-industries/zed` モノレポ内の GPL-3.0 / AGPL-3.0 クレートは一切参照せず、crates.io の `gpui 0.3.0`（Apache-2.0）のみを使用する。
- `packages/gpui/deny.toml` にて `aarch64-apple-darwin`（Metal）と `x86_64-pc-windows-msvc`（DirectX 11）の両ターゲットの依存グラフを検査し、寛容ライセンス 8 種（`Apache-2.0`, `MIT`, `0BSD`, `BSD-2-Clause`, `BSD-3-Clause`, `Unicode-3.0`, `Zlib`, `BSL-1.0`）以外が 1 つでも混入したら `cargo deny check licenses` で即失敗させる。

## やってはいけない

- **`gpui-component` 等の `gpui-pre` fork 依存クレートを混ぜる**: `gpui-component 0.13` は公式 `gpui 0.3` ではなく独自 fork `gpui-pre` に依存しており、GPUI 本体クレートが二重化・型非互換を起こす。公式 `gpui` 直上で組む。
- **`zed-industries/zed` リポジトリへ git 依存を向ける**: GPL-3.0 / AGPL-3.0 クレート混入事故を防ぐため、必ず crates.io リリース版（または `zed-industries/gpui` Apache-2.0 単体リポジトリ）のみを使い `cargo deny check licenses` を通す。
- **`creo_ui::tokens` の寸法値に `creo_ui::Scale` を掛けてから `gpui::px()` に渡す**: `gpui::Pixels` は既に論理 px なので Retina 2x / Windows 150% DPI で二重拡大になる。`logical_px(tokens::SPACING_M)` をそのまま渡す。
- **`CreoInput` 以外で生のキーイベント `Enter` を直接フックしてフォーム送信する**: 日本語 IME の漢字変換確定 `Enter` で誤送信が起きる。必ず `CreoInput::on_submit`（または `input.is_composing()` ガード）を通す。
- **手書きの 16 進カラー定数（`rgb(0x...)`）をプリミティブ内に書く**: 色はすべて `cx.creo_theme_for_window(window)`（`CreoTheme` 8 プリセット + Window 単位上書き）または `creo_ui::tokens::*` から導出する。
- **Xcode `MetalToolchain` 未導入の macOS 環境で `runtime_shaders` 無しの `gpui_platform` をビルドする**: 開発環境・example では `gpui_platform` に `features = ["font-kit", "runtime_shaders"]` を付けると `xcrun metal` 無しでビルド・実行できる。

## Status log

- 2026-12-10: `chronista-hub` ロビー（Unison QUIC `LobbyEngine` / `LobbySnapshot`）を初回消費者として Phase 1 GO。`transforms/config.rust.ts` による Rust 8 テーマ生成（`themes.rs`）と `packages/gpui`（`creo-ui-gpui` 0.1.0、8 プリミティブ・日本語 IME・OS 視差効果同期・Mac/Win `cargo-deny` 検査）を実装。
- 2026-12-10: 単体ネイティブ Inspector `creo-inspector`（`mem_1ChsNosTLfPnoePjUn4KnC` PR 2）向けに、`CreoSlider`（`SliderSpec` + `CreoKnobBadge` `1..=8` 物理ノブ番号バッジ）・`CreoSwitch`・`CreoSelect`・`CreoColorSwatch`（`oklch()` 純 Rust プレビュー変換対応）の 4 プリミティブを追加（計 12 種）。
- 2026-12-10: `mem_1ChsrL7vTo7pbEJCWeys2D`（PR 1/2）として、汎用テキスト・アイコンプリミティブ `CreoIcon`（`CreoIconName` 30 種 + `CreoIconSize`）・`CreoSelectableText`（`SelectableBuffer`）・`CreoTextarea`（`TextareaBuffer` + `TextareaSubmitMode`）の 3 プリミティブを追加（計 15 種）。
- 2026-12-10: `mem_1ChsrL7vTo7pbEJCWeys2D`（PR 2/2）として、GPUI ネイティブアプリ向け Editor Link `role: "surface"` クライアント `CreoEditorHost`（`EditorHostCore` + dual-stack `tungstenite` WS + `async-channel` ゼロ遅延イベント駆動 + `apply_editor_outline`）を追加。
- 2026-12-11: `mem_1Chu5zPknJXaEB33kyTURS` として、`CreoIcon` の全埋め込みパスを公式 Phosphor Icons（`@phosphor-icons/core` 256×256 `regular/`・`fill/`、MIT License、`fill="#000000"` 単色マスク正規化）へ刷新し、カタログを 30 種 → 69 種（Lrail 5 役・Sidebar・Actions・Devices `Faders`/`PlugsConnected`/`Devices`/`Usb`/`PianoKeys`・Rrail・Chat 汎用）へ拡充（`resvg` 0.49 実ラスタライズ検査付き）。
- 2026-12-11: `mem_1ChuBBU2A6R2bTqVVDvaYZ` として、`packages/gpui/src/shells/` を新設し、Web 版 `CUEdgeShell` と対になる 5-region Edge Ring コンテナ `CreoEdgeShell`（`Region` / `EdgeRegion` / `CornerRegion`）および統合タイトルバー `CreoTitlebar`・`CreoTitlebarButton`・`creo_titlebar_options`・`titlebar_left_inset_px` を追加。
- 2026-12-11: `mem_1ChuBaQK4WtBBNT1epetgL` として、`packages/gpui/src/frame/`（`easing.rs` / `spring.rs` / `spatial.rs`）を新設し、`CubicBezier`（`CREO_SPATIAL` 等）・解析物理スプリング `SpringConfig` / `SpringState`・2.5D Depth-Deck / Edge Peek トランジション `CreoSpatialExt`（`CreoMotionExt`）および `CreoAppThemeExt::creo_reduced_motion` を追加。
- 2026-12-11: `mem_1ChuXxt9ZW244V8DZVzzRb` として、`CreoThemeGlobal` / `CreoAppThemeExt` にグローバル UI・等幅フォント設定 API（`creo_ui_font_family`, `creo_mono_font_family`, `set_creo_font_families`, `resolve_creo_mono_font` + OS 別 CJK/Symbol/Emoji `FontFallbacks`、空白正規化・冪等ガード付き）を追加し、`CreoSelectableText::with_font_family` を含む全プリミティブ・`CreoEdgeShell` へ一貫反映。
- 2026-12-12: `mem_1ChwNCrP8fQJnFizoBuLa1` として、`CreoSlider` に高密度調整卓向け 64 セグメント隙間ゼロ連続ストリップモード `compact_strip(true)` および初期値基準線マーカー `initial_value(Option<f64>)`（「図と地」コントラスト着色）を追加。
- 2026-12-12: `mem_1ChwU1L9qyogckqqqbd2K4` として、`CreoSlider`（`compact_strip` をサブピクセル連続座標・`PaintQuad` 描画へ刷新）・`CreoSelect`・`CreoSwitch` に物理機材トラック LCD と 1:1 対応する地（Ground）キー表示スロット `ground_key` / `ground_accent` を追加し、`EditorFieldSpec` に `.short()` / `.accent()` を追加。
- 2026-12-13: `mem_1Chxyw3DVYC56SoWZCy1Uw` として、`packages/gpui/src/shells/pane.rs` を新設し、`@creo-ui/layout` の `"s1 | s2/s3"` 表記と `attention` 重みモデルを継承した `PaneLayout` / `PaneStructure` / `PaneColumn` および `CreoPane` / `CreoPaneContainer` / `PaneSplitter` を追加。
- 2026-12-17: `mem_1Ci5qip7DjFcXFq2uomTGr` / `mem_1Ci5EnpX4dgzpSAiLJeLo2` / `mem_1Ci5ujLH9DS5B1FLSvhXzf`（Route B Step 1 + KDL×Luau Deck）として、`CreoThemeGlobal` / `CreoAppThemeExt` / `CreoWindowThemeExt` に Window 単位の独立 `CreoTheme` 解決（全プリミティブ・シェル適用・`on_window_closed` 冪等回収）を追加し、`packages/gpui/src/controls.rs` に Physical Control Shape 契約（`Knob`/`Fader`/`Button` + `MiniLcd` SSOT + `ControlColor` 量子化）と 1 行 View Mixin（`.controls(...)` / `cx.control(&SPEC)`）および `CreoEditorHost::set_deck`（`SurfaceOutbound::Deck`）を実装。
- 2026-12-17: `mem_1Ci6sRf7Vx9ZK1wmCiFmwk` / `mem_1Ci6sZzM7RkmacKCTiUMgM` / `mem_1Ci71XBszkapFcQQoVs8Ah` として、`CreoSelect` に狭幅 Peek 向け 1 ライナー展開ドロップダウンモード（`.dropdown(open)` / `.display_value` / `.disabled_options`）を追加し、`packages/gpui/src/rack.rs` に Peek 縦横マウント機材ラック基盤 `CreoRack`（共通 `1U Faceplate` `RackFaceplate`、感圧 Touch パッド UI `pad_touch` / `on_slot_touch` つきの ROTO ⇄ LPD8 同型 8 スロット微調整ラック `InspectRack` / `TuneRack`、および nanoKONTROL2 8ch コントロールラック `ChannelRack` / `LaneRack` / `TrackRack`）を新設。
- 2026-12-18: `mem_1Ci8PciYBURabrAN5Tgudp` / `mem_1Ci8PsRyS9TnaH1JspsTb7` として、`InspectSlotSpec` に連続 min/max 上端値バー連動（`value_bar_linked` / `ValueBarPaintElement`・中央デテント時バイポーラ表示）と因果ハイライト（`highlighted` / `InspectRack::on_slot_hover`）を追加し、ROTO 下部 RGB ボタンおよび LPD8 パッドに動作ラベル（`RESET` / `ON` / `OFF` / `TRIG` / `NEXT`）を常時表示するアプリ横断の標準 `CreoRack` 表現型を固定。
- 2026-12-18: `mem_1Ci8Tax2ByrSrUe5JfqWuP` として、`RackFaceplate` / `InspectRack` に `[● Live / ○ Standby]` 対話トグル（`live_toggle`）および単色 Phosphor `⚙` 設定パネル統合口（`settings_open` / `settings_panel` / `on_toggle_settings`）を追加し、LPD8 の 8 Q-Link ノブセルにも ROTO と同一の上端連続値連動バー（`ValueBarPaintElement`）を搭載。
