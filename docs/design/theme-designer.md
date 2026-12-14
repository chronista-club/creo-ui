# ThemeDesigner — OKLCH テーマ導出コア & `creo-inspector` Theme タブ

**Status**: Phase 1 Shipped (`packages/rust/src/designer.rs`, `packages/inspector/src/theme_designer.rs`, `packages/editor-host/src/link.ts`)
**Related**: [theme-system.md](./theme-system.md), [05-creo-inspector.md](./05-creo-inspector.md), [editor-link.md](./editor-link.md)

---

## 1. 目的と位置づけ

`creo-ui` の公式テーマ（`tokens/color/themes/{id}-{dark,light}.json`）を **物理ノブ（ROTO-Control）または GUI スライダーでライブに探り、そのまま W3C DTCG JSON ペアとして書き出す** 制作ツール（[theme-system.md](./theme-system.md) Roadmap Phase 4）。

- **案 C（共有コア構成）**: 純粋な OKLCH 導出・WCAG 監査・DTCG JSON 生成ロジックを `packages/rust/src/designer.rs`（`#![forbid(unsafe_code)]`・外部依存ゼロ）に閉じ込め、Phase 1 では `creo-inspector`（GPUI + ROTO）から駆動し、Phase 2 で Web `apps/site` Lab へ同一数式・ゴールデンテストで展開する。

---

## 2. Pure Derivation Core (`creo_ui::designer`)

### 2.1 8 Seed パラメータ（ROTO Bank 1 = 8 ノブ）

| Seat | ID | Label | ROTO LCD | Range / Step | Haptics |
|---:|---|---|---|---|---|
| 1 | `primary_hue` | Primary Hue | `PRI H` | `0..360°` / `1` | Smooth |
| 2 | `primary_chroma` | Primary Chroma | `PRI C` | `0.02..0.24` / `0.005` | Smooth |
| 3 | `secondary_hue` | Secondary Hue | `SEC H` | `0..360°` / `1` | Smooth |
| 4 | `secondary_chroma` | Secondary Chroma | `SEC C` | `0.02..0.24` / `0.005` | Smooth |
| 5 | `neutral_hue` | Neutral Hue | `NEU H` | `0..360°` / `1` | Smooth |
| 6 | `neutral_chroma` | Neutral Tint | `NEU C` | `0.00..0.05` / `0.002` | Smooth |
| 7 | `contrast` | Contrast | `CNTRST` | `0.75..1.25x` / `0.02` | CentreIndent (`1.0x`) |
| 8 | `surface_depth` | Surface Depth | `DEPTH` | `0.75..1.25x` / `0.02` | CentreIndent (`1.0x`) |

- 既存 4 ファミリー（`Mint` / `Sora` / `Paradox` / `Oldschool`）を出発点プリセットとして読込可能。
- `SlotOverrides` により、導出した 43 色スロットのうち任意の項目を `L / C / H (/ A)` で個別上書きできる（Dark / Light 独立保持）。
- OKLCH → Oklab → Linear sRGB → `Rgb` 変換は `transforms/color-utils.js` と同一係数を使用し、`CreoTheme::MINT_DARK` とのバイト一致を単体テストで保証する。
- WCAG 2.1 §1.4.3 の 7 ペア（`Text/Base`, `Subtext/Base`, `Text/Card`, `Brand/Base`, `Focus/Base`, `Success/Subtle`, `Error/Subtle`）をリアルタイム計算する。

---

## 3. ライブ反映ブリッジ（Editor Link `theme_vars` / `clear_theme`）

`SurfaceInbound` / `LinkInbound` に後方互換の 2 コマンドを追加した:

- `{"t": "theme_vars", "vars": {"--color-brand-primary": "oklch(...)", ...}}`
  - `packages/editor-host/src/link.ts` は `--color-*` プレフィックスの文字列のみを受理し、`document.documentElement.style` へ即時適用する（非 `--color-*` キーは無視）。
- `{"t": "clear_theme"}`
  - 適用済みのインライン `--color-*` 上書きのみを撤去し、アプリ本来の `[data-theme]` へ戻す（`installLink` の cleanup 時にも自動撤去）。
- `creo-inspector` 自身は `CreoAppThemeExt::set_creo_custom_theme(derived.creo_theme)` で自身の GPUI ウィンドウへ即時反映する。

---

## 4. `creo-inspector` の `Theme` タブ & 書き出し

- 並列タブ列（`Global | Theme | Component...`）に `Theme` タブを常駐（対象プロセス未接続の待機状態からも「ThemeDesigner を開く」で単体起動可能）。
- `Theme` タブ選択中は ROTO-Control の Bank 1（Seat 1–8）が自動的に 8 Seed ノブへ切り替わり、物理ノブ回転で Inspector 自身と接続中アプリが同時に染まる。
- 下部 Export Dock（および Mini Float HUD）から以下を実行できる:
  - **Pair 書き出し**: `{slug}-dark.json` と `{slug}-light.json` を `tokens/color/themes/`（自動検出、リポ外では `~/Desktop/creo-themes`）へ W3C DTCG JSON 形式で出力。`creo-ui` リポ内（`<repo>/tokens/color/themes`）への書き出し時は、バックグラウンドで自動的に `bun run build` を実行して Web / Swift / Rust 全プラットフォーム生成物へ反映し、完了・失敗をステータス行へ通知する。
  - **JSON コピー**: 現在プレビュー中バリアントの DTCG JSON をクリップボードへコピー。
  - **適用リセット**: `Live` プレビューを OFF にし、Inspector 自身のプリセットテーマ復元と接続アプリへの `clear_theme` 送信を行う。
- **OKLCH 実スペクトル & 物理ノブ UI**:
  - `Theme` タブの Hue / Chroma / Lightness スライダーには `CreoSliderTrackGradient::OklchSpectrum` を適用。
  - 通常スライダーはテーパー発光グラデーション＋初期値からの増減差分ハイライト（＋=`brand_primary` / −=`brand_secondary`）を描画し、ROTO-Control 接続時は `Motorized`（`CentreIndent` ノッチ付き）、nanoKONTROL2 接続時は `Pickup`（未キャッチ時のゴースト針＋誘導ブリッジ）を自動出し分けする。
- **Mini Float HUD（ディスプレイ右上自動移動）**:
  - タイトルバーの縮小ボタンから `320×118px` の 3 段ミニ HUD カードへ縮小し、現在ディスプレイの `visibleFrame` 右上（余白 14px）へアニメーション移動＋自動最前面化。展開ボタンで元のウィンドウ位置・サイズとピン状態を復元する。
