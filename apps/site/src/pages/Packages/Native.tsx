import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

const NATIVE_PACKAGES = [
  {
    name: 'CreoUI (Swift / SPM)',
    path: 'packages/swift',
    badge: 'Apple',
    points: [
      'macOS 14+ / iOS 17+ / watchOS 10+ / tvOS 17+ 向け Swift Package',
      'protocol/themes/*.kdl から生成された全 8 テーマ（CreoTheme / CreoThemeFamily）',
      'Principal Shells（CUEdgeShell / CURail 0秒ホバーピル / CUStageLens）',
      'CUPinnableTabBar / CUPinnableTabState（ピン留め × N + 追従プレビュー × 1）',
      'CreoRhythm・共有 70 アイコン（CreoIconName）を本体同梱',
    ],
  },
  {
    name: 'creo-ui (Rust / crates.io v0.12.0)',
    path: 'packages/rust',
    badge: 'Rust',
    points: [
      '既定 zero-dep。定数モジュールは creo_ui::tokens::*',
      '全 8 テーマの CreoTheme / CreoThemeId / CreoThemeFamily を同梱',
      'feature flag: kdl（KDL テーマパーサー、opt-in）',
      'Rust ツールチェーン 1.100.1 統一',
    ],
  },
  {
    name: 'creo-ui-gpui',
    path: 'packages/gpui',
    badge: 'GPUI 0.3',
    points: [
      '15 プリミティブ（Button / Slider / Select / CreoIcon 70 種 等）',
      'Shells（CreoEdgeShell / Region / Titlebar）・CreoRack / RackFaceplate',
      'CreoEditorHost と Web / GPUI 共通の Editor Link 接続層',
    ],
  },
  {
    name: 'creo-ui-inspector',
    path: 'packages/inspector',
    badge: 'Standalone App',
    points: [
      'Web / GPUI アプリの Headless Editor Host へ接続する単体 GPUI Inspector',
      'KDL Deck + Luau バインディングで調整パネルを構築',
      'LNX 経由の物理コントローラ対応（ROTO / AKAI LPD8 mk2 / nanoKONTROL2）',
    ],
  },
] as const

export default function NativePackagesPage() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Shells &amp; Packages · Native</p>
        <h1>Apple · Rust · GPUI · Inspector</h1>
        <p class="docs-page-lead">
          Web と同じ <code>protocol/themes/*.kdl</code>・<code>{'tokens/**/*.json'}</code>・
          <code>icons/catalog.json</code> を単一ソースとして、SwiftUI・Rust（TUI / egui / GPUI
          0.3）・ 単体 Inspector へ一貫したトークンと部品を配布しています。
        </p>
      </header>

      <section>
        <div class="docs-grid-auto">
          <For each={NATIVE_PACKAGES}>
            {(pkg) => (
              <article class="creo-card docs-pkg-card" data-variant="outlined" data-padding="l">
                <div class="docs-pkg-meta">
                  <span class="creo-badge" data-variant="brand" data-size="s">
                    {pkg.badge}
                  </span>
                </div>
                <h2 style={{ margin: '4px 0 0', 'font-size': 'var(--typography-title-card)' }}>
                  {pkg.name}
                </h2>
                <code class="docs-pkg-code">{pkg.path}</code>
                <ul class="docs-bullet-list" style={{ 'margin-top': 'var(--spacing-xs)' }}>
                  <For each={pkg.points}>{(pt) => <li>{pt}</li>}</For>
                </ul>
              </article>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">最小の導入スニペット</h2>
        <CodeBlock
          code={`// SwiftUI (Package.swift)
import CreoUI
Text("Hello").foregroundColor(theme.brandPrimary).padding(CreoUITokens.spacingM)

// Rust (Cargo.toml: creo-ui = "0.14.0")
use creo_ui::tokens;
use creo_ui::themes::CreoThemeId;
let pad = tokens::SPACING_M;`}
        />
        <p class="docs-page-helper">
          → 生成パイプラインの詳細は <A href="/concepts/multi-platform">Multi-platform</A>、
          ライブ編集連携は <A href="/concepts/editor-mode">Editor Mode</A> を参照してください。
        </p>
      </section>
    </>
  )
}
