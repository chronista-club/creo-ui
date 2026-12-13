import type {
  FaceLandmarker as FaceLandmarkerType,
  HandLandmarker as HandLandmarkerType,
} from '@mediapipe/tasks-vision'
import { matrixToEuler, normalizeVector } from './mediapipe-utils'
import { requestCameraStream, stopCameraStream } from './permission'
import { applyGain, OneEuroFilter, Point3DSmoother, type SmoothingOptions } from './smoothing'
import type { VisionListener, VisionSource, VisionUpdate } from './source'
import type { Point3D } from './types'
import { isPinchActive, pinchCenter } from './utils'

export interface MediaPipeSourceOptions {
  /** default `'user'` */
  camera?: 'user' | 'environment'
  /** default `['hand']` */
  models?: readonly ('hand' | 'face')[]
  /** WASM assets base URL (default jsDelivr CDN) */
  wasmBase?: string
  handModelPath?: string
  faceModelPath?: string
  /** default `'GPU'` */
  delegate?: 'GPU' | 'CPU'
  /** `'user'` = x 反転 (右手→x大、`camera: 'user'` 既定) / `'camera'` = 生画像座標 (`camera: 'environment'` 既定) */
  coordSpace?: 'user' | 'camera'
  smoothing?: SmoothingOptions
}

/**
 * `@mediapipe/tasks-vision` の JS と WASM 版不一致は実行時のみ壊れるためここを SSOT とし、
 * `package.json` との一致を `scripts/check-mediapipe-version.mjs` で照合する。
 */
export const MEDIAPIPE_WASM_VERSION = '1.0.1'
const DEFAULT_WASM_BASE = `https://cdn.jsdelivr.net/npm/@mediapipe/tasks-vision@${MEDIAPIPE_WASM_VERSION}/wasm`
const DEFAULT_HAND_MODEL =
  'https://storage.googleapis.com/mediapipe-models/hand_landmarker/hand_landmarker/float16/latest/hand_landmarker.task'
const DEFAULT_FACE_MODEL =
  'https://storage.googleapis.com/mediapipe-models/face_landmarker/face_landmarker/float16/latest/face_landmarker.task'

const LANDMARK_WRIST = 0
const LANDMARK_THUMB_TIP = 4
const LANDMARK_INDEX_TIP = 8

/**
 * MediaPipe Tasks Web SDK (`@mediapipe/tasks-vision` optional peerDep) を動的 import して `VisionSource` を構築。
 * カメラ権限は `start()` 時に要求され、映像フレームは WASM 内で完結する (外部送信なし)。
 */
export async function createMediaPipeSource(
  options: MediaPipeSourceOptions = {},
): Promise<VisionSource> {
  const camera = options.camera ?? 'user'
  const models = options.models ?? ['hand']
  const delegate = options.delegate ?? 'GPU'
  const coordSpace = options.coordSpace ?? (camera === 'user' ? 'user' : 'camera')
  const mirrorX = coordSpace === 'user'
  const toUserSpace = (p: Point3D): Point3D => (mirrorX ? { x: 1 - p.x, y: p.y, z: p.z } : p)

  const smoothing = options.smoothing ?? {}
  const smoothEnabled = smoothing.enabled ?? true
  const minCutoff = smoothing.minCutoff ?? 1.0
  const beta = smoothing.beta ?? 0.0
  const gain = smoothing.gain ?? 1.0
  const pinchSmoother = smoothEnabled ? new Point3DSmoother(minCutoff, beta) : null
  const pointingOriginSmoother = smoothEnabled ? new Point3DSmoother(minCutoff, beta) : null
  const pointingDirSmoother = smoothEnabled ? new Point3DSmoother(minCutoff, beta) : null
  const yawSmoother = smoothEnabled ? new OneEuroFilter(minCutoff, beta) : null
  const pitchSmoother = smoothEnabled ? new OneEuroFilter(minCutoff, beta) : null
  const rollSmoother = smoothEnabled ? new OneEuroFilter(minCutoff, beta) : null

  // eslint-disable-next-line import/no-unresolved
  const tasksVision = await import('@mediapipe/tasks-vision')
  const { FilesetResolver, HandLandmarker, FaceLandmarker } = tasksVision

  const wasmBase = options.wasmBase ?? DEFAULT_WASM_BASE
  const filesetResolver = await FilesetResolver.forVisionTasks(wasmBase)

  let handLandmarker: HandLandmarkerType | null = null
  let faceLandmarker: FaceLandmarkerType | null = null

  if (models.includes('hand')) {
    handLandmarker = await HandLandmarker.createFromOptions(filesetResolver, {
      baseOptions: {
        modelAssetPath: options.handModelPath ?? DEFAULT_HAND_MODEL,
        delegate,
      },
      runningMode: 'VIDEO',
      numHands: 1,
    })
  }

  if (models.includes('face')) {
    faceLandmarker = await FaceLandmarker.createFromOptions(filesetResolver, {
      baseOptions: {
        modelAssetPath: options.faceModelPath ?? DEFAULT_FACE_MODEL,
        delegate,
      },
      outputFacialTransformationMatrixes: true,
      runningMode: 'VIDEO',
      numFaces: 1,
    })
  }

  const listeners = new Set<VisionListener>()
  const dispatch = (update: VisionUpdate): void => {
    for (const l of listeners) l(update)
  }

  let stream: MediaStream | null = null
  let video: HTMLVideoElement | null = null
  let rafId: number | null = null
  let running = false

  const tick = (): void => {
    if (!running) return
    if (!video || video.readyState < 2) {
      rafId = requestAnimationFrame(tick)
      return
    }

    const ts = performance.now()

    if (handLandmarker) {
      try {
        const result = handLandmarker.detectForVideo(video, ts)
        if (result.landmarks.length > 0) {
          const landmarks = result.landmarks[0]
          if (
            landmarks?.[LANDMARK_THUMB_TIP] &&
            landmarks[LANDMARK_INDEX_TIP] &&
            landmarks[LANDMARK_WRIST]
          ) {
            const thumb = toUserSpace(landmarks[LANDMARK_THUMB_TIP] as Point3D)
            const indexTip = toUserSpace(landmarks[LANDMARK_INDEX_TIP] as Point3D)
            const wrist = toUserSpace(landmarks[LANDMARK_WRIST] as Point3D)
            const handedness = result.handedness?.[0]?.[0]
            const score = handedness?.score ?? 0.8

            const active = isPinchActive(thumb, indexTip)
            const rawCenter = pinchCenter(thumb, indexTip)
            const rawDir = normalizeVector({
              x: indexTip.x - wrist.x,
              y: indexTip.y - wrist.y,
              z: indexTip.z - wrist.z,
            })

            const center = pinchSmoother ? pinchSmoother.filter(rawCenter, ts) : rawCenter
            const origin = pointingOriginSmoother ? pointingOriginSmoother.filter(wrist, ts) : wrist
            const direction = pointingDirSmoother ? pointingDirSmoother.filter(rawDir, ts) : rawDir

            dispatch({
              type: 'hand-pinch',
              data: {
                active,
                x: applyGain(center.x, gain),
                y: applyGain(center.y, gain),
                z: center.z,
                confidence: score,
              },
            })
            dispatch({
              type: 'hand-pointing',
              data: {
                origin,
                direction,
                confidence: score,
              },
            })
          }
        } else {
          dispatch({ type: 'hand-pinch', data: null })
          dispatch({ type: 'hand-pointing', data: null })
        }
      } catch (err) {
        dispatch({
          type: 'error',
          data: { message: err instanceof Error ? err.message : String(err) },
        })
      }
    }

    if (faceLandmarker) {
      try {
        const result = faceLandmarker.detectForVideo(video, ts)
        if (result.faceLandmarks.length > 0) {
          const matrix = result.facialTransformationMatrixes?.[0]?.data
          if (matrix) {
            const euler = matrixToEuler(matrix)
            // 4x4 行列の直接 mirror は pitch に誤差が乗るため、Euler 分解後に yaw / roll のみ符号反転する
            const rawPitch = euler.pitch
            const rawYaw = mirrorX ? -euler.yaw : euler.yaw
            const rawRoll = mirrorX ? -euler.roll : euler.roll
            dispatch({
              type: 'head-pose',
              data: {
                pitch: pitchSmoother ? pitchSmoother.filter(rawPitch, ts) : rawPitch,
                yaw: yawSmoother ? yawSmoother.filter(rawYaw, ts) : rawYaw,
                roll: rollSmoother ? rollSmoother.filter(rawRoll, ts) : rawRoll,
                confidence: 0.85,
              },
            })
          }
          dispatch({
            type: 'face-mesh',
            data: { present: true, focused: true, confidence: 0.85 },
          })
        } else {
          dispatch({ type: 'head-pose', data: null })
          dispatch({ type: 'face-mesh', data: null })
        }
      } catch (err) {
        dispatch({
          type: 'error',
          data: { message: err instanceof Error ? err.message : String(err) },
        })
      }
    }

    rafId = requestAnimationFrame(tick)
  }

  return {
    async start() {
      if (running) return
      stream = await requestCameraStream(camera)
      video = document.createElement('video')
      video.srcObject = stream
      video.autoplay = true
      video.playsInline = true
      video.muted = true
      try {
        await video.play()
      } catch {
        // muted=true でも autoplay が reject するブラウザがあるが readyState >= 2 以降はフレーム取得可能
      }
      running = true
      rafId = requestAnimationFrame(tick)
    },
    stop() {
      running = false
      if (rafId !== null) {
        cancelAnimationFrame(rafId)
        rafId = null
      }
      if (video) {
        video.srcObject = null
        video = null
      }
      if (stream) {
        stopCameraStream(stream)
        stream = null
      }
      handLandmarker?.close?.()
      faceLandmarker?.close?.()
      handLandmarker = null
      faceLandmarker = null

      // 再 start() 時の急ジャンプ防止
      pinchSmoother?.reset()
      pointingOriginSmoother?.reset()
      pointingDirSmoother?.reset()
      yawSmoother?.reset()
      pitchSmoother?.reset()
      rollSmoother?.reset()

      dispatch({ type: 'hand-pinch', data: null })
      dispatch({ type: 'hand-pointing', data: null })
      dispatch({ type: 'head-pose', data: null })
      dispatch({ type: 'face-mesh', data: null })
    },
    on(listener) {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
    isRunning() {
      return running
    },
  }
}
