import { triggerDownload } from '@/http/download'

export function bytesToBase64(bytes: Uint8Array): string {
  let text = ''
  for (let at = 0; at < bytes.length; at += 0x8000) text += String.fromCharCode(...bytes.subarray(at, at + 0x8000))
  return btoa(text)
}

export function base64ToBytes(encoded: string): Uint8Array<ArrayBuffer> {
  const text = atob(encoded)
  const bytes = new Uint8Array(text.length)
  for (let at = 0; at < text.length; at += 1) bytes[at] = text.charCodeAt(at)
  return bytes
}

export function downloadBase64(encoded: string, name: string): void {
  const url = URL.createObjectURL(new Blob([base64ToBytes(encoded)], { type: 'application/pdf' }))
  triggerDownload(url, name)
  URL.revokeObjectURL(url)
}
