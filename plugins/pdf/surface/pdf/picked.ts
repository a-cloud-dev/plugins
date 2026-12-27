import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { Bytes } from './model.ts'

export async function pickedFiles(accept: string, several = false): Promise<{ name: string; bytes: Bytes }[]> {
  const input = document.createElement('input')
  Object.assign(input, { type: 'file', accept, multiple: several })
  const chosen = await new Promise<File[]>((resolve) => {
    input.addEventListener('change', () => resolve([...(input.files ?? [])]))
    input.addEventListener('cancel', () => resolve([]))
    input.click()
  })
  return Promise.all(chosen.map(async (file) => ({ name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) })))
}

export type Picked = { name: string; bytes: Bytes }
type Told = { key: string; name: string } | null

export function fromFiles(surface: Pick<SurfaceArea, 'send' | 'read' | 'onMessage'>, kind: 'pdf' | 'any'): Promise<Picked[]> {
  return new Promise((resolve, reject) => {
    const leave = surface.onMessage(({ type, data }) => {
      if (type !== 'picked') return
      leave()
      const told = data as Told
      if (!told) return resolve([])
      surface.read(told.key).then((content) => resolve([{ name: told.name, bytes: new Uint8Array(content) }]), reject)
    })
    surface.send('pick', kind)
  })
}
