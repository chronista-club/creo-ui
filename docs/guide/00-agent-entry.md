# Agent Entry Guide — `creo-ui` 全体地図（Consumer Agent 向け正本）

> 別リポジトリ（Vantage Point / anycreative.tech / creo-memories / fleetstage / Ladyland 等）で `creo-ui` を使って UI を組む AI Agent が、**最初に 1 枚読むだけで迷わず設計・実装できる入口** です。
> （`creo-ui` 本体へのコントリビュート規約は [`AGENTS.md`](../../AGENTS.md) を参照してください）

---

## 1. まず押さえる 4 つの設計原則

1. **図と地（Figure / Ground / Latent）**:
   - **地（Ground）**: 定常の骨格・落ち着いたサーフェス・常駐コントロールです。主張しすぎません。
   - **図（Figure）**: 選択状態・変更差分・警告・いま操作中の対象だけにブランド色や強いコントラストを与えます。
   - **裏（Latent）**: 設定や接続診断は普段は折り畳み（例: `CreoRack` 内 `[⚙]`）、必要な瞬間だけ引き出します。
2. **Token SSOT（ハードコード色・マジックナンバー禁止）**:
   - 色はすべて `protocol/themes/*.kdl`（6 ファミリー × Light/Dark = 12 テーマ、5 色パレット `c1..c5` + セマンティックロール）と `tokens/**/*.json` から生成されます。
   - UI コードに生の `#RRGGBB` や `rgb(...)` を直書きしません。必ずテーマトークン（Web: `--color-*` / Swift: `CreoTheme` / Rust GPUI: `cx.creo_theme_for_window(window)`）を使います。
3. **5-tier 尺度統一（`xs / s / m / l / xl`）**:
   - 余白・角丸・タイポグラフィ・アイコンサイズ・モーション時間はすべて `xs / s / m / l / xl` です（Tailwind 流の `sm / md / lg` は廃止済みです）。
4. **箱（Shell）から先に決めて、中に部品（Primitive）を置く**:
   - 画面全体を手組み `div` / `VStack` で始める前に、まず **Principal Layout Shells**（`EdgeShell` / `Rail` / `PaneStage` / `StageLens` / `CreoRack`）で空間骨格を決めます。

---

## 2. 目的別パッケージ早見表（全 12 パッケージ）

### Web（SolidJS 2.0 + CSS）
| やりたいこと | パッケージ | 入口 README |
|---|---|---|
| 色・余白・タイポグラフィ・35+ 基本部品 CSS・Solid Shells & Controls | `@chronista-club/creo-ui` (`packages/core`) | [`packages/core/README.md`](../../packages/core/README.md) |
| アプリへ Editor Mode（Pick 青枠・ライブ変数同期・Deck 配信）を載せる | `@chronista-club/creo-ui-editor-host` (`packages/editor-host`) | [`packages/editor-host/README.md`](../../packages/editor-host/README.md) |
| 2D ペイン分割・attention 連続場・`PaneStage` | `@chronista-club/creo-ui-layout` (`packages/layout`) | [`packages/layout/README.md`](../../packages/layout/README.md) |
| 共通 Phosphor 70 アイコン（Web / Swift / GPUI 同一意味名） | `@chronista-club/creo-ui-icons` (`packages/icons`) | [`packages/icons/README.md`](../../packages/icons/README.md) |
| 3D Frame / FLIP / spring / timeline モーション | `@chronista-club/creo-ui-frame` (`packages/frame`) | [`packages/frame/README.md`](../../packages/frame/README.md) |
| 共通拍動（BPM）・Presence 入退場・`PresenceStage` | `@chronista-club/creo-ui-rhythm` (`packages/rhythm`) | [`packages/rhythm/README.md`](../../packages/rhythm/README.md) |
| `CreoPersona` v1 キャラクター再現（直交感情/存在/注意軸・Three.js/SVG・Solid 編集 UI） | `@chronista-club/creo-character` (`packages/character`) | [`packages/character/README.md`](../../packages/character/README.md) |
| オンデバイス Vision 入力（MediaPipe + One-Euro Filter） | `creo-ui-vision` (`packages/vision`, 未公開) | [`packages/vision/README.md`](../../packages/vision/README.md) |

### Apple（SwiftUI — iOS 17+ / macOS 14+ / tvOS 17+ / watchOS 10+）
| やりたいこと | パッケージ | 入口 README |
|---|---|---|
| 12 テーマ・トークン・Principal Shells (`CUEdgeShell` / `CURail` / `CUStageLens`)・`CUPillGroup`・`CUPinnableTabBar`・70 アイコン (`CreoIconName`)・入力用 rhythm | `CreoUI` (`packages/swift`, root `Package.swift`) | [`packages/swift/README.md`](../../packages/swift/README.md) |

### Rust（TUI / egui / GPUI 0.3 ネイティブ GUI / Inspector）
| やりたいこと | パッケージ | 入口 README |
|---|---|---|
| ゼロ依存トークン定数・12 `CreoTheme`・OKLCH `designer`・`ratatui` / `egui` | `creo-ui` (`packages/rust`, crates.io) | [`packages/rust/README.md`](../../packages/rust/README.md) |
| 純 Rust デスクトップ GUI（Metal / DX11・`CreoEdgeShell` / `CreoTitlebar` / `CreoRack` / 15+ プリミティブ / `.controls()` / `CreoEditorHost`） | `creo-ui-gpui` (`packages/gpui`) | [`packages/gpui/README.md`](../../packages/gpui/README.md) |
| 埋め込み共通 `InspectorPane` / 単体 `creo-inspector` / KDL×Luau Deck / LNX (ROTO・LPD8・nK2) / Review 2 層ピッカー | `creo-ui-inspector` (`packages/inspector`) | [`packages/inspector/README.md`](../../packages/inspector/README.md) |

---

## 3. 空間骨格（Principal Layout Shells）の選び方

| 構造 | Web (Solid 2) | SwiftUI (`CreoUI`) | Rust GPUI (`creo-ui-gpui`) | 用途 |
|---|---|---|---|---|
| 4 辺エッジ＋中央ステージ | `CUEdgeShell` | `CUEdgeShell` | `CreoEdgeShell` | アプリ全体の外枠（Titlebar・左右 Peek・下部 Dock） |
| サイドバー / レール | `CURail` | `CURail` | `CreoScrollList` + `CreoSurface` | ナビゲーション・Lane / セッション一覧 |
| 分割ペイン / ステージ | `PaneStage` (`layout`) | `CUStageLens` | `shells::pane` | マルチペイン・タブ切替・2.5D 深度遷移 |
| 機材・パラメータラック | — | — | `CreoRack` (`InspectRack` / `ChannelRack` / `LaneRack`) | 物理コントローラ同期ラック・1U 折畳み筐体 |

---

## 4. Editor Mode & Inspector の最新 3 層アーキテクチャ

アプリの視覚パラメータを **実機（ROTO-CONTROL / AKAI LPD8 / nanoKONTROL2）や画面ラックからライブ調整し、差分を Agent へ Review 送信する** ための標準構成です（詳細は [`docs/guide/creo-inspector.md`](./creo-inspector.md)）。

```text
Layer 1: App View (SSOT)
  - Web:  @chronista-club/creo-ui-editor-host (`installLink` + `--_<comp>__<knob>` + 任意 `deck`)
  - GPUI: creo-ui-gpui (`CreoInspectableExt::controls(...)` 1 行 Mixin + `CreoEditorHost::set_deck`)
      │  ws://127.0.0.1:32000/link (VP LinkHub または Inspector 内蔵 Hub)
      ▼
Layer 2: Deck 層 (8 スロット境界 KDL + 任意サンドボックス Luau)
  - 優先順: ~/.config/creo/decks/<app>.kdl (ホットリロード) > App 同梱 Deck > 自動導出 (AutoDerived)
  - 1 Page = 8 スロット (BANK_SIZE = 8) に自動整列 → 「1 タブ = 1 バンク」
      ▼
Layer 3: InspectorPane & 物理機材 (creo-ui-inspector + LNX)
  - 最上部 ROOT 固定: `CreoRack` (`ROTO-CONTROL` ⇄ `AKAI LPD8`) + `[● Live]` + `[⚙]`
  - 直下 1 行: Deck ページタブ (1 タブ = 1 バンク) + `[🎨 Theme]` `[◎ Pick]` `[🔍 Search]`
  - 最下部 Dock: `ReviewTargetCandidate` による 2 層グループ送信先ピッカー + 送信後フォーカス自動復帰
```

---

## 5. Consumer Agent がやりがちな NG（回避チェックリスト）

- **生の hex / rgb を UI に直書きする**: 必ずテーマトークンを使います（ダーク／ライト・12 テーマ切替が壊れます）。
- **既存の `Creo*` プリミティブ・Shell を無視して素の要素から組み直す**: まず対象プラットフォームの README と `docs/design/04-gpui-native-layer.md` / `apps/site/src/pages/` を確認します。
- **Web の `tokens.css` や Rust/Swift の `Generated/` を手編集する**: すべて `protocol/themes/*.kdl` と `tokens/**/*.json` から自動生成されます。
- **GPUI で `cx.creo_theme()` だけを決め打ちする**: Window 単位テーマに対応するため、描画時は `cx.creo_theme_for_window(window)` を使います。
- **独自アイコン SVG をコピペで増やす**: まず 70 種の共有カタログ（`icons/catalog.json` / `CreoIconName` / `@chronista-club/creo-ui-icons`）に無いか確認し、追加時は `icons/` SSOT から `bun scripts/build-icons.ts` で 3 プラットフォーム同時生成します。
- **Editor Mode でアプリ本体へパネルやオーバーレイを直接埋め込む**: アプリ側は 2px 青枠の Pick と `.controls()` / `editor-host` 公開に徹し、調整 UI は `InspectorPane`（VP R-Peek 等）または単体 `creo-inspector` に任せます。
