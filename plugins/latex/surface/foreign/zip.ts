import { unzipSync } from 'fflate'

export function loadAsync(bytes: ArrayBuffer) {
  const files = new Map(Object.entries(unzipSync(new Uint8Array(bytes))))
  const file = (name: string) => {
    const found = files.get(name)
    return found ? { async: () => Promise.resolve(found) } : null
  }
  return Promise.resolve({ file })
}
