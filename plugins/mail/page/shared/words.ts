import type { Doc } from '@a-cloud/ui'

export const linked = (words: string, href: string): Doc =>
  ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: words, marks: [{ type: 'link', attrs: { href } }] }] }] }) as Doc
