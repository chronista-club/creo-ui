# creo-ui-icons

Iconify-based adapter with an embedded shared Phosphor catalog for SolidJS web apps.

## 共通アイコン（Web / Swift / GPUI）

`SHARED.search` / `SHARED.microphone` / `SHARED.stop` など 70 個の意味名を公開します。
`creo:` prefix は `icons/catalog.json` + `icons/svg/` から生成した Phosphor 素材を同梱し、
`CreoIcon` がローカル登録するためネットワーク不要です。Swift / GPUI と同じ絵柄です。

```tsx
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
<CreoIcon name={SHARED.microphone} size={24} />
```

既存の `IconName` 文字列指定は維持します。`SYSTEM` の対応済み action は `SHARED` を参照し、
未対応の `remove` と専門 registry（brand / filetype 等）は従来のセットを維持します。

## External lineup (all permissive licenses)

| Prefix | Set | Role | License |
|--------|-----|------|---------|
| `mingcute:` | MingCute | friendly UI (button/dialog/menu) | Apache 2.0 |
| `iconoir:` | Iconoir | minimal/dense (sidebar/list/table) | MIT |
| `ph:` | Phosphor | expressive 6 weight (state-driven) | MIT |
| `svg-spinners:` | SVG Spinners | loading/pending (動的) | MIT |
| `codicon:` | Codicons | editor/git/layout (VS Code 文化) | MIT |
| `simple-icons:` | Simple Icons | brand mono logo | CC0 |
| `flagpack:` | Flagpack | i18n 国旗 (ISO 3166-1) | MIT |
| `noto:` | Noto Emoji | Unicode emoji (cross-platform 統一) | OFL 1.1 |
| `bi:` | Bootstrap Icons | file type (`filetype-*` subset) | MIT |

(Nerd Font は terminal/TUI/monospace 文脈用、 web UI 側ではない)

## Usage

```tsx
import { CreoIcon, SYSTEM } from '@chronista-club/creo-ui-icons'

// 直接 Iconify 名で
<CreoIcon name="ph:book-open" size={20} />
<CreoIcon name="ph:book-open-fill" size={20} color="var(--color-brand-primary)" />

// semantic alias 経由 (推奨)
<CreoIcon name={SYSTEM.settings} size={16} />
<CreoIcon name={SYSTEM.settingsActive} size={16} />

// HTML / ARIA 属性と ref の転送 (既定は aria-hidden="true" の装飾アイコン)
<CreoIcon name={SHARED.star} size={20} data-testid="fav-star" />
// aria-label / title 指定時は role="img" として公開され aria-hidden は外れる
<CreoIcon name={SHARED.warning} size={20} aria-label="警告" />
```

## Architecture

2-layer split:
- **`creo-ui-icons`** (this package) — generic adapter + universal semantic registry (system / status / editor / brand / motion / flag / emoji / filetype)
- **VP-domain registry** (consumer 側、 例: `vantage-point/.../icons/`) — Stand / Lane / Mailbox / TheWorld 等の VP 概念固有 alias

詳細: creo-ui memory `feedback_creo-ui_icon_dual_axis.md` (2026-04-29 確定)

## オフライン同梱と外部アイコンの取得

- **root entry（`@chronista-club/creo-ui-icons`）** は `CreoIcon` / `SHARED`（70 個） / `SYSTEM`（19 個）のみを公開し、初期バンドルを軽量に保ちます。
- **専門 7 registry**（`STATUS` / `EDITOR` / `BRAND` / `MOTION` / `FLAG` / `EMOJI` / `FILETYPE`、計 173 個）はサブパス（例: `@chronista-club/creo-ui-icons/registry/brand`）から import してください。各サブパスを import した時点で `addCollection()` され、外部通信なしで即座に描画されます（`flag` や `emoji` を不要なアプリへ抱え込みません）。
- 上記 registry 外の Iconify 名（例: `ph:book-open`）を直接文字列指定した場合のみ、Iconify の取得経路を使います。オフライン保証が必要な箇所は `SHARED` または各 registry 定数を使ってください。

## License

Code: Apache-2.0. Embedded Phosphor artwork: MIT (`PHOSPHOR-LICENSE`).
