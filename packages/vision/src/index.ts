export {
  useFaceMesh,
  useFacePresence,
  useGesture,
  useHandPinch,
  useHandPointing,
  useHeadPose,
  useVisionState,
} from './hooks'
export {
  type CameraPermissionState,
  getCameraPermission,
  requestCameraStream,
  stopCameraStream,
} from './permission'
export {
  useVision,
  type VisionContextValue,
  VisionProvider,
  type VisionProviderProps,
} from './provider'
export {
  applyGain,
  OneEuroFilter,
  Point3DSmoother,
  type SmoothingOptions,
} from './smoothing'
export type { VisionListener, VisionSource, VisionUpdate } from './source'
export type {
  FaceMesh,
  GestureEvent,
  HandPinch,
  HandPointing,
  HeadPose,
  Point3D,
  VisionConfig,
  VisionErrorKind,
  VisionState,
} from './types'
export {
  clamp,
  distance2D,
  distance3D,
  isPinchActive,
  normalizeAngle,
  pinchCenter,
  toViewportPixel,
} from './utils'
