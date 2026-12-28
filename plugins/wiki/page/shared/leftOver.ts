import type { Doc } from '@a-cloud/ui'
import type { Attachment } from './types.ts'

export function leftOver(attachments: Attachment[], doc: Doc | null, cover: string): Attachment[] {
  const text = JSON.stringify(doc)
  return attachments.filter((one) => cover !== `attachment:${one.id}` && !text.includes(`"upload:${one.blob}"`))
}
