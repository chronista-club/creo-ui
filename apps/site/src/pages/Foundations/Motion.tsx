import { createMemo, createSignal, For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'
import { MOTION_DURATION_MS, MOTION_DURATION_VAL, MOTION_EASING_VAL } from '../../ui/token-values'

type DurationItem = {
  readonly key: keyof typeof MOTION_DURATION_MS
  readonly label: string
  readonly value: string
  readonly ms: number
  readonly use: string
}

const DURATIONS: readonly DurationItem[] = [
  {
    key: 'instant',
    label: 'instant',
    value: MOTION_DURATION_VAL.instant,
    ms: MOTION_DURATION_MS.instant,
    use: '押下・フォーカスリング',
  },
  {
    key: 'fast',
    label: 'fast',
    value: MOTION_DURATION_VAL.fast,
    ms: MOTION_DURATION_MS.fast,
    use: 'ホバー・ドロップダウン',
  },
  {
    key: 'normal',
    label: 'normal',
    value: MOTION_DURATION_VAL.normal,
    ms: MOTION_DURATION_MS.normal,
    use: 'トグル・退場・画面遷移（既定）',
  },
  {
    key: 'slow',
    label: 'slow',
    value: MOTION_DURATION_VAL.slow,
    ms: MOTION_DURATION_MS.slow,
    use: 'モーダル登場・Frame morph',
  },
  {
    key: 'lazy',
    label: 'lazy',
    value: MOTION_DURATION_VAL.lazy,
    ms: MOTION_DURATION_MS.lazy,
    use: 'スケルトン・不定進行バー',
  },
] as const

type EasingItem = {
  readonly key: string
  readonly value: string
  readonly path: string
  readonly use: string
}

const EASINGS: readonly EasingItem[] = [
  {
    key: 'linear',
    value: MOTION_EASING_VAL.linear,
    path: 'M 0 100 L 100 0',
    use: '等速（読み込み・進捗バー）',
  },
  {
    key: 'in',
    value: MOTION_EASING_VAL.in,
    path: 'M 0 100 C 40 100 100 0 100 0',
    use: '加速（退場・押し込み）',
  },
  {
    key: 'out',
    value: MOTION_EASING_VAL.out,
    path: 'M 0 100 C 0 100 20 0 100 0',
    use: '減速（登場・ホバー）',
  },
  {
    key: 'in-out',
    value: MOTION_EASING_VAL.inOut,
    path: 'M 0 100 C 40 100 20 0 100 0',
    use: '両端滑らか（状態切替・遷移）',
  },
  {
    key: 'spring',
    value: MOTION_EASING_VAL.spring,
    path: 'M 0 100 C 20 20 20 0 100 0',
    use: '弾む曲線（3D Frame morph）',
  },
] as const

type MappingRow = {
  readonly useCase: string
  readonly durationKey: keyof typeof MOTION_DURATION_VAL
  readonly easingKey: 'linear' | 'in' | 'out' | 'in-out' | 'spring'
  readonly durationVar: string
  readonly easingVar: string
  readonly why: string
}

const MAPPINGS: readonly MappingRow[] = [
  {
    useCase: 'hover',
    durationKey: 'fast',
    easingKey: 'out',
    durationVar: '--motion-mapping-hover-duration',
    easingVar: '--motion-mapping-hover-easing',
    why: '小さな表面変化を軽やかに示し、静かに落ち着かせます。',
  },
  {
    useCase: 'press',
    durationKey: 'instant',
    easingKey: 'in',
    durationVar: '--motion-mapping-press-duration',
    easingVar: '--motion-mapping-press-easing',
    why: '押下への即応と、ぐっと押し込む感触を返します。',
  },
  {
    useCase: 'toggle',
    durationKey: 'normal',
    easingKey: 'in-out',
    durationVar: '--motion-mapping-toggle-duration',
    easingVar: '--motion-mapping-toggle-easing',
    why: 'Switch や Checkbox などの状態切替を両端滑らかに運びます。',
  },
  {
    useCase: 'focus-ring',
    durationKey: 'instant',
    easingKey: 'out',
    durationVar: '--motion-mapping-focus-ring-duration',
    easingVar: '--motion-mapping-focus-ring-easing',
    why: 'キーボードの Tab 移動に遅れずリングを立ち上げます。',
  },
  {
    useCase: 'dropdown',
    durationKey: 'fast',
    easingKey: 'out',
    durationVar: '--motion-mapping-dropdown-duration',
    easingVar: '--motion-mapping-dropdown-easing',
    why: 'メニューやツールチップを軽快に手前へ開きます。',
  },
  {
    useCase: 'modal-enter',
    durationKey: 'slow',
    easingKey: 'out',
    durationVar: '--motion-mapping-modal-enter-duration',
    easingVar: '--motion-mapping-modal-enter-easing',
    why: 'ダイアログやドロワーを落ち着いた速度で前面に据えます。',
  },
  {
    useCase: 'modal-exit',
    durationKey: 'normal',
    easingKey: 'in',
    durationVar: '--motion-mapping-modal-exit-duration',
    easingVar: '--motion-mapping-modal-exit-easing',
    why: '閉じるときは登場より素早く引き下げて邪魔をしません。',
  },
  {
    useCase: 'page-transition',
    durationKey: 'normal',
    easingKey: 'in-out',
    durationVar: '--motion-mapping-page-transition-duration',
    easingVar: '--motion-mapping-page-transition-easing',
    why: '画面の切り替わりを一定のテンポで滑らかに繋ぎます。',
  },
  {
    useCase: 'frame-morph',
    durationKey: 'slow',
    easingKey: 'spring',
    durationVar: '--motion-mapping-frame-morph-duration',
    easingVar: '--motion-mapping-frame-morph-easing',
    why: 'Creo らしい弾力のある曲線で立体的な変形を表します。',
  },
  {
    useCase: 'skeleton-shimmer',
    durationKey: 'lazy',
    easingKey: 'linear',
    durationVar: '--motion-mapping-skeleton-shimmer-duration',
    easingVar: '--motion-mapping-skeleton-shimmer-easing',
    why: '途切れのない一定速度の光で待機状態を示します。',
  },
  {
    useCase: 'progress-indeterminate',
    durationKey: 'lazy',
    easingKey: 'linear',
    durationVar: '--motion-mapping-progress-indeterminate-duration',
    easingVar: '--motion-mapping-progress-indeterminate-easing',
    why: '完了時刻が未知の進捗を等速で流し続けます。',
  },
] as const

const MAX_MS = MOTION_DURATION_MS.lazy

const easingValueFor = (key: MappingRow['easingKey']): string =>
  key === 'in-out' ? MOTION_EASING_VAL.inOut : MOTION_EASING_VAL[key]

type RuleItem = {
  readonly category: string
  readonly criteria: readonly string[]
}

const RULES: readonly RuleItem[] = [
  {
    category: '用途ベースでの選択',
    criteria: [
      '「何 ms にするか」を都度判断せず、11 種類の用途マッピングから近い意図を選びます。',
      '既存 11 種類で表現できない動きが必要になったときだけ、PR で新マッピングを追加します。',
      '個別コンポーネントの CSS に時間やイージングを直書きしません。',
    ],
  },
  {
    category: 'モーション低減への適合',
    criteria: [
      'prefers-reduced-motion: reduce では transition / animation を無効化します。',
      '色や位置など状態変化の結果自体は静的に反映し、情報が欠落しないようにします。',
      'フォーカスリングは表示を維持したまま、遷移アニメーションのみ停止します。',
    ],
  },
  {
    category: 'Rhythm & Presence との棲み分け',
    criteria: [
      'このページが扱うのはボタン押下・モーダル開閉など操作に反応する遷移トークンです。',
      '画面横断の呼吸や共通拍動など、継続的な存在感の演出は Rhythm & Presence が担当します。',
    ],
  },
] as const

export default function Motion() {
  const [selectedKey, setSelectedKey] = createSignal<string>('frame-morph')
  const [forward, setForward] = createSignal(false)

  const selected = createMemo(
    () => MAPPINGS.find((m) => m.useCase === selectedKey()) ?? MAPPINGS[0],
  )

  const handleSelect = (useCase: string): void => {
    setSelectedKey(useCase)
    setForward((v) => !v)
  }

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Motion</h1>
        <p class="docs-page-lead">
          動きは <strong>5 段階の時間 × 5 種の曲線</strong> を束ねた{' '}
          <strong>11 の用途マッピング</strong> で定義しています。数値を主観で決めるのではなく、
          「ホバー」「押下」「モーダル登場」などの用途名で参照します。継続的な拍動や存在感の仕組みは{' '}
          <A href="/packages/rhythm">Rhythm &amp; Presence</A> を参照してください。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Duration（5 段階）と Easing（5 曲線）</h2>
        <div class="docs-mdiag-durations">
          <For each={DURATIONS}>
            {(d) => (
              <div class="docs-mdiag-dur-row">
                <code>{d.label}</code>
                <div class="docs-mdiag-dur-track">
                  <div class="docs-mdiag-dur-fill" style={{ width: `${(d.ms / MAX_MS) * 100}%` }} />
                </div>
                <span class="docs-mdiag-dur-val">{d.value}</span>
                <small>{d.use}</small>
              </div>
            )}
          </For>
        </div>

        <div class="docs-mdiag-easings">
          <For each={EASINGS}>
            {(e) => (
              <article class="docs-mdiag-ease-card">
                <svg class="docs-mdiag-ease-svg" viewBox="-6 -6 112 112" aria-hidden="true">
                  <line x1="0" y1="100" x2="100" y2="0" class="docs-mdiag-ease-ref" />
                  <path d={e.path} class="docs-mdiag-ease-curve" />
                  <circle cx="0" cy="100" r="3.5" class="docs-mdiag-ease-dot" />
                  <circle cx="100" cy="0" r="3.5" class="docs-mdiag-ease-dot" />
                </svg>
                <code>{e.key}</code>
                <small>{e.use}</small>
                <span class="docs-mdiag-ease-fn">{e.value}</span>
              </article>
            )}
          </For>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">インタラクティブ再生ステージ（11 用途）</h2>
        <p class="docs-page-helper">
          用途を選ぶか「再生」を押すと、対応する <code>duration</code> と <code>easing</code>{' '}
          トークンで右のパックが移動します。
        </p>
        <div class="docs-mdiag-stage">
          <div class="docs-mdiag-pills">
            <For each={MAPPINGS}>
              {(m) => (
                <button
                  type="button"
                  class="creo-btn"
                  data-size="xs"
                  data-variant={selected().useCase === m.useCase ? 'primary' : 'secondary'}
                  onClick={() => handleSelect(m.useCase)}
                >
                  {m.useCase}
                </button>
              )}
            </For>
          </div>
          <div class="docs-mdiag-track-box">
            <div class="docs-mdiag-track">
              <div
                class="docs-mdiag-puck"
                data-forward={forward() ? 'true' : 'false'}
                style={{
                  'transition-duration': `var(${selected().durationVar})`,
                  'transition-timing-function': `var(${selected().easingVar})`,
                }}
              />
            </div>
            <button
              type="button"
              class="creo-btn"
              data-size="s"
              data-variant="primary"
              onClick={() => setForward((v) => !v)}
            >
              再生
            </button>
          </div>
          <div class="docs-mdiag-readout">
            <div>
              <code>motion.mapping.{selected().useCase}</code>
              <span>
                {selected().durationKey} ({MOTION_DURATION_VAL[selected().durationKey]}) /{' '}
                {selected().easingKey} ({easingValueFor(selected().easingKey)})
              </span>
            </div>
            <p>{selected().why}</p>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">11 マッピング一覧</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell">用途</th>
                <th class="creo-table-cell">Duration</th>
                <th class="creo-table-cell">Easing</th>
                <th class="creo-table-cell">意図</th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={MAPPINGS}>
                {(row) => (
                  <tr class="creo-table-row">
                    <th class="creo-table-cell">
                      <code>{row.useCase}</code>
                    </th>
                    <td class="creo-table-cell">
                      <code>
                        {row.durationKey} ({MOTION_DURATION_VAL[row.durationKey]})
                      </code>
                    </td>
                    <td class="creo-table-cell">
                      <code>{row.easingKey}</code>
                    </td>
                    <td class="creo-table-cell">{row.why}</td>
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
          code={`/* コンポーネントは用途マッピングを参照 */
.creo-btn {
  transition:
    background-color
      var(--motion-mapping-hover-duration)
      var(--motion-mapping-hover-easing),
    transform
      var(--motion-mapping-press-duration)
      var(--motion-mapping-press-easing);
}

/* モーダル登場 */
.creo-dialog[open] {
  animation: dialog-enter
    var(--motion-mapping-modal-enter-duration)
    var(--motion-mapping-modal-enter-easing);
}

/* スケルトン読み込み */
.creo-skeleton::after {
  animation: shimmer
    var(--motion-mapping-skeleton-shimmer-duration)
    var(--motion-mapping-skeleton-shimmer-easing)
    infinite;
}

/* モーション低減対応 */
@media (prefers-reduced-motion: reduce) {
  .creo-btn,
  .creo-skeleton::after {
    transition: none;
    animation: none;
  }
}`}
        />
      </section>
    </>
  )
}
