import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

type AxisRow = {
  readonly useCase: string
  readonly formula: string
  readonly visible: string
  readonly implementation: string
}

const OPERATIONAL: readonly AxisRow[] = [
  {
    useCase: 'Card 内 button',
    formula: 'parent radius.m (8px) - parent padding spacing.m (18px) → calc',
    visible:
      '親 padding が大きい (18 > 8) ため child radius が負数 (-10px) になり、結果は 0 (sharp) になります。親 radius を radius.l (17.5px) に格上げして padding を spacing.s (8px) に抑えると 9.5px の丸みを確保できます。',
    implementation: '`concentric("var(--radius-l)", "var(--spacing-s)")` → calc(17.5 - 8) = 9.5px',
  },
  {
    useCase: 'Modal / Dialog 内 panel',
    formula: 'parent radius.l (17.5px) - parent padding spacing.l (24px) → calc',
    visible:
      'radius.l - spacing.l = -6.5px、さらに最大値の radius.xl (21.5px) でも 21.5 - 24 = -2.5px と負数になります。丸みを残すには padding を spacing.m (18px) 以下に下げて child = 3.5px (radius.xs) とします。',
    implementation:
      '`concentric("var(--radius-xl)", "var(--spacing-m)")` → calc(21.5 - 18) = 3.5px',
  },
  {
    useCase: 'Hero card 内 nested card',
    formula: 'parent radius.xl (21.5px) - parent padding spacing.s (8px) → calc',
    visible:
      'child radius = 13.5px となり、hero の柔らかい外形に内側の panel が同心円で並びます（spacing.l = 24px の場合は 21.5 - 24 = -2.5px となるため注意が必要です）。',
    implementation:
      '`concentric("var(--radius-xl)", "var(--spacing-s)")` → calc(21.5 - 8) = 13.5px',
  },
  {
    useCase: 'Avatar 内 status dot',
    formula: 'avatar = radius.full (pill)、dot は formula 不要 (= radius.full で同心円)',
    visible: '両方 pill / circle のため formula 計算は不要で、子 dot も radius.full を採用します。',
    implementation: 'special semantic radius.full の dogfood、 formula 適用外',
  },
] as const

type RubricItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RUBRIC: readonly RubricItem[] = [
  {
    category: 'Apple HIG / visionOS 26 spec',
    criteria: [
      'iOS 16+ で SwiftUI cornerRadius は default で concentric を internal 計算',
      'visionOS 26 (2025-06 announcement) で container-concentric が formal spec 化',
      'real-time lensing / specular highlights を含む Liquid Glass の foundation',
      'creo-ui は Web (CSS calc) / Apple (SwiftUI default) / Rust (手計算 + concentric helper) で articulate',
    ],
  },
  {
    category: 'Formula (子 radius = 親 radius - 親 padding)',
    criteria: [
      '親 radius > 親 padding の関係を保つ (negative child radius は anti-pattern)',
      '親 radius が小さい (m=8px) 場合、padding を spacing.xs (4px) 以下にするか、親 radius を l (17.5px) に上げて設計',
      'multi-level nesting (grandparent → parent → child) は各 level で再帰計算',
      'special radius (none / full) では formula 適用外',
    ],
  },
  {
    category: 'Helper API (@chronista-club/creo-ui-editor-host)',
    criteria: [
      '`concentric(parentRadius, padding)` — string (CSS length) を受けて calc() string を返す',
      '`concentricTokens(radiusKey, paddingKey, opts?)` — token key の shortcut',
      'CSS 計算 ベース (build-time ではなく runtime) — token 切替で自動追従',
      'Swift / Rust では native cornerRadius が default concentric (Web 専用 helper)',
    ],
  },
  {
    category: 'Anti-pattern',
    criteria: [
      'Inverse concentric (子 radius > 親 radius) — 子が親に「食い込む」視覚的違和感',
      'Random radius nesting (formula 無視) — 同心円が崩れて「角に押される」不快感',
      'Padding が radius を上回る (negative child) — clamp(0, ...) 等で safety 必須',
      'Multi-level で formula 切れる (途中で hardcode 値) — design system articulate 違反',
    ],
  },
] as const

type FormulaRow = {
  readonly parentRadius: string
  readonly parentPadding: string
  readonly childRadius: string
  readonly note: string
}

const FORMULA_TABLE: readonly FormulaRow[] = [
  {
    parentRadius: 'radius.m (8px)',
    parentPadding: 'spacing.xs (4px)',
    childRadius: 'calc(8 - 4) = 4px (radius.s)',
    note: 'card 内 button / inline element — gentle nesting',
  },
  {
    parentRadius: 'radius.l (17.5px)',
    parentPadding: 'spacing.s (8px)',
    childRadius: 'calc(17.5 - 8) = 9.5px',
    note: 'modal / card 内 panel — 9.5px は token に無いが calc で調和',
  },
  {
    parentRadius: 'radius.xl (21.5px)',
    parentPadding: 'spacing.m (18px)',
    childRadius: 'calc(21.5 - 18) = 3.5px (radius.xs)',
    note: 'hero card 内 nested card — 最小の丸み (3.5px) を確保',
  },
  {
    parentRadius: 'radius.xl (21.5px)',
    parentPadding: 'spacing.l (24px)',
    childRadius: 'calc(21.5 - 24) = -2.5px (負数 → 0px 扱い)',
    note: '不整合例: spacing.l (24px) が radius.xl (21.5px) を上回るため直角化 (padding を m 以下に調整)',
  },
  {
    parentRadius: 'radius.full (pill)',
    parentPadding: 'spacing.xs (4px)',
    childRadius: 'radius.full (pill 維持)',
    note: 'pill 内 inline element — special semantic、formula 適用外',
  },
] as const

export default function ConcentricCorner() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Concentric corner</h1>
        <p class="docs-page-lead">
          Apple HIG (iOS 16+ / visionOS 26) で formal に articulate された{' '}
          <strong>「親子同心円 radius」</strong> の慣習です。子 radius = 親 radius - 親 padding の
          formula で機械的に揃えます。creo-ui では <A href="/foundations/principles">Principles</A>{' '}
          原則 04 (Concentric corners) として SSOT 化しており、{' '}
          <code>@chronista-club/creo-ui-editor-host</code> の <code>concentric()</code> /{' '}
          <code>concentricTokens()</code> helper が CSS calc を articulate します。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Concentric operational definition — 4 axis</h2>
        <p class="docs-page-helper">
          各 use-case を <strong>Use-case (nesting パターン)</strong> ×{' '}
          <strong>Formula (計算式)</strong> × <strong>Visible (見え方)</strong> ×{' '}
          <strong>Implementation (実装方法)</strong> で articulate します。「padding を radius
          より小さく設計する」という設計時の constraint を意識した judge path へ shift します。
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">Use-case</th>
                <th class="creo-table-cell">Formula</th>
                <th class="creo-table-cell">Visible</th>
                <th class="creo-table-cell">Implementation</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={OPERATIONAL}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.useCase}</code>
                    </th>
                    <td class="creo-table-cell">{row.formula}</td>
                    <td class="creo-table-cell">{row.visible}</td>
                    <td class="creo-table-cell">
                      <code>{row.implementation}</code>
                    </td>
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
          Apple HIG / visionOS 26 spec 準拠 / formula 適用 / helper 使用 / anti-pattern 回避の 4
          軸で rubric を articulate しています。PR review で nested radius を持つ component
          はこの基準と照合します。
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
        <h2 class="docs-section-title">Formula table — 主要 nesting パターン</h2>
        <p class="docs-page-helper">
          radius × padding の主要組み合わせと結果の child radius です。設計時の reference table
          として参照してください。
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">親 radius</th>
                <th class="creo-table-cell">親 padding</th>
                <th class="creo-table-cell">子 radius (formula 結果)</th>
                <th class="creo-table-cell">Note</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={FORMULA_TABLE}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.parentRadius}</code>
                    </th>
                    <td class="creo-table-cell">
                      <code>{row.parentPadding}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.childRadius}</code>
                    </td>
                    <td class="creo-table-cell">{row.note}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Live demo — concentric vs anti-pattern</h2>
        <p class="docs-page-helper">
          左は concentric (子 radius が親に追従)、右は anti-pattern (子 radius が独立し不調和)
          の例です。Header の theme switcher で 4 family を切り替えても concentric は維持されます
          (token alias が calc に bind されています)。
        </p>
        <div
          class="docs-component-preview"
          style={{
            display: 'grid',
            'grid-template-columns': 'repeat(2, 1fr)',
            gap: 'var(--spacing-l)',
          }}
        >
          {/* Concentric (good) */}
          <article
            class="creo-card"
            style={{
              padding: 'var(--spacing-s)',
              'border-radius': 'var(--radius-xl)',
            }}
          >
            <div
              style={{
                'border-radius': 'calc(var(--radius-xl) - var(--spacing-s))',
                background: 'var(--color-brand-primary-subtle)',
                padding: 'var(--spacing-m)',
                color: 'var(--color-text-primary)',
                'font-size': 'var(--typography-body-default)',
                'text-align': 'center',
              }}
            >
              <strong>✓ Concentric</strong>
              <br />
              parent radius xl (21.5px) - padding s (8px) = child 13.5px
            </div>
          </article>

          {/* Anti-pattern */}
          <article
            class="creo-card"
            style={{
              padding: 'var(--spacing-s)',
              'border-radius': 'var(--radius-xl)',
            }}
          >
            <div
              style={{
                'border-radius': 'var(--radius-l)',
                background:
                  'color-mix(in oklch, var(--color-semantic-error-subtle) 60%, transparent)',
                padding: 'var(--spacing-m)',
                color: 'var(--color-text-primary)',
                'font-size': 'var(--typography-body-default)',
                'text-align': 'center',
              }}
            >
              <strong>✗ Anti-pattern</strong>
              <br />
              parent radius xl (21.5px), child radius l (17.5px、random で食い込む)
            </div>
          </article>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`/* CSS — calc() で articulate */
.parent {
  border-radius: var(--radius-xl); /* 21.5px */
  padding: var(--spacing-m);       /* 18px (spacing-l=24px だと 21.5-24=-2.5px で負数) */
}
.parent .child {
  border-radius: max(0px, calc(var(--radius-xl) - var(--spacing-m))); /* 3.5px */
}

/* TS helper (@chronista-club/creo-ui-editor-host) */
import { concentric, concentricTokens } from '@chronista-club/creo-ui-editor-host'

// String 引数版
concentric('var(--radius-xl)', 'var(--spacing-m)')
// → 'calc(var(--radius-xl) - var(--spacing-m))' (= 3.5px)

// Token key shortcut 版
concentricTokens('xl', 'm')
// → 'calc(var(--radius-xl) - var(--spacing-m))'

// Custom prefix
concentricTokens('xl', 'm', { radiusPrefix: '--my-radius-', paddingPrefix: '--my-pad-' })

/* Apple SwiftUI — default で concentric */
.cornerRadius(CreoUITokens.radiusXl)  // 子が同 modifier で nested の場合 default 計算

/* Rust (手計算) */
let parent_radius = creo_ui::tokens::RADIUS_XL;   // 21.5
let parent_padding = creo_ui::tokens::SPACING_M; // 18.0 (SPACING_L=24.0 だと -2.5)
let child_radius = (parent_radius - parent_padding).max(0.0);  // 3.5`}
        />
      </section>
    </>
  )
}
