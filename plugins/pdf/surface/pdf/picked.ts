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
