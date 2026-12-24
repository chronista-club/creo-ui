import { createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'
import { DimensionScale, type DimensionToken } from '../../ui/TokenList'
import { RADIUS_PX, RADIUS_VAL, SPACING_VAL } from '../../ui/token-values'

const RADII: readonly DimensionToken[] = [
  {
    name: 'radius.none',
    cssVar: '--radius-none',
    value: RADIUS_VAL.none,
    hint: '直角リセット（特殊値）',
  },
  {
    name: 'radius.xs',
    editorField: 'radius.xs',
    cssVar: '--radius-xs',
    value: RADIUS_VAL.xs,
    hint: 'チップ・タグ・同心円の内側',
  },
  {
    name: 'radius.s',
    editorField: 'radius.s',
    cssVar: '--radius-s',
    value: RADIUS_VAL.s,
    hint: 'ボタン・入力欄・操作部品',
  },
  {
    name: 'radius.m',
    editorField: 'radius.m',
    cssVar: '--radius-m',
    value: RADIUS_VAL.m,
    hint: 'カード・ポップオーバー（標準）',
  },
  {
    name: 'radius.l',
    editorField: 'radius.l',
    cssVar: '--radius-l',
    value: RADIUS_VAL.l,
    hint: 'モーダル・ドロワー・上位面',
  },
  {
    name: 'radius.xl',
    editorField: 'radius.xl',
    cssVar: '--radius-xl',
    value: RADIUS_VAL.xl,
    hint: 'ヒーロー面・大きな舞台',
  },
  {
    name: 'radius.full',
    cssVar: '--radius-full',
    value: RADIUS_VAL.full,
    hint: 'ピル・アバター（特殊値・伸縮対象外）',
  },
]

const LADDER = [
  { key: 'none', val: RADIUS_VAL.none, role: 'リセット', surface: '表組み・格子' },
  { key: 'xs', val: RADIUS_VAL.xs, role: '最小', surface: 'タグ・チップ' },
  { key: 's', val: RADIUS_VAL.s, role: '操作部品', surface: 'ボタン・入力' },
  { key: 'm', val: RADIUS_VAL.m, role: '標準（既定）', surface: 'カード・枠' },
  { key: 'l', val: RADIUS_VAL.l, role: '上位面', surface: 'モーダル・シート' },
  { key: 'xl', val: RADIUS_VAL.xl, role: '最大', surface: 'ヒーロー面' },
  { key: 'full', val: RADIUS_VAL.full, role: '完全丸み', surface: 'ピル・円形' },
] as const

const SCALE_PRESETS = [
  { label: 'シャープ (0)', value: 0 },
  { label: '控えめ (0.6)', value: 0.6 },
  { label: '標準 (1.0)', value: 1 },
  { label: '柔らかめ (1.35)', value: 1.35 },
] as const

const USAGE_ROWS = [
  {
    token: 'radius.none',
    val: RADIUS_VAL.none,
    shape: '直角（伸縮対象外）',
    use: 'データ表・技術図・厳密な格子',
  },
  {
    token: 'radius.xs',
    val: RADIUS_VAL.xs,
    shape: 'ごく控えめな丸み',
    use: 'タグ・チップ・同心円の内側要素',
  },
  {
    token: 'radius.s',
    val: RADIUS_VAL.s,
    shape: '操作対象らしい丸み',
    use: 'ボタン・入力欄・セレクト',
  },
  {
    token: 'radius.m',
    val: RADIUS_VAL.m,
    shape: '親しみやすい標準の丸み',
    use: 'カード・メニュー・ポップオーバー',
  },
  {
    token: 'radius.l',
    val: RADIUS_VAL.l,
    shape: '包み込む上位面の丸み',
    use: 'モーダル・ドロワー・ダイアログ',
  },
  {
    token: 'radius.xl',
    val: RADIUS_VAL.xl,
    shape: '画面を象徴する大きな丸み',
    use: 'ヒーローカード・導入ステージ',
  },
  {
    token: 'radius.full',
    val: RADIUS_VAL.full,
    shape: 'ピル・真円（伸縮対象外）',
    use: 'アバター・バッジ・ピルボタン',
  },
] as const

export default function Radius() {
  const [scale, setScale] = createSignal(1)

  const scaledPx = (base: number) => `${Math.round(base * scale() * 10) / 10}px`

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Radius</h1>
        <p class="docs-page-lead">
          角丸は 5 段階（<code>xs: {RADIUS_VAL.xs}</code> / <code>s: {RADIUS_VAL.s}</code> /{' '}
          <code>m: {RADIUS_VAL.m}</code> / <code>l: {RADIUS_VAL.l}</code> /{' '}
          <code>xl: {RADIUS_VAL.xl}</code>）と両端の特殊値（<code>none</code> / <code>full</code>
          ）の計 7 ステップです。4px グリッドに沿って定義しているため、余白（
          <code>
            {SPACING_VAL.s} / {SPACING_VAL.m} / 24px
          </code>
          ）と組み合わせた <A href="/foundations/concentric-corner">同心円の角丸</A>{' '}
          が整数のトークン値同士で綺麗に揃います。さらに <code>--radius-scale</code> 変数 1
          本で、画面全体の角丸の柔らかさを一括で調整できます。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">7 段階の角丸と適用レイヤー</h2>
        <div class="docs-pdiag">
          <div class="docs-rdiag-ladder">
            <For each={LADDER}>
              {(step) => (
                <div class="docs-rdiag-step" data-default={step.key === 'm' ? 'true' : undefined}>
                  <div
                    class="docs-rdiag-swatch"
                    style={{ 'border-radius': `var(--radius-${step.key})` }}
                  />
                  <code>{step.key}</code>
                  <span>{step.val}</span>
                  <small>{step.surface}</small>
                </div>
              )}
            </For>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">--radius-scale ライブ体験（一括スケール）</h2>
        <p class="docs-page-helper">
          <code>--radius-xs</code>〜<code>--radius-xl</code> は内部で{' '}
          <code>calc(&lt;rem&gt; * var(--radius-scale, 1))</code> として出力されます。特殊値の{' '}
          <code>none (0)</code> と <code>full (9999px)</code> はスケール対象外なので、<code>0</code>
          （シャープ）にしてもピルバッジやアバターの円形は崩れません。
        </p>
        <div class="docs-pdiag">
          <div class="docs-rdiag-controls">
            <div class="cu-row cu-wrap cu-gap-xs">
              <For each={SCALE_PRESETS}>
                {(p) => (
                  <button
                    type="button"
                    class="creo-btn"
                    data-variant={scale() === p.value ? 'primary' : 'secondary'}
                    data-size="s"
                    aria-pressed={scale() === p.value ? 'true' : 'false'}
                    onClick={() => setScale(p.value)}
                  >
                    {p.label}
                  </button>
                )}
              </For>
            </div>
            <label class="docs-rdiag-slider">
              <span>
                <code>--radius-scale: {scale().toFixed(2)}</code>
              </span>
              <input
                type="range"
                min="0"
                max="1.5"
                step="0.05"
                value={scale()}
                onInput={(e) => setScale(Number.parseFloat(e.currentTarget.value))}
              />
            </label>
          </div>

          <div class="docs-rdiag-stage" style={{ '--radius-scale': String(scale()) }}>
            <article class="creo-card docs-rdiag-preview-card" data-padding="m">
              <div class="cu-row cu-wrap cu-gap-xs" style={{ 'justify-content': 'space-between' }}>
                <strong>カード（radius.m → {scaledPx(RADIUS_PX.m)}）</strong>
                <span class="creo-badge" data-variant="primary">
                  pill は radius.full 維持
                </span>
              </div>
              <div class="docs-rdiag-preview-tags">
                <span class="docs-rdiag-tag">タグ（xs → {scaledPx(RADIUS_PX.xs)}）</span>
                <span class="docs-rdiag-tag">チップ（xs → {scaledPx(RADIUS_PX.xs)}）</span>
              </div>
              <input
                type="text"
                class="creo-input"
                value={`入力欄（s → ${scaledPx(RADIUS_PX.s)}）`}
                readonly
              />
              <div class="cu-row cu-wrap cu-gap-xs">
                <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                  ボタン（s → {scaledPx(RADIUS_PX.s)}）
                </button>
                <button type="button" class="creo-btn" data-variant="secondary" data-size="s">
                  キャンセル
                </button>
              </div>
            </article>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">用途別の選び方</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">トークン</th>
                <th class="creo-table-cell">基準値</th>
                <th class="creo-table-cell">丸みの印象</th>
                <th class="creo-table-cell">主な用途</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={USAGE_ROWS}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.token}</code>
                    </th>
                    <td class="creo-table-cell">
                      <code>{row.val}</code>
                    </td>
                    <td class="creo-table-cell">{row.shape}</td>
                    <td class="creo-table-cell">{row.use}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブトークン一覧</h2>
        <DimensionScale tokens={RADII} type="radius" card />
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`/* CSS — 通常の指定（scale に自動追従） */
.card   { border-radius: var(--radius-m); }    /* 12px × --radius-scale */
.avatar { border-radius: var(--radius-full); } /* 9999px 固定（円形維持） */

/* アプリ全体または特定領域の角丸を一括調整 */
:root {
  --radius-scale: 0.6; /* シャープ寄りに統一 */
}
.hero-section {
  --radius-scale: 1.25; /* この領域だけ柔らかく */
}

/* 個別トークンの基準値上書き */
:root {
  --radius-m: calc(14px * var(--radius-scale, 1));
}

/* SwiftUI / Rust */
.cornerRadius(CreoUITokens.radiusM)          // 12pt
let r = scale.px(creo_ui::tokens::RADIUS_M); // 12.0 × scale_factor`}
        />
      </section>
    </>
  )
}
