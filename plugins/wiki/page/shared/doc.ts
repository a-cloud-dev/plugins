import type { Doc } from '@a-cloud/ui'

export const text = (value: string, href?: string): Doc => ({ type: 'text', text: value, ...(href && { marks: [{ type: 'link', attrs: { href } }] }) })
export const paragraph = (...content: Doc[]): Doc => ({ type: 'paragraph', content })

export function plain(node: Doc): string {
  if (node.type === 'text') return node.text ?? ''
  if (node.type === 'mention') return String(node.attrs?.label ?? '')
  return (node.content ?? []).map(plain).join('')
}

const words = (node: Doc): number => (node.type === 'text' ? (node.text ?? '').split(/\s+/).filter(Boolean).length : (node.content ?? []).reduce((sum, child) => sum + words(child), 0))

export const minutes = (doc: Doc | null): number => (doc === null ? 0 : Math.round(words(doc) / 200))

export const isBlank = (doc: Doc | null): boolean => (doc?.content ?? []).every((node) => node.type === 'paragraph' && !(node.content ?? []).some((child) => child.type !== 'text' || (child.text ?? '').trim() !== ''))

const DONE = ['☑', '☒']

export const boxes = (node: Doc | null): boolean[] => {
  if (node === null) return []
  const mark = (node.attrs?.list as { text?: string } | null | undefined)?.text ?? ''
  return [...(mark === '☐' || DONE.includes(mark) ? [DONE.includes(mark)] : []), ...(node.content ?? []).flatMap(boxes)]
}

export function mentioned(node: Doc | null): string[] {
  if (node === null) return []
  const own = node.type === 'mention' ? [String(node.attrs?.userId ?? '')] : []
  return [...own, ...(node.content ?? []).flatMap(mentioned)]
}
