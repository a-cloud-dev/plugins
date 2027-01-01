import type { Text } from '@codemirror/state'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { Workspace } from '../core/workspace.ts'
import { factsOf } from '../editor/scan.ts'
import { useAround } from './around.ts'
import { Key } from './Key.tsx'

type Item = { path: string; line: number; level: number; title: string }

const DEEP = 20

function itemsOf(work: Workspace, path: string, seen: ReadonlySet<string>): Item[] {
  const entry = work.at(path)
  const doc: Text | undefined = entry && work.text(entry.id)
  if (!doc || seen.has(path) || seen.size > DEEP) return []
  const { headings, inputs } = factsOf(path, doc)
  const parts = [
    ...headings.map((one) => ({ line: one.line, items: [{ path, ...one }] })),
    ...inputs.map(({ name, line }) => ({ line, items: itemsOf(work, /\.\w+$/.test(name) ? name : `${name}.tex`, new Set([...seen, path])) })),
  ]
  return parts.toSorted((one, other) => one.line - other.line).flatMap(({ items }) => items)
}

export function Outline({ onOpen, onCount }: { onOpen: () => void; onCount: () => void }) {
  const { work } = useAround()
  const say = useWords()
  const { main } = useStore(work.seen)
  const items = itemsOf(work, main, new Set())
  const least = Math.min(...items.map(({ level }) => level))
  return (
    <section className="outline" aria-label={say(['Outline', 'Gliederung'])}>
      <header className="strip">
        <h2>{say(['Outline', 'Gliederung'])}</h2>
        <span className="room" />
        <Key icon="sum" words={['Count words', 'Wörter zählen']} onPress={onCount} />
      </header>
      <ul className="ac-scroll">
        {items.map(({ path, line, level, title }) => (
          <li key={`${path}:${line}:${title}`} style={{ paddingInlineStart: (level - least) * 12 }}>
            <button type="button" className="name" onClick={() => (work.go(path, line), onOpen())}>
              <span>{title || '…'}</span>
            </button>
          </li>
        ))}
        {items.length === 0 ? <li className="quiet">{say(['Headings of your text stand here.', 'Hier stehen die Überschriften deines Textes.'])}</li> : null}
      </ul>
    </section>
  )
}
