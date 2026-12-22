import { CUButton } from '@chronista-club/creo-ui/controls'
import { DEFAULT_TEMPO_RULER, tempoAt } from '@chronista-club/creo-ui-rhythm'
import {
  PresenceStage,
  pulseCreoClick,
  setCreoPulseHover,
  sharedPulse,
  subscribeFieldPulse,
} from '@chronista-club/creo-ui-rhythm/solid'
import { createSignal, For, onCleanup } from 'solid-js'

type StageKey = 'ground' | 'figure' | 'latent'

const STAGE_COPY: Record<StageKey, { title: string; body: string }> = {
  ground: {
    title: '地（Ground）',
    body: '定常の骨格や落ち着いたサーフェスです。主張しすぎず、視線の基準面として機能します。',
  },
  figure: {
    title: '図（Figure）',
    body: '選択状態や警告など、いま意識を向けたい対象だけにブランド色と強いコントラストを与えます。',
  },
  latent: {
    title: '裏（Latent）',
    body: '設定や診断情報は普段は折り畳み、必要な瞬間だけ同じ拍動の上で静かに引き出します。',
  },
}

const STOPS = [0, 1 / 3, 2 / 3, 1] as const

export default function RhythmPage() {
  onCleanup(subscribeFieldPulse())
  const [ratio, setRatio] = createSignal(1 / 3)
  const [stageKey, setStageKey] = createSignal<StageKey>('ground')
  const bpm = () => tempoAt(ratio())

  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Shells &amp; Packages · Rhythm</p>
        <h1>Rhythm &amp; Presence — 共通の拍動と受け渡し</h1>
        <p class="docs-page-lead">
          <code>@chronista-club/creo-ui-rhythm</code> は、単一の <code>requestAnimationFrame</code>{' '}
          時計でUI 全体の微脈動（<code>sharedPulse</code>）・ BPM テンポ定規（
          <code>DEFAULT_TEMPO_RULER</code>）・ビュー切替の受け渡し（
          <code>PresenceStage</code>）を駆動します。購読者が 0 のとき、または{' '}
          <code>prefers-reduced-motion: reduce</code> では自動停止します。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">ライブ共有拍動（sharedPulse）</h2>
        <div
          class="creo-card cu-col cu-gap-m"
          data-variant="outlined"
          data-padding="l"
          onPointerEnter={() => setCreoPulseHover(true)}
          onPointerLeave={() => setCreoPulseHover(false)}
        >
          <div class="cu-row cu-center cu-gap-s">
            <strong>uiBeat</strong>
            <span class="creo-badge" data-size="s">
              {sharedPulse().uiBeat.toFixed(2)}
            </span>
            <strong style={{ 'margin-left': 'var(--spacing-m)' }}>creoBeat</strong>
            <span class="creo-badge" data-variant="brand" data-size="s">
              {sharedPulse().creoBeat.toFixed(2)}
            </span>
            <span style={{ 'margin-left': 'auto' }}>
              <CUButton variant="secondary" size="s" onClick={() => pulseCreoClick()}>
                インパルスを送る
              </CUButton>
            </span>
          </div>
          <div class="docs-pulse-bar" aria-hidden="true">
            <div
              class="docs-pulse-fill"
              style={{ width: `${Math.min(100, Math.round(sharedPulse().creoBeat * 100))}%` }}
            />
          </div>
          <p class="docs-page-helper" style={{ margin: 0 }}>
            カードにホバーすると <code>arousal</code> が立ち上がり、クリックで{' '}
            <code>clickImpulse</code> が乗ります。左上のヘッダドットとも同じ時計で同期しています。
          </p>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">Tempo Ruler（選択範囲 52.7〜142.7 BPM）</h2>
        <div class="creo-card cu-col cu-gap-m" data-variant="outlined" data-padding="l">
          <div class="cu-row cu-center cu-gap-s">
            <span style={{ 'font-size': 'var(--typography-title-section)', 'font-weight': 700 }}>
              {bpm().toFixed(1)} BPM
            </span>
            <span class="creo-badge" data-size="s">
              base {DEFAULT_TEMPO_RULER.base} BPM
            </span>
            <span class="creo-badge" data-size="s">
              domain [{DEFAULT_TEMPO_RULER.domain[0]}, {DEFAULT_TEMPO_RULER.domain[1]}]
            </span>
          </div>
          <div class="cu-row cu-wrap cu-gap-xs">
            <For each={STOPS}>
              {(stop) => {
                const value = tempoAt(stop)
                return (
                  <CUButton
                    variant={Math.abs(ratio() - stop) < 0.01 ? 'primary' : 'secondary'}
                    size="s"
                    onClick={() => setRatio(stop)}
                  >
                    {value.toFixed(1)} BPM
                  </CUButton>
                )
              }}
            </For>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">PresenceStage によるビュー受け渡し</h2>
        <div class="cu-row cu-wrap cu-gap-xs">
          <For each={['ground', 'figure', 'latent'] as const}>
            {(k) => (
              <CUButton
                variant={stageKey() === k ? 'primary' : 'secondary'}
                size="s"
                pressed={stageKey() === k}
                onClick={() => setStageKey(k)}
              >
                {STAGE_COPY[k].title}
              </CUButton>
            )}
          </For>
        </div>
        <div style={{ 'margin-top': 'var(--spacing-m)' }}>
          <PresenceStage
            activeKey={stageKey}
            render={(key) => (
              <div class="docs-stage-panel">
                <h3 style={{ margin: '0 0 var(--spacing-xs)' }}>{STAGE_COPY[key].title}</h3>
                <p style={{ margin: 0, color: 'var(--color-text-secondary)' }}>
                  {STAGE_COPY[key].body}
                </p>
              </div>
            )}
          />
        </div>
      </section>
    </>
  )
}
