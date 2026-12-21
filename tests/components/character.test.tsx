import { type JSX, render } from '@solidjs/web'
import { createSignal, flush } from 'solid-js'
import { afterEach, expect, test } from 'vitest'
import {
  type CharacterType,
  CREO_CLOUD_TYPE,
  type CreoPersona,
  defaultPersona,
} from '../../packages/character/src/index'
import {
  CreoCharacterEditor,
  CreoCharacterStage,
  CreoCharacterSvg,
} from '../../packages/character/src/solid-entry'

const cleanups: Array<() => void> = []

afterEach(() => {
  for (const cleanup of cleanups.splice(0).reverse()) cleanup()
})

function mount(component: () => JSX.Element): HTMLDivElement {
  const container = document.createElement('div')
  document.body.append(container)
  const dispose = render(component, container)
  flush()
  cleanups.push(() => {
    dispose()
    container.remove()
  })
  return container
}

const ALT_TYPE: CharacterType = {
  schemaVersion: 1,
  typeId: 'star-drop',
  name: 'Star Drop',
  description: '星しずくタイプ',
  shader: 'fluffy',
  scale: 4.4,
  defaultPalette: {
    body: '#5c6bc0',
    face: '#e8eaf6',
    back: '#283593',
    cheek: '#f48fb1',
    eyeIris: '#ffd54f',
    eyePupil: '#1a237e',
    mouth: '#1a237e',
  },
  parts: [
    {
      id: 'core',
      kind: 'sphere',
      role: 'body',
      radius: 0.7,
      position: [0, 0, 0],
      scale: [1, 1.05, 0.95],
      opacity: 0.95,
    },
  ],
  faceLayout: {
    eyeLeft: { x: -0.14, y: 0.04, z: 0.72 },
    eyeRight: { x: 0.14, y: 0.04, z: 0.72 },
    eyeSize: 0.15,
    pupilSize: 0.05,
    highlightOpacity: 0.95,
    mouthStyle: 'cat',
    mouthSize: 0.28,
    cheekOpacity: 0.5,
  },
  presets: [{ id: 'gold', name: 'Gold Star', palette: { body: '#ffb300' } }],
}

test('CreoCharacterSvg と CreoCharacterStage (WebGL 無し自動フォールバック) が空白にならず描画され inline style を一切持たない', () => {
  const c = mount(() => (
    <div>
      <CreoCharacterSvg persona={defaultPersona} />
      {/* happy-dom は WebGL 非対応のため preferSvg 無しでも自動的に SVG へフォールバックする */}
      <CreoCharacterStage persona={defaultPersona} />
    </div>
  ))
  const svgs = c.querySelectorAll('svg')
  expect(svgs.length).toBe(2)
  const stage = c.querySelector('.cu-char-stage') as HTMLElement
  expect(stage.dataset.renderer).toBe('svg')
  // chronista-hub 本番 CSP (style-src 'self') 準拠: inline style 属性が 0 件であること
  expect(c.querySelectorAll('[style]').length).toBe(0)
})

test('CreoCharacterEditor でタイプ切替・気質変更・preset 読込・JSON 読込・onSave が動作し inline style が 0 件である', async () => {
  const changes: CreoPersona[] = []
  let saved: CreoPersona | null = null

  const c = mount(() => (
    <CreoCharacterEditor
      initialValue={defaultPersona}
      catalog={[CREO_CLOUD_TYPE, ALT_TYPE]}
      preferSvgPreview
      saveLabel="Hub に保存"
      onChange={(p) => changes.push(p)}
      onSave={(p) => {
        saved = p
      }}
    />
  ))

  // CSP style-src 'self' 完全互換
  expect(c.querySelectorAll('[style]').length).toBe(0)

  // タイプ選択 (creo-cloud -> star-drop)
  const typeSelect = c.querySelector('[data-testid="char-type-select"]') as HTMLSelectElement
  expect(typeSelect).not.toBeNull()
  typeSelect.value = 'star-drop'
  typeSelect.dispatchEvent(new Event('change', { bubbles: true }))
  flush()
  expect(changes.at(-1)?.typeId).toBe('star-drop')

  // Preset ボタンクリック
  const presetBtn = c.querySelector('[data-preset-id="gold"]') as HTMLButtonElement
  expect(presetBtn).not.toBeNull()
  presetBtn.click()
  flush()
  expect(changes.at(-1)?.style.cloud.body).toBe('#ffb300')

  // 気質スライダー (きもち) 更新
  const kimochiSlider = c.querySelector('[data-temperament="kimochi"]') as HTMLInputElement
  expect(kimochiSlider).not.toBeNull()
  kimochiSlider.value = '0.85'
  kimochiSlider.dispatchEvent(new Event('input', { bubbles: true }))
  flush()
  expect(changes.at(-1)?.temperament.kimochi).toBeCloseTo(0.85, 2)

  // 保存ボタンで最新の persona が onSave に渡る
  const saveBtn = c.querySelector('[data-testid="char-save-btn"]') as HTMLButtonElement
  expect(saveBtn).not.toBeNull()
  expect(saveBtn.textContent).toContain('Hub に保存')
  saveBtn.click()
  flush()
  expect(saved).not.toBeNull()
  expect((saved as CreoPersona | null)?.typeId).toBe('star-drop')
  expect((saved as CreoPersona | null)?.temperament.kimochi).toBeCloseTo(0.85, 2)

  // 状態遷移後も inline style が一切生成されていないこと
  expect(c.querySelectorAll('[style]').length).toBe(0)
})

test('CreoCharacterEditor の JSON 読込 (正常反映・不正 JSON エラー表示) と URL state 同期が動作する', () => {
  const prevHref = window.location.href
  const changes: CreoPersona[] = []

  const c = mount(() => (
    <CreoCharacterEditor
      initialValue={defaultPersona}
      preferSvgPreview
      syncUrlParam="persona"
      onChange={(p) => changes.push(p)}
    />
  ))

  // JSON 読込パネルを開く
  const buttons = [...c.querySelectorAll('button')]
  const openImportBtn = buttons.find((b) => b.textContent?.includes('JSON 読込'))!
  openImportBtn.click()
  flush()

  const textarea = c.querySelector('textarea') as HTMLTextAreaElement
  expect(textarea).not.toBeNull()

  // 不正 JSON -> エラー表示
  textarea.value = '{ broken json'
  textarea.dispatchEvent(new Event('input', { bubbles: true }))
  flush()
  const applyBtn = [...c.querySelectorAll('button')].find((b) =>
    b.textContent?.includes('適用する'),
  )!
  applyBtn.click()
  flush()
  const errStatus = c.querySelector('[role="status"]') as HTMLElement
  expect(errStatus.dataset.tone).toBe('error')

  // 不正スキーマ JSON (構文は正しい JSON だが値域違反) -> normalize で握り潰さず検証エラー表示
  textarea.value = JSON.stringify({ schemaVersion: 2, seed: -1, temperament: { kimochi: 99 } })
  textarea.dispatchEvent(new Event('input', { bubbles: true }))
  flush()
  applyBtn.click()
  flush()
  expect((c.querySelector('[role="status"]') as HTMLElement).dataset.tone).toBe('error')
  expect(changes.length).toBe(0)

  // 正常 JSON -> 反映 & URL クエリ更新
  const nextPersona: CreoPersona = {
    ...defaultPersona,
    name: 'Imported Creo',
    temperament: { kimochi: 0.9, tension: 0.4, natsuki: 0.8 },
    seed: 12345,
  }
  textarea.value = JSON.stringify(nextPersona)
  textarea.dispatchEvent(new Event('input', { bubbles: true }))
  flush()
  applyBtn.click()
  flush()

  expect(changes.at(-1)?.name).toBe('Imported Creo')
  expect(changes.at(-1)?.seed).toBe(12345)
  expect(window.location.search).toContain('persona=')
  expect(c.querySelectorAll('[style]').length).toBe(0)

  window.history.replaceState(null, '', prevHref)
})

test('非制御モードの CreoCharacterEditor は親が catalog や saving を更新しても未保存の編集内容を失わない', () => {
  const [catalogList, setCatalogList] = createSignal<readonly CharacterType[]>([CREO_CLOUD_TYPE])
  const [saving, setSaving] = createSignal(false)

  const c = mount(() => (
    <CreoCharacterEditor
      initialValue={defaultPersona}
      catalog={catalogList()}
      saving={saving()}
      preferSvgPreview
    />
  ))

  const nameInput = c.querySelector('input[type="text"]') as HTMLInputElement
  nameInput.value = '編集中クレオ'
  nameInput.dispatchEvent(new Event('input', { bubbles: true }))
  flush()
  expect(nameInput.value).toBe('編集中クレオ')

  // 親側で非同期カタログ到着や saving フラグ変化が起きても未保存の名前がリセットされないこと
  setCatalogList([CREO_CLOUD_TYPE, ALT_TYPE])
  setSaving(true)
  setSaving(false)
  flush()

  expect(nameInput.value).toBe('編集中クレオ')
  expect(c.querySelector('.cu-char-preview-name')?.textContent).toBe('編集中クレオ')
})
