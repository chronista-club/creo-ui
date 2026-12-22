import { sharedPulse } from '@chronista-club/creo-ui-rhythm/solid'

export interface CreoBrandIconProps {
  /** 表示サイズ (px)。既定 22 */
  size?: number
  /** `sharedPulse()` に連動させて静かに呼吸させるか（既定 true） */
  animated?: boolean
  class?: string
  ariaLabel?: string
}

const TAU = Math.PI * 2
const DIAL_CX = 72
const DIAL_CY = 28
const DIAL_R = 14.2
const DIAL_START = 0.75 * Math.PI
const DIAL_FULL = 1.5 * Math.PI

function clamp(v: number, lo: number, hi: number): number {
  return v < lo ? lo : v > hi ? hi : v
}

function arcPath(cx: number, cy: number, r: number, start: number, sweep: number): string {
  const end = start + sweep
  const x1 = cx + r * Math.cos(start)
  const y1 = cy + r * Math.sin(start)
  const x2 = cx + r * Math.cos(end)
  const y2 = cy + r * Math.sin(end)
  const large = Math.abs(sweep) > Math.PI ? 1 : 0
  return `M ${x1.toFixed(2)} ${y1.toFixed(2)} A ${r} ${r} 0 ${large} 1 ${x2.toFixed(2)} ${y2.toFixed(2)}`
}

/**
 * `assets/brand/icon.luau`（VP Motion ID）の Web / SolidJS 版。
 * 2×2 グリッド上の 4 要素（Token Block / Rotary Dial / Slider / 3 Platform Bars）を
 * CSS テーマトークンと `creo-ui-rhythm` の共有拍動で描画する。
 */
export default function CreoBrandIcon(props: CreoBrandIconProps) {
  const animated = () => props.animated ?? true
  const size = () => props.size ?? 22

  const phase = () => (animated() ? sharedPulse().cometPhase : 0)
  const beat = () => (animated() ? Math.min(1, sharedPulse().creoBeat) : 0)
  const wave = () => (animated() ? Math.sin(phase() * TAU) : 0)
  const waveQ = () => (animated() ? Math.sin((phase() + 0.25) * TAU) : 0)

  const dialRatio = () => clamp(0.68 + 0.045 * wave() + 0.05 * beat(), 0.2, 0.96)
  const slRatio = () => clamp(0.62 + 0.05 * waveQ() + 0.04 * beat(), 0.18, 0.88)
  const thumbX = () => 13 + (43 - 13) * slRatio()

  const bar1W = () => clamp(29 + 1.0 * wave() + 0.6 * beat(), 14, 30)
  const bar2W = () => clamp(21 + 1.0 * waveQ(), 13, 30)
  const bar3W = () => clamp(26 - 1.0 * wave(), 14, 30)

  const guideOpacity = () => (0.18 + 0.1 * beat()).toFixed(3)

  return (
    <svg
      class={props.class}
      width={size()}
      height={size()}
      viewBox="0 0 100 100"
      fill="none"
      role={props.ariaLabel ? 'img' : undefined}
      aria-label={props.ariaLabel}
      aria-hidden={props.ariaLabel ? undefined : 'true'}
      style={{ display: 'block', 'flex-shrink': 0 }}
    >
      {/* 0. 2×2 整列ガイド */}
      <line
        x1="50"
        y1="12"
        x2="50"
        y2="88"
        stroke="var(--color-text-tertiary)"
        stroke-width="2.2"
        opacity={guideOpacity()}
      />
      <line
        x1="12"
        y1="50"
        x2="88"
        y2="50"
        stroke="var(--color-text-tertiary)"
        stroke-width="2.2"
        opacity={guideOpacity()}
      />

      {/* 1. 左上: Token / Surface Block */}
      <rect x="13" y="13" width="30" height="30" fill="var(--color-brand-primary)" opacity="0.95" />
      <rect
        x="18"
        y="19"
        width="14"
        height="4.8"
        fill="var(--color-surface-bg-base)"
        opacity="0.72"
      />

      {/* 2. 右上: Rotary Dial / Knob */}
      <path
        d={arcPath(DIAL_CX, DIAL_CY, DIAL_R, DIAL_START, DIAL_FULL)}
        stroke="var(--color-text-primary)"
        stroke-width="6.2"
        stroke-linecap="round"
        opacity="0.22"
      />
      <path
        d={arcPath(DIAL_CX, DIAL_CY, DIAL_R, DIAL_START, DIAL_FULL * dialRatio())}
        stroke="var(--color-brand-primary)"
        stroke-width="7.2"
        stroke-linecap="round"
      />
      <circle cx={DIAL_CX} cy={DIAL_CY} r="4" fill="var(--color-text-primary)" opacity="0.85" />

      {/* 3. 左下: Horizontal Slider */}
      <line
        x1="13"
        y1="72"
        x2="43"
        y2="72"
        stroke="var(--color-text-primary)"
        stroke-width="5.6"
        stroke-linecap="round"
        opacity="0.24"
      />
      <line
        x1="13"
        y1="72"
        x2={thumbX()}
        y2="72"
        stroke="var(--color-brand-secondary)"
        stroke-width="6.2"
        stroke-linecap="round"
      />
      <circle
        cx={thumbX()}
        cy="72"
        r="6.8"
        fill="var(--color-surface-bg-base)"
        stroke="var(--color-brand-secondary)"
        stroke-width="3"
      />

      {/* 4. 右下: 3 Platform Token Bars */}
      <rect x="57" y="57.5" width={bar1W()} height="5.8" fill="var(--color-brand-primary)" />
      <rect
        x="57"
        y="69.1"
        width={bar2W()}
        height="5.8"
        fill="var(--color-brand-secondary)"
        opacity="0.92"
      />
      <rect
        x="57"
        y="80.7"
        width={bar3W()}
        height="5.8"
        fill="var(--color-text-primary)"
        opacity="0.72"
      />
    </svg>
  )
}
