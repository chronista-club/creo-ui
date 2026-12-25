import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { SpacingMarginDiagram, TokenAliasDiagram } from '../../ui/PrincipleDiagrams'
import { A } from '../../ui/RouterLink'
import { DimensionScale, type DimensionToken } from '../../ui/TokenList'
import {
  CONTAINER_VAL,
  GRID_COL_MIN_VAL,
  MARGIN_PX,
  MARGIN_VAL,
  SPACING_PX,
  SPACING_VAL,
  TARGET_VAL,
} from '../../ui/token-values'

const SPACING: readonly DimensionToken[] = [
  { name: 'spacing.xs', cssVar: '--spacing-xs', value: SPACING_VAL.xs, hint: 'アイコン・文字間' },
  { name: 'spacing.s', cssVar: '--spacing-s', value: SPACING_VAL.s, hint: '密な内側余白・小要素' },
  {
    name: 'spacing.m',
    cssVar: '--spacing-m',
    value: SPACING_VAL.m,
    hint: '標準（margin.m と結節）',
  },
  { name: 'spacing.l', cssVar: '--spacing-l', value: SPACING_VAL.l, hint: '広めのカード内余白' },
  { name: 'spacing.xl', cssVar: '--spacing-xl', value: SPACING_VAL.xl, hint: '大きな要素グループ' },
]

const MARGIN: readonly DimensionToken[] = [
  { name: 'margin.xs', cssVar: '--margin-xs', value: MARGIN_VAL.xs, hint: '段落・小ブロック間' },
  { name: 'margin.s', cssVar: '--margin-s', value: MARGIN_VAL.s, hint: 'コンパクトな段落区切り' },
  {
    name: 'margin.m',
    cssVar: '--margin-m',
    value: MARGIN_VAL.m,
    hint: '標準（spacing.m と結節）',
  },
  { name: 'margin.l', cssVar: '--margin-l', value: MARGIN_VAL.l, hint: 'セクション同士の区切り' },
  {
    name: 'margin.xl',
    cssVar: '--margin-xl',
    value: MARGIN_VAL.xl,
    hint: 'ヒーロー・ページ大区切り',
  },
]

const GAPS: readonly DimensionToken[] = [
  {
    name: 'layout.gap.tight',
    cssVar: '--layout-gap-tight',
    value: SPACING_VAL.xs,
    hint: '→ {spacing.xs}（アイコン＋文字、チップ列）',
  },
  {
    name: 'layout.gap.sibling',
    cssVar: '--layout-gap-sibling',
    value: SPACING_VAL.m,
    hint: '→ {spacing.m}（フォーム縦並び、カード一覧）',
  },
  {
    name: 'layout.gap.section',
    cssVar: '--layout-gap-section',
    value: MARGIN_VAL.l,
    hint: '→ {margin.l}（セクション間の区切り）',
  },
  {
    name: 'layout.gap.page',
    cssVar: '--layout-gap-page',
    value: MARGIN_VAL.xl,
    hint: '→ {margin.xl}（ヒーローやフッターの大区切り）',
  },
]

const TARGETS: readonly DimensionToken[] = [
  {
    name: 'layout.target.tap',
    cssVar: '--layout-target-tap',
    value: TARGET_VAL.tap,
    hint: 'タッチ操作の最小領域（Apple HIG 推奨）',
  },
  {
    name: 'layout.target.focus',
    cssVar: '--layout-target-focus',
    value: TARGET_VAL.focus,
    hint: 'デスクトップ・ポインター操作向け',
  },
  {
    name: 'layout.target.hit',
    cssVar: '--layout-target-hit',
    value: TARGET_VAL.hit,
    hint: '高密度ツールバー（ホバー補助あり）',
  },
]

const CONTAINERS = [
  { key: 'xs', val: CONTAINER_VAL.xs, pct: 37.5, note: '単独フォーム・小ダイアログ' },
  { key: 's', val: CONTAINER_VAL.s, pct: 50, note: '短い設定パネル・コンパクト閲覧' },
  { key: 'm', val: CONTAINER_VAL.m, pct: 60, note: '長文リーディング標準（60〜80文字行）' },
  { key: 'l', val: CONTAINER_VAL.l, pct: 80, note: 'ダッシュボード・表組み中心' },
  { key: 'xl', val: CONTAINER_VAL.xl, pct: 100, note: 'ワイド画面・ランディング全体' },
] as const

const ROLES = [
  {
    cat: 'spacing.*',
    range: `${SPACING_PX.xs}〜${SPACING_PX.xl}px（5 段階）`,
    role: '同じかたまり内部の隙間（密）',
    example: 'カード内 padding、フォーム項目間、ボタン内のアイコンと文字',
  },
  {
    cat: 'margin.*',
    range: `${MARGIN_PX.xs}〜${MARGIN_PX.xl}px（5 段階）`,
    role: '異なるブロック同士の区切り（疎）',
    example: 'セクション間、見出しブロック前後、ヒーローと本文の境界',
  },
  {
    cat: 'layout.gap.*',
    range: `${SPACING_PX.xs} / ${SPACING_PX.m} / ${MARGIN_PX.l} / ${MARGIN_PX.xl}px`,
    role: '用途名で参照する意味エイリアス',
    example: 'flexbox / grid の gap 指定（基本トークン変更に自動追従）',
  },
  {
    cat: 'layout.target.*',
    range: `${TARGET_VAL.hit} / ${TARGET_VAL.focus} / ${TARGET_VAL.tap}`,
    role: '操作しやすい最小ヒット領域（5 段階外）',
    example: 'ボタン高さ、アイコンボタン、インライン操作の当たり判定',
  },
] as const

const OVERRIDE_LAYERS: readonly {
  readonly step: string
  readonly code: string
  readonly effect: string
  readonly href?: string
  readonly linkLabel?: string
}[] = [
  {
    step: '1. スコープ密度スケール',
    code: 'data-density="compact"',
    effect: '要素の余白・隙間・最小高さを倍率（0.7×〜1.25×）で一括伸縮',
    href: '/foundations/density',
    linkLabel: 'Density mode を見る',
  },
  {
    step: '2. 基準トークンの上書き',
    code: ':root { --spacing-m: 20px; }',
    effect: 'var() 参照のままなので layout.gap.sibling など依存先も自動追従',
  },
  {
    step: '3. 部品単位の局所フック',
    code: '.my-card { --_card__pad: var(--spacing-l); }',
    effect: '他コンポーネントや密度計算を壊さず、特定の部品だけ調整',
  },
]

export default function Spacing() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Spacing &amp; Margin</h1>
        <p class="docs-page-lead">
          4px / 8px グリッドを土台に、<strong>要素同士のまとまり（spacing）</strong> と{' '}
          <strong>セクション間の呼吸（margin）</strong> を 2 系統に分けて管理します。どちらも中央の{' '}
          <code>{`m = ${SPACING_VAL.m}`}</code> で結節し、大きい段階（<code>l / xl</code>）では{' '}
          <code>margin</code> が大きく開きます（<A href="/foundations/principles">原則 02</A>
          ）。Web では <code>rem</code>{' '}
          で出力されるため、ブラウザの文字サイズ設定にも自然に追従します。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">スケールの結節と画面内での役割</h2>
        <SpacingMarginDiagram />
      </section>

      <section>
        <h2 class="docs-section-title">意味エイリアス（layout.gap.*）とのつながり</h2>
        <p class="docs-page-helper">
          実装コードでは数値の大小ではなく役割で選べる <code>layout.gap.*</code>{' '}
          の利用を推奨しています。基本トークンを 1
          箇所変えるだけで、参照先のギャップがすべて揃って追従します。
        </p>
        <TokenAliasDiagram />
      </section>

      <section>
        <h2 class="docs-section-title">操作領域（layout.target.*）とコンテナ幅</h2>
        <div class="docs-pdiag docs-pdiag-2col">
          <div class="docs-pdiag-panel">
            <div class="docs-pdiag-panel-head">
              <span>入れ子で見る最小ヒット領域</span>
            </div>
            <div class="docs-sdiag-targets">
              <div class="docs-sdiag-target-box is-tap">
                <span class="docs-sdiag-target-label">
                  <code>tap</code> {TARGET_VAL.tap}
                </span>
                <div class="docs-sdiag-target-box is-focus">
                  <span class="docs-sdiag-target-label">
                    <code>focus</code> {TARGET_VAL.focus}
                  </span>
                  <div class="docs-sdiag-target-box is-hit">
                    <span>
                      <code>hit</code> {TARGET_VAL.hit}
                    </span>
                  </div>
                </div>
              </div>
              <ul class="docs-sdiag-target-notes">
                <li>
                  <strong>tap（{TARGET_VAL.tap}）</strong>: タッチ端末や主要ボタンの標準最小高さ
                </li>
                <li>
                  <strong>focus（{TARGET_VAL.focus}）</strong>: デスクトップ向け操作コントロール
                </li>
                <li>
                  <strong>hit（{TARGET_VAL.hit}）</strong>: 高密度ツールバーの補助アイコン
                </li>
              </ul>
            </div>
          </div>

          <div class="docs-pdiag-panel">
            <div class="docs-pdiag-panel-head">
              <span>コンテナ幅（layout.container.*）</span>
              <code>
                col-min: {GRID_COL_MIN_VAL.xs}〜{GRID_COL_MIN_VAL.xl}
              </code>
            </div>
            <div class="docs-sdiag-containers">
              <For each={CONTAINERS}>
                {(c) => (
                  <div class="docs-sdiag-cont-row">
                    <code>{c.key}</code>
                    <div class="docs-sdiag-cont-track">
                      <div class="docs-sdiag-cont-fill" style={{ width: `${c.pct}%` }} />
                    </div>
                    <span>{c.val}</span>
                    <small>{c.note}</small>
                  </div>
                )}
              </For>
            </div>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">基準値の上書きとスケール変更（3 段階）</h2>
        <p class="docs-page-helper">
          <code>spacing</code> と <code>margin</code> の基準値は、用途に合わせて次の 3
          つの階層で柔軟に調整できます。
        </p>
        <div class="docs-sdiag-overrides">
          <For each={OVERRIDE_LAYERS}>
            {(layer) => (
              <div class="docs-sdiag-override-card">
                <strong>{layer.step}</strong>
                <code>{layer.code}</code>
                <p>{layer.effect}</p>
                {layer.href && (
                  <A href={layer.href} class="docs-sdiag-override-link">
                    {layer.linkLabel} →
                  </A>
                )}
              </div>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">カテゴリ別の役割一覧</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">カテゴリ</th>
                <th class="creo-table-cell">値の範囲</th>
                <th class="creo-table-cell">役割</th>
                <th class="creo-table-cell">主な使いどころ</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={ROLES}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.cat}</code>
                    </th>
                    <td class="creo-table-cell">
                      <code>{row.range}</code>
                    </td>
                    <td class="creo-table-cell">{row.role}</td>
                    <td class="creo-table-cell">{row.example}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブトークン一覧</h2>
        <h3 class="docs-subsection-title">spacing（要素同士の隙間・内側余白）</h3>
        <DimensionScale tokens={SPACING} type="spacing" card />
        <h3 class="docs-subsection-title">margin（ブロック同士の区切り）</h3>
        <DimensionScale tokens={MARGIN} type="spacing" card />
        <h3 class="docs-subsection-title">layout.gap（意味エイリアス）</h3>
        <DimensionScale tokens={GAPS} type="spacing" card />
        <h3 class="docs-subsection-title">layout.target（操作領域）</h3>
        <DimensionScale tokens={TARGETS} type="spacing" card />
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`/* CSS — 役割エイリアスと基本トークン */
.card {
  padding: var(--spacing-m);            /* ${SPACING_VAL.m}（標準内側余白） */
  gap: var(--layout-gap-sibling);       /* → var(--spacing-m) */
}
section + section {
  margin-top: var(--layout-gap-section); /* → var(--margin-l) = ${MARGIN_VAL.l} */
}

/* 基準値の上書き（依存エイリアスも自動追従） */
:root {
  --spacing-m: 20px;
}

/* スコープ単位の密度変更・部品フック */
.toolbar { --_btn__pad-x: var(--spacing-s); }

/* SwiftUI */
.padding(CreoUITokens.spacingM)         // 16pt（内側余白）
.padding(.top, CreoUITokens.marginL)    // 40pt（セクション間）

/* Rust（生描画は Scale で物理 px 化） */
let pad = scale.px(creo_ui::tokens::SPACING_M); // 16.0 × scale_factor`}
        />
      </section>
    </>
  )
}
