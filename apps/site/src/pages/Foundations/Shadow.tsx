import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'

type ElevationRow = {
  readonly token: string
  readonly zDepth: string
  readonly layer: string
  readonly floatiness: string
  readonly context: string
}

const OPERATIONAL: readonly ElevationRow[] = [
  {
    token: 'none',
    zDepth: 'z=0（平面）',
    layer: '背景と同じ面',
    floatiness: '0（固定）',
    context: 'リセット・表のセル・平坦なグリッド面',
  },
  {
    token: 's',
    zDepth: 'z=1（わずかに浮く）',
    layer: 'ホバーや状態のヒント',
    floatiness: '1（微細）',
    context: 'サイドバー項目やチップのホバー・選択中セグメント',
  },
  {
    token: 'm',
    zDepth: 'z=2（中程度の浮き）',
    layer: 'カード浮き・ポップオーバー層',
    floatiness: '2（浮上）',
    context: 'カードホバー・ドロップダウン・ツールチップ',
  },
  {
    token: 'l',
    zDepth: 'z=3（高い浮き）',
    layer: 'シート・ドロワー層',
    floatiness: '3（浮遊）',
    context: 'サイドドロワー・ボトムシート・オーバーレイパネル',
  },
  {
    token: 'xl',
    zDepth: 'z=4（最前面）',
    layer: 'モーダル・最注目層',
    floatiness: '4（強調）',
    context: 'モーダルダイアログ・画面全体を覆う確認ダイアログ',
  },
] as const

const SHADOW_PRIMITIVES = [
  {
    name: 'shadow.none',
    cssVar: '--shadow-none',
    z: 'z=0',
    hint: '影なし（明示リセット）',
  },
  {
    name: 'shadow.s',
    cssVar: '--shadow-s',
    z: 'z=1',
    hint: '微細な浮き・ホバーの合図',
  },
  {
    name: 'shadow.m',
    cssVar: '--shadow-m',
    z: 'z=2',
    hint: 'カードホバー・ポップオーバー（既定）',
  },
  {
    name: 'shadow.l',
    cssVar: '--shadow-l',
    z: 'z=3',
    hint: 'シート・ドロワー・オーバーレイ',
  },
  {
    name: 'shadow.xl',
    cssVar: '--shadow-xl',
    z: 'z=4',
    hint: 'モーダル・最前面の面',
  },
] as const

const ELEVATION_TOKENS = [
  {
    name: '--elevation-0',
    hint: '平面（影なし）',
  },
  {
    name: '--elevation-1',
    hint: '上辺ハイライト + 弱い影',
  },
  {
    name: '--elevation-2',
    hint: '上辺ハイライト + 中程度の影',
  },
  {
    name: '--elevation-3',
    hint: '上辺ハイライト + 深い影',
  },
  {
    name: '--elevation-well',
    hint: '内向きの影（窪み・トラック）',
  },
  {
    name: '--elevation-glow-brand-subtle',
    hint: 'ブランド色の控えめな発光',
  },
] as const

type RuleItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RULES: readonly RuleItem[] = [
  {
    category: '2 層モデルの使い分け',
    criteria: [
      '--shadow-{none,s,m,l,xl} は DTCG トークン（tokens/shadow/scale.json）が生成する固定の影です。',
      '--elevation-{0..3} / --elevation-well は _elevation.css が定義するテーマ適応層です。上辺ハイライト（--elevation-border-light）と --color-shadow-base / -strong を合成します。',
      '通常コンポーネントではテーマの明暗に自動追従する --elevation-* を優先し、固定影が必要な場面で --shadow-* を使います。',
    ],
  },
  {
    category: 'Z-depth の一貫性',
    criteria: [
      '「影を少し大きくするか」ではなく「どの Z 階層に置くか（z=0〜4）」で段階を選びます。',
      '同じ画面の中で同じ階層にある要素は同じ段階を共有し、逆転させません。',
      '新しい段階を増やすのは意味のある階層区別が生じた場合のみにします。',
    ],
  },
  {
    category: '視認性とアクセシビリティ',
    criteria: [
      '影だけで面の境界や階層を伝えず、必ず border や背景色の明度差を併用します。',
      'ダークテーマでは --color-shadow-base / -strong が強まり、ライトテーマでは控えめになります。',
      'ホバー時の影の切り替えには motion トークンを使い、prefers-reduced-motion では遷移を無効化します。',
    ],
  },
] as const

export default function Shadow() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Shadow</h1>
        <p class="docs-page-lead">
          影と奥行きは <strong>2 層モデル</strong> で構成しています。固定プリミティブの{' '}
          <code>--shadow-{'{none,s,m,l,xl}'}</code> と、テーマの明暗・上辺ハイライトに追従する{' '}
          <code>--elevation-{'{0..3}'}</code>・<code>--elevation-well</code> です。
          大きさの印象ではなく、どの奥行き階層（z=0〜4）に置くかで段階を選びます。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Z-depth 階段モデル（z=0〜4）</h2>
        <div class="docs-shdiag-stairs">
          <For each={SHADOW_PRIMITIVES}>
            {(step, idx) => (
              <div
                class="docs-shdiag-step"
                style={{
                  'margin-top': `${(4 - idx()) * 10}px`,
                  'box-shadow': `var(${step.cssVar})`,
                }}
              >
                <span class="docs-shdiag-z">{step.z}</span>
                <code>{step.name}</code>
                <small>{step.hint}</small>
              </div>
            )}
          </For>
        </div>
        <div class="docs-shdiag-a11y">
          <strong>アクセシビリティ原則:</strong>{' '}
          影は補助的な奥行き表現です。低コントラスト環境やテーマ切替時にも面の境界を見失わないよう、必ず{' '}
          <code>border</code> や背景色の段差を組み合わせてください。
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブプレビュー — 固定プリミティブとテーマ適応層</h2>
        <div class="docs-preview-row-label">
          Layer 1: <code>--shadow-*</code>（tokens/shadow/scale.json の固定値）
        </div>
        <div class="docs-shadow-grid">
          <For each={SHADOW_PRIMITIVES}>
            {(s) => (
              <article class="docs-shadow-card" style={{ 'box-shadow': `var(${s.cssVar})` }}>
                <code class="docs-shadow-name">{s.name}</code>
                <code class="docs-shadow-var">{s.cssVar}</code>
                <p class="docs-shadow-hint">{s.hint}</p>
              </article>
            )}
          </For>
        </div>

        <div class="docs-preview-row-label" style={{ 'margin-top': 'var(--spacing-xl)' }}>
          Layer 2: <code>--elevation-*</code>（テーマの影色 + 上辺ハイライトを合成）
        </div>
        <div class="docs-shadow-grid">
          <For each={ELEVATION_TOKENS}>
            {(e) => (
              <article class="docs-shadow-card" style={{ 'box-shadow': `var(${e.name})` }}>
                <code class="docs-shadow-name">{e.name}</code>
                <p class="docs-shadow-hint">{e.hint}</p>
              </article>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">階層ごとの定義一覧</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">段階</th>
                <th class="creo-table-cell">奥行き</th>
                <th class="creo-table-cell">視覚層</th>
                <th class="creo-table-cell">浮遊感</th>
                <th class="creo-table-cell">主な用途</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={OPERATIONAL}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.token}</code>
                    </th>
                    <td class="creo-table-cell">{row.zDepth}</td>
                    <td class="creo-table-cell">{row.layer}</td>
                    <td class="creo-table-cell">{row.floatiness}</td>
                    <td class="creo-table-cell">{row.context}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">設計ルール</h2>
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
          code={`/* テーマ適応の elevation（通常のコンポーネントはこちらを推奨） */
.surface-card {
  border: 1px solid var(--color-surface-border-subtle);
  box-shadow: var(--elevation-1);
  transition: box-shadow var(--motion-mapping-hover-duration)
    var(--motion-mapping-hover-easing);
}
.surface-card:hover {
  box-shadow: var(--elevation-2);
}

/* 固定プリミティブ（z-depth を直接指定する場面） */
.modal-panel {
  box-shadow: var(--shadow-xl);
}

/* 窪み（入力欄やスライダートラック） */
.well-track {
  box-shadow: var(--elevation-well);
}`}
        />
      </section>
    </>
  )
}
