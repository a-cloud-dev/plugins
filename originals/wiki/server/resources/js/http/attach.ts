import type { WikiAttachment } from '@/types/api'
import { withQuery } from './url'
import { sendBinary } from './xsrf'

export function sendAttachment(file: File, pageId: number): Promise<WikiAttachment> {
  return sendBinary<WikiAttachment>(withQuery(`/wiki/pages/${pageId}/attachments`, { name: file.name }), file)
}
