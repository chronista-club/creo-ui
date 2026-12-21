import * as THREE from 'three'
import type { CharacterType } from '../catalog'
import type { EnvironmentProfile } from '../composer'
import type { MoodInput } from '../emotion'
import type { CreoPersona } from '../persona'
import type { ArrivalVariant } from '../presence'
import { type CharacterActor, createCharacterActor } from './actor'

export interface MountViewportOptions {
  persona: CreoPersona
  catalog?: readonly CharacterType[]
  arrivalVariant?: ArrivalVariant
  interactive?: boolean
  environment?: Partial<EnvironmentProfile>
  onWebglLost?: (reason: string) => void
}

export type MountViewportResult =
  | {
      readonly ok: true
      readonly actor: CharacterActor
      readonly setPersona: (persona: CreoPersona, catalog?: readonly CharacterType[]) => void
      readonly setMood: (mood: MoodInput | null) => void
      readonly setEnvironment: (env: Partial<EnvironmentProfile>) => void
      readonly triggerClick: () => void
      readonly dispose: () => void
    }
  | {
      readonly ok: false
      readonly reason: string
    }

export function isWebglAvailable(): boolean {
  if (typeof document === 'undefined' || typeof window === 'undefined') return false
  try {
    const testCanvas = document.createElement('canvas')
    const gl = testCanvas.getContext('webgl2') || testCanvas.getContext('webgl')
    return Boolean(gl)
  } catch {
    return false
  }
}

export function mountCharacterViewport(
  container: HTMLElement,
  options: MountViewportOptions,
): MountViewportResult {
  if (!isWebglAvailable()) {
    return { ok: false, reason: 'WebGL context is not available' }
  }

  const canvas = document.createElement('canvas')
  canvas.className = 'cu-char-canvas'

  let renderer: THREE.WebGLRenderer
  try {
    renderer = new THREE.WebGLRenderer({
      canvas,
      alpha: true,
      antialias: !options.environment?.lowPower,
      powerPreference: 'low-power',
    })
  } catch (err) {
    return {
      ok: false,
      reason: err instanceof Error ? err.message : 'Failed to initialize WebGLRenderer',
    }
  }

  container.appendChild(canvas)

  const scene = new THREE.Scene()
  const camera = new THREE.PerspectiveCamera(36, 1, 0.1, 100)
  camera.position.set(0, 0, 16)

  const actor = createCharacterActor(options.persona, {
    catalog: options.catalog,
    arrivalVariant: options.arrivalVariant ?? 'revisit',
    spawnY: -1.1,
    targetY: 0,
    environment: options.environment,
  })
  scene.add(actor.group)

  let lowPower = Boolean(options.environment?.lowPower)
  const syncSize = () => {
    const rect = container.getBoundingClientRect()
    const w = Math.max(64, Math.floor(rect.width || 240))
    const h = Math.max(64, Math.floor(rect.height || 240))
    const maxDpr = lowPower ? 1.25 : 2
    const dpr = Math.min(window.devicePixelRatio || 1, maxDpr)
    renderer.setPixelRatio(dpr)
    renderer.setSize(w, h, false)
    camera.aspect = w / h
    camera.updateProjectionMatrix()
  }
  syncSize()

  let resizeObserver: ResizeObserver | null = null
  if (typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => syncSize())
    resizeObserver.observe(container)
  }

  const pointer = { inside: false, x: 0, y: 0, clicked: false }
  const interactive = options.interactive !== false

  const onPointerMove = (ev: PointerEvent) => {
    if (!interactive) return
    const rect = container.getBoundingClientRect()
    if (rect.width <= 0 || rect.height <= 0) return
    pointer.inside = true
    pointer.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1
    pointer.y = -(((ev.clientY - rect.top) / rect.height) * 2 - 1)
  }
  const onPointerLeave = () => {
    pointer.inside = false
  }
  const onClick = () => {
    if (!interactive) return
    pointer.clicked = true
  }

  container.addEventListener('pointermove', onPointerMove)
  container.addEventListener('pointerleave', onPointerLeave)
  container.addEventListener('click', onClick)

  const onContextLost = (ev: Event) => {
    ev.preventDefault()
    options.onWebglLost?.('WebGL context lost')
  }
  canvas.addEventListener('webglcontextlost', onContextLost)

  let lastTs = 0
  let rafId = 0
  let disposed = false

  const onVisibilityChange = () => {
    if (document.visibilityState === 'visible') {
      lastTs = 0
      actor.notifyTabReturned()
    }
  }
  document.addEventListener('visibilitychange', onVisibilityChange)

  const loop = (ts: number) => {
    if (disposed) return
    const dt = lastTs > 0 ? Math.min(0.1, (ts - lastTs) / 1000) : 0.016
    lastTs = ts

    actor.step(dt, {
      inside: pointer.inside,
      x: pointer.x,
      y: pointer.y,
      clicked: pointer.clicked,
    })
    pointer.clicked = false

    renderer.render(scene, camera)
    rafId = requestAnimationFrame(loop)
  }
  rafId = requestAnimationFrame(loop)

  return {
    ok: true,
    actor,
    setPersona(next, nextCatalog) {
      actor.setPersona(next, nextCatalog)
    },
    setMood(mood) {
      actor.setMood(mood)
    },
    setEnvironment(env) {
      if (env.lowPower !== undefined && env.lowPower !== lowPower) {
        lowPower = env.lowPower
        syncSize()
      }
      actor.setEnvironment(env)
    },
    triggerClick() {
      actor.triggerClick()
    },
    dispose() {
      if (disposed) return
      disposed = true
      if (rafId) cancelAnimationFrame(rafId)
      resizeObserver?.disconnect()
      container.removeEventListener('pointermove', onPointerMove)
      container.removeEventListener('pointerleave', onPointerLeave)
      container.removeEventListener('click', onClick)
      canvas.removeEventListener('webglcontextlost', onContextLost)
      document.removeEventListener('visibilitychange', onVisibilityChange)
      scene.remove(actor.group)
      actor.dispose()
      renderer.dispose()
      canvas.remove()
    },
  }
}
