import type { Params } from './session.ts'

export type Pasted = { written: Params | null; pictures: readonly File[] }

export function pastedFrom(data: DataTransfer): Pasted {
  const [text, html] = [data.getData('text/plain'), data.getData('text/html')]
  return {
    written: text || html ? { text, ...(html ? { html } : {}) } : null,
    pictures: [...data.files].filter((file) => file.type.startsWith('image/')),
  }
}
