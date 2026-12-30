import { useEffect, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords, type Speak } from '../core/words.ts'
import { reading } from '../model/arrange.ts'
import type { Thing } from '../model/thing.ts'
import type { Session } from '../tools/session.ts'

const MOST = 500
const LONGEST = 120
const EVERY_MS = 1000

export function nameOf(thing: Thing, say: Speak): string {
  const kinds = { note: say(['Note', 'Notizzettel']), shape: say(['Shape', 'Form']), text: say(['Text', 'Text']), line: say(['Arrow', 'Pfeil']), pen: say(['Drawing', 'Zeichnung']), picture: say(['Picture', 'Bild']), frame: say(['Frame', 'Rahmen']), other: say(['Something from another app', 'Etwas aus einer anderen App']) }
  const words = thing.text.replaceAll('\n', ' ').trim().slice(0, LONGEST)
  return words === '' ? kinds[thing.kind] : `${kinds[thing.kind]}: ${words}`
}

type Row = { readonly thing: Thing; readonly inside: readonly Thing[] }

function rowsOf({ board }: Session): readonly Row[] {
  const things = reading(board.all().filter(({ kind, text }) => kind !== 'pen' && (kind !== 'line' || text !== ''))).slice(0, MOST)
  const inside = new Map(things.filter(({ kind }) => kind === 'frame').map(({ id }) => [id, things.filter(({ frame }) => frame === id)]))
  return things.flatMap((thing) => (thing.frame !== null && board.get(thing.frame) ? [] : [{ thing, inside: thing.kind === 'frame' ? (inside.get(thing.id) ?? []) : [] }]))
}

function useRows(session: Session): readonly Row[] {
  const [rows, setRows] = useState<readonly Row[]>([])
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null
    const renew = (): void => {
      timer = null
      setRows(rowsOf(session))
    }
    renew()
    const stop = session.board.subscribe(() => (timer ??= setTimeout(renew, EVERY_MS)))
    return () => {
      stop()
      if (timer) clearTimeout(timer)
    }
  }, [session])
  return rows
}

export function Outline({ session }: { session: Session }) {
  const say = useWords()
  const { editor } = session
  const rows = useRows(session)
  const chosen = useStore(editor.store, (state) => state.chosen)
  const [first] = chosen.size === 1 ? editor.chosen : []
  const told = first ? nameOf(first, say) : chosen.size > 1 ? say([`${chosen.size} chosen`, `${chosen.size} ausgewählt`]) : ''
  const button = (thing: Thing) => (
    <button
      type="button"
      tabIndex={-1}
      aria-pressed={chosen.has(thing.id)}
      onClick={() => {
        editor.choose([thing.id])
        editor.reveal([thing])
        if (thing.kind !== 'frame') editor.edit(thing.id)
      }}
    >
      {nameOf(thing, say)}
    </button>
  )
  return (
    <>
      <nav className="unseen" aria-label={say(['Everything on this board', 'Alles auf diesem Board'])}>
        <ul>
          {rows.map(({ thing, inside }) => (
            <li key={thing.id}>
              {button(thing)}
              {inside.length > 0 ? (
                <ul>
                  {inside.map((one) => (
                    <li key={one.id}>{button(one)}</li>
                  ))}
                </ul>
              ) : null}
            </li>
          ))}
        </ul>
      </nav>
      <p className="unseen" role="status">
        {told}
      </p>
    </>
  )
}
