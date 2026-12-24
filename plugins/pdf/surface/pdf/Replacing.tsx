import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { useHost, useSession, type Searching } from './host.ts'
import { replaceAll, replaceOne } from './replacing.ts'

export function Replacing({ search }: { search: Searching }) {
  const host = useHost()
  const say = useWords()
  const pages = useSession((state) => state.view.pages.length)
  const [done, setDone] = useState<number | null>(null)
  const going = useRef(false)
  const single = useRef(false)
  useEffect(() => () => void (going.current = false), [])
  const none = search.hits.length === 0
  const one = async () => {
    if (single.current || going.current || none) return
    single.current = true
    await replaceOne(host, say)
    single.current = false
  }
  const all = async () => {
    going.current = true
    setDone(0)
    await replaceAll(host, say, (count) => (setDone(count), going.current))
    going.current = false
    setDone(null)
  }
  return (
    <>
      <div className="line">
        <input
          type="text"
          aria-label={say(['Replace with', 'Ersetzen durch'])}
          placeholder={say(['Replace with', 'Ersetzen durch'])}
          value={search.put}
          onChange={(event) => host.frame.set({ search: { ...host.frame.get().search, put: event.currentTarget.value } })}
          onKeyDown={(event) => {
            event.stopPropagation()
            if (event.key === 'Enter') void one()
            if (event.key === 'Escape') host.frame.set({ search: { ...host.frame.get().search, open: false } })
          }}
        />
      </div>
      <div className="line">
        <button type="button" disabled={(none && !search.running) || done !== null} onClick={() => void one()}>
          {say(['Replace', 'Ersetzen'])}
        </button>
        <button type="button" disabled={none || search.running || done !== null} onClick={() => void all()}>
          {say(['Replace all', 'Alle ersetzen'])}
        </button>
        {done === null ? null : (
          <>
            <progress max={pages} value={done} aria-label={say(['Replacing', 'Ersetzen läuft'])} />
            <button type="button" onClick={() => void (going.current = false)}>
              {say(['Cancel', 'Abbrechen'])}
            </button>
          </>
        )}
      </div>
    </>
  )
}
