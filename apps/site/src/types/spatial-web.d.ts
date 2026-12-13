/** SolidJS JSX intrinsic augmentation for Apple WebKit `<model>` (visionOS 26+ Safari; falls back to child `<img>` elsewhere). */
import '@solidjs/web'

declare module '@solidjs/web' {
  namespace JSX {
    interface ModelElementAttributes extends HTMLAttributes<HTMLElement> {
      /** Enables pinch-and-drag orbit rotation in visionOS Safari. */
      stagemode?: 'orbit'
      autoplay?: boolean
      loop?: boolean
      /** Equirectangular HDR environment map URL. */
      environmentmap?: string
    }

    interface IntrinsicElements {
      model: ModelElementAttributes
    }
  }
}

/** Runtime interface exposed on `window` in visionOS 26+ Safari. */
interface HTMLModelElement extends HTMLElement {
  readonly ready: Promise<void>
  readonly environmentMapReady: Promise<void>
  entityTransform: DOMMatrix
  readonly boundingBoxCenter: DOMPointReadOnly
  readonly boundingBoxExtents: DOMPointReadOnly
  readonly duration: number
  currentTime: number
  playbackRate: number
  play(): void
  pause(): void
}

declare global {
  interface Window {
    HTMLModelElement?: typeof HTMLModelElement
  }
}
