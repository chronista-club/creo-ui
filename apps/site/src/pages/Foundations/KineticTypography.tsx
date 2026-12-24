import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

type AxisRow = {
  readonly utility: string
  readonly trigger: string
  readonly effect: string
  readonly useCase: string
}

const OPERATIONAL: readonly AxisRow[] = [
  {
    utility: '.creo-kinetic-hero',
    trigger: ':hover',
    effect: 'letter-spacing 詰め → 開く / font-weight 700 → 800 / font-variation-settings slnt -2',
    useCase: 'Hero headline / landing CTA / hero card title — interactive emphasis',
  },
  {
    utility: '.creo-kinetic-gradient',
    trigger: 'static (no animation)',
    effect: 'brand primary → secondary の linear-gradient で text 塗り (background-clip: text)',
    useCase: 'Hero brand identity / promotional headline — visual anchor (mint→violet 等)',
  },
  {
    utility: '.creo-kinetic-reveal',
    trigger: 'page load (animation forwards)',
    effect: 'opacity 0 + translateY 8px → 1 + 0 (modal-enter mapping)、data-delay で staggered',
    useCase: 'Page hero on landing / onboarding / staggered reveal — choreographed entry',
  },
] as const

type RubricItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RUBRIC: readonly RubricItem[] = [
  {
    category: 'Display 限定 (avoid path)',
    criteria: [
      '本文・長文リーディング領域での使用禁止 — long-form reading では typography stability が最優先',
      'テキスト編集・執筆領域での使用禁止 — 入力体験は static で集中させ、kinetic による疲労を防止',
      '通常アプリ UI は抑制的に — 限定 hover effect (button hover の transform 等) のみ',
      'ログ・コード・ターミナル領域では完全禁止 — 等幅数字やグリッドの判読性・安定性を優先',
    ],
  },
  {
    category: 'Variable font 対応',
    criteria: [
      'font-variation-settings は variable font (Inter Variable / Roboto Flex / Recursive) 採用時のみ機能',
      'fallback non-variable font では variation 無視、ただし transition は他 property (letter-spacing 等) で機能',
      'wght / slnt / wdth axis を tokenize する場合は別 token group で articulate (将来)',
      '現在は単一 root font stack (--typography-family-sans) に一本化されているため、consumer 側の font override で variable font を使う場合に自動適用',
    ],
  },
  {
    category: 'Reduced-motion 適合 (a11y baseline)',
    criteria: [
      'prefers-reduced-motion: reduce で kinetic effects を全て無効化',
      'ただし *static* effect (gradient text) は維持 (motion ではないため)',
      'reveal animation は opacity 1 + transform none に固定',
      'reduced-motion でも visual hierarchy は維持される設計',
    ],
  },
  {
    category: 'Motion mapping coordination',
    criteria: [
      'kinetic transition は motion mapping (--motion-mapping-frame-morph-duration / -easing) を参照',
      'reveal animation は --motion-mapping-modal-enter-* を参照',
      'hardcode duration 禁止、全部 mapping token bind',
      'token tune で全 kinetic effect が同期 (原則 03 dogfood)',
    ],
  },
] as const

export default function KineticTypography() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Kinetic typography</h1>
        <p class="docs-page-lead">
          2026 dynamic typography trend を <strong>display 限定</strong> で articulate
          しています。単一 root font stack (<code>--typography-family-sans</code>) の上で、hero /
          landing / onboarding で「文字が呼吸する」visual anchor として機能しますが、
          <A href="/foundations/typography">本文・執筆・ログ等の読み書き領域</A>
          への侵食は禁止しています (long-form reading の stability 優先)。motion mapping
          と連携し、reduced-motion では安全に degrade します。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Live preview — 3 utility class</h2>
        <p class="docs-page-helper">
          各 utility class の visual demo です。Tab / hover / page reload で trigger を試せます。
        </p>

        <div class="docs-preview-row-label">creo-kinetic-hero (hover で variation)</div>
        <div
          class="docs-component-preview"
          style={{ padding: 'var(--spacing-xl)', 'text-align': 'center' }}
        >
          <h2 class="creo-kinetic-hero">Hover me, breathe</h2>
        </div>

        <div class="docs-preview-row-label">creo-kinetic-gradient (brand identity gradient)</div>
        <div
          class="docs-component-preview"
          style={{ padding: 'var(--spacing-xl)', 'text-align': 'center' }}
        >
          <h2 class="creo-kinetic-gradient">Creo Identity</h2>
        </div>

        <div class="docs-preview-row-label">creo-kinetic-reveal (page load animation)</div>
        <div
          class="docs-component-preview"
          style={{
            padding: 'var(--spacing-xl)',
            'text-align': 'center',
            display: 'flex',
            'flex-direction': 'column',
            gap: 'var(--spacing-s)',
          }}
        >
          <h3 class="creo-kinetic-reveal" style={{ 'font-size': 'var(--typography-display-s)' }}>
            First line
          </h3>
          <h3
            class="creo-kinetic-reveal"
            data-delay="1"
            style={{ 'font-size': 'var(--typography-display-s)' }}
          >
            Staggered second
          </h3>
          <h3
            class="creo-kinetic-reveal"
            data-delay="2"
            style={{ 'font-size': 'var(--typography-display-s)' }}
          >
            Staggered third
          </h3>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Kinetic operational definition — 4 axis</h2>
        <p class="docs-page-helper">
          各 utility を <strong>Utility class</strong> × <strong>Trigger (発動条件)</strong> ×{' '}
          <strong>Effect (効果)</strong> × <strong>Use-case</strong> で articulate しています。
          「いつ、どう動くか」を意図的に articulate するため、random な kinetic effect 適用は NG
          です。
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">Utility</th>
                <th class="creo-table-cell">Trigger</th>
                <th class="creo-table-cell">Effect</th>
                <th class="creo-table-cell">Use-case</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={OPERATIONAL}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.utility}</code>
                    </th>
                    <td class="creo-table-cell">{row.trigger}</td>
                    <td class="creo-table-cell">{row.effect}</td>
                    <td class="creo-table-cell">{row.useCase}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">派生要件 — operational から rubric へ</h2>
        <p class="docs-page-helper">
          Display 限定 articulate / Variable font 対応 / Reduced-motion 適合 / Motion mapping
          coordination の 4 軸で rubric を articulate しています。PR review で kinetic effect
          追加時に照合します。
        </p>
        <dl class="docs-rubric">
          <For each={RUBRIC}>
            {(item) => (
              <>
                <dt>
                  <code>{item.category}</code>
                </dt>
                <dd>
                  <ul>
                    <For each={item.criteria}>{(c) => <li>{c}</li>}</For>
                  </ul>
                </dd>
              </>
            )}
          </For>
        </dl>
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`<!-- Hover で variation -->
<h1 class="creo-kinetic-hero">Hero title</h1>

<!-- Brand gradient text -->
<h1 class="creo-kinetic-gradient">Creo Identity</h1>

<!-- Page load reveal (staggered) -->
<h1 class="creo-kinetic-reveal">First line</h1>
<h2 class="creo-kinetic-reveal" data-delay="1">Second line</h2>
<p class="creo-kinetic-reveal" data-delay="2">Third line</p>

<!-- ❌ Anti-pattern: 本文・長文リーディング領域への適用 -->
<article class="memory-content">
  <p class="creo-kinetic-hero">  <!-- 本文領域で kinetic は禁止 -->
    Long-form reading text...
  </p>
</article>

<!-- ✅ Display 限定 -->
<header class="hero">
  <h1 class="creo-kinetic-hero">Display title</h1>  <!-- hero / display ↑ -->
</header>
<article class="memory-content">
  <p>Long-form reading text...</p>  <!-- static、 stability 優先 -->
</article>`}
        />
      </section>
    </>
  )
}
