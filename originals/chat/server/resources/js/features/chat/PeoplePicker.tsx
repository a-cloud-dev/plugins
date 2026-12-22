import { useState } from 'react'
import type { ChatPerson } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { List } from '@/ui/List'
import { RowButton, SearchField } from '@/ui/kit'
import { CheckIcon } from 'lucide-react'
import type { ChatTranslator } from './messages'
import { filterPeople } from './model/rooms'

type Props = { people: readonly ChatPerson[]; selected: readonly string[]; exclude?: readonly string[]; t: ChatTranslator; onToggle: (username: string) => void }

export function PeoplePicker({ people, selected, exclude, t, onToggle }: Props) {
  const [query, setQuery] = useState('')
  const shown = filterPeople(people, query, exclude)
  return (
    <div className="flex flex-col gap-2">
      <SearchField label={t('chat.peopleSearch')} placeholder={t('chat.peopleSearch')} value={query} onChange={setQuery} onClear={() => setQuery('')} clearLabel={t('chat.close')} />
      <List className="scroll-thin max-h-60 overflow-y-auto">
        {shown.length === 0 ? <li className="px-3 py-2 text-sm text-muted-foreground">{t('chat.mention.none')}</li> : null}
        {shown.map((person) => (
          <li key={person.username}>
            <RowButton aria-pressed={selected.includes(person.username)} className="h-row gap-2 rounded-none px-3 text-base" onClick={() => onToggle(person.username)}>
              <Avatar name={person.name} size={20} />
              <span className="min-w-0 flex-1 truncate">{person.name}</span>
              <span className="shrink-0 text-xs text-subtle">@{person.username}</span>
              <span className="flex size-4 shrink-0 items-center justify-center text-primary">{selected.includes(person.username) ? <CheckIcon className="size-4" /> : null}</span>
            </RowButton>
          </li>
        ))}
      </List>
    </div>
  )
}
