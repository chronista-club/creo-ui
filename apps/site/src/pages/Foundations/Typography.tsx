import { createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import {
  TYPO_DISPLAY_PX,
  TYPO_DISPLAY_VAL,
  TYPO_ICON_PX,
  TYPO_ICON_VAL,
  TYPO_LH_VAL,
  TYPO_SIZE_PX,
  TYPO_SIZE_VAL,
  TYPO_WEIGHT_VAL,
} from '../../ui/token-values'

type ScaleEntry = {
  readonly key: string
  readonly name: string
  readonly cssVar: string
  readonly value: string
  readonly px: number
  readonly use: string
  readonly def?: boolean
}

const SIZES: readonly ScaleEntry[] = [
  {
    key: 'xs',
    name: 'typography.size.xs',
    cssVar: '--typography-size-xs',
    value: TYPO_SIZE_VAL.xs,
    px: TYPO_SIZE_PX.xs,
    use: 'キャプション・メタ情報',
  },
  {
    key: 's',
    name: 'typography.size.s',
    cssVar: '--typography-size-s',
    value: TYPO_SIZE_VAL.s,
    px: TYPO_SIZE_PX.s,
    use: '小さめ本文・補足テキスト',
  },
  {
    key: 'm',
    name: 'typography.size.m',
    cssVar: '--typography-size-m',
    value: TYPO_SIZE_VAL.m,
    px: TYPO_SIZE_PX.m,
    use: '既定の本文サイズ',
    def: true,
  },
  {
    key: 'l',
    name: 'typography.size.l',
    cssVar: '--typography-size-l',
    value: TYPO_SIZE_VAL.l,
    px: TYPO_SIZE_PX.l,
    use: '大きめ本文・小見出し',
  },
  {
    key: 'xl',
    name: 'typography.size.xl',
    cssVar: '--typography-size-xl',
    value: TYPO_SIZE_VAL.xl,
    px: TYPO_SIZE_PX.xl,
    use: '最大本文・カード見出し（h4）',
  },
] as const

const DISPLAYS: readonly ScaleEntry[] = [
  {
    key: 'xs',
    name: 'typography.display.xs',
    cssVar: '--typography-display-xs',
    value: TYPO_DISPLAY_VAL.xs,
    px: TYPO_DISPLAY_PX.xs,
    use: '小見出し・カード見出し（h4）',
  },
  {
    key: 's',
    name: 'typography.display.s',
    cssVar: '--typography-display-s',
    value: TYPO_DISPLAY_VAL.s,
    px: TYPO_DISPLAY_PX.s,
    use: 'セクション見出し（h3）',
  },
  {
    key: 'm',
    name: 'typography.display.m',
    cssVar: '--typography-display-m',
    value: TYPO_DISPLAY_VAL.m,
    px: TYPO_DISPLAY_PX.m,
    use: '既定ヒーロー・ページ見出し（h2）',
    def: true,
  },
  {
    key: 'l',
    name: 'typography.display.l',
    cssVar: '--typography-display-l',
    value: TYPO_DISPLAY_VAL.l,
    px: TYPO_DISPLAY_PX.l,
    use: 'ページヒーロー（h1）',
  },
  {
    key: 'xl',
    name: 'typography.display.xl',
    cssVar: '--typography-display-xl',
    value: TYPO_DISPLAY_VAL.xl,
    px: TYPO_DISPLAY_PX.xl,
    use: 'ランディングの大見出し',
  },
] as const

const ICONS: readonly ScaleEntry[] = [
  {
    key: 'xs',
    name: 'typography.icon.xs',
    cssVar: '--typography-icon-xs',
    value: TYPO_ICON_VAL.xs,
    px: TYPO_ICON_PX.xs,
    use: '行内補助マーク・高密度リスト',
  },
  {
    key: 's',
    name: 'typography.icon.s',
    cssVar: '--typography-icon-s',
    value: TYPO_ICON_VAL.s,
    px: TYPO_ICON_PX.s,
    use: 'ボタン・入力欄の先頭アイコン',
    def: true,
  },
  {
    key: 'm',
    name: 'typography.icon.m',
    cssVar: '--typography-icon-m',
    value: TYPO_ICON_VAL.m,
    px: TYPO_ICON_PX.m,
    use: 'リスト項目・行内強調',
  },
  {
    key: 'l',
    name: 'typography.icon.l',
    cssVar: '--typography-icon-l',
    value: TYPO_ICON_VAL.l,
    px: TYPO_ICON_PX.l,
    use: '空状態（既定）・カード上部',
  },
  {
    key: 'xl',
    name: 'typography.icon.xl',
    cssVar: '--typography-icon-xl',
    value: TYPO_ICON_VAL.xl,
    px: TYPO_ICON_PX.xl,
    use: '空状態（大）・ヒーロー装飾',
  },
] as const

const WEIGHTS = [
  {
    name: 'regular',
    cssVar: '--typography-weight-regular',
    value: TYPO_WEIGHT_VAL.regular,
    use: '通常本文',
  },
  {
    name: 'medium',
    cssVar: '--typography-weight-medium',
    value: TYPO_WEIGHT_VAL.medium,
    use: '控えめな強調・ラベル',
  },
  {
    name: 'semibold',
    cssVar: '--typography-weight-semibold',
    value: TYPO_WEIGHT_VAL.semibold,
    use: '小見出し・ボタン',
  },
  {
    name: 'bold',
    cssVar: '--typography-weight-bold',
    value: TYPO_WEIGHT_VAL.bold,
    use: '見出し・重要指標',
  },
] as const

const LINE_HEIGHTS = [
  {
    name: 'tight',
    cssVar: '--typography-line-height-tight',
    value: TYPO_LH_VAL.tight,
    use: '見出し・ディスプレイ表示向け',
  },
  {
    name: 'normal',
    cssVar: '--typography-line-height-normal',
    value: TYPO_LH_VAL.normal,
    use: '既定の本文・UI テキスト向け',
  },
  {
    name: 'relaxed',
    cssVar: '--typography-line-height-relaxed',
    value: TYPO_LH_VAL.relaxed,
    use: '長文ドキュメント・日本語の読み物向け',
  },
] as const

const TITLES = [
  {
    name: 'typography.title.hero',
    alias: 'display.xl',
    cssVar: '--typography-title-hero',
    px: TYPO_DISPLAY_PX.xl,
    label: 'Hero — ランディング最大見出し',
  },
  {
    name: 'typography.title.page',
    alias: 'display.m',
    cssVar: '--typography-title-page',
    px: TYPO_DISPLAY_PX.m,
    label: 'Page — ページ見出し（h1）',
  },
  {
    name: 'typography.title.section',
    alias: 'display.s',
    cssVar: '--typography-title-section',
    px: TYPO_DISPLAY_PX.s,
    label: 'Section — セクション見出し（h2）',
  },
  {
    name: 'typography.title.subsection',
    alias: 'display.xs',
    cssVar: '--typography-title-subsection',
    px: TYPO_DISPLAY_PX.xs,
    label: 'Subsection — 小見出し（h3）',
  },
  {
    name: 'typography.title.card',
    alias: 'size.xl',
    cssVar: '--typography-title-card',
    px: TYPO_SIZE_PX.xl,
    label: 'Card — カード見出し（h4）',
  },
] as const

const BODIES = [
  {
    name: 'typography.body.lead',
    alias: 'size.xl',
    cssVar: '--typography-body-lead',
    px: TYPO_SIZE_PX.xl,
    label: 'Lead — ページ導入文',
  },
  {
    name: 'typography.body.default',
    alias: 'size.m',
    cssVar: '--typography-body-default',
    px: TYPO_SIZE_PX.m,
    label: 'Default — 通常本文',
  },
  {
    name: 'typography.body.emphasis',
    alias: 'size.m',
    cssVar: '--typography-body-emphasis',
    px: TYPO_SIZE_PX.m,
    label: 'Emphasis — 意味的な強調（太さで区別）',
  },
  {
    name: 'typography.body.helper',
    alias: 'size.s',
    cssVar: '--typography-body-helper',
    px: TYPO_SIZE_PX.s,
    label: 'Helper — 入力欄の補足・状態説明',
  },
  {
    name: 'typography.body.caption',
    alias: 'size.xs',
    cssVar: '--typography-body-caption',
    px: TYPO_SIZE_PX.xs,
    label: 'Caption — 注釈・メタ情報',
  },
] as const

const SCALE_PRESETS = [
  { label: 'コンパクト (0.90)', value: 0.9 },
  { label: '標準 (1.00)', value: 1 },
  { label: 'ゆったり (1.12)', value: 1.12 },
] as const

const fmtPx = (value: number): string => `${Math.round(value * 10) / 10}px`

export default function Typography() {
  const [scale, setScale] = createSignal(1)

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Typography</h1>
        <p class="docs-page-lead">
          タイポグラフィは <strong>3 層構造</strong> です。単一のフォントスタック（
          <code>--typography-family-sans</code>）、5 段階のサイズスケール（
          <code>size</code>・<code>display</code>・<code>icon</code>）、意味別のロール（
          <code>title</code>・<code>body</code>）に分けて管理しています。値は論理 px
          を正本とし、Web・SwiftUI・Rust それぞれに適した単位で出力します。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">3 層構造と各環境への出力単位</h2>
        <div class="docs-tydiag-layers">
          <div class="docs-tydiag-layer">
            <span class="docs-tydiag-step">Layer 1</span>
            <strong>単一フォントスタック</strong>
            <code>--typography-family-sans</code>
            <p>Gen Interface JP（UI・本文）+ UDEV Gothic 35NF（等幅数字・Nerd icon）</p>
          </div>
          <div class="docs-tydiag-layer">
            <span class="docs-tydiag-step">Layer 2</span>
            <strong>5 段階スケール &amp; 調子</strong>
            <code>size / display / icon</code>
            <p>
              本文 {TYPO_SIZE_PX.xs}–{TYPO_SIZE_PX.xl}px・見出し {TYPO_DISPLAY_PX.xs}–
              {TYPO_DISPLAY_PX.xl}px・アイコン {TYPO_ICON_PX.xs}–{TYPO_ICON_PX.xl}px
            </p>
          </div>
          <div class="docs-tydiag-layer">
            <span class="docs-tydiag-step">Layer 3</span>
            <strong>意味的ロール</strong>
            <code>title.* / body.*</code>
            <p>
              <code>page</code> や <code>helper</code> など、役割名で下位スケールを参照
            </p>
          </div>
        </div>
        <div class="docs-tydiag-units">
          <div class="docs-tydiag-unit">
            <strong>Web (CSS)</strong>
            <code>rem × var(--typography-scale, 1)</code>
            <span>ブラウザの文字サイズ設定と動的倍率の両方に追従</span>
          </div>
          <div class="docs-tydiag-unit">
            <strong>SwiftUI</strong>
            <code>pt（論理ポイント）</code>
            <span>システム環境と同じ論理寸法でそのまま描画</span>
          </div>
          <div class="docs-tydiag-unit">
            <strong>Rust / GPUI</strong>
            <code>論理 px × Scale</code>
            <span>描画時に画面倍率を掛けて物理ピクセルへ変換</span>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Family — 単一のルートフォントスタック</h2>
        <p class="docs-page-helper">
          <strong>Gen Interface JP</strong> と <strong>UDEV Gothic 35NF</strong> の 2 段に汎用{' '}
          <code>sans-serif</code> を続けた 1 本だけで運用します。モードごとのフォント切替は行わず、
          <code>code</code>・<code>pre</code>・<code>kbd</code>{' '}
          などの等幅要素は同じスタックを参照して統一感と判読性を両立します。
        </p>
        <div class="cu-col cu-gap-m docs-typo-table">
          <article class="docs-typo-row">
            <div class="docs-typo-meta">
              <code>typography.family.sans</code>
              <span>ルートスタック（1 本のみ）</span>
              <small>'Gen Interface JP', 'UDEV Gothic 35NF', sans-serif</small>
            </div>
            <div
              class="docs-typo-sample"
              style={{ 'font-family': 'var(--typography-family-sans)' }}
            >
              見出し・本文・コード — Aa Bb 0123 漢字仮名
            </div>
          </article>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">倍率シミュレータ — --typography-scale</h2>
        <p class="docs-page-helper">
          基準値（<code>xs–xl</code>）は変えずに、<code>--typography-scale</code>{' '}
          で画面全体の文字サイズをまとめて拡大・縮小できます。下の本文スケールと見出しスケールが倍率に連動して変化します。
        </p>
        <div class="docs-rdiag-controls">
          <label class="docs-rdiag-slider" for="typo-scale-range">
            <span>
              倍率 <code>--typography-scale</code>: <strong>{scale().toFixed(2)}</strong>（本文{' '}
              <code>m</code> = {fmtPx(TYPO_SIZE_PX.m * scale())}）
            </span>
            <input
              id="typo-scale-range"
              type="range"
              min="0.8"
              max="1.25"
              step="0.02"
              value={scale()}
              onInput={(e) => setScale(Number.parseFloat(e.currentTarget.value))}
            />
          </label>
          <div class="docs-rdiag-preview-tags">
            <For each={SCALE_PRESETS}>
              {(preset) => (
                <button
                  type="button"
                  class="creo-btn"
                  data-size="xs"
                  data-variant={Math.abs(scale() - preset.value) < 0.005 ? 'primary' : 'secondary'}
                  onClick={() => setScale(preset.value)}
                >
                  {preset.label}
                </button>
              )}
            </For>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Size scale — 本文（5 段階）</h2>
        <p class="docs-page-helper">
          通常本文の基準です。中央（<code>m</code> = {TYPO_SIZE_VAL.m}）を既定として 2px 刻み（
          {TYPO_SIZE_PX.xs} / {TYPO_SIZE_PX.s} / {TYPO_SIZE_PX.m} / {TYPO_SIZE_PX.l} /{' '}
          {TYPO_SIZE_PX.xl}px）で並べています。各行は Editor Mode で個別に選択・調整できます。
        </p>
        <div class="docs-typo-sizes">
          <For each={SIZES}>
            {(s) => (
              <article
                class="creo-card docs-typo-size-row"
                data-padding="s"
                data-editor-fields={s.name}
                data-editor-selectable-id={s.name}
              >
                <code class="docs-typo-size-name">{s.name}</code>
                <span class="docs-typo-size-value">
                  {fmtPx(s.px * scale())}
                  {scale() === 1 ? (s.def ? ' (default)' : '') : ` (基準 ${s.value})`}
                </span>
                <span
                  class="docs-typo-size-sample"
                  style={{ 'font-size': `calc(${s.px / 16}rem * ${scale()})` }}
                >
                  creo-ui — {s.use}
                </span>
              </article>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Display scale — 見出し・ヒーロー（5 段階）</h2>
        <p class="docs-page-helper">
          本文とは独立した見出し用の軸です。中央（<code>m</code> = {TYPO_DISPLAY_VAL.m}
          ）を既定とし、ページタイトルからランディングの大見出しまでをカバーします。
        </p>
        <div class="docs-typo-sizes">
          <For each={DISPLAYS}>
            {(d) => (
              <div class="docs-typo-size-row">
                <code class="docs-typo-size-name">{d.name}</code>
                <span class="docs-typo-size-value">
                  {fmtPx(d.px * scale())}
                  {scale() === 1 ? (d.def ? ' (default)' : '') : ` (基準 ${d.value})`}
                </span>
                <span
                  class="docs-typo-size-sample"
                  style={{
                    'font-size': `calc(${d.px / 16}rem * ${scale()})`,
                    'line-height': '1.15',
                  }}
                >
                  {d.use}
                </span>
              </div>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Icon scale — アイコンサイズ（5 段階）</h2>
        <p class="docs-page-helper">
          本文の読みやすさではなく、視覚的な重さに合わせた別スケールです。空状態の既定は{' '}
          <code>l</code>（{TYPO_ICON_VAL.l}）です。
        </p>
        <div class="docs-typo-sizes">
          <For each={ICONS}>
            {(i) => (
              <div class="docs-typo-size-row">
                <code class="docs-typo-size-name">{i.name}</code>
                <span class="docs-typo-size-value">
                  {i.value}
                  {i.def ? ' (default)' : ''}
                </span>
                <span
                  class="docs-typo-size-sample"
                  style={{
                    'font-size': `var(${i.cssVar})`,
                    'font-family': 'var(--typography-family-sans)',
                    'line-height': '1',
                  }}
                >
                  {i.use}
                </span>
              </div>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Weight &amp; Line-height</h2>
        <p class="docs-page-helper">
          太さは 4 段階、行間は 3 段階です。見出しは <code>tight</code>（{TYPO_LH_VAL.tight}
          ）、通常本文は <code>normal</code>（{TYPO_LH_VAL.normal}）、長文は <code>relaxed</code>（
          {TYPO_LH_VAL.relaxed}）を使います。
        </p>
        <div class="docs-typo-weights">
          <For each={WEIGHTS}>
            {(w) => (
              <div class="docs-typo-weight-row">
                <code>{w.name}</code>
                <span class="docs-typo-weight-value">{w.value}</span>
                <span style={{ 'font-weight': `var(${w.cssVar})` }}>
                  {w.use} — あいうえお Aa 0123
                </span>
              </div>
            )}
          </For>
        </div>
        <div class="docs-tydiag-lh-grid">
          <For each={LINE_HEIGHTS}>
            {(lh) => (
              <article class="docs-tydiag-lh-card">
                <div class="docs-tydiag-lh-head">
                  <code>{lh.name}</code>
                  <span>{lh.value}</span>
                </div>
                <p style={{ 'line-height': `var(${lh.cssVar})` }}>
                  同じ 2
                  行の日本語テキストでも、行間トークンの違いで視線の流れやすさと密度が大きく変わります。
                </p>
                <small>{lh.use}</small>
              </article>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Semantic roles — title / body（各 5 段）</h2>
        <p class="docs-page-helper">
          直接 <code>size</code> や <code>display</code> を書く代わりに、役割名（
          <code>title.*</code> / <code>body.*</code>）を参照すると将来のスケール調整が波及します。
        </p>
        <div class="docs-typo-semantics">
          <For each={TITLES}>
            {(t) => (
              <div class="docs-typo-semantic-row">
                <div>
                  <code>{t.name}</code>
                  <span class="docs-tydiag-alias">
                    → {t.alias} ({t.px}px)
                  </span>
                </div>
                <span
                  class="docs-typo-semantic-sample"
                  style={{
                    'font-size': `var(${t.cssVar})`,
                    'line-height': `${TYPO_LH_VAL.tight}`,
                  }}
                >
                  {t.label}
                </span>
              </div>
            )}
          </For>
        </div>
        <div class="docs-typo-semantics" style={{ 'margin-top': 'var(--spacing-l)' }}>
          <For each={BODIES}>
            {(b) => (
              <div class="docs-typo-semantic-row">
                <div>
                  <code>{b.name}</code>
                  <span class="docs-tydiag-alias">
                    → {b.alias} ({b.px}px)
                  </span>
                </div>
                <span class="docs-typo-semantic-sample" style={{ 'font-size': `var(${b.cssVar})` }}>
                  {b.label}
                </span>
              </div>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">上書き方法 — ローカルフォントと全体倍率</h2>
        <p class="docs-page-helper">
          <code>--typography-family-sans</code> は CSS のカスケードでそのまま上書きできます。
          独自フォントを先頭に置いて既定スタックを残しておくと、未インストール環境でも安全にフォールバックします。
          設計の詳細は{' '}
          <a
            href="https://github.com/chronista-club/creo-ui/blob/main/docs/design/typography-system.md"
            target="_blank"
            rel="noopener noreferrer"
          >
            <code>docs/design/typography-system.md</code>
          </a>{' '}
          を参照してください。
        </p>
        <CodeBlock
          code={`/* (a) アプリ全体のフォントを先頭に追加 */
:root {
  --typography-family-sans: 'Mizolet', var(--typography-family-sans);
}

/* (b) 特定テーマのみ切替 */
[data-theme="oldschool-dark"] {
  --typography-family-sans: 'Departure Mono', var(--typography-family-sans);
}

/* (c) 特定ワークスペースのみ切替 */
.atelier-workspace {
  --typography-family-sans: 'iA Writer Quattro S', var(--typography-family-sans);
}

/* (d) 基準トークンを変えずに全体倍率だけ調整 */
:root {
  --typography-scale: 1.06;
}`}
        />
      </section>
    </>
  )
}
