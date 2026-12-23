import type { Doc } from '@a-cloud/ui'

export const CHILDREN = '/apps/wiki/children'

export const text = (value: string, href?: string): Doc => ({ type: 'text', text: value, ...(href && { marks: [{ type: 'link', attrs: { href } }] }) })
export const paragraph = (...content: Doc[]): Doc => ({ type: 'paragraph', content })
export const childrenBlock = (label: string): Doc => paragraph(text(label, CHILDREN))
export const pageLink = (id: number, title: string): Doc => paragraph(text(title, `/apps/wiki/pages/${id}`))

export const append = (doc: Doc | null, block: Doc): Doc => {
  const held = (doc?.content ?? []).filter((node, at, all) => at < all.length - 1 || plain(node) !== '' || node.type !== 'paragraph')
  return { type: 'doc', content: [...held, block, { type: 'paragraph' }] }
}

export function plain(node: Doc): string {
  if (node.type === 'text') return node.text ?? ''
  if (node.type === 'mention') return String(node.attrs?.label ?? '')
  return (node.content ?? []).map(plain).join('')
}

export const passages = (doc: Doc | null): string[] => {
  const found = (doc?.content ?? []).flatMap((node) => (node.type === 'table' ? [] : [plain(node).trim()])).filter((line) => line !== '')
  return [...new Set(found.map((line) => line.slice(0, 200)))].slice(0, 200)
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
