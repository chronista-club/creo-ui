import { A } from '../../ui/RouterLink'

const NAMING = [
  {
    token: 'color.brand.primary',
    web: '--color-brand-primary',
    apple: 'colorBrandPrimary',
    rust: 'COLOR_BRAND_PRIMARY',
  },
  {
    token: 'spacing.m',
    web: '--spacing-m',
    apple: 'spacingM',
    rust: 'SPACING_M',
  },
  {
    token: 'typography.size.l',
    web: '--typography-size-l',
    apple: 'typographySizeL',
    rust: 'TYPOGRAPHY_SIZE_L',
  },
  {
    token: 'radius.m',
    web: '--radius-m',
    apple: 'radiusM',
    rust: 'RADIUS_M',
  },
] as const

export default function MultiPlatform() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Concepts</p>
        <h1>Multi-platform pipeline</h1>
        <p class="docs-page-lead">
          <code>protocol/themes/*.kdl</code> + DTCG JSON (SSOT) →{' '}
          <strong>Style Dictionary v5</strong> → Web (CSS) / Apple (SwiftUI) / Rust (struct +
          interop + GPUI) へ生成します。命名規約は platform 慣習に追従しつつ、意味は統一しています。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Pipeline</h2>
        <div class="cu-col cu-center cu-gap-s docs-pipeline-diagram">
          <div class="docs-pipeline-step docs-pipeline-source">
            <div class="docs-pipeline-step-label">SSOT</div>
            <div class="docs-pipeline-step-name">{'tokens/**/*.json'}</div>
            <div class="docs-pipeline-step-meta">W3C DTCG 準拠 · 3 階層 dot-notation</div>
          </div>
          <div class="docs-pipeline-arrow" aria-hidden="true">
            ↓
          </div>
          <div class="docs-pipeline-step docs-pipeline-engine">
            <div class="docs-pipeline-step-label">Engine</div>
            <div class="docs-pipeline-step-name">Style Dictionary v5 + custom format</div>
            <div class="docs-pipeline-step-meta">transforms/config.{'{web,swift,rust}'}.ts</div>
          </div>
          <div class="docs-pipeline-arrow" aria-hidden="true">
            ↓
          </div>
          <div class="docs-pipeline-outputs">
            <div class="docs-pipeline-step docs-pipeline-out">
              <div class="docs-pipeline-step-label">Web</div>
              <div class="docs-pipeline-step-name">creo-ui</div>
              <div class="docs-pipeline-step-meta">CSS variable + JS export</div>
            </div>
            <div class="docs-pipeline-step docs-pipeline-out">
              <div class="docs-pipeline-step-label">Apple</div>
              <div class="docs-pipeline-step-name">CreoUI (Swift)</div>
              <div class="docs-pipeline-step-meta">SwiftUI Color + CGFloat</div>
            </div>
            <div class="docs-pipeline-step docs-pipeline-out">
              <div class="docs-pipeline-step-label">Rust</div>
              <div class="docs-pipeline-step-name">creo-ui (Rust)</div>
              <div class="docs-pipeline-step-meta">Rgb 構造体 + f32 const</div>
            </div>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">命名規約</h2>
        <p class="docs-page-helper">
          同一 token が platform ごとに慣習に従った識別子で expose
          されます。同じ意味・同じ値のまま、書式だけが変わります。
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell" scope="col">
                  Token (DTCG)
                </th>
                <th class="creo-table-cell" scope="col">
                  Web
                </th>
                <th class="creo-table-cell" scope="col">
                  Apple (Swift)
                </th>
                <th class="creo-table-cell" scope="col">
                  Rust
                </th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              {NAMING.map((n) => (
                <tr class="creo-table-row">
                  <td class="creo-table-cell">
                    <code>{n.token}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{n.web}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{n.apple}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{n.rust}</code>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Per-platform output</h2>

        <h3 class="docs-platform-title">Web — creo-ui</h3>
        <p class="docs-page-helper">
          CSS custom property です。OKLCH 値は literal で emit し、modern browser
          がそのまま解釈します。
        </p>
        <pre class="docs-code">
          <code>{`/* dist/tokens.css */
:root {
  --color-brand-primary: oklch(73% 0.15 160);
  --spacing-m: 18px;
}

/* dist/components.css — 全 token 経由で書かれた component 集 */
.creo-btn { padding: var(--spacing-m); ... }`}</code>
        </pre>

        <h3 class="docs-platform-title">Apple — CreoUI (Swift)</h3>
        <p class="docs-page-helper">
          SwiftUI <code>Color</code> + <code>CGFloat</code> です。iOS 17+ / macOS 14+ / watchOS 10+
          / tvOS 17+ に対応しています。<code>protocol/themes/*.kdl</code> から全 8 テーマ（
          <code>CreoTheme</code> / <code>CreoThemeFamily</code>）を生成しています。
        </p>
        <pre class="docs-code">
          <code>{`// Sources/CreoUI/Generated/Tokens.swift
public extension Color {
    static let colorBrandPrimary = Color(red: 0.3804, green: 0.7725, blue: 0.5804)
}

public enum CreoUITokens {
    public static let spacingM: CGFloat = 18.0
    public static let radiusM: CGFloat = 8.0
}`}</code>
        </pre>

        <h3 class="docs-platform-title">Rust — creo-ui</h3>
        <p class="docs-page-helper">
          struct + const です。ratatui / egui interop は opt-in feature flag で提供し、ネイティブ
          GUI 層は creo-ui-gpui が担います。zero-dep base crate です。
        </p>
        <pre class="docs-code">
          <code>{`// src/generated/tokens.rs (include! 経由で lib.rs から取り込み)
pub struct Rgb { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }

pub const COLOR_BRAND_PRIMARY: Rgb = Rgb::new(97, 197, 148);
pub const SPACING_M: f32 = 18.0;
pub const RADIUS_M: f32 = 8.0;

// ratatui interop (feature = "ratatui")
use creo_ui::ratatui::{color, palette};
let style = ratatui::style::Style::default()
    .fg(palette::brand_primary());`}</code>
        </pre>
      </section>

      <section>
        <h2 class="docs-section-title">Custom format を hand-roll した理由</h2>
        <p class="docs-page-helper">
          Style Dictionary v5 の標準 transform は使わず、<code>transforms/config.swift.ts</code> /{' '}
          <code>config.rust.ts</code> で hand-roll しています。理由は以下の通りです:
        </p>
        <ul class="docs-bullet-list">
          <li>
            <strong>Apple 標準 transform は UIKit 指向</strong> — SwiftUI の <code>Color</code>{' '}
            ではなく <code>UIColor</code> を出力するため、cross-platform (macOS / iOS) に使えません
          </li>
          <li>
            <strong>Rust 標準 transform は存在しない</strong> — Style Dictionary v5 に Rust output
            は無いため、自分で書く必要がありました
          </li>
          <li>
            <strong>命名規約の細かい制御</strong> — Apple は camelCase、Rust は SCREAMING_SNAKE
            を採用し、sanitize (先頭数字回避) も独自に制御しています
          </li>
          <li>
            <strong>
              Rust の <code>include!</code> 互換
            </strong>{' '}
            — generated file は <code>lib.rs</code> の <code>pub mod tokens</code> 内に{' '}
            <code>include!</code> されます。inner attribute / inner doc を出すと parse error
            になるため、manually 抑制しています
          </li>
        </ul>
      </section>

      <section>
        <h2 class="docs-section-title">Build flow</h2>
        <pre class="docs-code">
          <code>{`bun run build         # 全 platform を再生成
bun run build:web     # Web のみ
bun run build:swift   # Swift のみ
bun run build:rust    # Rust のみ`}</code>
        </pre>
        <p class="docs-page-helper">
          Web の <code>dist/</code> は gitignore 対象 (npm publish workflow で生成) ですが、Swift /
          Rust の generated ファイルは <strong>commit 対象</strong> です。これは consumer (cargo
          build / swift build) が docs generate を実行できない前提で、git に乗せておく方が build
          が安定するためです。<code>tokens/**</code> を変更した PR は Swift / Rust generated の diff
          も一緒に commit します。
        </p>
      </section>

      <section>
        <h2 class="docs-section-title">関連</h2>
        <ul class="docs-bullet-list">
          <li>
            <A href="/foundations/principles">Principles</A> 原則 5 (Multi-platform parity) で哲学を
            articulate しています
          </li>
          <li>
            <A href="/foundations/color">Color</A> /{' '}
            <A href="/foundations/typography">Typography</A> 等で実 token を確認できます
          </li>
        </ul>
      </section>
    </>
  )
}
