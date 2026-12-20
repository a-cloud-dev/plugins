import { useState } from 'react'
import { httpApi } from '@/http/client'
import { useT } from '@/i18n'
import { Avatar } from '@/ui/Avatar'
import { TextField } from '@/ui/Fields'
import { Icon } from '@/ui/Icon'
import { RowButton } from '@/ui/kit'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import type { ShareTargets } from '@/types/api'
import { UsersRoundIcon } from 'lucide-react'

export type Grantee = { userId: number | null; groupId: number | null; name: string }

const NONE: ShareTargets = { people: [], groups: [] }

export function PeoplePicker({ onPick, exclude }: { onPick: (grantee: Grantee) => void; exclude: (grantee: Grantee) => boolean }) {
  const t = useT()
  const [query, setQuery] = useState('')
  const found = useAsyncResult(query.trim() ? query.trim() : null, (text, signal) => httpApi.shareTargets(text, signal), NONE)
  const rows: Grantee[] = [
    ...found.people.map((person) => ({ userId: person.id, groupId: null, name: person.displayName })),
    ...found.groups.map((group) => ({ userId: null, groupId: group.id, name: group.name })),
  ].filter((row) => !exclude(row))
  return (
    <div className="grid gap-1">
      <TextField label={t('wiki.people.add')} value={query} onChange={(event) => setQuery(event.target.value)} autoComplete="off" />
      {query.trim() ? (
        <ul aria-label={t('wiki.people.results')} className="m-0 list-none p-0 scroll-thin max-h-52 overflow-y-auto">
          {rows.length === 0 ? <li className="px-2 py-2 text-sm text-muted-foreground">{t('wiki.people.none')}</li> : null}
          {rows.map((row) => (
            <li key={`${row.userId ?? 'g'}-${row.groupId ?? 'u'}`}>
              <RowButton
                className="min-h-row gap-3 px-2"
                onClick={() => {
                  onPick(row)
                  setQuery('')
                }}
              >
                {row.userId !== null ? <Avatar name={row.name} id={row.userId} size={24} /> : <Icon icon={UsersRoundIcon} size={16} className="text-muted-foreground" />}
                {row.name}
              </RowButton>
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  )
}
