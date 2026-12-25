import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { ColorGroup, type ColorSwatchSpec } from '../../ui/ColorSwatch'
import { A } from '../../ui/RouterLink'

const COLOR_GROUPS = [
  {
    group: 'Palette (c1〜c5)',
    role: 'テーマの世界観を決める 5 原色',
    visual: 'KDL マニフェスト（protocol/themes/*.kdl）に定義する唯一の元パレット',
    rule: 'UI に直接貼るのではなく、下の役割スロットへマッピングして使う（スウォッチ表示やチャート表現には直接参照可）',
  },
  {
    group: 'Brand (12)',
    role: '主アクション・リンク・選択状態・アクセント',
    visual: 'primary / secondary / tertiary の 3 軸 ×（base・hover・active・subtle）',
    rule: 'ファミリーごとの個性を担う前景アクセント。Light / Dark で色相（Hue）を保ちつつ明度を自動反転する',
  },
  {
    group: 'Surface (6 + 2)',
    role: '画面の床・カード・パネル・境界線・暗幕',
    visual: '彩度を抑えた（C ≤ 0.04）背景レイヤー（bg-base → bg-subtle → surface → bg-emphasis）',
    rule: '主役の色味を邪魔せず奥行きと区切りだけを伝える。scrim / scrim-modal はモーダル背面の遮光用',
  },
  {
    group: 'Text (5)',
    role: '見出し・本文・補足・注釈・無効状態の読み順',
    visual: 'primary（AAA 7.0+）> secondary（AA 4.5+）> tertiary（3.0+）> disabled + inverse',
    rule: '純黒・純白を避け、背景色相をわずかに含ませることで長時間の読書でも目が疲れにくいコントラストを保つ',
  },
  {
    group: 'Semantic (20)',
    role: '成功・注意・エラー・案内などのシステム状態通知',
    visual:
      'success（緑 145°）・warning（琥珀 85°）・error（朱赤 15〜25°）・info（青 240°）× 5 派生',
    rule: 'どのテーマに切り替えても色相の意味（緑＝成功、赤＝エラー）を崩さず、背景明度に合わせて視認性を確保する',
  },
] as const

const PALETTE: readonly ColorSwatchSpec[] = [
  { name: 'color.palette.c1', cssVar: '--color-palette-c1', hint: 'Palette pillar 1' },
  { name: 'color.palette.c2', cssVar: '--color-palette-c2', hint: 'Palette pillar 2' },
  { name: 'color.palette.c3', cssVar: '--color-palette-c3', hint: 'Palette pillar 3' },
  { name: 'color.palette.c4', cssVar: '--color-palette-c4', hint: 'Palette pillar 4' },
  { name: 'color.palette.c5', cssVar: '--color-palette-c5', hint: 'Palette pillar 5' },
]

const BRAND: readonly ColorSwatchSpec[] = [
  {
    name: 'color.brand.primary',
    cssVar: '--color-brand-primary',
    hint: '主ボタン・リンク・選択状態',
  },
  {
    name: 'color.brand.primary-subtle',
    cssVar: '--color-brand-primary-subtle',
    hint: '選択行・強調チップの淡色背景',
  },
  {
    name: 'color.brand.secondary',
    cssVar: '--color-brand-secondary',
    hint: '副アクセント・ホバー補色',
  },
  {
    name: 'color.brand.tertiary',
    cssVar: '--color-brand-tertiary',
    hint: '第 3 アクセント・図解補助',
  },
]

const SEMANTIC: readonly ColorSwatchSpec[] = [
  { name: 'color.semantic.success', cssVar: '--color-semantic-success', hint: '完了・正常稼働' },
  { name: 'color.semantic.warning', cssVar: '--color-semantic-warning', hint: '注意・確認待ち' },
  { name: 'color.semantic.error', cssVar: '--color-semantic-error', hint: '失敗・破壊的操作' },
  { name: 'color.semantic.info', cssVar: '--color-semantic-info', hint: '補足案内・ヒント' },
]

const SURFACE: readonly ColorSwatchSpec[] = [
  {
    name: 'color.surface.bg-base',
    cssVar: '--color-surface-bg-base',
    hint: 'ページ最背面のキャンバス',
  },
  {
    name: 'color.surface.bg-subtle',
    cssVar: '--color-surface-bg-subtle',
    hint: 'コードブロック・控えめな器',
  },
  {
    name: 'color.surface.surface',
    cssVar: '--color-surface-surface',
    hint: 'カード・ポップオーバー面',
  },
  {
    name: 'color.surface.bg-emphasis',
    cssVar: '--color-surface-bg-emphasis',
    hint: 'ホバー面・強調バッジ背景',
  },
  {
    name: 'color.surface.border',
    cssVar: '--color-surface-border',
    hint: '標準の枠線・区切り線',
  },
  {
    name: 'color.surface.border-subtle',
    cssVar: '--color-surface-border-subtle',
    hint: '内側の控えめな区切り線',
  },
]

const TEXT: readonly ColorSwatchSpec[] = [
  {
    name: 'color.text.primary',
    cssVar: '--color-text-primary',
    hint: '見出し・本文（コントラスト 7.0+ 目安）',
  },
  {
    name: 'color.text.secondary',
    cssVar: '--color-text-secondary',
    hint: '説明文・ラベル（コントラスト 4.5+ 目安）',
  },
  {
    name: 'color.text.tertiary',
    cssVar: '--color-text-tertiary',
    hint: '注釈・フッター・プレースホルダー',
  },
  { name: 'color.text.disabled', cssVar: '--color-text-disabled', hint: '操作不可（Disabled）' },
]

export default function Color() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Color &amp; Protocol</h1>
        <p class="docs-page-lead">
          <code>creo-ui</code> の色彩設計は、<strong>Creo Theme Protocol v1</strong>（
          <code>{'protocol/themes/*.kdl'}</code>）に定義した{' '}
          <strong>5 色パレット（c1〜c5）と役割割り当て（roles）</strong>{' '}
          を唯一の起点とします。知覚的に均等な <strong>OKLCH 色空間</strong> のうえで、Light / Dark
          それぞれのコントラストを満たす <strong>53 個のカラートークン</strong>{' '}
          を自動導出し、Web・SwiftUI・Rust へ一括配布します（全 12 テーマの一覧は{' '}
          <A href="/foundations/theming">Theming</A> を参照してください）。
        </p>
      </header>

      {/* 図解 1: Creo Theme Protocol v1 パイプライン */}
      <section>
        <h2 class="docs-section-title">Creo Theme Protocol v1 — 5 色から 53 トークンへの展開</h2>
        <p class="docs-page-helper">
          53 個の色を手作業でメンテするのではなく、「世界観を決める 5 色」と「UI 上の 5
          つの役割」だけを KDL に記述し、ホバー段階・淡色背景・WCAG
          コントラスト調整はコンパイラが一貫した式で導出します（右上のテーマスイッチャーを切り替えると下の
          5 色もリアルタイムに変化します）。
        </p>

        <div class="docs-pdiag">
          <div class="docs-cdiag-flow">
            {/* Step 1 */}
            <div class="docs-cdiag-step">
              <div class="docs-cdiag-step-head">
                <span class="docs-pdiag-badge">Step 1</span>
                <strong>5 色パレット（KDL）</strong>
              </div>
              <div class="docs-cdiag-pillars">
                <For each={['c1', 'c2', 'c3', 'c4', 'c5'] as const}>
                  {(c) => (
                    <div class="docs-cdiag-pillar">
                      <span
                        class="docs-cdiag-pillar-swatch"
                        style={{ background: `var(--color-palette-${c})` }}
                      />
                      <code>{c}</code>
                    </div>
                  )}
                </For>
              </div>
              <small>調和する 5 色だけを OKLCH で定義</small>
            </div>

            <div class="docs-cdiag-arrow" aria-hidden="true">
              →
            </div>

            {/* Step 2 */}
            <div class="docs-cdiag-step">
              <div class="docs-cdiag-step-head">
                <span class="docs-pdiag-badge">Step 2</span>
                <strong>5 つの役割（roles）</strong>
              </div>
              <div class="docs-cdiag-roles">
                <span>
                  <code>canvas</code> 背景の基調
                </span>
                <span>
                  <code>ink</code> 文字の基調
                </span>
                <span>
                  <code>primary</code> 主アクセント
                </span>
                <span>
                  <code>secondary</code> 副アクセント
                </span>
                <span>
                  <code>tertiary</code> 第 3 アクセント
                </span>
              </div>
              <small>パレット番号を入れ替えるだけで別表情に</small>
            </div>

            <div class="docs-cdiag-arrow" aria-hidden="true">
              →
            </div>

            {/* Step 3 */}
            <div class="docs-cdiag-step is-highlight">
              <div class="docs-cdiag-step-head">
                <span class="docs-pdiag-badge">Step 3</span>
                <strong>53 トークン自動生成（Dark / Light）</strong>
              </div>
              <div class="docs-cdiag-slots">
                <div>
                  <strong>Palette</strong>
                  <span>5 個（c1〜c5）</span>
                </div>
                <div>
                  <strong>Brand</strong>
                  <span>12 個（3 軸 × 4 状態）</span>
                </div>
                <div>
                  <strong>Surface</strong>
                  <span>6 個（4 面 + 2 境界線）</span>
                </div>
                <div>
                  <strong>Text</strong>
                  <span>5 個（4 階層 + 反転）</span>
                </div>
                <div>
                  <strong>Semantic</strong>
                  <span>20 個（4 状態 × 5 派生）</span>
                </div>
                <div>
                  <strong>Focus / Hero / Shadow</strong>
                  <span>5 個（リング・影・背景）</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* 図解 2: 画面上の色レイヤー構造 */}
      <section>
        <h2 class="docs-section-title">画面上のレイヤー構造（地と図の役割分担）</h2>
        <p class="docs-page-helper">
          低彩度の <code>Surface</code> が空間の奥行き（地）をつくり、その上に読み順をつくる{' '}
          <code>Text</code>、操作を誘う <code>Brand</code>、システム状態を知らせる{' '}
          <code>Semantic</code>（図）が載る 4 層構造です。
        </p>

        <div class="docs-pdiag docs-pdiag-2col">
          {/* 左: Surface 深度の入れ子プレビュー */}
          <div class="docs-cdiag-layer-box">
            <div class="docs-cdiag-layer-label">
              <code>surface.bg-base</code>（最背面キャンバス）
            </div>
            <div class="docs-cdiag-layer-subtle">
              <div class="docs-cdiag-layer-label">
                <code>surface.bg-subtle</code>（コード・補助領域）
              </div>
              <div class="docs-cdiag-layer-card">
                <div class="docs-cdiag-layer-label">
                  <code>surface.surface</code> + <code>surface.border</code>（カード面）
                </div>
                <div class="docs-cdiag-layer-emphasis">
                  <code>surface.bg-emphasis</code>（強調・アクティブ面）
                </div>
              </div>
            </div>
          </div>

          {/* 右: その上に載る Text / Brand / Semantic */}
          <div class="docs-pdiag-panel">
            <div class="docs-pdiag-panel-head">
              <span>カード面の上に載る「図」の 3 系統</span>
            </div>
            <div class="docs-cdiag-fg-demo">
              <div class="docs-cdiag-fg-texts">
                <span style={{ color: 'var(--color-text-primary)', 'font-weight': '700' }}>
                  text.primary — 見出しと主本文（最も高いコントラスト）
                </span>
                <span style={{ color: 'var(--color-text-secondary)' }}>
                  text.secondary — 補足説明やラベル
                </span>
                <span style={{ color: 'var(--color-text-tertiary)' }}>
                  text.tertiary — 注釈・タイムスタンプ・フッター
                </span>
              </div>
              <div class="docs-cdiag-fg-pills">
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-brand-primary)',
                    color: 'var(--color-surface-bg-base)',
                  }}
                >
                  brand.primary
                </span>
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-brand-secondary)',
                    color: 'var(--color-surface-bg-base)',
                  }}
                >
                  brand.secondary
                </span>
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-brand-tertiary)',
                    color: 'var(--color-surface-bg-base)',
                  }}
                >
                  brand.tertiary
                </span>
              </div>
              <div class="docs-cdiag-fg-pills">
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-semantic-success-subtle)',
                    color: 'var(--color-semantic-success-text)',
                  }}
                >
                  <CreoIcon name={SHARED.check} size={12} /> success
                </span>
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-semantic-warning-subtle)',
                    color: 'var(--color-semantic-warning-text)',
                  }}
                >
                  warning
                </span>
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-semantic-error-subtle)',
                    color: 'var(--color-semantic-error-text)',
                  }}
                >
                  error
                </span>
                <span
                  class="docs-cdiag-chip"
                  style={{
                    background: 'var(--color-semantic-info-subtle)',
                    color: 'var(--color-semantic-info-text)',
                  }}
                >
                  info
                </span>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* 5 グループの役割と設計ルール */}
      <section>
        <h2 class="docs-section-title">カラーグループの役割と設計基準</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">グループ</th>
                <th class="creo-table-cell">画面での役割</th>
                <th class="creo-table-cell">構成・視覚特性</th>
                <th class="creo-table-cell">運用ルール</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={COLOR_GROUPS}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.group}</code>
                    </th>
                    <td class="creo-table-cell">{row.role}</td>
                    <td class="creo-table-cell">{row.visual}</td>
                    <td class="creo-table-cell">{row.rule}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      {/* Live tokens */}
      <section>
        <h2 class="docs-section-title">ライブトークン一覧</h2>
        <p class="docs-page-helper">
          ヘッダー右上のテーマスイッチャーでファミリーや Light / Dark
          を切り替えると、同じトークン名のまま値が切り替わる様子を確認できます。
        </p>
        <ColorGroup
          title="Palette（5 原色）"
          description="各テーマの KDL マニフェストで定義された 5 本の柱となるパレット色です。"
          swatches={PALETTE}
        />
        <ColorGroup
          title="Brand（ブランドアクセント）"
          description="操作対象やリンク、ブランドらしさを出す強調色です。primary / secondary / tertiary のそれぞれに hover・active・subtle 派生が自動生成されます。"
          swatches={BRAND}
        />
        <ColorGroup
          title="Semantic（状態フィードバック）"
          description="トースト・アラート・フォーム検証などに使う状態色です。テーマファミリーを変えても「緑＝成功・赤＝エラー」の意味が揺らぎません。"
          swatches={SEMANTIC}
        />
        <ColorGroup
          title="Surface（背景と境界線）"
          description="ページ背景からカード面、区切り線までの構造色です。彩度を抑えてコンテンツへの没入を助けます。"
          swatches={SURFACE}
        />
        <ColorGroup
          title="Text（文字階層）"
          description="見出し・本文から注釈・無効状態まで、WCAG コントラスト基準に沿って視線の優先順位をつくります。"
          swatches={TEXT}
        />
      </section>

      <section>
        <h2 class="docs-section-title">使い方</h2>
        <CodeBlock
          code={`// 1. テーマ正本 (protocol/themes/tale.kdl)
theme "tale" name="Tale" {
  palette {
    c1 "oklch(0.377 0.036 233.8)"
    c2 "oklch(0.635 0.076 183.1)"
    c3 "oklch(0.833 0.106 90.9)"
    c4 "oklch(0.775 0.109 62.8)"
    c5 "oklch(0.67 0.129 39.1)"
  }
  roles canvas=1 ink=3 primary=2 secondary=5 tertiary=4
}

/* 2. Web (CSS) */
.button {
  background: var(--color-brand-primary);
  color: var(--color-surface-bg-base);
}

// 3. Apple (SwiftUI)
Color.colorBrandPrimary

// 4. Rust (creo-ui / GPUI)
creo_ui::tokens::COLOR_BRAND_PRIMARY  // Rgb { r, g, b, a }`}
        />
      </section>
    </>
  )
}
