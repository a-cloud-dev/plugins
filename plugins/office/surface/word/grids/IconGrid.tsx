import { useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import type { WordSession } from '../session.ts'

type Found = { id: string; name?: string; svg?: string; path?: string }

export function IconGrid({ session, onChoose }: { session: WordSession; onChoose: (id: string) => void }) {
  const say = useWords()
  const [query, setQuery] = useState('')
  const [icons, setIcons] = useState<readonly Found[]>([])
  useEffect(() => void session.ask<{ icons?: Found[] } | Found[]>('insert.icon', query ? { query } : {}).then((found) => setIcons(Array.isArray(found) ? found : (found?.icons ?? []))), [session, query])
  return (
    <div className="symbols icons">
      <input type="search" value={query} placeholder={say(['Search icons', 'Piktogramme durchsuchen'])} aria-label={say(['Search icons', 'Piktogramme durchsuchen'])} onChange={(event) => setQuery(event.currentTarget.value)} />
      <div>
        {icons.slice(0, 120).map(({ id, name }) => (
          <button key={id} type="button" role="menuitem" onClick={() => onChoose(id)}>
            {name ?? id}
          </button>
        ))}
      </div>
    </div>
  )
}
