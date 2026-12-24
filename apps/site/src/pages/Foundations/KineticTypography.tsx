import { createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'
import { MOTION_DURATION_VAL, MOTION_EASING_VAL } from '../../ui/token-values'

type KineticRow = {
  readonly utility: string
  readonly trigger: string
  readonly effect: string
  readonly useCase: string
}

const UTILITIES: readonly KineticRow[] = [
  {
    utility: '.creo-kinetic-hero',
    trigger: ':hover',
    effect: '字間（-0.02em → -0.01em）・太さ（700 → 800）・傾き（slnt -2）を遷移',
    useCase: 'ヒーロー見出し・ランディング CTA・注目カードタイトル',
  },
  {
    utility: '.creo-kinetic-gradient',
    trigger: '静的（動きなし）',
    effect: 'brand primary → secondary のグラデーションで文字を塗りつぶし',
    useCase: 'ブランド見出し・プロモーション強調',
  },
  {
    utility: '.creo-kinetic-reveal',
    trigger: '要素表示時（forwards）',
    effect: 'opacity 0 / translateY(8px) → 1 / 0。data-delay="1..3" で 80ms ずつ遅延',
    useCase: 'ページ初期表示やオンボーディングの段階的な登場演出',
  },
] as const

type RuleItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RULES: readonly RuleItem[] = [
  {
    category: '適用範囲（表示専用）',
    criteria: [
      '本文・長文リーディング領域には使いません。読み進める際の視線の安定を最優先します。',
      'テキスト編集・執筆領域には使いません。集中を妨げる動きを避けます。',
      'コード・ログ・ターミナル領域では一切使いません。等幅グリッドの判読性を守ります。',
      '通常の操作 UI ではボタンのホバーなど控えめな反応に留めます。',
    ],
  },
  {
    category: 'バリアブルフォントへの対応',
    criteria: [
      'font-variation-settings（wght / slnt）は可変フォント利用時のみ細かく反応します。',
      '非可変フォントの環境でも、字間（letter-spacing）の遷移など他プロパティは機能します。',
      'アプリ側で --typography-family-sans に可変フォントを先頭追加すれば自動で有効になります。',
    ],
  },
  {
    category: 'モーション低減への配慮',
    criteria: [
      'prefers-reduced-motion: reduce 環境ではトランジションと登場アニメーションを停止します。',
      '.creo-kinetic-reveal は最初から opacity: 1 / transform: none の静止表示に切り替わります。',
      '.creo-kinetic-gradient は動きを持たない装飾のため、 reduced-motion でも維持します。',
    ],
  },
  {
    category: 'Motion トークンとの連動',
    criteria: [
      '.creo-kinetic-hero の遷移は --motion-mapping-frame-morph-*（slow / spring）を参照します。',
      '.creo-kinetic-reveal の登場は --motion-mapping-modal-enter-*（slow / out）を参照します。',
      '時間やイージングは直書きせず、モーション定義と同期させます。',
    ],
  },
] as const

export default function KineticTypography() {
  const [replayKey, setReplayKey] = createSignal(0)

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Kinetic typography</h1>
        <p class="docs-page-lead">
          文字が呼吸するような表現を、<strong>ヒーロー・見出しなどの表示専用</strong>{' '}
          に限定して用意しています。
          <A href="/foundations/typography">本文・執筆・ログの領域</A>{' '}
          には持ち込まず、読み書きの安定を守ります。時間と曲線は{' '}
          <A href="/foundations/motion">Motion</A> トークンと連動し、
          <code>prefers-reduced-motion: reduce</code> では静的な表示へ安全に切り替わります。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">適用境界とモーション低減時の挙動</h2>
        <div class="docs-ktdiag-boundary">
          <article class="docs-ktdiag-zone" data-kind="ok">
            <span class="docs-ktdiag-badge">使ってよい領域（Display 限定）</span>
            <ul>
              <li>ランディングページのヒーロー見出し</li>
              <li>オンボーディングの段階的な導入見出し</li>
              <li>ブランドを象徴する静的なグラデーションタイトル</li>
            </ul>
          </article>
          <article class="docs-ktdiag-zone" data-kind="ng">
            <span class="docs-ktdiag-badge">使わない領域（静的維持）</span>
            <ul>
              <li>本文・記事・長文ドキュメント</li>
              <li>エディタ・フォームなどの編集・執筆画面</li>
              <li>コード・ログ・ターミナル出力</li>
            </ul>
          </article>
        </div>
        <div class="docs-ktdiag-fallback">
          <code>prefers-reduced-motion: reduce</code>
          <span>
            <code>.creo-kinetic-hero</code> 遷移なし固定 ・ <code>.creo-kinetic-reveal</code>{' '}
            最初から不透明表示 ・ <code>.creo-kinetic-gradient</code> 静止装飾のため維持
          </span>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ライブプレビュー — 3 つのユーティリティ</h2>
        <p class="docs-page-helper">
          ホバーや再生ボタンで実際の挙動を確認できます。色と曲線は現在のテーマおよび{' '}
          <code>motion.mapping</code> に追従します。
        </p>

        <div class="docs-preview-row-label">
          .creo-kinetic-hero（ホバーで字間・太さ・傾きが変化 — frame-morph:{' '}
          {MOTION_DURATION_VAL.slow} / {MOTION_EASING_VAL.spring}）
        </div>
        <div
          class="docs-component-preview"
          style={{ padding: 'var(--spacing-xl)', 'text-align': 'center' }}
        >
          <h2 class="creo-kinetic-hero">Hover me, breathe</h2>
        </div>

        <div class="docs-preview-row-label">
          .creo-kinetic-gradient（brand primary → secondary の静止グラデーション）
        </div>
        <div
          class="docs-component-preview"
          style={{ padding: 'var(--spacing-xl)', 'text-align': 'center' }}
        >
          <h2 class="creo-kinetic-gradient">Creo Identity</h2>
        </div>

        <div class="docs-ktdiag-replay-head">
          <div class="docs-preview-row-label" style={{ margin: 0 }}>
            .creo-kinetic-reveal（data-delay 1..3 で 80ms ずつ段階表示）
          </div>
          <button
            type="button"
            class="creo-btn"
            data-size="xs"
            data-variant="secondary"
            onClick={() => setReplayKey((n) => n + 1)}
          >
            もう一度再生
          </button>
        </div>
        <div class="docs-component-preview docs-ktdiag-reveal-stage">
          <For each={[replayKey()]}>
            {() => (
              <>
                <h3
                  class="creo-kinetic-reveal"
                  style={{ 'font-size': 'var(--typography-display-s)' }}
                >
                  1. First line
                </h3>
                <h3
                  class="creo-kinetic-reveal"
                  data-delay="1"
                  style={{ 'font-size': 'var(--typography-display-s)' }}
                >
                  2. Staggered second (+80ms)
                </h3>
                <h3
                  class="creo-kinetic-reveal"
                  data-delay="2"
                  style={{ 'font-size': 'var(--typography-display-s)' }}
                >
                  3. Staggered third (+160ms)
                </h3>
              </>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">ユーティリティ仕様一覧</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">クラス名</th>
                <th class="creo-table-cell">発動条件</th>
                <th class="creo-table-cell">変化内容</th>
                <th class="creo-table-cell">主な用途</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={UTILITIES}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.utility}</code>
                    </th>
                    <td class="creo-table-cell">{row.trigger}</td>
                    <td class="creo-table-cell">{row.effect}</td>
                    <td class="creo-table-cell">{row.useCase}</td>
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
          code={`<!-- ヒーロー見出し（ホバーで変化） -->
<h1 class="creo-kinetic-hero">Hero title</h1>

<!-- ブランドグラデーション文字（静止装飾） -->
<h1 class="creo-kinetic-gradient">Creo Identity</h1>

<!-- 初期表示の段階的な登場（data-delay="1".."3"） -->
<h1 class="creo-kinetic-reveal">First line</h1>
<h2 class="creo-kinetic-reveal" data-delay="1">Second line</h2>
<p class="creo-kinetic-reveal" data-delay="2">Third line</p>

<!-- NG: 本文・長文領域への適用 -->
<article class="memory-content">
  <p class="creo-kinetic-hero">Long-form reading text...</p>
</article>

<!-- OK: 表示専用の見出しに限定 -->
<header class="hero">
  <h1 class="creo-kinetic-hero">Display title</h1>
</header>
<article class="memory-content">
  <p>Long-form reading text...</p>
</article>`}
        />
      </section>
    </>
  )
}
