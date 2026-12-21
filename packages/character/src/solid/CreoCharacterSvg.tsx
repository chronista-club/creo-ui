import type { JSX } from '@solidjs/web'
import { createMemo, For, Show } from 'solid-js'
import { BUILTIN_CHARACTER_CATALOG, type CharacterType, findCharacterType } from '../catalog'
import type { ComposedCharacterFrame } from '../composer'
import { type CreoPersona, normalizePersona } from '../persona'
import { buildCharacterSvgModel } from '../svgModel'

export interface CreoCharacterSvgProps {
  persona: CreoPersona
  characterType?: CharacterType
  catalog?: readonly CharacterType[]
  frame?: ComposedCharacterFrame
  class?: string
  ariaLabel?: string
}

export function CreoCharacterSvg(props: CreoCharacterSvgProps): JSX.Element {
  const resolvedPersona = createMemo(() =>
    normalizePersona(props.persona, props.catalog ?? BUILTIN_CHARACTER_CATALOG),
  )
  const resolvedType = createMemo(
    () =>
      props.characterType ??
      findCharacterType(resolvedPersona().typeId, props.catalog ?? BUILTIN_CHARACTER_CATALOG),
  )
  const model = createMemo(() =>
    buildCharacterSvgModel(resolvedPersona(), resolvedType(), props.frame),
  )

  return (
    <svg
      class={props.class ? `cu-char-svg ${props.class}` : 'cu-char-svg'}
      viewBox={model().viewBox}
      role="img"
      aria-label={props.ariaLabel ?? model().title}
    >
      <title>{props.ariaLabel ?? model().title}</title>
      <For each={model().parts}>
        {(part) => (
          <ellipse
            cx={part.cx}
            cy={part.cy}
            rx={part.rx}
            ry={part.ry}
            fill={part.fill}
            opacity={part.opacity}
            transform={
              part.rotateDeg !== undefined
                ? `rotate(${part.rotateDeg} ${part.cx} ${part.cy})`
                : undefined
            }
          />
        )}
      </For>
      <For each={model().cheeks}>
        {(cheek) => (
          <ellipse
            cx={cheek.cx}
            cy={cheek.cy}
            rx={cheek.rx}
            ry={cheek.ry}
            fill={cheek.fill}
            opacity={cheek.opacity}
          />
        )}
      </For>
      <For each={model().eyes}>
        {(eye) => (
          <Show
            when={!eye.closed}
            fallback={
              <path
                d={`M ${(eye.cx - eye.rx).toFixed(2)} ${eye.cy} Q ${eye.cx} ${(eye.cy + eye.rx * 0.4).toFixed(2)} ${(eye.cx + eye.rx).toFixed(2)} ${eye.cy}`}
                stroke={eye.lidColor}
                stroke-width="2.4"
                stroke-linecap="round"
                fill="none"
              />
            }
          >
            <g>
              <ellipse cx={eye.cx} cy={eye.cy} rx={eye.rx} ry={eye.ry} fill={eye.irisColor} />
              <circle cx={eye.pupilCx} cy={eye.pupilCy} r={eye.pupilR} fill={eye.pupilColor} />
              <circle
                cx={eye.highlightCx}
                cy={eye.highlightCy}
                r={eye.highlightR}
                fill="#ffffff"
                opacity={eye.highlightOpacity}
              />
            </g>
          </Show>
        )}
      </For>
      <Show
        when={!model().mouth.isDot}
        fallback={
          <circle
            cx={model().mouth.cx}
            cy={model().mouth.cy}
            r={model().mouth.r}
            fill={model().mouth.fill}
          />
        }
      >
        <path
          d={model().mouth.d}
          stroke={model().mouth.stroke}
          stroke-width={model().mouth.strokeWidth}
          stroke-linecap="round"
          stroke-linejoin="round"
          fill={model().mouth.fill}
        />
      </Show>
    </svg>
  )
}
