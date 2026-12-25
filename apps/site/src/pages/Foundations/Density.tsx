import { createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

const DENSITIES = [
  {
    id: 'comfortable',
    label: 'Comfortable',
    padding: '1.25×',
    gap: '1.25×',
    minH: '1.10×',
    useCase: '長文リーディング・オンボーディング・ゆったりした導入画面',
  },
  {
    id: 'default',
    label: 'Default',
    padding: '1.00×',
    gap: '1.00×',
    minH: '1.00×',
    useCase: '標準のアプリ画面（属性未指定時の既定動作）',
  },
  {
    id: 'compact',
    label: 'Compact',
    padding: '0.85×',
    gap: '0.85×',
    minH: '0.95×',
    useCase: 'ダッシュボード・表組み・設定パネルなど情報量重視の画面',
  },
  {
    id: 'cozy',
    label: 'Cozy',
    padding: '0.70×',
    gap: '0.70×',
    minH: '0.85×',
    useCase: 'ログビューア・ターミナル周辺・キーボード主体の高密度ツール',
  },
] as const

type DensityId = (typeof DENSITIES)[number]['id']

const SCALE_AXES = [
  {
    name: '1. 余白の密度',
    control: 'data-density="..."',
    vars: '--density-padding-scale / --density-gap-scale / --density-min-height-scale',
    note: '文字の大きさや角丸を変えずに、詰まり具合だけを一括で伸縮します。',
    href: '/foundations/spacing',
    link: 'Spacing & Margin',
  },
  {
    name: '2. 文字サイズ',
    control: '--typography-scale',
    vars: 'size / display / icon に乗算（既定 1）',
    note: '余白密度や角丸に影響せず、読みやすさだけを独立して調整できます。',
    href: '/foundations/typography',
    link: 'Typography',
  },
  {
    name: '3. 角丸の柔らかさ',
    control: '--radius-scale',
    vars: 'radius.xs〜xl に乗算（既定 1 / none・full 除外）',
    note: 'シャープ寄り〜柔らかめまで、部品の寸法を保ったまま印象を変えられます。',
    href: '/foundations/radius',
    link: 'Radius',
  },
] as const

export default function Density() {
  const [selected, setSelected] = createSignal<DensityId>('default')

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Density mode</h1>
        <p class="docs-page-lead">
          <code>data-density</code>{' '}
          属性を親要素に付けるだけで、内部にある全コンポーネントの余白・隙間・最小高さを一括で伸縮する仕組みです。文字サイズ（
          <code>--typography-scale</code>）や角丸（<code>--radius-scale</code>
          ）とは独立しているため、同じ画面構造のまま用途に合わせて情報密度だけを切り替えられます。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">3 つの独立スケール軸（直交設計）</h2>
        <p class="docs-page-helper">
          <code>creo-ui</code> では「全体の見え方」を 3
          つの独立した軸に分けており、互いに干渉せず自由に組み合わせられます。
        </p>
        <div class="docs-sdiag-overrides">
          <For each={SCALE_AXES}>
            {(axis) => (
              <div class="docs-sdiag-override-card">
                <strong>{axis.name}</strong>
                <code>{axis.control}</code>
                <p>{axis.note}</p>
                <small class="docs-ddiag-vars">{axis.vars}</small>
                <A href={axis.href} class="docs-sdiag-override-link">
                  {axis.link} →
                </A>
              </div>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">4 段階のライブ比較</h2>
        <p class="docs-page-helper">
          下のカードは固定のインライン余白を使わず、実際の <code>.creo-card</code>・
          <code>.creo-btn</code>・<code>.creo-input</code> をそのまま <code>data-density</code>{' '}
          配下に置いて伸縮させています。
        </p>
        <div class="docs-pdiag">
          <div class="docs-rdiag-controls">
            <div class="cu-row cu-wrap cu-gap-xs">
              <For each={DENSITIES}>
                {(d) => (
                  <button
                    type="button"
                    class="creo-btn"
                    data-variant={selected() === d.id ? 'primary' : 'secondary'}
                    data-size="s"
                    aria-pressed={selected() === d.id ? 'true' : 'false'}
                    onClick={() => setSelected(d.id)}
                  >
                    {`${d.id} (${d.padding})`}
                  </button>
                )}
              </For>
            </div>
          </div>

          <div class="docs-ddiag-focus" data-density={selected()}>
            <article class="creo-card">
              <div class="creo-stack" data-gap="s">
                <div
                  class="cu-row cu-wrap cu-gap-xs"
                  style={{ 'justify-content': 'space-between' }}
                >
                  <strong>プレビュー：{selected()}</strong>
                  <span class="creo-badge" data-variant="primary">
                    {`padding ${DENSITIES.find((d) => d.id === selected())?.padding}`}
                  </span>
                </div>
                <input
                  type="text"
                  class="creo-input"
                  placeholder="入力欄の高さ・内側余白が連動します"
                />
                <div class="cu-row cu-wrap cu-gap-xs">
                  <button type="button" class="creo-btn" data-variant="primary">
                    保存する
                  </button>
                  <button type="button" class="creo-btn" data-variant="secondary">
                    キャンセル
                  </button>
                </div>
              </div>
            </article>
          </div>

          <div class="docs-ddiag-grid">
            <For each={DENSITIES}>
              {(d) => (
                <article
                  class="creo-card docs-ddiag-mini"
                  data-density={d.id}
                  data-active={selected() === d.id ? 'true' : undefined}
                >
                  <div class="creo-stack" data-gap="s">
                    <code>{`data-density="${d.id}"`}</code>
                    <input type="text" class="creo-input" placeholder="Input" />
                    <button type="button" class="creo-btn" data-variant="primary">
                      Button ({d.padding})
                    </button>
                  </div>
                </article>
              )}
            </For>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">倍率一覧と使い分け</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">値</th>
                <th class="creo-table-cell">padding 倍率</th>
                <th class="creo-table-cell">gap 倍率</th>
                <th class="creo-table-cell">min-height 倍率</th>
                <th class="creo-table-cell">向いている画面</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={DENSITIES}>
                {(d) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{d.id}</code>
                    </th>
                    <td class="creo-table-cell">
                      <code>{d.padding}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{d.gap}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{d.minH}</code>
                    </td>
                    <td class="creo-table-cell">{d.useCase}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
        <p class="docs-page-helper">
          ※ タッチ端末での操作性を保つため、<code>compact</code> / <code>cozy</code>{' '}
          を使う際はデスクトップ・ポインター操作中心の領域（表組み・サイドバー・ツールバーなど）に限定して指定することを推奨します。
        </p>
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`<!-- 画面全体を一括でコンパクトにする -->
<body data-density="compact">
  <main>...</main>
</body>

<!-- 領域ごとに密度を入れ子で変える -->
<body data-density="default">
  <article data-density="comfortable">長文リーディング領域</article>
  <aside data-density="compact">サイドバー・一覧領域</aside>
</body>

/* 独自コンポーネントを密度に連動させる書き方 */
.my-panel {
  padding: calc(var(--spacing-m) * var(--density-padding-scale, 1));
  gap: calc(var(--spacing-s) * var(--density-gap-scale, 1));
  min-height: calc(var(--layout-target-focus) * var(--density-min-height-scale, 1));
}`}
        />
      </section>
    </>
  )
}
