export type CameraPermissionState = 'unknown' | 'granted' | 'denied' | 'pending'

/** `navigator.permissions` からカメラ権限状態を取得 (未対応環境では `'unknown'`) */
export async function getCameraPermission(): Promise<CameraPermissionState> {
  if (typeof navigator === 'undefined') return 'unknown'
  if (!navigator.permissions?.query) return 'unknown'
  try {
    const status = await navigator.permissions.query({
      name: 'camera' as PermissionName,
    })
    if (status.state === 'granted') return 'granted'
    if (status.state === 'denied') return 'denied'
    return 'pending'
  } catch {
    return 'unknown'
  }
}

/** カメラ権限を要求して `MediaStream` を取得 (拒否・未対応時は throw) */
export async function requestCameraStream(
  facingMode: 'user' | 'environment' = 'user',
): Promise<MediaStream> {
  if (typeof navigator === 'undefined' || !navigator.mediaDevices) {
    throw new Error('navigator.mediaDevices unavailable (SSR or insecure context)')
  }
  return navigator.mediaDevices.getUserMedia({
    video: { facingMode },
    audio: false,
  })
}

/** 全 track を停止して OS / ブラウザのカメラ ON インジケータを消灯する */
export function stopCameraStream(stream: MediaStream): void {
  for (const t of stream.getTracks()) t.stop()
}
