import type { JSX } from '@solidjs/web'
import { createMemo, createSignal, For, Show, untrack } from 'solid-js'
import {
  BUILTIN_CHARACTER_CATALOG,
  type CharacterType,
  findCharacterType,
  type MouthStyle,
} from '../catalog'
import type { MoodInput } from '../emotion'
import {
  applyCharacterTypeToPersona,
  type CreoPersona,
  type CreoTemperament,
  clamp01,
  decodePersonaParam,
  defaultPersona,
  encodePersonaParam,
  MAX_PERSONA_SEED,
  normalizePersona,
  validatePersona,
} from '../persona'
import { type CharacterStageController, CreoCharacterStage } from './CreoCharacterStage'

export interface CreoCharacterEditorProps {
  value?: CreoPersona
  initialValue?: CreoPersona
  catalog?: readonly CharacterType[]
  /** URL クエリキー (例: `"p"`) を指定すると初期読込 & `history.replaceState` 同期を有効化する */
  syncUrlParam?: string | false
  onChange?: (persona: CreoPersona) => void
  onSave?: (persona: CreoPersona) => void | Promise<void>
  saveLabel?: string
  saving?: boolean
  readOnly?: boolean
  preferSvgPreview?: boolean
  lowPower?: boolean
  class?: string
}

const MOUTH_OPTIONS: readonly { id: MouthStyle; label: string }[] = [
  { id: 'smile', label: 'にっこり' },
  { id: 'cat', label: 'ねこ口' },
  { id: 'line', label: 'まっすぐ' },
  { id: 'dot', label: 'ぽつん' },
]

const TEMPERAMENT_AXES: readonly {
  key: keyof CreoTemperament
  title: string
  lowLabel: string
  highLabel: string
}[] = [
  { key: 'kimochi', title: 'きもち', lowLabel: 'しょんぼり', highLabel: 'うれしい' },
  { key: 'tension', title: 'テンション', lowLabel: 'まったり', highLabel: 'わくわく' },
  { key: 'natsuki', title: 'なつき', lowLabel: 'ひとりの時間', highLabel: 'こっち向き' },
]

function readInitialUrlPersona(
  paramKey: string | false | undefined,
  catalog: readonly CharacterType[],
): CreoPersona | null {
  if (!paramKey || typeof window === 'undefined') return null
  try {
    const params = new URLSearchParams(window.location.search)
    const raw = params.get(paramKey)
    return raw ? decodePersonaParam(raw, catalog) : null
  } catch {
    return null
  }
}

export function CreoCharacterEditor(props: CreoCharacterEditorProps): JSX.Element {
  const catalog = createMemo(() =>
    props.catalog && props.catalog.length > 0 ? props.catalog : BUILTIN_CHARACTER_CATALOG,
  )

  const initialPersonaValue = untrack(() => {
    const fromUrl = readInitialUrlPersona(props.syncUrlParam, catalog())
    if (fromUrl) return fromUrl
    return normalizePersona(props.value ?? props.initialValue ?? defaultPersona, catalog())
  })
  const [internalPersona, setInternalPersona] = createSignal<CreoPersona>(initialPersonaValue)
  const [previewMood, setPreviewMood] = createSignal<MoodInput | null>(null)
  const [jsonInput, setJsonInput] = createSignal('')
  const [showJsonImport, setShowJsonImport] = createSignal(false)
  const [feedback, setFeedback] = createSignal<{ tone: 'info' | 'error'; text: string } | null>(
    null,
  )
  let stageCtrl: CharacterStageController | undefined

  const persona = createMemo(() =>
    props.value ? normalizePersona(props.value, catalog()) : internalPersona(),
  )
  const currentType = createMemo(() => findCharacterType(persona().typeId, catalog()))
  const isDisabled = () => Boolean(props.readOnly || props.saving)

  const syncUrlIfNeeded = (next: CreoPersona) => {
    if (!props.syncUrlParam || typeof window === 'undefined') return
    try {
      const url = new URL(window.location.href)
      url.searchParams.set(props.syncUrlParam, encodePersonaParam(next))
      window.history.replaceState(null, '', `${url.pathname}${url.search}${url.hash}`)
    } catch {
      // Ignore history update errors in sandboxed frames
    }
  }

  const commitPersona = (next: CreoPersona) => {
    if (isDisabled()) return
    const normalized = normalizePersona(next, catalog())
    if (!props.value) {
      setInternalPersona(normalized)
    }
    syncUrlIfNeeded(normalized)
    props.onChange?.(normalized)
  }

  const updateTemperament = (axis: keyof CreoTemperament, rawVal: number) => {
    const p = persona()
    commitPersona({
      ...p,
      temperament: {
        ...p.temperament,
        [axis]: Number(clamp01(rawVal).toFixed(2)),
      },
    })
  }

  const updateCloudColor = (part: 'body' | 'face' | 'back', color: string) => {
    const p = persona()
    commitPersona({
      ...p,
      style: {
        ...p.style,
        cloud: { ...p.style.cloud, [part]: color },
      },
    })
  }

  const copyText = async (text: string, label: string) => {
    try {
      if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text)
        setFeedback({ tone: 'info', text: `${label}をコピーしました` })
      } else {
        setJsonInput(text)
        setShowJsonImport(true)
        setFeedback({ tone: 'info', text: `${label}を下欄に出力しました` })
      }
    } catch {
      setJsonInput(text)
      setShowJsonImport(true)
      setFeedback({ tone: 'info', text: `${label}を下欄に出力しました` })
    }
  }

  const handleCopyJson = () => {
    const text = JSON.stringify(persona(), null, 2)
    void copyText(text, 'CreoPersona JSON ')
  }

  const handleCopyShareUrl = () => {
    const paramKey = typeof props.syncUrlParam === 'string' ? props.syncUrlParam : 'p'
    const encoded = encodePersonaParam(persona())
    if (typeof window !== 'undefined') {
      try {
        const url = new URL(window.location.href)
        url.searchParams.set(paramKey, encoded)
        void copyText(url.toString(), '共有 URL ')
        return
      } catch {
        // Fallback to query string only
      }
    }
    void copyText(`?${paramKey}=${encoded}`, 'URL パラメータ ')
  }

  const handleApplyJson = () => {
    const raw = jsonInput().trim()
    if (!raw) {
      setFeedback({ tone: 'error', text: 'JSON を貼り付けてください' })
      return
    }
    let parsed: unknown
    try {
      parsed = JSON.parse(raw)
    } catch {
      setFeedback({ tone: 'error', text: 'JSON の構文が正しくありません' })
      return
    }
    const checked = validatePersona(parsed, catalog())
    if (!checked.ok) {
      setFeedback({ tone: 'error', text: `検証エラー: ${checked.errors.join(', ')}` })
      return
    }
    commitPersona(checked.value)
    setShowJsonImport(false)
    setFeedback({ tone: 'info', text: 'JSON からキャラクターを読み込みました' })
  }

  const handleSave = async () => {
    if (!props.onSave || isDisabled()) return
    const current = persona()
    const checked = validatePersona(current, catalog())
    if (!checked.ok) {
      setFeedback({ tone: 'error', text: `保存できません: ${checked.errors.join(', ')}` })
      return
    }
    try {
      await props.onSave(checked.value)
      setFeedback({ tone: 'info', text: '保存しました' })
    } catch (err) {
      setFeedback({
        tone: 'error',
        text: err instanceof Error ? err.message : '保存中にエラーが発生しました',
      })
    }
  }

  const rollSeed = () => {
    const nextSeed = Math.floor(Math.random() * 1000000) + 1
    commitPersona({ ...persona(), seed: Math.min(MAX_PERSONA_SEED, nextSeed) })
  }

  return (
    <div class={props.class ? `cu-char-editor ${props.class}` : 'cu-char-editor'}>
      <div class="cu-char-editor-preview creo-card">
        <div class="cu-char-preview-header">
          <div class="cu-char-preview-titles">
            <span class="cu-char-preview-name">{persona().name}</span>
            <span class="cu-char-preview-type">{currentType().name}</span>
          </div>
          <div class="cu-char-mood-bar">
            <button
              type="button"
              class="creo-btn"
              data-variant="ghost"
              data-size="s"
              onClick={() => {
                setPreviewMood({ kimochi: 0.92, tension: 0.8, natsuki: 0.85 })
                stageCtrl?.triggerClick()
              }}
            >
              よろこぶ
            </button>
            <button
              type="button"
              class="creo-btn"
              data-variant="ghost"
              data-size="s"
              onClick={() => setPreviewMood({ kimochi: 0.55, tension: 0.2, natsuki: 0.4 })}
            >
              まったり
            </button>
            <button
              type="button"
              class="creo-btn"
              data-variant="ghost"
              data-size="s"
              onClick={() => setPreviewMood(null)}
            >
              平常
            </button>
          </div>
        </div>

        <CreoCharacterStage
          persona={persona()}
          catalog={catalog()}
          mood={previewMood()}
          preferSvg={props.preferSvgPreview}
          lowPower={props.lowPower}
          onController={(ctrl) => {
            stageCtrl = ctrl
          }}
        />
      </div>

      <div class="cu-char-editor-controls creo-card">
        <section class="cu-char-section">
          <h3 class="cu-char-section-title">基本・タイプ</h3>
          <div class="cu-char-field-grid">
            <label class="cu-char-field">
              <span class="cu-char-label">名前</span>
              <input
                type="text"
                class="creo-input"
                data-size="s"
                maxlength={64}
                value={persona().name}
                disabled={isDisabled()}
                onInput={(e) => commitPersona({ ...persona(), name: e.currentTarget.value })}
              />
            </label>

            <label class="cu-char-field">
              <span class="cu-char-label">キャラクタータイプ</span>
              <select
                class="creo-input cu-char-select"
                data-size="s"
                data-testid="char-type-select"
                value={currentType().typeId}
                disabled={isDisabled()}
                onChange={(e) => {
                  const targetType = findCharacterType(e.currentTarget.value, catalog())
                  commitPersona(applyCharacterTypeToPersona(persona(), targetType))
                }}
              >
                <For each={catalog()}>{(t) => <option value={t.typeId}>{t.name}</option>}</For>
              </select>
            </label>
          </div>

          <Show when={(currentType().presets?.length ?? 0) > 0}>
            <div class="cu-char-presets">
              <span class="cu-char-label">プリセット</span>
              <div class="cu-char-chip-row">
                <For each={currentType().presets ?? []}>
                  {(preset) => (
                    <button
                      type="button"
                      class="creo-btn"
                      data-variant="secondary"
                      data-size="s"
                      data-preset-id={preset.id}
                      disabled={isDisabled()}
                      onClick={() =>
                        commitPersona(
                          applyCharacterTypeToPersona(persona(), currentType(), preset.id),
                        )
                      }
                    >
                      {preset.name}
                    </button>
                  )}
                </For>
              </div>
            </div>
          </Show>
        </section>

        <section class="cu-char-section">
          <h3 class="cu-char-section-title">気質（性格のつまみ）</h3>
          <div class="cu-char-stack">
            <For each={TEMPERAMENT_AXES}>
              {(axis) => (
                <div class="cu-char-slider-row">
                  <div class="cu-char-slider-head">
                    <span class="cu-char-label">{axis.title}</span>
                    <span class="cu-char-value">
                      {Math.round(persona().temperament[axis.key] * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    class="cu-char-range"
                    min="0"
                    max="1"
                    step="0.01"
                    data-temperament={axis.key}
                    value={persona().temperament[axis.key]}
                    disabled={isDisabled()}
                    onInput={(e) =>
                      updateTemperament(axis.key, Number.parseFloat(e.currentTarget.value))
                    }
                  />
                  <div class="cu-char-poles">
                    <span>{axis.lowLabel}</span>
                    <span>{axis.highLabel}</span>
                  </div>
                </div>
              )}
            </For>
          </div>
        </section>

        <section class="cu-char-section">
          <h3 class="cu-char-section-title">見た目（色・表情パーツ）</h3>
          <div class="cu-char-color-grid">
            <label class="cu-char-color-item">
              <input
                type="color"
                class="cu-char-color-input"
                value={persona().style.cloud.body}
                disabled={isDisabled()}
                onInput={(e) => updateCloudColor('body', e.currentTarget.value)}
              />
              <span>からだ</span>
            </label>
            <label class="cu-char-color-item">
              <input
                type="color"
                class="cu-char-color-input"
                value={persona().style.cloud.face}
                disabled={isDisabled()}
                onInput={(e) => updateCloudColor('face', e.currentTarget.value)}
              />
              <span>かお周り</span>
            </label>
            <label class="cu-char-color-item">
              <input
                type="color"
                class="cu-char-color-input"
                value={persona().style.cloud.back}
                disabled={isDisabled()}
                onInput={(e) => updateCloudColor('back', e.currentTarget.value)}
              />
              <span>背面・しっぽ</span>
            </label>
            <label class="cu-char-color-item">
              <input
                type="color"
                class="cu-char-color-input"
                value={persona().style.eye.iris}
                disabled={isDisabled()}
                onInput={(e) =>
                  commitPersona({
                    ...persona(),
                    style: {
                      ...persona().style,
                      eye: { ...persona().style.eye, iris: e.currentTarget.value },
                    },
                  })
                }
              />
              <span>瞳の色</span>
            </label>
            <label class="cu-char-color-item">
              <input
                type="color"
                class="cu-char-color-input"
                value={persona().style.cheek.color}
                disabled={isDisabled()}
                onInput={(e) =>
                  commitPersona({
                    ...persona(),
                    style: {
                      ...persona().style,
                      cheek: { ...persona().style.cheek, color: e.currentTarget.value },
                    },
                  })
                }
              />
              <span>ほっぺ</span>
            </label>
            <label class="cu-char-color-item">
              <input
                type="color"
                class="cu-char-color-input"
                value={persona().style.mouth.color}
                disabled={isDisabled()}
                onInput={(e) =>
                  commitPersona({
                    ...persona(),
                    style: {
                      ...persona().style,
                      mouth: { ...persona().style.mouth, color: e.currentTarget.value },
                    },
                  })
                }
              />
              <span>口の色</span>
            </label>
            <Show when={Boolean(persona().style.accent || currentType().defaultPalette.accent)}>
              <label class="cu-char-color-item">
                <input
                  type="color"
                  class="cu-char-color-input"
                  value={
                    persona().style.accent ??
                    currentType().defaultPalette.accent ??
                    persona().style.cheek.color
                  }
                  disabled={isDisabled()}
                  onInput={(e) =>
                    commitPersona({
                      ...persona(),
                      style: {
                        ...persona().style,
                        accent: e.currentTarget.value,
                      },
                    })
                  }
                />
                <span>アクセント</span>
              </label>
            </Show>
          </div>

          <div class="cu-char-presets">
            <span class="cu-char-label">口のかたち</span>
            <div class="cu-char-chip-row">
              <For each={MOUTH_OPTIONS}>
                {(opt) => (
                  <button
                    type="button"
                    class="creo-btn"
                    data-variant={persona().style.mouth.style === opt.id ? 'primary' : 'secondary'}
                    data-size="s"
                    aria-pressed={persona().style.mouth.style === opt.id ? 'true' : 'false'}
                    disabled={isDisabled()}
                    onClick={() =>
                      commitPersona({
                        ...persona(),
                        style: {
                          ...persona().style,
                          mouth: { ...persona().style.mouth, style: opt.id },
                        },
                      })
                    }
                  >
                    {opt.label}
                  </button>
                )}
              </For>
            </div>
          </div>

          <div class="cu-char-field-grid">
            <label class="cu-char-slider-row">
              <div class="cu-char-slider-head">
                <span class="cu-char-label">目の大きさ</span>
                <span class="cu-char-value">{persona().style.eye.size.toFixed(2)}</span>
              </div>
              <input
                type="range"
                class="cu-char-range"
                min="0.08"
                max="0.28"
                step="0.01"
                value={persona().style.eye.size}
                disabled={isDisabled()}
                onInput={(e) =>
                  commitPersona({
                    ...persona(),
                    style: {
                      ...persona().style,
                      eye: {
                        ...persona().style.eye,
                        size: Number.parseFloat(e.currentTarget.value),
                      },
                    },
                  })
                }
              />
            </label>

            <label class="cu-char-slider-row">
              <div class="cu-char-slider-head">
                <span class="cu-char-label">ほっぺの濃さ</span>
                <span class="cu-char-value">
                  {Math.round(persona().style.cheek.opacity * 100)}%
                </span>
              </div>
              <input
                type="range"
                class="cu-char-range"
                min="0"
                max="1"
                step="0.05"
                value={persona().style.cheek.opacity}
                disabled={isDisabled()}
                onInput={(e) =>
                  commitPersona({
                    ...persona(),
                    style: {
                      ...persona().style,
                      cheek: {
                        ...persona().style.cheek,
                        opacity: Number.parseFloat(e.currentTarget.value),
                      },
                    },
                  })
                }
              />
            </label>
          </div>
        </section>

        <details class="cu-char-details">
          <summary class="cu-char-details-summary">
            詳細な個体パラメータ（種・スケール・動き）
          </summary>
          <div class="cu-char-details-body">
            <div class="cu-char-field-grid">
              <label class="cu-char-field">
                <span class="cu-char-label">個体の種 (seed)</span>
                <div class="cu-char-inline-row">
                  <input
                    type="number"
                    class="creo-input"
                    data-size="s"
                    min={0}
                    max={MAX_PERSONA_SEED}
                    value={persona().seed}
                    disabled={isDisabled()}
                    onInput={(e) => {
                      const n = Number.parseInt(e.currentTarget.value, 10)
                      if (Number.isFinite(n)) {
                        commitPersona({
                          ...persona(),
                          seed: Math.max(0, Math.min(MAX_PERSONA_SEED, n)),
                        })
                      }
                    }}
                  />
                  <button
                    type="button"
                    class="creo-btn"
                    data-variant="secondary"
                    data-size="s"
                    disabled={isDisabled()}
                    onClick={rollSeed}
                  >
                    種を振る
                  </button>
                </div>
              </label>

              <label class="cu-char-slider-row">
                <div class="cu-char-slider-head">
                  <span class="cu-char-label">体のスケール</span>
                  <span class="cu-char-value">{persona().style.scale.toFixed(1)}</span>
                </div>
                <input
                  type="range"
                  class="cu-char-range"
                  min="2.4"
                  max="6.5"
                  step="0.1"
                  value={persona().style.scale}
                  disabled={isDisabled()}
                  onInput={(e) =>
                    commitPersona({
                      ...persona(),
                      style: {
                        ...persona().style,
                        scale: Number.parseFloat(e.currentTarget.value),
                      },
                    })
                  }
                />
              </label>
            </div>
          </div>
        </details>

        <footer class="cu-char-actions">
          <div class="cu-char-chip-row">
            <button
              type="button"
              class="creo-btn"
              data-variant="secondary"
              data-size="s"
              data-testid="char-copy-json-btn"
              onClick={handleCopyJson}
            >
              JSON コピー
            </button>
            <button
              type="button"
              class="creo-btn"
              data-variant="secondary"
              data-size="s"
              onClick={() => setShowJsonImport((v) => !v)}
            >
              JSON 読込
            </button>
            <button
              type="button"
              class="creo-btn"
              data-variant="secondary"
              data-size="s"
              onClick={handleCopyShareUrl}
            >
              URL コピー
            </button>
          </div>

          <Show when={props.onSave}>
            <button
              type="button"
              class="creo-btn"
              data-variant="primary"
              data-size="m"
              data-testid="char-save-btn"
              disabled={isDisabled()}
              onClick={() => void handleSave()}
            >
              {props.saving ? '保存中…' : (props.saveLabel ?? '保存')}
            </button>
          </Show>
        </footer>

        <Show when={showJsonImport()}>
          <div class="cu-char-json-box">
            <textarea
              class="creo-input cu-char-textarea"
              rows={5}
              placeholder="CreoPersona JSON をここに貼り付け"
              value={jsonInput()}
              onInput={(e) => setJsonInput(e.currentTarget.value)}
            />
            <div class="cu-char-chip-row">
              <button
                type="button"
                class="creo-btn"
                data-variant="primary"
                data-size="s"
                disabled={isDisabled()}
                onClick={handleApplyJson}
              >
                適用する
              </button>
              <button
                type="button"
                class="creo-btn"
                data-variant="ghost"
                data-size="s"
                onClick={() => setShowJsonImport(false)}
              >
                閉じる
              </button>
            </div>
          </div>
        </Show>

        <Show when={feedback()}>
          {(fb) => (
            <p class="cu-char-feedback" data-tone={fb().tone} role="status">
              {fb().text}
            </p>
          )}
        </Show>
      </div>
    </div>
  )
}
