const REGION_TOKENS = [
  {
    name: 'editor-mode.region.border',
    value: 'var(--color-surface-border)',
    desc: 'Editor panel / control の輪郭色 (active theme に追従)',
  },
] as const

const AXIS_TOKENS = [
  {
    name: 'editor-mode.axis.global',
    value: 'var(--color-brand-secondary)',
    desc: 'Global control accent (active theme の brand secondary に追従)',
  },
  {
    name: 'editor-mode.axis.future',
    value: 'var(--color-brand-primary)',
    desc: 'Tool / interactive control accent (active theme の brand primary)',
  },
] as const

const PANEL_TOKENS = [
  {
    name: 'editor-mode.panel.field-label',
    value: 'var(--color-text-secondary)',
    desc: 'Field label の text 色 (active theme の text secondary)',
  },
  {
    name: 'editor-mode.panel.field-value',
    value: 'var(--color-text-primary)',
    desc: 'Field value の text 色 (active theme の text primary)',
  },
  {
    name: 'editor-mode.panel.field-gap',
    value: '8px',
    desc: 'Field 同士の縦間隔',
  },
] as const

const SELECTION_TOKENS = [
  {
    name: 'editor-mode.selection.outline-hover',
    value: 'var(--color-brand-primary-subtle)',
    desc: 'Editor mode 中の hover outline',
  },
  {
    name: 'editor-mode.selection.outline-active',
    value: 'var(--color-brand-primary)',
    desc: '選択中の要素 outline (active theme の brand primary)',
  },
  {
    name: 'editor-mode.selection.outline-width',
    value: '2px',
    desc: 'Selection outline の太さ',
  },
] as const

export default function Layers() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Concepts</p>
        <h1>Layers — Editor / Content の非侵襲設計</h1>
        <p class="docs-page-lead">
          Editor Mode protocol の根幹は <strong>2 layer 分離</strong> です。Content Layer (app
          の本体) と Editor Layer (overlay) は完全に独立しており、Editor は Content の座標 / 可視性
          / 操作を一切奪いません。そして Editor Layer 内は <strong>4 region semantic layout</strong>{' '}
          で意味を持ちます。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Layer hierarchy</h2>
        <div class="cu-col cu-gap-s docs-layers-stack">
          <div class="docs-layer-card docs-layer-editor">
            <div class="docs-layer-tag">overlay</div>
            <div class="docs-layer-name">Editor Layer (Headless outline overlay)</div>
            <div class="docs-layer-meta">
              <code>position: fixed</code> · <code>z-index: 9998</code> ·{' '}
              <code>pointer-events: none</code> · 選択・ホバー・sibling の 2px
              枠のみ描画（操作パネルは外部 <code>creo-inspector</code> 等に分離）
            </div>
          </div>
          <div class="docs-layer-card docs-layer-content">
            <div class="docs-layer-tag">base</div>
            <div class="docs-layer-name">Content Layer</div>
            <div class="docs-layer-meta">
              app の DOM 本体 — Editor からは <strong>read-only</strong> (CSS variable
              経由でのみ間接編集可)
            </div>
          </div>
        </div>
        <p class="docs-page-helper">
          Editor が Content の <code>className</code> や inline <code>style</code>{' '}
          を直接書き換えたり、DOM tree を再配置することは禁止しています。編集は{' '}
          <strong>必ず CSS variable / state binding 経由</strong> で行います (D-9 reactive 反映)。
        </p>
      </section>

      <section>
        <h2 class="docs-section-title">D-6 非侵襲性</h2>
        <p>Editor Layer が満たすべき 5 不変条件です:</p>
        <ul class="docs-bullet-list">
          <li>
            <strong>Reflow ゼロ</strong> — Editor ON / OFF で Content の layout が 1px も動きません
          </li>
          <li>
            <strong>z-index 隔離</strong> — Editor Layer の <code>position: fixed</code> overlay は
            Content の stacking context に侵入しません
          </li>
          <li>
            <strong>Pointer-events 透過</strong> — Editor の non-interactive 部分 (decorations 等)
            は Content の click を遮りません
          </li>
          <li>
            <strong>focus 干渉なし</strong> — Editor が user の text input focus を奪いません
          </li>
          <li>
            <strong>OFF で outline を完全 unmount</strong> — Mode OFF 時、
            <code>&lt;EditorLayer /&gt;</code> は{' '}
            <code>&lt;Show when=&#123;mode() === 'on'&#125;&gt;</code> で outline 要素を unmount
            し、container も <code>visibility: hidden</code> になるため画面上に一切残りません
          </li>
        </ul>
      </section>

      <section>
        <h2 class="docs-section-title">4 region semantic layout (D-2)</h2>
        <div class="docs-region-diagram">
          <div class="docs-region-top">
            TOP — global tools
            <br />
            <span class="docs-region-axis-label">視線の起点 / 全体設定 / mode toggle</span>
          </div>
          <div class="docs-region-middle">
            <div class="docs-region-left">
              <div>LEFT</div>
              <div class="docs-region-axis-label">
                過去 ◀<br />
                参照 / 元ソース
                <br />
                ref データ
              </div>
            </div>
            <div class="docs-region-content">
              CONTENT
              <br />
              <span class="docs-region-axis-label">(Content Layer = ここは触らない)</span>
            </div>
            <div class="docs-region-right">
              <div>RIGHT</div>
              <div class="docs-region-axis-label">
                ▶ 未来
                <br />
                ツール / 生成
                <br />
                transform
              </div>
            </div>
          </div>
          <div class="docs-region-bottom">
            BOTTOM — utility / local tools
            <br />
            <span class="docs-region-axis-label">multi-select / batch / AI chat</span>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">2 軸の意味 (D-3)</h2>
        <div class="docs-axes-grid">
          <article class="docs-axis-card">
            <h3>水平軸 — 時系列</h3>
            <p>
              <strong>左 = 過去</strong>、<strong>右 = 未来</strong> です。LEFT に「参照する元ソース
              / ref / 既存データ」を、RIGHT に「これから生成する tool / transform /
              出力」を置きます。視線の流れは「ref を見て (左) → content を編集 (中央) → tool で
              transform (右)」となります。
            </p>
          </article>
          <article class="docs-axis-card">
            <h3>垂直軸 — 階層</h3>
            <p>
              <strong>上 = グローバル</strong>、<strong>下 = ローカル</strong> です。TOP
              に「全体設定 / mode toggle / app 全体に効く tools」、BOTTOM に「local utility /
              選択中要素に効く action / multi-select
              batch」を置きます。影響範囲が大きい順に上から下へ配置します。
            </p>
          </article>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Editor Mode tokens (tokens/editor-mode/*.json)</h2>
        <p class="docs-page-helper">
          現行の <code>&lt;EditorLayer /&gt;</code> は Headless な outline overlay として{' '}
          <code>selection.*</code> を参照し、panel / region / axis 系 token は外部調整 UI
          やテーマ追従の契約として定義されています。
        </p>
        <p class="docs-page-helper">領域輪郭 (region.json):</p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <tbody class="creo-table-body">
              {REGION_TOKENS.map((t) => (
                <tr class="creo-table-row">
                  <td class="creo-table-cell">
                    <code>{t.name}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{t.value}</code>
                  </td>
                  <td class="creo-table-cell">{t.desc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p class="docs-page-helper">軸色 (axis.json) — 制御軸の accent 色:</p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <tbody class="creo-table-body">
              {AXIS_TOKENS.map((t) => (
                <tr class="creo-table-row">
                  <td class="creo-table-cell">
                    <code>{t.name}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{t.value}</code>
                  </td>
                  <td class="creo-table-cell">{t.desc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p class="docs-page-helper">Panel 表示 (panel.json):</p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <tbody class="creo-table-body">
              {PANEL_TOKENS.map((t) => (
                <tr class="creo-table-row">
                  <td class="creo-table-cell">
                    <code>{t.name}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{t.value}</code>
                  </td>
                  <td class="creo-table-cell">{t.desc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p class="docs-page-helper">
          選択枠 (selection.json — Headless &lt;EditorLayer /&gt; が参照):
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <tbody class="creo-table-body">
              {SELECTION_TOKENS.map((t) => (
                <tr class="creo-table-row">
                  <td class="creo-table-cell">
                    <code>{t.name}</code>
                  </td>
                  <td class="creo-table-cell">
                    <code>{t.value}</code>
                  </td>
                  <td class="creo-table-cell">{t.desc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p class="docs-page-helper">
          axis 色は <strong>theme 切替に追従</strong> します — <code>axis.global</code> は{' '}
          <code>--color-brand-secondary</code>、<code>axis.future</code> は{' '}
          <code>--color-brand-primary</code> を参照しているため、active theme
          に応じて自動で切り替わります。
        </p>
      </section>

      <section>
        <h2 class="docs-section-title">Stacking discipline</h2>
        <ul class="docs-bullet-list">
          <li>Content Layer: app 標準の z-index (1〜100 程度)</li>
          <li>
            Editor Layer: <code>z-index: 1000+</code> (Content の最大 z-index を超える固定値)
          </li>
          <li>
            Editor 内 modal / popover: <code>z-index: 2000+</code> (Editor の他 region より前面、
            ただし system modal 未満)
          </li>
        </ul>
        <p class="docs-page-helper">
          Editor Layer の z-index が Content を超えるのは、<strong>overlay として絶対前面</strong>{' '}
          である必要があるためです。Content の高 z-index modal も Editor Mode ON 中は Editor の
          overlay の下に隠れます (Editor 操作中は Editor 自身が最優先になります)。
        </p>
      </section>
    </>
  )
}
