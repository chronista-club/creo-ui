import { describe, expect, test } from 'bun:test'
import { type CharacterType, CREO_CLOUD_TYPE, defaultPersona } from './index'
import { createCharacterActor, createCreoKun } from './three-entry'

describe('Three.js CharacterActor (./three)', () => {
  test('既定の creo-cloud で 3D Group を構築し step / setMood / triggerClick / dispose が動作する', () => {
    const actor = createCharacterActor(defaultPersona, { arrivalVariant: 'revisit' })
    expect(actor.group.children.length).toBeGreaterThan(CREO_CLOUD_TYPE.parts.length)

    // revisit の登場完了まで進める
    const frame = actor.step(2.0)
    expect(frame.faceVisible).toBe(true)
    expect(frame.bodyOpacity).toBeGreaterThan(0.8)

    actor.setMood({ kimochi: 0.95, tension: 0.85 })
    const moodFrame = actor.step(0.5)
    expect(moodFrame.face.mouth.curve).toBeGreaterThan(1)

    actor.triggerClick()
    expect(['greet', 'shy']).toContain(actor.getState().attention.mode)

    actor.dispose()
  })

  test('任意の CharacterType (capsule / ellipsoid / sphere) からメッシュ群を汎用生成し setPersona で切替できる', () => {
    const sproutType: CharacterType = {
      schemaVersion: 1,
      typeId: 'sprout-spirit',
      name: 'Sprout Spirit',
      description: 'カプセルと楕円体のキャラ',
      shader: 'smooth',
      scale: 3.6,
      defaultPalette: {
        body: '#4caf50',
        face: '#c8e6c9',
        back: '#2e7d32',
        cheek: '#ff8a65',
        eyeIris: '#3e2723',
        eyePupil: '#1a0f0d',
        mouth: '#1b5e20',
      },
      parts: [
        {
          id: 'trunk',
          kind: 'capsule',
          role: 'body',
          radius: 0.5,
          length: 0.6,
          position: [0, 0, 0],
          scale: [1, 1, 1],
          opacity: 0.95,
        },
        {
          id: 'leaf',
          kind: 'ellipsoid',
          role: 'accent',
          radius: 0.25,
          position: [0.2, 0.8, 0],
          scale: [1.4, 0.6, 0.8],
          opacity: 0.9,
        },
      ],
      faceLayout: {
        eyeLeft: { x: -0.14, y: 0.1, z: 0.55 },
        eyeRight: { x: 0.14, y: 0.1, z: 0.55 },
        eyeSize: 0.13,
        pupilSize: 0.045,
        highlightOpacity: 0.9,
        mouthStyle: 'smile',
        mouthSize: 0.24,
        cheekOpacity: 0.4,
      },
    }

    const catalog = [CREO_CLOUD_TYPE, sproutType]
    const actor = createCharacterActor(defaultPersona, { catalog, arrivalVariant: 'reenter' })
    expect(actor.getState().characterType.typeId).toBe('creo-cloud')

    actor.setPersona(
      {
        ...defaultPersona,
        typeId: 'sprout-spirit',
        name: 'Sprout',
      },
      catalog,
    )
    expect(actor.getState().characterType.typeId).toBe('sprout-spirit')
    // 2 body parts + 1 faceGroup = 3 top-level children
    expect(actor.group.children.length).toBe(3)
    actor.dispose()
  })

  test('後方互換ラッパー createCreoKun(style).update(time) がそのまま動作する', () => {
    const kun = createCreoKun(defaultPersona.style)
    kun.update(0.2)
    kun.update(4.0)
    expect(kun.group.scale.x).toBeCloseTo(defaultPersona.style.scale, 4)
    kun.dispose()
  })

  test('modeling-factory の 4 タイプ (fluffy / matte / glossy, capsule height & Euler deg rotation) をすべて 3D 構築できる', () => {
    const actor = createCharacterActor(defaultPersona, { arrivalVariant: 'reenter' })
    for (const typeId of ['creo-cat', 'creo-mochi', 'creo-star', 'creo-cloud']) {
      actor.setPersona({ ...defaultPersona, typeId })
      const frame = actor.step(0.5)
      expect(Number.isFinite(frame.bodyOpacity)).toBe(true)
      expect(actor.getState().characterType.typeId).toBe(typeId)
    }
    actor.dispose()
  })
})
