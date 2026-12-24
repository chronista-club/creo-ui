import { CUButton } from '@chronista-club/creo-ui/controls'
import { CUEdgeShell } from '@chronista-club/creo-ui/shells'
import { createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

const PARITY_ROWS = [
  {
    concept: '外枠（EdgeShell）',
    web: 'CUEdgeShell',
    swift: 'CUEdgeShell',
    gpui: 'CreoEdgeShell',
    note: 'up / left / center / right / down の 5 領域。未指定の枠は幅・高さ 0 に畳まれます。',
  },
  {
    concept: 'サイドレール（Rail）',
    web: 'CURail',
    swift: 'CURail（0秒ホバーピル付き）',
    gpui: 'shells / rail',
    note: '48px アイコン列 + 展開 peek。leftEdge / rightEdge で自動反転し、常に center 側へ開きます。',
  },
  {
    concept: '本文領域（PageShell）',
    web: 'CUPageShell',
    swift: '標準 VStack + padding',
    gpui: 'Region + scroll',
    note: 'maxWidth と reduced-motion 対応の入場アニメーションを備えます。',
  },
  {
    concept: '2 カラム（FacetGrid）',
    web: 'CUFacetGrid',
    swift: 'NavigationSplitView 等',
    gpui: '2D split / stack',
    note: '920px 以下で自動的に 1 カラムへ折り返します。',
  },
  {
    concept: '時間視点切替（StageLens）',
    web: '設計共通語彙',
    swift: 'CUStageLens / CUStageLensPicker',
    gpui: '—',
    note: 'Compose / Perform / Produce の 3 視点を切り替えるコントロールです。',
  },
  {
    concept: 'ピン留めタブバー',
    web: '—',
    swift: 'CUPinnableTabBar / CUPinnableTabState',
    gpui: '—',
    note: 'ピン留め × N + 追従プレビュー × 1 のタブバーと純粋状態モデルです。',
  },
  {
    concept: '常駐ツール棚（CreoRack）',
    web: 'Editor Link 経由で接続',
    swift: '—',
    gpui: 'CreoRack / RackFaceplate',
    note: 'Live / Idle トグルと折り畳み設定 [⚙] を統合した操作ラックです。',
  },
] as const

export default function ShellsPage() {
  const [showUp, setShowUp] = createSignal(true)
  const [showLeft, setShowLeft] = createSignal(true)
  const [showRight, setShowRight] = createSignal(false)
  const [showDown, setShowDown] = createSignal(false)

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Components · Layout</p>
        <h1>App Layout（画面の枠組み）</h1>
        <p class="docs-page-lead">
          アプリの「上下左右の帯（ヘッダ・サイドバー・インスペクタ・ステータスバー）」と
          「中央の本文」を揃えるための枠組み部品です。コード上では{' '}
          <code>@chronista-club/creo-ui/shells</code>（<code>CUEdgeShell</code>・<code>CURail</code>
          ・<code>CUPageShell</code>）として提供しており、
          このドキュメントサイト自体も同じ部品で組まれています。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">触って確かめる — 実 CUEdgeShell プレビュー</h2>
        <div class="creo-card cu-col cu-gap-m" data-variant="outlined" data-padding="m">
          <fieldset
            class="cu-row cu-wrap cu-gap-xs"
            style={{ border: 0, margin: 0, padding: 0 }}
            aria-label="表示する枠を切り替え"
          >
            <CUButton
              variant={showUp() ? 'primary' : 'secondary'}
              size="s"
              pressed={showUp()}
              onClick={() => setShowUp((v) => !v)}
            >
              上: Header（upEdge）
            </CUButton>
            <CUButton
              variant={showLeft() ? 'primary' : 'secondary'}
              size="s"
              pressed={showLeft()}
              onClick={() => setShowLeft((v) => !v)}
            >
              左: サイドバー（leftEdge）
            </CUButton>
            <CUButton
              variant={showRight() ? 'primary' : 'secondary'}
              size="s"
              pressed={showRight()}
              onClick={() => setShowRight((v) => !v)}
            >
              右: パネル（rightEdge）
            </CUButton>
            <CUButton
              variant={showDown() ? 'primary' : 'secondary'}
              size="s"
              pressed={showDown()}
              onClick={() => setShowDown((v) => !v)}
            >
              下: ステータス（downEdge）
            </CUButton>
          </fieldset>

          <div
            style={{
              height: '220px',
              border: '1px solid var(--color-surface-border)',
              'border-radius': 'var(--radius-m)',
              overflow: 'hidden',
              background: 'var(--color-surface-bg-subtle)',
            }}
          >
            <CUEdgeShell
              upEdge={
                showUp() ? (
                  <div
                    style={{
                      padding: 'var(--spacing-xs) var(--spacing-m)',
                      'border-bottom': '1px solid var(--color-surface-border)',
                      background: 'var(--color-surface-surface)',
                      'font-size': 'var(--typography-size-xs)',
                    }}
                  >
                    <strong>upEdge</strong> — Header / グローバル操作
                  </div>
                ) : undefined
              }
              leftEdge={
                showLeft() ? (
                  <div
                    style={{
                      width: '128px',
                      height: '100%',
                      padding: 'var(--spacing-s)',
                      'border-right': '1px solid var(--color-surface-border)',
                      background: 'var(--color-surface-surface)',
                      'font-size': 'var(--typography-size-xs)',
                    }}
                  >
                    <strong>leftEdge</strong>
                    <div class="docs-pkg-code">Rail + peek</div>
                  </div>
                ) : undefined
              }
              rightEdge={
                showRight() ? (
                  <div
                    style={{
                      width: '128px',
                      height: '100%',
                      padding: 'var(--spacing-s)',
                      'border-left': '1px solid var(--color-surface-border)',
                      background: 'var(--color-surface-surface)',
                      'font-size': 'var(--typography-size-xs)',
                    }}
                  >
                    <strong>rightEdge</strong>
                    <div class="docs-pkg-code">Inspector 等</div>
                  </div>
                ) : undefined
              }
              downEdge={
                showDown() ? (
                  <div
                    style={{
                      padding: 'var(--spacing-xs) var(--spacing-m)',
                      'border-top': '1px solid var(--color-surface-border)',
                      background: 'var(--color-surface-surface)',
                      'font-size': 'var(--typography-size-xs)',
                    }}
                  >
                    <strong>downEdge</strong> — Status / Utility
                  </div>
                ) : undefined
              }
            >
              <div
                style={{
                  height: '100%',
                  display: 'flex',
                  'flex-direction': 'column',
                  'align-items': 'center',
                  'justify-content': 'center',
                  gap: '4px',
                  padding: 'var(--spacing-m)',
                  background: 'var(--color-brand-primary-subtle)',
                  'font-size': 'var(--typography-size-xs)',
                  'text-align': 'center',
                }}
              >
                <strong>center（本文領域）</strong>
                <span class="docs-pkg-code">OFF にした枠は 0px に畳まれ、中央が広がります</span>
              </div>
            </CUEdgeShell>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">プラットフォーム横断の対応表</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell" scope="col">
                  概念
                </th>
                <th class="creo-table-cell" scope="col">
                  Web
                </th>
                <th class="creo-table-cell" scope="col">
                  Apple (SwiftUI)
                </th>
                <th class="creo-table-cell" scope="col">
                  Rust (GPUI)
                </th>
                <th class="creo-table-cell" scope="col">
                  役割
                </th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={PARITY_ROWS}>
                {(row) => (
                  <tr class="creo-table-row">
                    <td class="creo-table-cell">
                      <strong>{row.concept}</strong>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.web}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.swift}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.gpui}</code>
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
        <h2 class="docs-section-title">Web での最小構成</h2>
        <CodeBlock
          code={`import '@chronista-club/creo-ui/tokens.css'
import '@chronista-club/creo-ui/components.css'
import '@chronista-club/creo-ui/shells/index.css'
import { CUEdgeShell, CUPageShell, CURail } from '@chronista-club/creo-ui/shells'

<CUEdgeShell
  upEdge={<Header />}
  leftEdge={<CURail registry={rails} pathname={pathname} onNavigate={navigate} />}
>
  <CUPageShell>
    <article>{props.children}</article>
  </CUPageShell>
</CUEdgeShell>`}
        />
        <p class="docs-page-helper">
          → ルート遷移の法則（<code>selectRailId</code>）や角の規律は{' '}
          <A href="/concepts/layers">Layers</A> や{' '}
          <A href="/foundations/concentric-corner">Concentric corner</A>{' '}
          もあわせて参照してください。
        </p>
      </section>
    </>
  )
}
