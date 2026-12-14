# ThemeDesigner & Creo Theme Protocol v1 (`protocol/themes/*.kdl`)

**Status**: Shipped (`protocol/themes/*.kdl`, `transforms/protocol-compiler.ts`, `packages/rust/src/designer.rs`, `packages/inspector/src/theme_designer.rs`)
**Related**: [theme-system.md](./theme-system.md), [05-creo-inspector.md](./05-creo-inspector.md), [editor-link.md](./editor-link.md)

---

## 1. 真の Root (SSOT): Creo Theme Protocol v1 (`protocol/themes/*.kdl`)

テーマの真の Single Source of Truth はフラット展開後の DTCG JSON ではなく、**5 色スウォッチ（`c1`〜`c5`）と UI 役割マッピングを保持する KDL v2 マニフェスト `protocol/themes/{id}.kdl`** とする。

```kdl
// Creo Theme Protocol v1 — Single Source of Truth
theme "mint" name="Creo" {
  flavor "Default mint green accent — 萌芽、創造の原色"

  palette {
    c1 "oklch(0.15 0.02 260)"
    c2 "oklch(0.95 0.01 260)"
    c3 "oklch(0.75 0.12 160)"
    c4 "oklch(0.7 0.12 300)"
    c5 "oklch(0.75 0.11 195)"
  }

  roles canvas=1 ink=2 primary=3 secondary=4 tertiary=5
  tuning contrast=1 surface-depth=1
  overrides mode="dark" {}
  overrides mode="light" {}
}
```

### 1.1 コンパイルパイプライン
1. `protocol/themes/{id}.kdl`（真の SSOT、無損失で再読込・再編集可能）
2. `bun run build:protocol`（`scripts/compile-protocol.ts` / `transforms/protocol-compiler.ts`、`bun run build` の先頭で自動実行）
3. `tokens/color/themes/{id}-{dark,light}.json`（自動生成される W3C DTCG 互換中間層・52 色スロット + `gradient.hero` = 53 トークン。`bun run health` で鮮度検証）
4. Style Dictionary により Web (`tokens.css`)・Swift (`Themes.swift` / `Tokens.swift`)・Rust (`themes.rs` / `tokens.rs`) を一括生成。

### 1.2 最低保証トークン（5 種パレット & 3 段ブランド色）
すべてのテーマは最低 spec として以下を持つ:
- **5 原色パレット**: `palette.c1`〜`palette.c5`（CSS: `--color-palette-c1`..`c5` / Swift: `paletteC1`..`C5` / Rust: `palette_c1`..`c5`）
- **3 段ブランドアクセント**: `brand.primary*`, `brand.secondary*`, `brand.tertiary*`（各 `base / hover / active / subtle`）
- Rust `creo_ui::designer`（`#![forbid(unsafe_code)]`、ベースゼロ依存 + optional `kdl` feature）と TypeScript `transforms/protocol-compiler.ts` は同一導出式を持ち、全 8 テーマ × 53 トークン = 424 トークンのバイト一致を単体テストで保証する。

---

## 2. `creo-inspector` の 2 ステップ制作フロー（`Theme` タブ）

### Step 1: `1. Palette`（5 色パレット作成に集中）
UI の役割概念を一旦切り離し、世界観となる 5 色スウォッチ `C1`〜`C5` の調和を作るステージ:
- 大きな **5 枚カラースウォッチ**（個別 `LOCK / FREE` ロック付き）＋ **`Shuffle (再提案)`**（ロック外のスウォッチのみ黄金角ハーモニーで再提案）
- **ROTO-Control Bank 1（8 ノブ）**:
  - Seat 1–4 (`BASE H`, `SPREAD`, `CHROMA`, `RHYTHM`): ロック外の 5 色を和音のように連動変化
  - Seat 5–7 (`Ci L`, `Ci C`, `Ci H`): 選択中スウォッチのダイレクト OKLCH 調整（実 OKLCH スペクトルバー）
  - Seat 8 (`SWATCH`): 編集対象スウォッチ切替（`C1`〜`C5` ハプティクスステップ、切替と同時にモーターノブ 5–7 が該当色の L/C/H へ追従）

### Step 2: `2. Roles & Tune`（役割の紐付け → ワンクリック入替 → 微調整 → 保存）
1. Step 2 へ進んだ時点で、5 色の明度・彩度から **`Canvas(地)` / `Ink(文字)` / `Primary(主)` / `Secondary(副)` / `Tertiary(差)`** を自動おすすめ割当。
2. **`自動おすすめ`**・**`主/副/差 ローテート`**・**`主⇄副 入替`** や各ロール行の `C1`〜`C5` ピル（または ROTO Seat 1–5）でワンクリック入れ替え。
3. ROTO Seat 6–8 で `Contrast` / `Surface Depth` / `Dark・Light` を調整し、必要に応じて 52 スロットの個別微調整（Overrides）を行う。
4. 下部 Dock（または Mini Float HUD）の **`KDL 保存 & Build`** で `protocol/themes/{id}.kdl` へ保存し、バックグラウンドで自動的に `bun run build` を走らせて全プラットフォーム生成物まで反映する（上部 `KDL:` バーから既存 `.kdl` の無損失再編集も可能）。
