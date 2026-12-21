import * as THREE from 'three'
import {
  drawCheek,
  drawEye,
  drawHighlight,
  drawMouth,
  drawPupil,
  type EyeLayout,
  type EyeParams,
  type FaceParams,
  resolveEye,
} from '../faceModel'

export interface FaceRig {
  group: THREE.Group
  apply(face: FaceParams): void
  setGaze(x: number, y: number): void
  setLidCover(cover: number | null): void
  setCheekPulse(delta: number): void
  dispose(): void
}

interface CanvasTex {
  size: number
  ctx: CanvasRenderingContext2D | null
  tex: THREE.Texture
  key: string
}

function makeCanvasTex(size: number): CanvasTex {
  if (typeof document !== 'undefined') {
    const canvas = document.createElement('canvas')
    canvas.width = size
    canvas.height = size
    let ctx: CanvasRenderingContext2D | null = null
    try {
      ctx = canvas.getContext('2d')
    } catch {
      ctx = null
    }
    if (ctx) {
      return { size, ctx, tex: new THREE.CanvasTexture(canvas), key: '' }
    }
  }
  const fallback = new THREE.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1)
  fallback.needsUpdate = true
  return { size, ctx: null, tex: fallback, key: '' }
}

const SPRITE_OPTS = { depthTest: false, depthWrite: false } as const

interface EyeSprites {
  iris: THREE.Sprite
  pupil: THREE.Sprite
  highlight: THREE.Sprite
  subHighlight: THREE.Sprite
  irisTex: CanvasTex
  pupilTex: CanvasTex
}

export function createFaceRig(initial: FaceParams): FaceRig {
  const group = new THREE.Group()
  group.renderOrder = 10

  const spriteMaterials: THREE.SpriteMaterial[] = []
  const textures: THREE.Texture[] = []

  const highlightTex = makeCanvasTex(64)
  if (highlightTex.ctx) {
    drawHighlight(highlightTex.ctx, 64)
    highlightTex.tex.needsUpdate = true
  }
  textures.push(highlightTex.tex)

  const makeSprite = (
    map: THREE.Texture,
    renderOrder: number,
    extra: Partial<THREE.SpriteMaterialParameters> = {},
  ): THREE.Sprite => {
    const mat = new THREE.SpriteMaterial({ map, ...SPRITE_OPTS, ...extra })
    spriteMaterials.push(mat)
    const s = new THREE.Sprite(mat)
    s.renderOrder = renderOrder
    group.add(s)
    return s
  }

  const makeEye = (): EyeSprites => {
    const irisTex = makeCanvasTex(128)
    const pupilTex = makeCanvasTex(64)
    textures.push(irisTex.tex, pupilTex.tex)
    return {
      iris: makeSprite(irisTex.tex, 20),
      pupil: makeSprite(pupilTex.tex, 21, { transparent: true }),
      highlight: makeSprite(highlightTex.tex, 22, { transparent: true }),
      subHighlight: makeSprite(highlightTex.tex, 22, { transparent: true }),
      irisTex,
      pupilTex,
    }
  }
  const left = makeEye()
  const right = makeEye()

  const mouthTex = makeCanvasTex(128)
  textures.push(mouthTex.tex)
  const mouth = makeSprite(mouthTex.tex, 20)

  const cheekTex = makeCanvasTex(64)
  textures.push(cheekTex.tex)
  const leftCheek = makeSprite(cheekTex.tex, 20, { transparent: true })
  const rightCheek = makeSprite(cheekTex.tex, 20, { transparent: true })

  let current = initial
  let gazeX = 0
  let gazeY = 0
  let lidCover: number | null = null
  let cheekPulse = 0

  const redraw = (
    ct: CanvasTex,
    key: string,
    draw: (c: CanvasRenderingContext2D, size: number) => void,
  ) => {
    if (ct.key === key) return
    ct.key = key
    if (ct.ctx) {
      draw(ct.ctx, ct.size)
      ct.tex.needsUpdate = true
    }
  }

  const applyEye = (s: EyeSprites, eye: EyeParams, at: EyeLayout) => {
    const lid = lidCover === null ? eye.lid : { ...eye.lid, cover: lidCover }
    const e = { ...eye, lid }
    redraw(s.irisTex, JSON.stringify({ iris: e.iris, lid: e.lid }), (c, n) => drawEye(c, n, e))
    redraw(s.pupilTex, JSON.stringify([e.iris.outer, e.pupil.softness]), (c, n) =>
      drawPupil(c, n, e.iris.outer, e.pupil.softness),
    )
    const open = e.lid.cover >= 1 ? 0 : 1
    s.iris.position.set(at.x, at.y, at.z)
    s.iris.scale.set(e.size, e.size * e.aspect, 1)
    s.iris.material.rotation = e.tilt
    s.pupil.position.set(
      at.x + e.pupil.offsetX + gazeX,
      at.y + e.pupil.offsetY + gazeY,
      at.z + 0.01,
    )
    s.pupil.scale.set(e.pupil.size, e.pupil.size, 1)
    s.pupil.material.opacity = e.pupil.opacity * open
    s.pupil.visible = s.pupil.material.opacity > 0
    s.highlight.position.set(at.x + e.highlight.x, at.y + e.highlight.y, at.z + 0.02)
    s.highlight.scale.set(e.highlight.size, e.highlight.size, 1)
    s.highlight.material.opacity = e.highlight.opacity * open
    s.highlight.visible = s.highlight.material.opacity > 0
    s.subHighlight.position.set(at.x + e.subHighlight.x, at.y + e.subHighlight.y, at.z + 0.02)
    s.subHighlight.scale.set(e.subHighlight.size, e.subHighlight.size, 1)
    s.subHighlight.material.opacity = e.subHighlight.opacity * open
    s.subHighlight.visible = s.subHighlight.material.opacity > 0
  }

  const applyAll = () => {
    const f = current
    applyEye(left, resolveEye(f, 'left'), f.layout.left)
    applyEye(right, resolveEye(f, 'right'), f.layout.right)

    redraw(mouthTex, JSON.stringify(f.mouth), (c, n) => drawMouth(c, n, f.mouth))
    mouth.position.set(f.layout.mouth.x, f.layout.mouth.y, f.layout.mouth.z)
    const ms = f.mouth.size * f.mouth.scale
    mouth.scale.set(ms, ms, 1)

    redraw(cheekTex, f.cheek.color, (c, n) => drawCheek(c, n, f.cheek.color))
    leftCheek.position.set(f.layout.cheekLeft.x, f.layout.cheekLeft.y, f.layout.cheekLeft.z)
    rightCheek.position.set(f.layout.cheekRight.x, f.layout.cheekRight.y, f.layout.cheekRight.z)
    for (const ck of [leftCheek, rightCheek]) {
      ck.scale.set(f.cheek.scaleX, f.cheek.scaleY, 1)
      ck.material.opacity = Math.max(0, Math.min(1, f.cheek.opacity + cheekPulse))
    }
  }

  applyAll()

  return {
    group,
    apply(face) {
      current = face
      applyAll()
    },
    setGaze(x, y) {
      gazeX = x
      gazeY = y
      applyAll()
    },
    setLidCover(cover) {
      lidCover = cover
      applyAll()
    },
    setCheekPulse(delta) {
      cheekPulse = delta
      applyAll()
    },
    dispose() {
      for (const m of spriteMaterials) m.dispose()
      for (const t of textures) t.dispose()
    },
  }
}
