import type { Doc } from '@a-cloud/ui'

export const listsItself = (node: Doc | null): boolean => node !== null && (node.type === 'toc' || (node.content ?? []).some(listsItself))
