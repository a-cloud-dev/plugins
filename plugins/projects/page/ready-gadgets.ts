import type { GadgetDraft } from './gadget-dialog.tsx'

const READY = [
  { id: 'mine', kind: 'list', query: 'assignee = currentUser() AND statusCategory != Done ORDER BY priority DESC', groupBy: null },
  { id: 'sprint', kind: 'sprint', query: '', groupBy: null },
  { id: 'recent', kind: 'list', query: 'updated >= -7d ORDER BY updated DESC', groupBy: null },
  { id: 'load', kind: 'count', query: 'statusCategory != Done', groupBy: 'assignee' },
]

export const readyGadgets = (t: (key: string) => string): GadgetDraft[] => READY.map(({ id, ...gadget }) => ({ ...gadget, title: t(`prj.dashboard.ready.${id}`), across: null }))
