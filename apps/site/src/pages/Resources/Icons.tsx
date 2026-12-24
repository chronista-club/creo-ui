import { CreoIcon, type IconName, SYSTEM } from '@chronista-club/creo-ui-icons'
import { BRAND } from '@chronista-club/creo-ui-icons/registry/brand'
import { EDITOR } from '@chronista-club/creo-ui-icons/registry/editor'
import { EMOJI } from '@chronista-club/creo-ui-icons/registry/emoji'
import { FILETYPE } from '@chronista-club/creo-ui-icons/registry/filetype'
import { FLAG } from '@chronista-club/creo-ui-icons/registry/flag'
import { MOTION } from '@chronista-club/creo-ui-icons/registry/motion'
import { STATUS } from '@chronista-club/creo-ui-icons/registry/status'
import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

interface CategorySpec {
  name: string
  registry: Record<string, IconName>
  source: string
  description?: string
}

const CATEGORIES: readonly CategorySpec[] = [
  {
    name: 'System',
    registry: SYSTEM as Record<string, IconName>,
    source: 'phosphor (SHARED) / mingcute',
    description: 'navigation / common UI control 用 — close / search / menu / settings 等',
  },
  {
    name: 'Status',
    registry: STATUS as Record<string, IconName>,
    source: 'mingcute / svg-spinners',
    description: 'success / error / warning / info / loading の汎用 state expression',
  },
  {
    name: 'Editor',
    registry: EDITOR as Record<string, IconName>,
    source: 'codicon',
    description: 'text edit / format / shortcut / keyboard 系',
  },
  {
    name: 'Brand',
    registry: BRAND as Record<string, IconName>,
    source: 'simple-icons',
    description: '外部 service / framework のロゴ — github / npm / discord / framework logos',
  },
  {
    name: 'Motion',
    registry: MOTION as Record<string, IconName>,
    source: 'mingcute',
    description: 'play / pause / forward / record 等 transport control',
  },
  {
    name: 'Flag',
    registry: FLAG as Record<string, IconName>,
    source: 'flagpack',
    description: '国旗 (i18n / locale UI 用)',
  },
  {
    name: 'Emoji',
    registry: EMOJI as Record<string, IconName>,
    source: 'noto',
    description: '感情 / decorative ピクト',
  },
  {
    name: 'Filetype',
    registry: FILETYPE as Record<string, IconName>,
    source: 'bi / codicon',
    description: '拡張子 → アイコン (file explorer / upload UI 用)',
  },
]

export default function Icons() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Resources</p>
        <h1>Icons</h1>
        <p class="docs-page-lead">
          Iconify-based icon adapter (<code>@chronista-club/creo-ui-icons</code>) です。8 つの
          semantic category に整理された universal registry を提供します。{' '}
          <code>{'<CreoIcon name="..." size={24} />'}</code> で render し、色は{' '}
          <code>currentColor</code> 経由で <A href="/foundations/color">creo-ui token</A>{' '}
          に追従します。
        </p>
      </header>

      <For each={CATEGORIES}>
        {(cat) => (
          <section class="docs-icons-category">
            <header class="cu-row cu-between cu-gap-s docs-icons-category-head">
              <h3>{cat.name}</h3>
              <span class="docs-icons-source">{cat.source}</span>
            </header>
            {cat.description && <p class="docs-icons-category-desc">{cat.description}</p>}
            <div class="docs-icons-grid">
              <For each={Object.entries(cat.registry)}>
                {([key, iconName]) => (
                  <div class="docs-icons-cell" title={iconName}>
                    <CreoIcon name={iconName} size={28} />
                    <code class="docs-icons-key">{key}</code>
                  </div>
                )}
              </For>
            </div>
          </section>
        )}
      </For>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`import { CreoIcon } from '@chronista-club/creo-ui-icons'
import { STATUS } from '@chronista-club/creo-ui-icons/registry/status'

// Registry の semantic key 経由 (推奨)
<CreoIcon name={STATUS.success} size={24} />
<CreoIcon name={STATUS.error} size={32} />

// 直接 iconify name を渡す
<CreoIcon name="mingcute:check-circle-line" size={24} />

// token 連動
<CreoIcon
  name={STATUS.success}
  size={24}
  color="var(--color-semantic-success)"
/>

// Rotate / flip
<CreoIcon name={SYSTEM.arrowRight} rotate={90} />
<CreoIcon name={EDITOR.bold} flip="horizontal" />`}
        />
      </section>

      <section>
        <h2 class="docs-section-title">設計</h2>
        <ul class="docs-bullet-list">
          <li>
            <strong>Iconify Web Component</strong> (<code>iconify-icon</code>) を thin wrap
            しており、customElements + currentColor で <code>1em</code> を default
            サイズとしています
          </li>
          <li>
            Registry は <code>const</code> map で <strong>tree-shake が効きます</strong> — 使った
            key だけが bundle に乗ります (registry import は metadata のみ、svg は CDN
            から取得します)
          </li>
          <li>
            8 category は <strong>semantic 分類</strong> (icon set 横断) です — 「success」は
            mingcute から、「github」は logos からというように、同じ意味で違う source
            を統合しています
          </li>
          <li>
            将来的な platform abstract: SwiftUI / Rust 側でも同じ semantic key 経由で SF Symbols /
            別 set に backing を切替える予定です (multi-platform parity)
          </li>
        </ul>
      </section>
    </>
  )
}
