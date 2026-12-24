import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { createEffect, createMemo, createSignal, For, onCleanup, onSettled, Show } from 'solid-js'

type FamilyId = 'mint' | 'sora' | 'contrast' | 'oldschool' | 'tale' | 'ichimi'
type Mode = 'light' | 'dark'
type ThemeId = `${FamilyId}-${Mode}`

interface FamilyMeta {
  id: FamilyId
  label: string
  /** 5 色カラフル版パレット（Contrast / Old School は元パレット確定値、Sora は素材抽出、Creo は暫定補完） */
  palette: readonly [string, string, string, string, string]
  /** 閉じたトリガーピル用の代表 2 色 */
  miniDots: readonly [string, string]
}

const FAMILIES: readonly FamilyMeta[] = [
  {
    id: 'mint',
    label: 'Creo',
    palette: [
      'oklch(0.78 0.13 140)',
      'oklch(0.75 0.12 160)',
      'oklch(0.75 0.11 195)',
      'oklch(0.72 0.11 250)',
      'oklch(0.7 0.12 300)',
    ],
    miniDots: ['oklch(0.75 0.12 160)', 'oklch(0.7 0.12 300)'],
  },
  {
    id: 'sora',
    label: '空 (Sora)',
    palette: [
      'oklch(0.851 0.112 155.1)',
      'oklch(0.918 0.104 172.7)',
      'oklch(0.958 0.054 196.3)',
      'oklch(0.943 0.086 149.8)',
      'oklch(0.98 0.073 107.7)',
    ],
    miniDots: ['oklch(0.851 0.112 155.1)', 'oklch(0.958 0.054 196.3)'],
  },
  {
    id: 'contrast',
    label: 'Contrast',
    palette: [
      'oklch(0.505 0.15 270.7)',
      'oklch(0.27 0.149 270.6)',
      'oklch(0.726 0.205 333.7)',
      'oklch(0.648 0.271 346.5)',
      'oklch(0.88 0.102 200.1)',
    ],
    miniDots: ['oklch(0.505 0.15 270.7)', 'oklch(0.648 0.271 346.5)'],
  },
  {
    id: 'oldschool',
    label: 'Old School',
    palette: [
      'oklch(0.658 0.119 218.5)',
      'oklch(0.732 0.14 111.3)',
      'oklch(0.98 0.099 109.9)',
      'oklch(0.393 0.106 141.7)',
      'oklch(0.706 0.187 47.2)',
    ],
    miniDots: ['oklch(0.658 0.119 218.5)', 'oklch(0.706 0.187 47.2)'],
  },
  {
    id: 'tale',
    label: 'tale',
    palette: [
      'oklch(0.377 0.036 233.8)',
      'oklch(0.635 0.076 183.1)',
      'oklch(0.833 0.106 90.9)',
      'oklch(0.775 0.109 62.8)',
      'oklch(0.67 0.129 39.1)',
    ],
    miniDots: ['oklch(0.635 0.076 183.1)', 'oklch(0.67 0.129 39.1)'],
  },
  {
    id: 'ichimi',
    label: 'Ichimi Bass',
    palette: [
      'oklch(0.482 0.092 308.4)',
      'oklch(0.263 0.098 311.9)',
      'oklch(0.684 0.192 351.5)',
      'oklch(0.603 0.24 6.4)',
      'oklch(0.768 0.028 208.3)',
    ],
    miniDots: ['oklch(0.684 0.192 351.5)', 'oklch(0.603 0.24 6.4)'],
  },
]

const VALID_IDS = new Set<string>(FAMILIES.flatMap((f) => [`${f.id}-light`, `${f.id}-dark`]))
const STORAGE_KEY = 'creo-ui-docs.theme'

function splitTheme(id: ThemeId): { family: FamilyId; mode: Mode } {
  const [family, mode] = id.split('-') as [FamilyId, Mode]
  return { family, mode }
}

/**
 * コンパクトなテーマスイッチャー。
 * 閉じたときは「2 色ドット + モードアイコン」の小さなピル、
 * 開くと昼夜トグル + 6 ファミリーの 5 色パレットチップが並ぶ。
 */
export default function ThemeSwitcher() {
  const [theme, setTheme] = createSignal<ThemeId>('mint-dark')
  const [open, setOpen] = createSignal(false)
  let rootRef: HTMLDivElement | undefined

  const current = createMemo(() => splitTheme(theme()))
  const currentFamily = createMemo(
    () => FAMILIES.find((f) => f.id === current().family) ?? FAMILIES[0],
  )

  onSettled(() => {
    if (typeof window === 'undefined') return
    const saved = window.localStorage.getItem(STORAGE_KEY)
    if (saved && VALID_IDS.has(saved)) {
      setTheme(saved as ThemeId)
    }
  })

  createEffect(
    () => theme(),
    (next) => {
      if (typeof document === 'undefined') return
      document.documentElement.setAttribute('data-theme', next)
      if (typeof window !== 'undefined') {
        window.localStorage.setItem(STORAGE_KEY, next)
      }
    },
  )

  createEffect(
    () => open(),
    (isOpen) => {
      if (!isOpen || typeof document === 'undefined') return
      const onPointerDown = (e: PointerEvent) => {
        if (rootRef && !rootRef.contains(e.target as Node)) setOpen(false)
      }
      const onKeyDown = (e: KeyboardEvent) => {
        if (e.key === 'Escape') setOpen(false)
      }
      document.addEventListener('pointerdown', onPointerDown)
      document.addEventListener('keydown', onKeyDown)
      onCleanup(() => {
        document.removeEventListener('pointerdown', onPointerDown)
        document.removeEventListener('keydown', onKeyDown)
      })
    },
  )

  const pickFamily = (family: FamilyId) => {
    setTheme(`${family}-${current().mode}`)
  }

  const pickMode = (mode: Mode) => {
    setTheme(`${current().family}-${mode}`)
  }

  return (
    <div class="docs-theme-picker" ref={rootRef}>
      <button
        type="button"
        class="docs-theme-trigger"
        aria-label={`テーマ切替（現在: ${currentFamily().label} ${current().mode}）`}
        title={`${currentFamily().label} · ${current().mode}`}
        aria-haspopup="dialog"
        aria-expanded={open() ? 'true' : 'false'}
        onClick={() => setOpen((v) => !v)}
      >
        <span class="docs-theme-mini-dots" aria-hidden="true">
          <span style={{ background: currentFamily().miniDots[0] }} />
          <span style={{ background: currentFamily().miniDots[1] }} />
        </span>
        <span class="docs-theme-mode-glyph" aria-hidden="true">
          {current().mode === 'dark' ? '☾' : '☀'}
        </span>
      </button>

      <Show when={open()}>
        <div class="docs-theme-popover" role="dialog" aria-label="テーマを選択">
          <fieldset class="docs-theme-modes" aria-label="Light / Dark">
            <button
              type="button"
              class="docs-theme-mode-btn"
              data-active={current().mode === 'light' ? 'true' : undefined}
              onClick={() => pickMode('light')}
            >
              <span aria-hidden="true">☀</span>
              <span>Light</span>
            </button>
            <button
              type="button"
              class="docs-theme-mode-btn"
              data-active={current().mode === 'dark' ? 'true' : undefined}
              onClick={() => pickMode('dark')}
            >
              <span aria-hidden="true">☾</span>
              <span>Dark</span>
            </button>
          </fieldset>

          <div class="docs-theme-grid">
            <For each={FAMILIES}>
              {(fam) => {
                const selected = () => current().family === fam.id
                return (
                  <button
                    type="button"
                    class="docs-theme-item"
                    data-active={selected() ? 'true' : undefined}
                    onClick={() => pickFamily(fam.id)}
                  >
                    <span class="docs-theme-swatch" aria-hidden="true">
                      <For each={fam.palette}>
                        {(color) => <span class="docs-theme-dot" style={{ background: color }} />}
                      </For>
                    </span>
                    <span class="docs-theme-item-row">
                      <span class="docs-theme-item-label">{fam.label}</span>
                      <Show when={selected()}>
                        <span class="docs-theme-item-check" aria-hidden="true">
                          <CreoIcon name={SHARED.check} size={13} />
                        </span>
                      </Show>
                    </span>
                  </button>
                )
              }}
            </For>
          </div>
        </div>
      </Show>
    </div>
  )
}
