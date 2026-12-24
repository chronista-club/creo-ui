import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { For, Show } from 'solid-js'
import { THEME_FAMILIES, type ThemeId, useDocsTheme } from '../../layout/theme-store'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

export default function Theming() {
  const { theme, setTheme } = useDocsTheme()

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Theming</h1>
        <p class="docs-page-lead">
          <code>creo-ui</code> は <strong>6 ファミリー × Light / Dark = 全 12 テーマ</strong>（
          <code>Creo</code> / <code>Sora</code> / <code>Contrast</code> / <code>Old School</code> /{' '}
          <code>Tale</code> / <code>Ichimi</code>）を標準搭載しています。すべて{' '}
          <code>{'protocol/themes/*.kdl'}</code> の 5 色パレットから生成され、Web の{' '}
          <code>data-theme</code> 属性、SwiftUI の <code>CreoTheme</code>、Rust の{' '}
          <code>CreoTheme::ALL</code> で同じ 12 テーマを共有します（53 スロットの導出仕様は{' '}
          <A href="/foundations/color">Color &amp; Protocol</A> を参照してください）。
        </p>
      </header>

      {/* 図解: Light / Dark 適応とテーマ解決の優先順位 */}
      <section>
        <h2 class="docs-section-title">Light / Dark の役割とテーマ解決の仕組み</h2>
        <p class="docs-page-helper">
          Light / Dark
          は単なる色反転ではなく、周囲の明るさや作業時間に合わせて背景と文字の明度バランスを最適化する仕組みです。色相（ファミリーの個性）はそのまま保たれます。
        </p>

        <div class="docs-pdiag">
          <div class="docs-pdiag-2col">
            <div class="docs-pdiag-panel">
              <div class="docs-pdiag-panel-head">
                <span class="docs-pdiag-badge">☀ Light モード</span>
                <code>*-light</code>
              </div>
              <p class="docs-pdiag-gov-desc">
                日中のオフィスや屋外など周囲光が強い環境向けです。明るい背景（明度 L ≈
                0.96〜1.0）に濃い文字（L ≈
                0.15〜0.25）を合わせ、外光による画面の反射に負けない視認性を確保します。
              </p>
            </div>

            <div class="docs-pdiag-panel is-good">
              <div class="docs-pdiag-panel-head">
                <span class="docs-pdiag-badge">☾ Dark モード（既定）</span>
                <code>*-dark</code>
              </div>
              <p class="docs-pdiag-gov-desc">
                夜間や落ち着いた室内での長時間セッション向けです。深い背景（L ≈
                0.12〜0.22）に純白を避けた柔らかな明色文字（L ≈
                0.88〜0.95）を合わせ、眩しさと目の疲労を抑えます。
              </p>
            </div>
          </div>

          <div class="docs-tdiag-cascade">
            <div class="docs-tdiag-cascade-title">Web でのテーマ決定の優先順位</div>
            <div class="docs-tdiag-cascade-steps">
              <div class="docs-tdiag-cascade-step">
                <span class="docs-pdiag-badge">優先 1</span>
                <code>data-theme="ichimi-dark"</code>
                <span>明示指定（localStorage 保存値など）</span>
              </div>
              <span class="docs-tdiag-sep" aria-hidden="true">
                →
              </span>
              <div class="docs-tdiag-cascade-step">
                <span class="docs-pdiag-badge is-secondary">優先 2</span>
                <code>.dark / [data-theme="light"]</code>
                <span>下流互換エイリアス（mint-dark / mint-light）</span>
              </div>
              <span class="docs-tdiag-sep" aria-hidden="true">
                →
              </span>
              <div class="docs-tdiag-cascade-step">
                <span class="docs-pdiag-badge is-secondary">優先 3</span>
                <code>prefers-color-scheme</code>
                <span>未指定時は OS の Light / Dark 設定に追従</span>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* 12 テーマ ライブギャラリー */}
      <section>
        <h2 class="docs-section-title">全 12 テーマ ギャラリー（クリックでサイト全体に適用）</h2>
        <p class="docs-page-helper">
          各ファミリーの Light / Dark
          プレビューをクリックすると、このドキュメントサイト全体のテーマがその場で切り替わります。
        </p>

        <div class="docs-theme-grid">
          <For each={THEME_FAMILIES}>
            {(fam) => (
              <article class="docs-theme-card">
                <header class="docs-tcard-head">
                  <div class="cu-row cu-center cu-gap-xs">
                    <h3>{fam.label}</h3>
                    <code>{fam.id}</code>
                    <Show when={fam.isDefault}>
                      <span class="docs-theme-default-badge">default</span>
                    </Show>
                  </div>
                  <div class="docs-tcard-pillars" title="KDL 5色パレット (c1〜c5)">
                    <For each={fam.palette}>
                      {(color) => (
                        <span class="docs-tcard-pillar-dot" style={{ background: color }} />
                      )}
                    </For>
                  </div>
                </header>

                <p class="docs-theme-note">{fam.useCase}</p>
                <code class="docs-tcard-roles">{fam.rolesSummary}</code>

                <div class="docs-theme-pair">
                  <ThemePreviewButton
                    themeId={`${fam.id}-light`}
                    label="Light"
                    active={theme() === `${fam.id}-light`}
                    onSelect={setTheme}
                  />
                  <ThemePreviewButton
                    themeId={`${fam.id}-dark`}
                    label="Dark"
                    active={theme() === `${fam.id}-dark`}
                    onSelect={setTheme}
                  />
                </div>
              </article>
            )}
          </For>
        </div>
      </section>

      {/* 6 ファミリー比較一覧 */}
      <section>
        <h2 class="docs-section-title">6 ファミリーの特性と使い分け</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">ファミリー</th>
                <th class="creo-table-cell">配色構成</th>
                <th class="creo-table-cell">雰囲気・トーン</th>
                <th class="creo-table-cell">向いている画面</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={THEME_FAMILIES}>
                {(fam) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <strong>{fam.label}</strong> <code>({fam.id})</code>
                    </th>
                    <td class="creo-table-cell">{fam.hueSummary}</td>
                    <td class="creo-table-cell">{fam.mood}</td>
                    <td class="creo-table-cell">{fam.useCase}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      {/* 切り替え実装例 */}
      <section>
        <h2 class="docs-section-title">テーマの切り替えとリロード時のちらつき防止</h2>
        <p class="docs-page-helper">
          ブラウザに選択テーマを保存する場合は、<code>&lt;head&gt;</code>{' '}
          内の短い同期スクリプトで初回描画前に <code>data-theme</code>{' '}
          を復元すると、リロード時の一瞬の色ちらつき（FOUC）を防げます。
        </p>
        <CodeBlock
          code={`<!-- 1. index.html の <head> 内で初回描画前に同期復元（ちらつき防止） -->
<html lang="ja" data-theme="mint-dark">
  <head>
    <script>
      try {
        const saved = localStorage.getItem('app-theme')
        if (saved) document.documentElement.setAttribute('data-theme', saved)
      } catch {}
    </script>
  </head>
</html>

// 2. 実行時のテーマ切り替え（Web）
function applyTheme(next: string) {
  document.documentElement.setAttribute('data-theme', next)
  localStorage.setItem('app-theme', next)
}

// 3. SwiftUI / Rust でも同じ 12 テーマ ID を利用可能
// Swift: CreoTheme.ichimiDark / CreoThemeFamily.allCases (6 families)
// Rust:  creo_ui::themes::CreoTheme::ICHIMI_DARK / CreoTheme::ALL (12 themes)`}
        />
      </section>
    </>
  )
}

function ThemePreviewButton(props: {
  themeId: ThemeId
  label: string
  active: boolean
  onSelect: (id: ThemeId) => void
}) {
  return (
    <button
      type="button"
      class="docs-theme-preview docs-tcard-preview-btn"
      data-theme={props.themeId}
      data-active={props.active ? 'true' : undefined}
      aria-pressed={props.active ? 'true' : 'false'}
      onClick={() => props.onSelect(props.themeId)}
    >
      <div class="docs-tcard-preview-top">
        <span class="docs-theme-preview-mode">{props.label}</span>
        <Show when={props.active}>
          <span class="docs-tcard-active-icon" aria-hidden="true">
            <CreoIcon name={SHARED.check} size={12} />
          </span>
        </Show>
      </div>
      <div class="docs-tcard-mini-card">
        <span class="docs-tcard-mini-title">Aa 見出し</span>
        <div class="cu-row docs-theme-preview-bar">
          <span
            class="docs-theme-preview-dot"
            style={{ background: 'var(--color-brand-primary)' }}
          />
          <span
            class="docs-theme-preview-dot"
            style={{ background: 'var(--color-brand-secondary)' }}
          />
          <span
            class="docs-theme-preview-dot"
            style={{ background: 'var(--color-brand-tertiary)' }}
          />
          <span
            class="docs-theme-preview-dot"
            style={{ background: 'var(--color-semantic-success)' }}
          />
        </div>
      </div>
      <code class="docs-theme-preview-label">{props.themeId}</code>
    </button>
  )
}
