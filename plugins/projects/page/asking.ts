import { useRemember, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import type { Finding } from './finding.ts'
import { useText } from './model.ts'
import { isWritten, readQuery, writeQuery, type Query } from './narrowing.ts'
import { useKnown } from './picks.ts'
import { suggest } from './suggest.ts'
import type { Config, Found } from './types.ts'

const LONGEST = 500
const LONGEST_COMMAND = 200

export type Asking = { read: Query; isQuery: boolean; isLong: boolean; onWriting: () => void; load: (q: string, exported?: 'csv' | 'excel' | '') => Promise<unknown>; finding: Finding }

export function useAsking({ path, found, project = '', config }: { path: string; found: Found; project?: string; config?: Config }): Asking {
  const t = useText()
  const visit = useTurn()
  const [typed, setTyped] = useState({ base: '', isQuery: false, text: '' })
  const [writing, setWriting] = useRemember(false, 'list.written')
  const read = readQuery(found.q)
  const isQuery = writing || read.rest !== ''
  const start = isQuery ? found.q : read.words
  const isLong = start.length > LONGEST
  const text = typed.base === found.q && typed.isQuery === isQuery ? typed.text : start
  const onType = (next: string) => setTyped({ base: found.q, isQuery, text: next })
  const known = useKnown(project, text !== start && (isQuery || isWritten(text)))
  const load = (q: string, exported: 'csv' | 'excel' | '' = '') => visit('get', listAddress(path, { q, exported }))
  const onEnter = (next: string) => {
    if (isQuery) return void load(next)
    const own = readQuery(next)
    const chosen = Object.fromEntries(Object.entries(read.chosen).map(([field, values]) => [field, own.chosen[field as 'status'].length > 0 ? own.chosen[field as 'status'] : values])) as typeof read.chosen
    void load(writeQuery({ ...own, chosen, order: own.order || read.order }))
  }
  const hints = text === start || !(isQuery || isWritten(text)) ? [] : suggest(text, { config, known })
  const commands = hints.map((hint, index) => ({ id: String(index), label: `${hint.label} · ${text.trim()}` })).filter(({ label }) => label.length <= LONGEST_COMMAND)
  const finding = { placeholder: t(isQuery ? 'prj.query.placeholder' : 'prj.nav.search'), value: isLong ? '' : text.slice(0, LONGEST), commands, onType, onEnter, onCommand: (id: string) => onType(hints[Number(id)]?.text ?? text) }
  return { read, isQuery, isLong, onWriting: () => setWriting(!writing), load, finding }
}
