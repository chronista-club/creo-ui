# Typography system — creo-ui の font family 規約 + consumer override path

**Status**: Updated (2026-07 font 一本化反映 — 現行 `tokens/typography/family.json` は `typography.family.sans` の 1 本のみ。旧 14 family token は廃止済み)
**Owners**: creo-ui (token defaults + override path 明文化)、consumer apps (任意 local font の override 実装)
**Scope**: 現行の単一 root font stack (`tokens/typography/family.json` の `typography.family.sans` → `--typography-family-sans`) の扱いと **consumer が任意の local font を自由に乗せる override path** の規律、および旧 14 family token 設計の履歴記録。`@font-face` を creo-ui 側に置かないこと・font museum 化しないことを宣言。
**Related**: [frame-system.md](./frame-system.md), [theme-system.md](./theme-system.md), [principal-layout.md](./principal-layout.md), [identity.md](./identity.md), [editor-mode.md](./editor-mode.md), [stack-adr.md](./stack-adr.md)

> **改定注記（2026-07 font 一本化）**:
> 2026-07 の font 一本化により、`tokens/typography/family.json` は **`typography.family.sans`（CSS 変数 `--typography-family-sans`、Swift `CreoUITokens.typographyFamilySans`、Rust `tokens::TYPOGRAPHY_FAMILY_SANS`）の 1 本のみ** になりました（値: `'Gen Interface JP', 'UDEV Gothic 35NF', sans-serif`）。
> 本書の §2 以下に記載されていた旧 14 family token（`app` / `read` / `editor` / `editor-mono` / `editor-quattro` / `terminal` / `mono` / `mono-legible` / `mono-retro` / `mono-corporate` / `mono-display` / `display` / `icon` 等）および `--typography-family-app` 等の CSS 変数は **すべて廃止済み** です。
> 現行で consumer が font を上書きする場合は、`--typography-family-sans` に対して prepend override を行ってください:
> ```css
> :root {
>   --typography-family-sans: 'Mizolet', var(--typography-family-sans);
> }
> ```
> 以下、§2 以降の旧 14 family token に関する記述は **廃止済み / 履歴** として位置付けて残置しています。

---

## 1. Overview (Why)

**現行**の `tokens/typography/family.json` には `typography.family.sans` 1 本のみが定義されており、Style Dictionary が `--typography-family-sans` という CSS custom property として `:root` に emit します（Gen Interface JP + UDEV Gothic 35NF の単一スタックで UI text・等幅数字・Nerd icon glyph をまとめて供給）。

（**履歴 / 廃止済み**: 2026-05 初版時点では mode-based + variant-aware な 14 family token が置かれていましたが、2026-07 の font 一本化 directive により `sans` 1 本へ統合されました。）

本 doc が掲げる **「consumer が好みの local font を乗せる supported path」** の規律自体は現在も有効です。CSS cascade で override 可能なのは事実ですが、consumer が「token を fork するしかない」と誤解しないよう override path を **first-class supported path** として articulate しています。

> **暗黙のメッセージ**: 「Mizolet を creo-ui の principal にしたい」 のような local font 採用は **creo-ui 側に追加しない**。consumer 側 (creo-web / fleetstage hq・backstage / apps/site 等) で **1 行 CSS override** すれば達成する。creo-ui は「sensible defaults + 明確な override API」を提供する design system であって、全 user の font 好みを内蔵する font museum ではない。
> これは PL-1 (`creo-ui-frame` 別 primitive) / EH-1 (Web reference runtime に限定) / [identity.md](./identity.md) (auth は consumer 領分) と同じ **「consumer の自由を奪わない / SSOT を declarative に articulate する」規律** の延長。

## 2. 現行 token と【廃止済み / 履歴】旧 14 family token の構造

### 現行（2026-07 一本化以降）

`tokens/typography/family.json` の正本は以下の 1 本のみです:

| token | CSS 変数 | 値 |
|---|---|---|
| `typography.family.sans` | `--typography-family-sans` | `'Gen Interface JP', 'UDEV Gothic 35NF', sans-serif` |

### 【廃止済み / 履歴】旧 14 family token の構造（〜2026-07）

> **注意**: 以下の 14 token は **2026-07 の font 一本化で廃止済み** です。現在は生成・emit されません（歴史的経緯として残置）。

役割で 3 群に分かれる:

### 2.1. mode-based 4 family (= UI 体験の core)

| token | mode | 用途 | 現 chain の主軸 |
|---|---|---|---|
| **`app`** ★ | App UI mode | chrome 全般 (sidebar / button / dialog / tab) | JetBrainsMono Nerd Font Mono + PlemolJP (CJK 等幅統一) |
| `read` | Read mode | 読み専用 (memory view / chat history / canvas markdown / log viewer) | PlemolJP + JetBrainsMono Mono |
| `editor` | Editor mode (default) | textarea / Markdown editor / chat input | iA Writer Duo S + PlemolJP |
| `terminal` | Terminal mode | xterm.js 等 | JetBrainsMono Nerd Font Mono (`app` と同 stack だが意味分離) |

★ = **principal slot**。VP Phase A1 default として CHANGELOG v0.14.0 で articulate された。「principal font を override したい」= `--typography-family-app` を override する、と読み替える。

### 2.2. editor mode variant (= 書き手の好みで切替)

| token | 想定読者 | 主軸 |
|---|---|---|
| `editor-mono` | コード重視 user | iA Writer Mono S |
| `editor-quattro` | 長文散文 user | iA Writer Quattro S (semi-proportional) |

(`editor` 本体が Duo、それと並列の選択肢として Mono / Quattro を用意)

### 2.3. 用途別 (= 個別 component / aesthetic 用途)

| token | 用途 |
|---|---|
| `sans` | Default UI sans-serif (multi-language EN/JA/KO、multi-platform macOS/Win/Linux) |
| `mono` | Default monospace for code blocks / tokens / IDs |
| `mono-legible` | a11y / 低視力 / 小サイズ / long session (Atkinson Hyperlegible Mono + Hack) |
| `mono-retro` | retro / pixel / lo-fi aesthetic (Departure Mono / GohuFont / 3270 / Terminus) |
| `mono-corporate` | corporate / professional tone (IBM Plex Mono + Adwaita Mono) |
| `mono-display` | display / heading / cyberpunk aesthetic (Share Tech Mono + Victor Mono) |
| `display` | hero / large marketing headline |
| `icon` | Nerd Fonts ~10k アイコン + OS native emoji fallback |

## 3. 設計判断 (TY-1 〜 TY-5)

### TY-1 — Override = CSS custom property の cascade、first-class supported path

family token は `--typography-family-sans` という CSS custom property として `:root` に emit されます（旧 14 family 時代は `--typography-family-{name}`）。consumer は **CSS cascade で override 可能** = creo-ui が認める first-class supported override path。token を fork する必要は無い。

```css
/* 現行: consumer 側 (例: creo-web の src/index.css) */
:root {
  --typography-family-sans: 'Mizolet', var(--typography-family-sans);
}
```

これだけで `sans` family を参照する全 UI primitive (Principal Layout / CUPageShell 等) が Mizolet を使う。（※旧 `--typography-family-app` 指定は廃止済み）

### TY-2 — `@font-face` / web-hosted font asset は creo-ui 側に置かない

creo-ui は web font asset (woff2 / otf / ttf) を提供しない。全 font は **OS local / user-installed 前提** (Nerd Font も同様、user が install してる前提で chain に並んでる)。`@font-face` declaration も creo-ui 側には置かない。

理由: web font asset を creo-ui が host すると (a) bundle 肥大化、(b) license 管理が creo-ui に縛られる、(c) consumer が別 host (self-host / Google Fonts / Adobe Fonts 等) を選ぶ自由を奪う。auth SDK ラッパーを creo-ui に入れない ([identity.md](./identity.md) §6) と同じ規律。

consumer 側で `@font-face` が必要なら、そちらの index.css / global stylesheet で declare する (TY-5 参照)。

### TY-3 — Override は **prepend pattern** を推奨

custom font を chain 先頭に置き、creo-ui defaults を fallback として残す:

```css
/* ✅ 推奨 (prepend pattern) — Mizolet 不在環境では既存 chain に degrade */
:root {
  --typography-family-sans: 'Mizolet', var(--typography-family-sans);
}

/* ❌ 非推奨 (replace pattern) — Mizolet 不在環境で system default に落ち、Nerd Font icon が見えなくなる */
:root {
  --typography-family-sans: 'Mizolet';
}
```

prepend なら font 不在環境 (= 別 OS / install 忘れ) で既存 fallback (UDEV Gothic 35NF / Nerd Font / system) に grace degrade する。replace すると Nerd Font icon が消えたり CJK 等幅が崩れる。

### TY-4 — Override scope を 4 段階で articulate

scope の柔軟性は **CSS cascade そのものの性質** であり、consumer が自由に選べる:

| scope | selector 例 | 用途 |
|---|---|---|
| **global** | `:root { ... }` | app 全体で 1 font に統一 (mito の Mizolet 採用は通常これ) |
| **theme-scoped** | `[data-theme="mint-dark"] { ... }` | 特定 theme でだけ font 切替 |
| **app/section-scoped** | `.my-workspace { ... }` | 特定 subtree のみ |
| **inline** | `style={{ '--typography-family-sans': '...' }}` | 動的 / 例外 |

scope 間で 1 ヶ所だけ override すれば、他 scope は creo-ui defaults を継続。

### TY-5 — Consumer-side `@font-face` を足す場合の規律

consumer が web-hosted custom font (e.g., woff2) を使う場合、**creo-ui repo の外** (consumer の index.css 等) で declare する:

```css
/* consumer 側の index.css 例 */
@font-face {
  font-family: 'Mizolet';
  src: url('/fonts/Mizolet.woff2') format('woff2');
  font-display: swap; /* FOIT 回避、FOUT 容認 */
  font-weight: 400;
}

@font-face {
  font-family: 'Mizolet';
  src: url('/fonts/Mizolet-Bold.woff2') format('woff2');
  font-display: swap;
  font-weight: 700;
}

:root {
  --typography-family-sans: 'Mizolet', var(--typography-family-sans);
}
```

trade-off: `font-display: swap` で FOUT (Flash of Unstyled Text) は出るが FOIT (Flash of Invisible Text) は回避。preload hint (`<link rel="preload" as="font" ...>`) を入れれば swap 期間を短縮可。詳細は consumer 側の判断。

## 4. Override の具体例

### 4.1. Mizolet をベース font に (mito の典型 use case)

```css
/* creo-web の src/index.css に 1 行追加 */
:root {
  --typography-family-sans: 'Mizolet', var(--typography-family-sans);
}
```

Mizolet が install 済の Mac では Mizolet で描画、未 install / 別 OS では既存 chain (Gen Interface JP → UDEV Gothic 35NF → sans-serif) に degrade。

### 4.2. 【廃止済み / 履歴】旧 14 family token 時代の例

> **注意**: 以下の `--typography-family-read` / `editor` / `app` / `mono-retro` は **2026-07 に廃止済み** です。現在は特定テーマや subtree ごとに `--typography-family-sans` を上書きしてください。

```css
/* (履歴) read mode と editor mode を同 font に揃える */
:root {
  --typography-family-read: 'Iosevka', var(--typography-family-read);
  --typography-family-editor: 'Iosevka', var(--typography-family-editor);
}

/* (履歴) 特定 theme でだけ retro font に切替 */
[data-theme="oldschool-dark"] {
  --typography-family-app: var(--typography-family-mono-retro);
}

/* (履歴) subtree のみ override (例: 特定 workspace) */
.atelier-workspace {
  --typography-family-app: 'JetBrainsMono Nerd Font Mono', var(--typography-family-app);
  --typography-family-editor: 'iA Writer Quattro S', var(--typography-family-editor);
}
```

## 5. やってはいけない

- creo-ui の `tokens/typography/family.json` を **consumer が fork** する (override で十分、fork は upstream drift の元)
- consumer の component で `font-family: 'XXX'` を **inline で大量 hard-code** する (token 経由を維持しないと override の起点を失う)
- creo-ui に **web-hosted font asset (woff2 / otf 等) を入れる** PR を出す (TY-2、bundle 肥大化と license 縛りで consumer の自由を奪う)
- principal font を creo-ui defaults で **1 個に固定する** (mode-based の articulate が崩れ、editor mode に app mode 用 font が漏れる)
- 4 mode family の意味を ambiguate する **新 mode token** を追加する (CHANGELOG v0.14.0 で確立した 4 mode 規律を壊さない)
- creo-ui に **font picker UI / font management API を出す** (font 選択は consumer のドメイン、auth SDK ラッパーを入れない規律と同じ)

## 6. 関連

- token SSOT: [`tokens/typography/family.json`](../../tokens/typography/family.json) (`typography.family.sans` 1 本の正本。旧 14 family token は 2026-07 に廃止)
- emit 経路: [`transforms/config.web.ts`](../../transforms/config.web.ts) (Style Dictionary `css/creo-ui-themed` format)
- 生成物: `packages/core/dist/tokens.css` (`--typography-family-*` の宣言、gitignore、npm publish 成果物)
- dogfood viewer: [`apps/site/src/pages/Foundations/Typography.tsx`](../../apps/site/src/pages/Foundations/Typography.tsx) (typography 全 family の visible 確認)
- 兄弟 doc: [theme-system.md](./theme-system.md), [principal-layout.md](./principal-layout.md), [identity.md](./identity.md), [editor-mode.md](./editor-mode.md), [frame-system.md](./frame-system.md), [stack-adr.md](./stack-adr.md)
- CHANGELOG 関連 entries:
  - v0.12.0 — multi-platform fonts (Nerd Fonts + `--typography-family-icon`)
  - v0.13.0 — mono variant tokens (legible / retro / corporate / display) + Top 5 Nerd Fonts
  - v0.14.0 — mode-based typography family (app / read / editor / terminal)
  - v0.18 — 5 tier 統一 (sm/md/lg → s/m/l、typography 含む)
  - v0.20 — Phase 2-3 完走、 typography baseline 確定
