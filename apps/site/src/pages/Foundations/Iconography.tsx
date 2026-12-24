import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'
import { TYPO_ICON_PX, TYPO_ICON_VAL } from '../../ui/token-values'

type PathwayRow = {
  readonly pathway: string
  readonly badge: string
  readonly source: string
  readonly offline: string
  readonly useCase: string
}

const PATHWAYS: readonly PathwayRow[] = [
  {
    pathway: 'SHARED / SYSTEM（creo:*）',
    badge: 'root 同梱・共通 70',
    source: 'icons/catalog.json + icons/svg/（Phosphor 素材）',
    offline: '完全オフライン（Web / Swift / GPUI で同一絵柄）',
    useCase: 'ナビゲーション・操作ボタン・設定・検索などの共通 UI アイコン',
  },
  {
    pathway: '専門 7 registry（registry/*）',
    badge: 'サブパス・計 173',
    source: 'Iconify 厳選セット（STATUS / EDITOR / BRAND / MOTION / FLAG / EMOJI / FILETYPE）',
    offline: 'サブパス import 時に addCollection() で自動登録',
    useCase: 'ブランドロゴ・国旗・絵文字・ファイル種別・スピナーなどの専門アイコン',
  },
  {
    pathway: '.creo-ui-icon（CSS のみ）',
    badge: '超軽量・単色',
    source: 'UDEV Gothic 35NF（Nerd Font グリフ、currentColor 追従）',
    offline: 'フォント同梱環境では追加 JS・通信ゼロ',
    useCase: '高密度リストや文字と同じ流れに並ぶ補助マーク',
  },
] as const

const SIZES = [
  {
    key: 'xs',
    token: 'typography.icon.xs',
    value: TYPO_ICON_VAL.xs,
    px: TYPO_ICON_PX.xs,
    visualSize: '極小インライン',
    useCase: '本文行内の補助マーク・高密度リストの先頭',
  },
  {
    key: 's',
    token: 'typography.icon.s (default)',
    value: TYPO_ICON_VAL.s,
    px: TYPO_ICON_PX.s,
    visualSize: '小（既定）',
    useCase: 'ボタン・入力欄・チップの先頭アイコン、ツールバー操作',
  },
  {
    key: 'm',
    token: 'typography.icon.m',
    value: TYPO_ICON_VAL.m,
    px: TYPO_ICON_PX.m,
    visualSize: '中',
    useCase: 'リスト項目の強調・小さな状態アイコン',
  },
  {
    key: 'l',
    token: 'typography.icon.l',
    value: TYPO_ICON_VAL.l,
    px: TYPO_ICON_PX.l,
    useCase: '空状態の既定・カード見出し・機能紹介',
    visualSize: '大',
  },
  {
    key: 'xl',
    token: 'typography.icon.xl',
    value: TYPO_ICON_VAL.xl,
    px: TYPO_ICON_PX.xl,
    visualSize: '特大',
    useCase: '空状態（大）・ヒーロー装飾・オンボーディング',
  },
] as const

const VARIANTS = ['primary', 'secondary', 'success', 'warning', 'error', 'info', 'muted'] as const

type RuleItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RULES: readonly RuleItem[] = [
  {
    category: '5 段階サイズスケール',
    criteria: [
      'サイズは typography.icon.{xs,s,m,l,xl} の 5 段階に統一します（sm / md / lg 命名は使いません）。',
      '中央の s（24px）がボタン・ツールバーの既定です。',
      '本文スケールとは独立し、視覚的な重さに応じた広い幅（16–96px）を持ちます。',
    ],
  },
  {
    category: '経路の選び方',
    criteria: [
      'Web・SwiftUI・GPUI で同じ絵柄を揃えたい操作アイコンは SHARED（creo:*）を使います。',
      'ブランド・国旗・絵文字など必要な画面だけで使いたいアイコンは registry/* をサブパス import します。',
      '文字と同じ流れに並ぶ単色・高密度の記号には .creo-ui-icon を使います。',
      'registry 外の Iconify 名を文字列で直接渡した場合のみオンライン取得となるため、オフライン必須箇所では避けます。',
    ],
  },
  {
    category: '色の追従',
    criteria: [
      '単色アイコンは currentColor を既定とし、親要素の文字色やテーマ切替に追従させます。',
      '.creo-ui-icon は data-variant で primary / success / warning / error などの意味色へ切り替えられます。',
      '多色 SVG（国旗・絵文字など）はそのまま表示し、色コードの直書きは避けます。',
    ],
  },
  {
    category: 'アクセシビリティ',
    criteria: [
      '装飾目的のアイコンには aria-hidden="true" を付け、読み上げ対象から外します。',
      'アイコンのみのボタンなど機能を持つ場合は aria-label を必ず指定します。',
      '単独アイコンボタンのタップ領域は 44px 以上を確保します。',
    ],
  },
] as const

export default function Iconography() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Iconography</h1>
        <p class="docs-page-lead">
          アイコンは用途と配布範囲に応じて <strong>3 つの経路</strong> を用意しています。
          Web・SwiftUI・GPUI で絵柄を揃える <strong>共通 70 アイコン</strong>、必要な分だけ
          サブパスで同梱する <strong>専門 7 レジストリ（オフライン自動登録）</strong>、 そして追加
          JS 不要の <strong>CSS グリフ</strong> です。サイズは{' '}
          <A href="/foundations/typography">typography.icon</A> の 5 段階を共有します。 一覧は{' '}
          <A href="/icons">Icons（70 shared）</A> から検索できます。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">3 経路パイプライン（オフライン対応と配布単位）</h2>
        <div class="docs-icdiag-lanes">
          <For each={PATHWAYS}>
            {(lane) => (
              <article class="docs-icdiag-lane">
                <span class="docs-icdiag-badge">{lane.badge}</span>
                <strong>{lane.pathway}</strong>
                <p>
                  <b>ソース:</b> {lane.source}
                </p>
                <p>
                  <b>動作:</b> {lane.offline}
                </p>
                <p>
                  <b>用途:</b> {lane.useCase}
                </p>
              </article>
            )}
          </For>
        </div>
        <p class="docs-page-helper">
          なお、<code>SHARED</code> や <code>registry/*</code> に含まれない Iconify 名（例:{' '}
          <code>ph:book-open</code>）を文字列で直接渡した場合のみ、実行時に Iconify
          からオンデマンド取得されます。
        </p>
      </section>

      <section>
        <h2 class="docs-section-title">Size scale — typography.icon（5 段階）</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">トークン</th>
                <th class="creo-table-cell">値</th>
                <th class="creo-table-cell">大きさ</th>
                <th class="creo-table-cell">主な用途</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={SIZES}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.token}</code>
                    </th>
                    <td class="creo-table-cell">
                      <code>
                        {row.px / 16}rem ({row.value})
                      </code>
                    </td>
                    <td class="creo-table-cell">{row.visualSize}</td>
                    <td class="creo-table-cell">{row.useCase}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブプレビュー — 5 サイズ × 7 カラーバリアント</h2>
        <div class="docs-preview-row-label">
          <code>&lt;CreoIcon name=&#123;SHARED.star&#125; /&gt;</code>（Web / Swift / GPUI
          共通カタログ）
        </div>
        <div class="docs-component-preview docs-icdiag-preview-grid">
          <For each={SIZES}>
            {(s) => (
              <div class="docs-icdiag-tile">
                <CreoIcon name={SHARED.star} size={s.px} />
                <code>
                  {s.key} ({s.value})
                </code>
              </div>
            )}
          </For>
        </div>

        <div class="docs-preview-row-label" style={{ 'margin-top': 'var(--spacing-l)' }}>
          <code>.creo-ui-icon</code>（CSS のみ・5 サイズ）
        </div>
        <div class="docs-component-preview docs-icdiag-preview-grid">
          <For each={SIZES}>
            {(s) => (
              <div class="docs-icdiag-tile">
                <span class="creo-ui-icon" data-size={s.key} aria-hidden="true">
                  ★
                </span>
                <code>
                  {s.key} ({s.value})
                </code>
              </div>
            )}
          </For>
        </div>

        <div class="docs-preview-row-label" style={{ 'margin-top': 'var(--spacing-l)' }}>
          <code>.creo-ui-icon</code> カラーバリアント（<code>data-variant</code>）
        </div>
        <div class="docs-component-preview docs-icdiag-preview-grid">
          <For each={VARIANTS}>
            {(variant) => (
              <div class="docs-icdiag-tile">
                <span class="creo-ui-icon" data-size="m" data-variant={variant} aria-hidden="true">
                  ●
                </span>
                <code>{variant}</code>
              </div>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">設計ルールとアクセシビリティ</h2>
        <dl class="docs-rubric">
          <For each={RULES}>
            {(item) => (
              <>
                <dt>{item.category}</dt>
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
          code={`// 1) 共通 70 アイコン（root 同梱・通信不要・Swift/GPUI と同一絵柄）
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
<CreoIcon name={SHARED.microphone} size={24} />

// 2) 専門 registry（サブパス import で自動登録・通信不要）
import { BRAND } from '@chronista-club/creo-ui-icons/registry/brand'
<CreoIcon name={BRAND.github} size={20} />

// 3) CSS のみ（単色グリフ・currentColor 追従）
<span class="creo-ui-icon" data-size="l" data-variant="success" aria-hidden="true">✓</span>

// アクセシビリティ: アイコンのみのボタンには aria-label を指定
<button type="button" class="creo-btn" aria-label="お気に入りに追加">
  <CreoIcon name={SHARED.star} size={20} />
</button>`}
        />
      </section>
    </>
  )
}
