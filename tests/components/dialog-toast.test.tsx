import { type JSX, render } from '@solidjs/web'
import { createSignal, flush } from 'solid-js'
import { afterEach, expect, test, vi } from 'vitest'
import {
  CUButton,
  CUDialog,
  CUDialogBody,
  type CUDialogCloseReason,
  CUDialogFooter,
  CUDialogHeader,
  CUDialogTitle,
  CUToast,
  CUToastRegion,
  createToaster,
} from '../../packages/core/src/controls'

const cleanups: Array<() => void> = []

afterEach(() => {
  vi.useRealTimers()
  for (const cleanup of cleanups.splice(0).reverse()) cleanup()
})

function mount(component: () => JSX.Element): HTMLDivElement {
  const container = document.createElement('div')
  document.body.append(container)
  const dispose = render(component, container)
  cleanups.push(() => {
    dispose()
    container.remove()
  })
  return container
}

test('CUDialog (宣言的 props) は ARIA 自動結線・開閉同期・閉じる要因通知・トリガーへのフォーカス復帰を行う', () => {
  const [open, setOpen] = createSignal(false)
  const reasons: Array<CUDialogCloseReason | 'open'> = []
  let triggerBtn!: HTMLButtonElement

  const container = mount(() => (
    <div>
      <button
        ref={triggerBtn}
        type="button"
        onClick={() => {
          setOpen(true)
        }}
      >
        削除ダイアログを開く
      </button>
      <CUDialog
        open={open()}
        onOpenChange={(next, reason) => {
          reasons.push(reason)
          setOpen(next)
        }}
        size="s"
        variant="destructive"
        title="削除の確認"
        description="この項目を完全に削除します。取り消せません。"
        footer={<CUButton onClick={() => setOpen(false)}>キャンセル</CUButton>}
      />
    </div>
  ))
  flush()

  const dialog = container.querySelector('dialog')!
  expect(dialog.open).toBe(false)
  expect(dialog.getAttribute('data-size')).toBe('s')
  expect(dialog.getAttribute('data-variant')).toBe('destructive')

  // aria-labelledby & aria-describedby match the rendered title and body elements
  const titleEl = dialog.querySelector('.creo-dialog-title') as HTMLElement
  const bodyEl = dialog.querySelector('.creo-dialog-body') as HTMLElement
  expect(dialog.getAttribute('aria-labelledby')).toBe(titleEl.id)
  expect(dialog.getAttribute('aria-describedby')).toBe(bodyEl.id)

  // Focus trigger, open modal, then close via close button -> focus returns to triggerBtn
  triggerBtn.focus()
  expect(document.activeElement).toBe(triggerBtn)
  triggerBtn.click()
  flush()
  expect(dialog.open).toBe(true)

  const closeBtn = dialog.querySelector('.creo-dialog-close') as HTMLButtonElement
  closeBtn.focus()
  closeBtn.click()
  flush()
  expect(dialog.open).toBe(false)
  expect(reasons).toEqual(['close-button'])
  expect(document.activeElement).toBe(triggerBtn)
})

test('CUDialog (Compound) は Controlled 時の Escape 拒否（DOM 非乖離）と backdrop 座標ガードを守る', () => {
  const [open, setOpen] = createSignal(true)
  const [locked, setLocked] = createSignal(true)
  const closeRequests: CUDialogCloseReason[] = []

  const container = mount(() => (
    <CUDialog
      open={open()}
      onOpenChange={(next, reason) => {
        if (reason !== 'open') closeRequests.push(reason)
        if (!locked()) setOpen(next)
      }}
    >
      <CUDialogHeader>
        <CUDialogTitle>編集中</CUDialogTitle>
      </CUDialogHeader>
      <CUDialogBody>未保存の変更があります</CUDialogBody>
      <CUDialogFooter>
        <button type="button">保存</button>
      </CUDialogFooter>
    </CUDialog>
  ))
  flush()

  const dialog = container.querySelector('dialog')!
  expect(dialog.open).toBe(true)
  // describe 未指定のため aria-describedby は出力しない
  expect(dialog.getAttribute('aria-describedby')).toBeNull()

  // Controlled parent rejects close while locked() === true -> native dialog.open stays true!
  const cancelEv = new Event('cancel', { cancelable: true })
  dialog.dispatchEvent(cancelEv)
  flush()
  expect(cancelEv.defaultPrevented).toBe(true)
  expect(closeRequests).toEqual(['escape'])
  expect(dialog.open).toBe(true)

  // Coordinate guard: synthetic click (detail=0) or interior coordinates do NOT count as backdrop
  dialog.getBoundingClientRect = () =>
    ({
      left: 100,
      top: 100,
      right: 500,
      bottom: 400,
      width: 400,
      height: 300,
      x: 100,
      y: 100,
      toJSON: () => ({}),
    }) as DOMRect

  setLocked(false)
  flush()

  // Inside rect -> ignored
  dialog.dispatchEvent(
    new MouseEvent('click', { bubbles: true, detail: 1, clientX: 250, clientY: 200 }),
  )
  flush()
  expect(dialog.open).toBe(true)

  // Keyboard synthetic click (detail=0) -> ignored
  dialog.dispatchEvent(
    new MouseEvent('click', { bubbles: true, detail: 0, clientX: 10, clientY: 10 }),
  )
  flush()
  expect(dialog.open).toBe(true)

  // True backdrop click outside rect -> closes cleanly
  dialog.dispatchEvent(
    new MouseEvent('click', { bubbles: true, detail: 1, clientX: 20, clientY: 20 }),
  )
  flush()
  expect(dialog.open).toBe(false)
  expect(closeRequests[closeRequests.length - 1]).toBe('backdrop')
})

test('CUToastRegion と createToaster は severity 別 ARIA role・DOM 保持・ホバー一時停止・Portal 描画を行う', () => {
  vi.useFakeTimers()
  const toaster = createToaster({ defaultDuration: 2000, maxToasts: 4 })

  mount(() => <CUToastRegion toaster={toaster} placement="bottom-right" disposeOnUnmount />)
  flush()

  // Portaled into document.body
  const region = document.body.querySelector('.creo-toast-region') as HTMLElement
  expect(region).not.toBeNull()
  expect(region.getAttribute('data-placement')).toBe('bottom-right')

  const idOk = toaster.success('保存しました', { title: 'Saved' })
  const idErr = toaster.error('接続に失敗しました', { title: 'Error', duration: null })
  flush()

  const toasts = Array.from(region.querySelectorAll<HTMLElement>('.creo-toast'))
  expect(toasts.length).toBe(2)
  expect(toasts[0]!.getAttribute('role')).toBe('status')
  expect(toasts[1]!.getAttribute('role')).toBe('alert')

  const firstToastEl = toasts[0]!
  // Pushing another toast preserves existing toast DOM node
  toaster.info('同期中')
  flush()
  expect(region.querySelectorAll('.creo-toast')[0]).toBe(firstToastEl)

  // Hover pauses auto-dismiss timer on first toast while unhovered third toast expires
  vi.advanceTimersByTime(1000)
  firstToastEl.dispatchEvent(new PointerEvent('pointerenter', { bubbles: true }))
  vi.advanceTimersByTime(2500)
  flush()

  // idOk (hovered) and idErr (duration: null) survive; '同期中' auto-dismissed
  expect(toaster.toasts().map((t) => t.id)).toEqual([idOk, idErr])

  // Pointer leave resumes remaining ~1000ms timer on idOk
  firstToastEl.dispatchEvent(new PointerEvent('pointerleave', { bubbles: true }))
  vi.advanceTimersByTime(1100)
  flush()
  expect(toaster.toasts().map((t) => t.id)).toEqual([idErr])

  // Close button dismisses remaining error toast
  const closeBtn = region.querySelector<HTMLButtonElement>('.creo-toast-close')!
  closeBtn.click()
  flush()
  expect(toaster.toasts()).toEqual([])
})

test('CUToast 単体はカスタム role / icon 非表示 / action スロットを描画できる', () => {
  let closed = 0
  const container = mount(() => (
    <CUToast
      variant="warning"
      icon={false}
      title="オフライン"
      description="ローカルキューに保存しました"
      action={<button type="button">再試行</button>}
      onClose={() => closed++}
    />
  ))
  flush()

  const toast = container.querySelector('.creo-toast') as HTMLElement
  expect(toast.getAttribute('role')).toBe('alert')
  expect(toast.querySelector('.creo-toast-icon')).toBeNull()
  expect(toast.querySelector('.creo-toast-actions button')?.textContent).toBe('再試行')
  ;(toast.querySelector('.creo-toast-close') as HTMLButtonElement).click()
  expect(closed).toBe(1)
})
