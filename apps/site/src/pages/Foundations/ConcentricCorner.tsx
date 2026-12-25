import { createMemo, createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { ConcentricDiagram } from '../../ui/PrincipleDiagrams'
import { A } from '../../ui/RouterLink'
import { RADIUS_PX, RADIUS_VAL, SPACING_PX, SPACING_VAL } from '../../ui/token-values'

type RadiusTier = 'm' | 'l' | 'xl'
type PaddingTier = 'xs' | 's' | 'm'

const PARENT_RADII: readonly RadiusTier[] = ['m', 'l', 'xl']
const PARENT_PADDINGS: readonly PaddingTier[] = ['xs', 's', 'm']

const tokenNameForPx = (px: number): string | null => {
  if (px === RADIUS_PX.none) return 'radius.none'
  if (px === RADIUS_PX.xs) return 'radius.xs'
  if (px === RADIUS_PX.s) return 'radius.s'
  if (px === RADIUS_PX.m) return 'radius.m'
  if (px === RADIUS_PX.l) return 'radius.l'
  if (px === RADIUS_PX.xl) return 'radius.xl'
  return null
}

const GOLDEN_PAIRS = [
  {
    scene: 'カード内のタグ・小枠',
    parentR: 'm',
    padding: 's',
    child: RADIUS_PX.m - SPACING_PX.s,
    note: '標準カードでそのまま成立する最小の入れ子',
  },
  {
    scene: 'モーダル内の情報パネル',
    parentR: 'l',
    padding: 's',
    child: RADIUS_PX.l - SPACING_PX.s,
    note: 'ゆったりしたカード同士の二重構造に最適',
  },
  {
    scene: 'モーダル内の入力枠',
    parentR: 'l',
    padding: 'm',
    child: RADIUS_PX.l - SPACING_PX.m,
    note: '標準余白（16px）でも負数にならず揃う',
  },
  {
    scene: 'ヒーロー面内のカード',
    parentR: 'xl',
    padding: 'm',
    child: RADIUS_PX.xl - SPACING_PX.m,
    note: '主役コンテナと標準カード（radius.m）の組み合わせ',
  },
  {
    scene: '広い余白のステージ内要素',
    parentR: 'xl',
    padding: 'l',
    child: RADIUS_PX.xl - SPACING_PX.l,
    note: '24px の厚い余白でも内側に 4px の丸みが残る',
  },
] as const

export default function ConcentricCorner() {
  const [parentR, setParentR] = createSignal<RadiusTier>('xl')
  const [parentP, setParentP] = createSignal<PaddingTier>('m')

  const diff = createMemo(() => Math.max(0, RADIUS_PX[parentR()] - SPACING_PX[parentP()]))
  const matched = createMemo(() => tokenNameForPx(diff()))

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Concentric corner</h1>
        <p class="docs-page-lead">
          入れ子になったカードやダイアログで、
          <strong>子の角丸 ＝ max(0px, 親の角丸 − 親の余白)</strong> に揃えるルールです（
          <A href="/foundations/principles">原則 04</A> / Apple HIG）。
          <code>creo-ui</code> の <code>radius</code>（{RADIUS_VAL.xs} / {RADIUS_VAL.s} /{' '}
          {RADIUS_VAL.m} / {RADIUS_VAL.l} / {RADIUS_VAL.xl}）と <code>spacing</code>（
          {SPACING_VAL.xs} / {SPACING_VAL.s} / {SPACING_VAL.m} / {SPACING_VAL.l}
          ）は、主要な入れ子パターンが整数トークン同士で噛み合うように設計されています。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">同心円になる理由</h2>
        <ConcentricDiagram />
      </section>

      <section>
        <h2 class="docs-section-title">黄金ペア早見図（トークン同士でピタッと一致）</h2>
        <p class="docs-page-helper">
          親の角丸から親の余白を引いた値が、そのまま既存の <code>radius.*</code>{' '}
          トークンに着地する代表的な組み合わせです。
        </p>
        <div class="docs-pdiag">
          <div class="docs-cdiag-pairs">
            <For each={GOLDEN_PAIRS}>
              {(p) => (
                <div class="docs-cdiag-pair-row">
                  <span class="docs-cdiag-pair-scene">{p.scene}</span>
                  <div class="docs-cdiag-pair-eq">
                    <code>{`radius.${p.parentR} (${RADIUS_VAL[p.parentR]})`}</code>
                    <span>−</span>
                    <code>{`spacing.${p.padding} (${SPACING_VAL[p.padding]})`}</code>
                    <span>＝</span>
                    <strong class="docs-pdiag-badge">{`${p.child}px (${tokenNameForPx(p.child) ?? 'custom'})`}</strong>
                  </div>
                  <small>{p.note}</small>
                </div>
              )}
            </For>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブ比較シミュレータ</h2>
        <p class="docs-page-helper">
          親の角丸と内側余白を切り替えて、同心円（左）と「親子で同じ角丸を指定した例」（右）の角の余白バランスを見比べてみてください。
        </p>
        <div class="docs-pdiag">
          <div class="docs-rdiag-controls">
            <div class="cu-row cu-wrap cu-gap-xs" style={{ 'align-items': 'center' }}>
              <span class="docs-cdiag-ctrl-label">親 radius:</span>
              <For each={PARENT_RADII}>
                {(r) => (
                  <button
                    type="button"
                    class="creo-btn"
                    data-variant={parentR() === r ? 'primary' : 'secondary'}
                    data-size="s"
                    aria-pressed={parentR() === r ? 'true' : 'false'}
                    onClick={() => setParentR(r)}
                  >
                    {`${r} (${RADIUS_VAL[r]})`}
                  </button>
                )}
              </For>
            </div>
            <div class="cu-row cu-wrap cu-gap-xs" style={{ 'align-items': 'center' }}>
              <span class="docs-cdiag-ctrl-label">親 padding:</span>
              <For each={PARENT_PADDINGS}>
                {(p) => (
                  <button
                    type="button"
                    class="creo-btn"
                    data-variant={parentP() === p ? 'primary' : 'secondary'}
                    data-size="s"
                    aria-pressed={parentP() === p ? 'true' : 'false'}
                    onClick={() => setParentP(p)}
                  >
                    {`${p} (${SPACING_VAL[p]})`}
                  </button>
                )}
              </For>
            </div>
          </div>

          <div class="docs-pdiag-2col">
            {/* OK */}
            <div class="docs-pdiag-panel is-good">
              <div class="docs-pdiag-panel-head">
                <span class="docs-pdiag-status is-ok">OK：同心円</span>
                <code>{`子 = ${diff()}px${matched() ? ` (${matched()})` : ''}`}</code>
              </div>
              <div
                class="docs-cdiag-sim-outer"
                style={{
                  'border-radius': `var(--radius-${parentR()})`,
                  padding: `var(--spacing-${parentP()})`,
                }}
              >
                <div
                  class="docs-cdiag-sim-inner is-ok"
                  style={{
                    'border-radius': `max(0px, calc(var(--radius-${parentR()}) - var(--spacing-${parentP()})))`,
                  }}
                >
                  <strong>
                    {RADIUS_VAL[parentR()]} − {SPACING_VAL[parentP()]} = {diff()}px
                  </strong>
                  <span>角のカーブに沿って余白幅が均一になります</span>
                </div>
              </div>
            </div>

            {/* NG */}
            <div class="docs-pdiag-panel">
              <div class="docs-pdiag-panel-head">
                <span class="docs-pdiag-status is-bad">NG：同じ角丸を指定</span>
                <code>{`子 = ${RADIUS_VAL[parentR()]}`}</code>
              </div>
              <div
                class="docs-cdiag-sim-outer"
                style={{
                  'border-radius': `var(--radius-${parentR()})`,
                  padding: `var(--spacing-${parentP()})`,
                }}
              >
                <div
                  class="docs-cdiag-sim-inner is-bad"
                  style={{ 'border-radius': `var(--radius-${parentR()})` }}
                >
                  <strong>{`親も子も ${RADIUS_VAL[parentR()]}`}</strong>
                  <span>斜め角の隙間が広がり、浮いて見えます</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">設計時のチェックポイント</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">項目</th>
                <th class="creo-table-cell">ルール</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <tr class="creo-table-row">
                <th class="creo-table-cell">負数の防止</th>
                <td class="creo-table-cell">
                  親の余白が角丸を上回る場合（例：<code>m 12px − m 16px</code>）は{' '}
                  <code>max(0px, calc(...))</code> で直角（<code>0px</code>）に安全に丸めます。
                </td>
              </tr>
              <tr class="creo-table-row">
                <th class="creo-table-cell">スケール追従</th>
                <td class="creo-table-cell">
                  CSS の <code>calc()</code> なら実行時に計算されるため、<code>--radius-scale</code>{' '}
                  や <code>--spacing-*</code> を上書きしても子の角丸が自動追従します。
                </td>
              </tr>
              <tr class="creo-table-row">
                <th class="creo-table-cell">適用対象外</th>
                <td class="creo-table-cell">
                  特殊値の <code>radius.none</code>（0px）と <code>radius.full</code>
                  （アバター・ピル形状）は計算式を通さず形状をそのまま保ちます。
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`/* CSS — 動的計算で --radius-scale 変更にも追従 */
.parent {
  border-radius: var(--radius-xl); /* 28px × --radius-scale */
  padding: var(--spacing-m);       /* 16px */
}
.parent > .child {
  border-radius: max(0px, calc(var(--radius-xl) - var(--spacing-m))); /* 12px */
}

/* TypeScript ヘルパー (@chronista-club/creo-ui-editor-host) */
import { concentric, concentricTokens } from '@chronista-club/creo-ui-editor-host'

concentric('var(--radius-xl)', 'var(--spacing-m)')
// → 'calc(var(--radius-xl) - var(--spacing-m))'

concentricTokens('l', 's')
// → 'calc(var(--radius-l) - var(--spacing-s))' (= 12px)

/* Rust（生描画での計算例） */
let parent_r = creo_ui::tokens::RADIUS_XL; // 28.0
let pad      = creo_ui::tokens::SPACING_M; // 16.0
let child_r  = (parent_r - pad).max(0.0);  // 12.0`}
        />
      </section>
    </>
  )
}
