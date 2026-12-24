import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { createEffect, createSignal, For, onCleanup, Show } from 'solid-js'
import { type FamilyId, type Mode, THEME_FAMILIES, useDocsTheme } from './theme-store'

/**
 * コンパクトなテーマスイッチャー。
 * 閉じたときは「2 色ドット + モードアイコン」の小さなピル、
 * 開くと昼夜トグル + 6 ファミリーの 5 色パレットチップが並ぶ。
 */
export default function ThemeSwitcher() {
  const { setTheme, current, currentFamily } = useDocsTheme()
  const [open, setOpen] = createSignal(false)
  let rootRef: HTMLDivElement | undefined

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

          <div class="docs-theme-list">
            <For each={THEME_FAMILIES}>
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
                    <span class="docs-theme-item-label">{fam.label}</span>
                    <Show when={selected()}>
                      <span class="docs-theme-item-check" aria-hidden="true">
                        <CreoIcon name={SHARED.check} size={13} />
                      </span>
                    </Show>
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
