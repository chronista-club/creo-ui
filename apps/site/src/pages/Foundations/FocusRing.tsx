import { createMemo, For } from 'solid-js'
import { useDocsTheme } from '../../layout/theme-store'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'
import { FOCUS_RING_VAL } from '../../ui/token-values'

const FAMILY_HUES = [
  {
    family: 'Creo (Mint)',
    hue: '160°',
    light: 'L 0.45 / C 0.16',
    dark: 'L 0.85 / C 0.14',
    halo: '0.18',
  },
  { family: 'Sora', hue: '230°', light: 'L 0.42 / C 0.16', dark: 'L 0.82 / C 0.13', halo: '0.18' },
  {
    family: 'Contrast',
    hue: '270°',
    light: 'L 0.40 / C 0.22',
    dark: 'L 0.78 / C 0.20',
    halo: '0.20',
  },
  {
    family: 'Old School',
    hue: '145°',
    light: 'L 0.38 / C 0.16',
    dark: 'L 0.82 / C 0.14',
    halo: '0.18',
  },
  {
    family: 'Tale',
    hue: '183.1°',
    light: 'L 0.45 / C 0.116',
    dark: 'L 0.85 / C 0.096',
    halo: '0.18',
  },
  {
    family: 'Ichimi',
    hue: '351.5°',
    light: 'L 0.45 / C 0.232',
    dark: 'L 0.85 / C 0.212',
    halo: '0.18',
  },
] as const

const TRIGGERS = [
  { input: 'キーボード Tab / Shift+Tab', visible: true, note: '外周リング + ハローを表示' },
  { input: 'プログラム的フォーカス', visible: true, note: 'キーボード操作相当として表示' },
  {
    input: 'マウスクリック（ボタン・リンク）',
    visible: false,
    note: ':focus-visible のため非表示',
  },
  {
    input: 'マウスクリック（テキスト入力欄）',
    visible: false,
    note: '境界色で編集状態を示しリングは出さない',
  },
] as const

const SCAFFOLD_TOKENS = [
  {
    name: 'focus-ring.width',
    cssVar: '--focus-ring-width',
    value: FOCUS_RING_VAL.width,
    hint: '外周リングの太さ（WCAG 2.4.11 の下限 2 CSS px を確保）',
  },
  {
    name: 'focus-ring.offset',
    cssVar: '--focus-ring-offset',
    value: FOCUS_RING_VAL.offset,
    hint: '要素の外周から離す余白（要素自体を隠さず呼吸させる）',
  },
  {
    name: 'focus-ring.halo-width',
    cssVar: '--focus-ring-halo-width',
    value: FOCUS_RING_VAL.haloWidth,
    hint: 'リングの外側に重ねる柔らかなハローの幅',
  },
  {
    name: 'focus-ring.style',
    cssVar: '--focus-ring-style',
    value: FOCUS_RING_VAL.style,
    hint: '線の種類（視認性の安定した実線のみを採用）',
  },
] as const

const COLOR_TOKENS = [
  {
    name: 'color.focus-ring.color',
    cssVar: '--color-focus-ring-color',
    hint: 'テーマ別のリング色（ファミリー色相を保持し、明暗で輝度を反転）',
  },
  {
    name: 'color.focus-ring.halo',
    cssVar: '--color-focus-ring-halo',
    hint: '同色相・低透明度のハロー色（通常 0.18、Contrast のみ 0.20）',
  },
] as const

type RuleItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RULES: readonly RuleItem[] = [
  {
    category: 'WCAG 2.4 への適合',
    criteria: [
      '2.4.7 Focus Visible（Level AA）: キーボードフォーカス位置が必ず視認できます。',
      '2.4.11 Focus Appearance（Level AAA）: 2 CSS px の輪郭幅と背景に対する十分なコントラストを満たします。',
      '全 12 テーマ（6 ファミリー × Light / Dark）で各ファミリーの色相を保ったまま輝度を調整しています。',
    ],
  },
  {
    category: ':focus-visible の共通適用',
    criteria: [
      '個別コンポーネントではなく共通ファイル（_focus.css）に一括定義しています。',
      ':where() で詳細度を 0 に保ち、アプリ側からの調整を妨げないようにしています。',
      'マウス操作では出さずキーボード操作時のみ表示する方針です。',
    ],
  },
  {
    category: '個別上書きが許される例外',
    criteria: [
      '原則として各コンポーネント CSS で :focus-visible を上書きしません。',
      'Switch のように兄弟セレクタ（~）でトラックにリングを描く特殊な構造のみ個別指定を認めます。',
      '例外時も数値を直書きせず、必ず --focus-ring-* と --color-focus-ring-* を参照します。',
    ],
  },
] as const

function readCssVar(name: string): string {
  if (typeof window === 'undefined') return '—'
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim() || '—'
}

export default function FocusRing() {
  const { theme } = useDocsTheme()
  const resolvedColors = createMemo(() => {
    theme()
    return COLOR_TOKENS.map((t) => ({
      ...t,
      resolved: readCssVar(t.cssVar),
    }))
  })

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Focus Ring</h1>
        <p class="docs-page-lead">
          外周{' '}
          <strong>
            {FOCUS_RING_VAL.width} {FOCUS_RING_VAL.style}
          </strong>{' '}
          のリングと <strong>{FOCUS_RING_VAL.haloWidth}</strong> の柔らかなハローを{' '}
          <strong>{FOCUS_RING_VAL.offset}</strong> 離して描く二重構造のフォーカスリングです。
          <strong>全 12 テーマ（6 ファミリー × Light / Dark）</strong>{' '}
          で各テーマの色相を保ったまま高い視認性を確保し、<code>:focus-visible</code>{' '}
          によってキーボード操作時にのみ表示します。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">拡大断面図と表示条件</h2>
        <div class="docs-frdiag-grid">
          <div class="docs-frdiag-anatomy">
            <div class="docs-frdiag-halo">
              <div class="docs-frdiag-ring">
                <div class="docs-frdiag-element">Button</div>
              </div>
            </div>
            <div class="docs-frdiag-legend">
              <span>
                <i class="docs-frdiag-dot is-halo" />
                ハロー <code>{FOCUS_RING_VAL.haloWidth}</code>（<code>--color-focus-ring-halo</code>
                ）
              </span>
              <span>
                <i class="docs-frdiag-dot is-ring" />
                外周リング{' '}
                <code>
                  {FOCUS_RING_VAL.width} {FOCUS_RING_VAL.style}
                </code>
                （<code>--color-focus-ring-color</code>）
              </span>
              <span>
                <i class="docs-frdiag-dot is-offset" />
                余白オフセット <code>{FOCUS_RING_VAL.offset}</code>（要素を覆わない）
              </span>
            </div>
          </div>

          <div class="docs-frdiag-triggers">
            <For each={TRIGGERS}>
              {(item) => (
                <div class="docs-frdiag-trigger-row">
                  <span class="docs-frdiag-pill" data-show={item.visible ? 'true' : 'false'}>
                    {item.visible ? '表示' : '非表示'}
                  </span>
                  <div>
                    <strong>{item.input}</strong>
                    <small>{item.note}</small>
                  </div>
                </div>
              )}
            </For>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブプレビュー — 常時表示サンプルと Tab 操作</h2>
        <p class="docs-page-helper">
          左のボタンは現在のテーマのフォーカスリングを常時再現しています。右の各要素は実際に{' '}
          <kbd>Tab</kbd> キーでフォーカスして確認でき、ヘッダーのテーマ切替に即座に追従します。
        </p>
        <div class="docs-component-preview docs-frdiag-preview">
          <div class="docs-frdiag-static-wrap">
            <span class="docs-frdiag-static-label">常時表示サンプル</span>
            <button type="button" class="creo-btn docs-frdiag-demo-btn" data-variant="primary">
              Focused state
            </button>
          </div>
          <div class="docs-frdiag-live-group">
            <button type="button" class="creo-btn" data-variant="primary">
              Primary
            </button>
            <button type="button" class="creo-btn" data-variant="secondary">
              Secondary
            </button>
            <button type="button" class="creo-btn" data-variant="ghost">
              Ghost
            </button>
            <input
              type="text"
              class="creo-input"
              placeholder="Tab to focus"
              style={{ 'max-width': '180px' }}
            />
            <a href="#focus-demo" id="focus-demo">
              Focus link
            </a>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">トークン一覧（共通寸法・テーマ色）</h2>
        <p class="docs-page-helper">
          寸法トークンは全 12 テーマで共通です。色トークンは現在のテーマ（
          <code>{theme()}</code>）での実際の値を表示しています。詳細は{' '}
          <A href="/foundations/theming">Theming</A> を参照してください。
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">トークン</th>
                <th class="creo-table-cell">値</th>
                <th class="creo-table-cell">役割</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={SCAFFOLD_TOKENS}>
                {(t) => (
                  <tr class="creo-table-row">
                    <td class="creo-table-cell">
                      <code>{t.name}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{t.value}</code>
                    </td>
                    <td class="creo-table-cell">{t.hint}</td>
                  </tr>
                )}
              </For>
              <For each={resolvedColors()}>
                {(t) => (
                  <tr class="creo-table-row">
                    <td class="creo-table-cell">
                      <code>{t.name}</code>
                    </td>
                    <td class="creo-table-cell">
                      <span class="docs-frdiag-swatch-inline">
                        <i style={{ background: `var(${t.cssVar})` }} />
                        <code>{t.resolved}</code>
                      </span>
                    </td>
                    <td class="creo-table-cell">{t.hint}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">6 ファミリーの色相と輝度調整</h2>
        <p class="docs-page-helper">
          各ファミリーの基本色相を保ちながら、Dark では明るく、Light
          では暗くして背景とのコントラストを確保しています。
        </p>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">ファミリー</th>
                <th class="creo-table-cell">色相 (H)</th>
                <th class="creo-table-cell">Light</th>
                <th class="creo-table-cell">Dark</th>
                <th class="creo-table-cell">Halo alpha</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={FAMILY_HUES}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">{row.family}</th>
                    <td class="creo-table-cell">
                      <code>{row.hue}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.light}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.dark}</code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.halo}</code>
                    </td>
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
          code={`/* 通常は _focus.css が .creo-* の操作要素へ自動適用します */

/* 例外: Switch など兄弟セレクタでトラックにリングを描く場合 */
.creo-switch-input:focus-visible ~ .creo-switch-track {
  outline: var(--focus-ring-width) var(--focus-ring-style) var(--color-focus-ring-color);
  outline-offset: var(--focus-ring-offset);
  box-shadow: 0 0 0 var(--focus-ring-halo-width) var(--color-focus-ring-halo);
}

/* マウス操作時も枠線だけ反応させたい入力欄 */
.creo-input:focus {
  border-color: var(--color-focus-ring-color);
  /* outline と halo は :focus-visible がキーボード時のみ担当 */
}`}
        />
      </section>
    </>
  )
}
