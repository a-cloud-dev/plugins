import type { FileContent } from './files.ts'

export type Relation = { rel_type?: string; event_id?: string; answers?: string }
export type Content = FileContent & { body: string; newer: string | null; relation: Relation | null }

type Fields = Record<string, unknown>

const isFields = (value: unknown): value is Fields => typeof value === 'object' && value !== null && !Array.isArray(value)
const isTextOrNone = (value: unknown): value is string | undefined => value === undefined || typeof value === 'string'
const isNumberOrNone = (value: unknown): value is number | undefined => value === undefined || typeof value === 'number'

export function fieldsOf(text: string): Fields {
  try {
    const read: unknown = JSON.parse(text)
    return isFields(read) ? read : {}
  } catch {
    return {}
  }
}

function relationIn(value: unknown): Relation | null | undefined {
  if (value === undefined) return null
  if (!isFields(value)) return undefined
  const { rel_type, event_id, 'm.in_reply_to': reply } = value
  const answers = reply === undefined ? undefined : isFields(reply) ? reply.event_id : null
  return isTextOrNone(rel_type) && isTextOrNone(event_id) && isTextOrNone(answers) ? { rel_type, event_id, answers } : undefined
}

function fileIn({ file, info }: Fields): Pick<FileContent, 'file' | 'info'> | null {
  if (file === undefined) return {}
  if (!isFields(file) || typeof file.url !== 'string') return null
  if (info === undefined) return { file: { ...file, url: file.url } }
  if (!isFields(info) || !isTextOrNone(info.mimetype) || !isNumberOrNone(info.size)) return null
  return { file: { ...file, url: file.url }, info: { mimetype: info.mimetype, size: info.size } }
}

export function contentIn(value: unknown): Content | null {
  if (!isFields(value)) return null
  const { msgtype, body, filename, 'm.new_content': next } = value
  const [relation, carried] = [relationIn(value['m.relates_to']), fileIn(value)]
  if (typeof body !== 'string' || !isTextOrNone(msgtype) || !isTextOrNone(filename) || relation === undefined || carried === null) return null
  if (next !== undefined && (!isFields(next) || typeof next.body !== 'string')) return null
  return { msgtype, body, filename, relation, newer: isFields(next) && typeof next.body === 'string' ? next.body : null, ...carried }
}
