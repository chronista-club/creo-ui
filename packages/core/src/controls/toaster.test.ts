import { describe, expect, test } from 'bun:test'
import { createToaster } from './toaster'

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms))

describe('createToaster', () => {
  test('shorthand 追加・同一 ID in-place 更新・maxToasts 上限退去と onDismiss が機能する', () => {
    const dismissed: string[] = []
    const toaster = createToaster({ defaultDuration: null, maxToasts: 3 })

    const id1 = toaster.info('1 件目', { onDismiss: (id) => dismissed.push(id) })
    const id2 = toaster.success('保存しました', { title: 'Saved' })
    const id3 = toaster.warning('接続が不安定です')
    expect(toaster.toasts().map((t) => t.id)).toEqual([id1, id2, id3])
    expect(toaster.toasts()[1]?.title).toBe('Saved')
    expect(toaster.toasts()[1]?.description).toBe('保存しました')

    // 同一 ID push は位置を保ったまま内容を in-place 更新する
    toaster.push({ id: id2, variant: 'success', title: 'Updated', description: '更新完了' })
    expect(toaster.toasts().map((t) => t.id)).toEqual([id1, id2, id3])
    expect(toaster.toasts()[1]?.title).toBe('Updated')

    // maxToasts (3) を超えると最古の id1 が退去して onDismiss が呼ばれる
    const id4 = toaster.error('失敗しました')
    expect(toaster.toasts().map((t) => t.id)).toEqual([id2, id3, id4])
    expect(dismissed).toEqual([id1])

    toaster.clear()
    expect(toaster.toasts()).toEqual([])
  })

  test('auto-dismiss タイマーと pause / resume による残り時間保持が機能する', async () => {
    const toaster = createToaster({ defaultDuration: 45 })
    const id = toaster.success('一時通知')
    expect(toaster.toasts().length).toBe(1)

    await wait(15)
    toaster.pause(id)
    // 一時停止中は元の duration (45ms) を大きく超えても消えない
    await wait(60)
    expect(toaster.toasts().length).toBe(1)

    toaster.resume(id)
    await wait(50)
    expect(toaster.toasts().length).toBe(0)
  })
})
