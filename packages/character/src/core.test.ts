import { describe, expect, test } from 'bun:test'
import {
  applyCharacterTypeToPersona,
  BUILTIN_CHARACTER_CATALOG,
  buildCharacterSvgModel,
  type CharacterType,
  CREO_CLOUD_TYPE,
  composeCharacterFrame,
  createAttentionState,
  createEmotionState,
  createPresenceState,
  decodePersonaParam,
  defaultPersona,
  encodePersonaParam,
  mergeCharacterCatalog,
  normalizePersona,
  parseCharacterCatalogJson,
  renderCharacterSvgString,
  resolveArrivalVariant,
  setEmotionMood,
  stepAttention,
  stepEmotion,
  stepPresence,
  triggerEmotionImpulse,
  validateCharacterType,
  validatePersona,
} from './index'

describe('CharacterType & Catalog v1 contract', () => {
  test('内蔵カタログに modeling-factory v1 互換の 4 タイプ (creo-cloud / creo-cat / creo-mochi / creo-star) が含まれ全 preset が検証を通過する', () => {
    expect(BUILTIN_CHARACTER_CATALOG.map((t) => t.typeId)).toEqual([
      'creo-cloud',
      'creo-cat',
      'creo-mochi',
      'creo-star',
    ])
    expect(CREO_CLOUD_TYPE.typeId).toBe('creo-cloud')
    for (const charType of BUILTIN_CHARACTER_CATALOG) {
      const res = validateCharacterType(charType)
      expect(res.ok).toBe(true)
      for (const preset of charType.presets ?? []) {
        const applied = applyCharacterTypeToPersona(defaultPersona, charType, preset.id)
        expect(validatePersona(applied, BUILTIN_CHARACTER_CATALOG).ok).toBe(true)
      }
    }

    // presets[].faceLayout と palette.accent の反映確認 (creo-cat kuro / creo-mochi matcha / creo-star)
    const cat = BUILTIN_CHARACTER_CATALOG.find((t) => t.typeId === 'creo-cat')!
    const kuro = applyCharacterTypeToPersona(defaultPersona, cat, 'kuro')
    expect(kuro.style.eye.size).toBe(0.18)
    expect(kuro.style.accent).toBe('#f48fb1')

    const mochi = BUILTIN_CHARACTER_CATALOG.find((t) => t.typeId === 'creo-mochi')!
    const matcha = applyCharacterTypeToPersona(defaultPersona, mochi, 'matcha')
    expect(matcha.style.mouth.style).toBe('smile')
    expect(matcha.style.accent).toBe('#fff59d')

    const star = BUILTIN_CHARACTER_CATALOG.find((t) => t.typeId === 'creo-star')!
    const starPersona = applyCharacterTypeToPersona(defaultPersona, star, 'default')
    const starSvg = renderCharacterSvgString(buildCharacterSvgModel(starPersona, star))
    expect(starSvg).toContain('rotate(')
    expect(starSvg).toContain('#fffde7')
    expect(starSvg).not.toContain('style=')
  })

  test('外部カタログ JSON (modeling-factory 出力配列) を検証・マージでき任意パーツ種別を扱える', () => {
    const customType: CharacterType = {
      schemaVersion: 1,
      typeId: 'sprout-drop',
      name: 'Sprout Drop',
      description: 'しずく型の精霊',
      shader: 'fluffy',
      scale: 4.2,
      defaultPalette: {
        body: '#66bb6a',
        face: '#e8f5e9',
        back: '#2e7d32',
        cheek: '#ffab91',
        eyeIris: '#4e342e',
        eyePupil: '#1b0000',
        mouth: '#1b5e20',
      },
      parts: [
        {
          id: 'core',
          kind: 'ellipsoid',
          role: 'body',
          radius: 0.72,
          position: [0, 0, 0],
          scale: [0.95, 1.15, 0.9],
          opacity: 0.95,
        },
        {
          id: 'stem',
          kind: 'capsule',
          role: 'accent',
          radius: 0.12,
          length: 0.35,
          position: [0, 0.85, 0],
          scale: [1, 1, 1],
          opacity: 0.9,
        },
      ],
      faceLayout: {
        eyeLeft: { x: -0.15, y: 0.04, z: 0.75 },
        eyeRight: { x: 0.15, y: 0.04, z: 0.75 },
        eyeSize: 0.14,
        pupilSize: 0.05,
        highlightOpacity: 0.9,
        mouthStyle: 'cat',
        mouthSize: 0.28,
        cheekOpacity: 0.45,
      },
      presets: [{ id: 'autumn', name: 'Autumn', palette: { body: '#ef6c00' } }],
    }

    const parsed = parseCharacterCatalogJson(JSON.stringify([customType]))
    expect(parsed.ok).toBe(true)
    if (!parsed.ok) return
    const merged = mergeCharacterCatalog(parsed.value)
    expect(merged.map((t) => t.typeId)).toContain('creo-cloud')
    expect(merged.map((t) => t.typeId)).toContain('sprout-drop')

    const updated = applyCharacterTypeToPersona(defaultPersona, customType, 'autumn')
    expect(updated.typeId).toBe('sprout-drop')
    expect(updated.style.cloud.body).toBe('#ef6c00')
    expect(updated.style.mouth.style).toBe('cat')
  })

  test('不正な typeId や未知の part.kind、不正な presets / cloud / capsule length / scale<=0 を拒否する', () => {
    expect(validateCharacterType({ ...CREO_CLOUD_TYPE, typeId: 'UPPER_BAD!' }).ok).toBe(false)
    expect(
      validateCharacterType({ ...CREO_CLOUD_TYPE, description: 123 as unknown as string }).ok,
    ).toBe(false)
    expect(
      validateCharacterType({ ...CREO_CLOUD_TYPE, presets: 'not-an-array' as unknown }).ok,
    ).toBe(false)
    expect(
      validateCharacterType({
        ...CREO_CLOUD_TYPE,
        presets: [{ id: 'bad', name: 'Bad', palette: { body: 'not-hex' } }],
      }).ok,
    ).toBe(false)
    expect(
      validateCharacterType({
        ...CREO_CLOUD_TYPE,
        presets: [
          {
            id: 'bad-fl-key',
            name: 'Bad Face Key',
            faceLayout: { 'eye-size': 0.2 } as unknown as CharacterType['faceLayout'],
          },
        ],
      }).ok,
    ).toBe(false)
    expect(
      validateCharacterType({
        ...CREO_CLOUD_TYPE,
        presets: [{ id: 'bad-fl-range', name: 'Huge Eye', faceLayout: { eyeSize: 6 } }],
      }).ok,
    ).toBe(false)
    expect(validateCharacterType({ ...CREO_CLOUD_TYPE, shader: 'toon' }).ok).toBe(true)
    expect(
      validateCharacterType({
        ...CREO_CLOUD_TYPE,
        cloud: { ...CREO_CLOUD_TYPE.cloud, spread: Number.NaN },
      }).ok,
    ).toBe(false)
    expect(
      validateCharacterType({
        ...CREO_CLOUD_TYPE,
        parts: [
          {
            id: 'bad-cap',
            kind: 'capsule',
            role: 'body',
            radius: 0.5,
            length: -1,
            position: [0, 0, 0],
            scale: [1, 0, 1],
            opacity: 0.9,
          },
        ],
      }).ok,
    ).toBe(false)
  })
})

describe('CreoPersona v1 validation, legacy compatibility & URL state', () => {
  test('defaultPersona は schemaVersion=1, typeId=creo-cloud を持ち検証を通過する', () => {
    expect(defaultPersona.schemaVersion).toBe(1)
    expect(defaultPersona.typeId).toBe('creo-cloud')
    expect(validatePersona(defaultPersona).ok).toBe(true)
  })

  test('旧 CUStyle 単体や schemaVersion 省略データも v1 CreoPersona に上位互換正規化できる', () => {
    const legacyPersona = {
      name: 'Old Creo',
      style: defaultPersona.style,
      temperament: { kimochi: 0.8, tension: 0.3, natsuki: 0.7 },
      seed: 42,
    }
    const norm1 = normalizePersona(legacyPersona)
    expect(norm1.schemaVersion).toBe(1)
    expect(norm1.typeId).toBe('creo-cloud')
    expect(norm1.seed).toBe(42)

    const norm2 = normalizePersona(defaultPersona.style)
    expect(norm2.schemaVersion).toBe(1)
    expect(norm2.style.cloud.body).toBe(defaultPersona.style.cloud.body)
  })

  test('temperament 範囲外・負の seed・16KiB 超過・不正な motion や style 数値を拒否する', () => {
    expect(
      validatePersona({
        ...defaultPersona,
        temperament: { kimochi: 1.5, tension: 0.5, natsuki: 0.5 },
      }).ok,
    ).toBe(false)
    expect(validatePersona({ ...defaultPersona, seed: -1 }).ok).toBe(false)
    expect(validatePersona({ ...defaultPersona, name: 'あ'.repeat(8000) }).ok).toBe(false)
    expect(
      validatePersona({
        ...defaultPersona,
        style: { ...defaultPersona.style, scale: -5 },
      }).ok,
    ).toBe(false)
    expect(
      validatePersona({
        ...defaultPersona,
        motion: { breath: { daySpeed: 'evil' as unknown as number } },
      }).ok,
    ).toBe(false)
  })

  test('URL state パラメータへ往復エンコードでき、破損文字列や不正スキーマ JSON は null を返す', () => {
    const custom = {
      ...defaultPersona,
      name: 'クレオ雲',
      temperament: { kimochi: 0.75, tension: 0.35, natsuki: 0.9 },
      seed: 777,
    }
    const encoded = encodePersonaParam(custom)
    expect(encoded).not.toContain('+')
    expect(encoded).not.toContain('/')
    expect(encoded).not.toContain('=')
    const decoded = decodePersonaParam(encoded)
    expect(decoded).not.toBeNull()
    expect(decoded?.name).toBe('クレオ雲')
    expect(decoded?.temperament.natsuki).toBeCloseTo(0.9, 5)
    expect(decodePersonaParam('%%%invalid%%%')).toBeNull()
    // 空オブジェクト "{}" (= e30) や不正 motion 入り JSON は defaultPersona に化けず null を返す
    expect(decodePersonaParam('e30')).toBeNull()
    const badMotionB64 = Buffer.from(
      JSON.stringify({ ...defaultPersona, motion: { breath: { daySpeed: 'evil' } } }),
    ).toString('base64url')
    expect(decodePersonaParam(badMotionB64)).toBeNull()
  })
})

describe('段 3: 存在軸 (PresenceAxis)', () => {
  test('first 訪問は rise -> reveal -> greet -> present(settled) の拍を順に踏み、revisit は短縮される', () => {
    let first = createPresenceState({ variant: 'first', spawnY: -2, targetY: 0 })
    expect(first.phase).toBe('arriving')
    expect(first.beat).toBe('rise')
    expect(first.faceVisible).toBe(false)

    // rise 途中
    first = stepPresence(first, 0.8)
    expect(first.beat).toBe('rise')
    expect(first.opacity).toBeGreaterThan(0)
    expect(first.y).toBeGreaterThan(-2)

    // reveal 拍へ到達
    first = stepPresence(first, 1.2)
    expect(['reveal', 'greet']).toContain(first.beat)
    expect(first.faceVisible).toBe(true)

    // 完了すると present / settled へ着地し不透明度が定常値になる
    first = stepPresence(first, 2.0)
    expect(first.phase).toBe('present')
    expect(first.beat).toBe('settled')
    expect(first.opacity).toBeCloseTo(1, 5)
    expect(first.y).toBeCloseTo(0, 5)

    // revisit は同じ 1.3s で既に完了着地している（待たせない＝原則 5）
    let revisit = createPresenceState({ variant: 'revisit', spawnY: -2, targetY: 0 })
    revisit = stepPresence(revisit, 1.3)
    expect(revisit.phase).toBe('present')
    expect(revisit.opacity).toBeCloseTo(1, 5)
  })

  test('背面タブ復帰など大きな dt が一度に来ても体が透明のまま取り残されない', () => {
    let p = createPresenceState({ variant: 'first', spawnY: -2, targetY: 0 })
    p = stepPresence(p, 30.0)
    expect(p.phase).toBe('present')
    expect(p.opacity).toBe(1)
    expect(p.faceVisible).toBe(true)
  })

  test('storage の訪問履歴から first / revisit を判定できる', () => {
    const store = new Map<string, string>()
    const mockStorage = {
      getItem: (k: string) => store.get(k) ?? null,
      setItem: (k: string, v: string) => {
        store.set(k, v)
      },
    }
    expect(resolveArrivalVariant(mockStorage, 'creo:visited', true)).toBe('first')
    expect(resolveArrivalVariant(mockStorage, 'creo:visited', true)).toBe('revisit')
  })
})

describe('段 4: 感情 3 軸力学 + 注意軸 + 直交合成', () => {
  test('感情 3 軸は impulse で押された後、気質の平常点へ滑らかに減衰復帰する', () => {
    const persona = {
      ...defaultPersona,
      temperament: { kimochi: 0.4, tension: 0.3, natsuki: 0.5 },
    }
    let emo = createEmotionState(persona.temperament)
    emo = triggerEmotionImpulse(emo, { kimochi: 0.45, tension: 0.5 })
    expect(emo.current.kimochi).toBeGreaterThan(0.75)

    // 数秒経過で平常点方向へ戻る
    for (let i = 0; i < 40; i++) {
      emo = stepEmotion(emo, 0.25, persona.temperament, { tod: 0.5 })
    }
    expect(emo.current.kimochi).toBeCloseTo(0.4, 1)
    expect(emo.current.tension).toBeCloseTo(0.3, 1)
  })

  test('外部口 setMood() は感情座標を指定値へ誘導し、null 解除で平常点へ戻る', () => {
    let emo = createEmotionState(defaultPersona.temperament)
    emo = setEmotionMood(emo, { kimochi: 0.95, tension: 0.85, natsuki: 0.9 })
    for (let i = 0; i < 20; i++) {
      emo = stepEmotion(emo, 0.1, defaultPersona.temperament, { tod: 0.5 })
    }
    expect(emo.current.kimochi).toBeGreaterThan(0.85)
    expect(emo.current.tension).toBeGreaterThan(0.75)

    emo = setEmotionMood(emo, null)
    for (let i = 0; i < 50; i++) {
      emo = stepEmotion(emo, 0.25, defaultPersona.temperament, { tod: 0.5 })
    }
    expect(emo.current.kimochi).toBeCloseTo(0.5, 1)
  })

  test('注意軸はカーソル接近で notice/greet へ遷移して視線を向け、クリックで反応し、放置で idle に戻る', () => {
    const friendly = { kimochi: 0.6, tension: 0.5, natsuki: 0.8 }
    let att = createAttentionState()
    expect(att.mode).toBe('idle')

    // カーソルが近づく
    for (let i = 0; i < 6; i++) {
      att = stepAttention(att, 0.1, friendly, {
        inside: true,
        x: 0.4,
        y: 0.2,
        clicked: false,
      })
    }
    expect(['notice', 'greet']).toContain(att.mode)
    expect(att.gazeX).toBeGreaterThan(0)

    // なつき低めの気質でクリックされると shy に入り少し視線を逸らす
    const shyTemp = { kimochi: 0.6, tension: 0.5, natsuki: 0.2 }
    let shyAtt = stepAttention(att, 0.05, shyTemp, {
      inside: true,
      x: 0.1,
      y: 0.1,
      clicked: true,
    })
    expect(shyAtt.mode).toBe('shy')

    // ポインタが離れて放置されると idle（自分の時間）に戻る
    for (let i = 0; i < 40; i++) {
      shyAtt = stepAttention(shyAtt, 0.2, shyTemp, {
        inside: false,
        x: 0,
        y: 0,
        clicked: false,
      })
    }
    expect(shyAtt.mode).toBe('idle')

    // pointer.x / y に NaN が渡されても状態が NaN に汚染されない
    const nanSafe = stepAttention(shyAtt, 0.1, friendly, {
      inside: true,
      x: Number.NaN,
      y: Number.NaN,
    })
    expect(Number.isFinite(nanSafe.gazeX)).toBe(true)
    expect(Number.isFinite(nanSafe.gazeY)).toBe(true)
  })

  test('直交合成 composeCharacterFrame は reducedMotion 時に揺れ・ノイズ振幅を抑える (段 6)', () => {
    const presence = stepPresence(createPresenceState({ variant: 'reenter' }), 2.0)
    const emotion = createEmotionState({ kimochi: 0.8, tension: 0.9, natsuki: 0.7 })
    const attention = createAttentionState()

    const normalFrame = composeCharacterFrame({
      persona: defaultPersona,
      characterType: CREO_CLOUD_TYPE,
      presence,
      emotion,
      attention,
      environment: { reducedMotion: false, lowPower: false, webgl: true },
      time: 1.5,
      tod: 0.5,
    })
    const quietFrame = composeCharacterFrame({
      persona: defaultPersona,
      characterType: CREO_CLOUD_TYPE,
      presence,
      emotion,
      attention,
      environment: { reducedMotion: true, lowPower: false, webgl: true },
      time: 1.5,
      tod: 0.5,
    })

    expect(Math.abs(quietFrame.noiseAmp)).toBeLessThan(Math.abs(normalFrame.noiseAmp))
    expect(Math.abs(quietFrame.bodyRotationZ)).toBeLessThanOrEqual(
      Math.abs(normalFrame.bodyRotationZ),
    )
    expect(quietFrame.face.mouth.curve).toBeGreaterThan(1) // kimochi=0.8 で口角が上がる
  })
})

describe('段 6: WebGL 無し純粋 SVG フォールバックモデル', () => {
  test('任意の CharacterType と Persona から inline style 属性無しの静止 SVG を生成できる', () => {
    const model = buildCharacterSvgModel(defaultPersona, CREO_CLOUD_TYPE)
    expect(model.parts.length).toBe(CREO_CLOUD_TYPE.parts.length)
    const svg = renderCharacterSvgString(model)
    expect(svg).toContain('<svg')
    expect(svg).toContain(defaultPersona.style.cloud.body)
    // CSP style-src 'self' 準拠: inline style="..." を一切含まない
    expect(svg).not.toContain('style=')
  })
})
