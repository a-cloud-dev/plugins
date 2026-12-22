import { useReducer } from 'react'
import type { BookDuplicates, ContactFields, ContactView } from '@/types/api'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { Card } from '@/ui/Card'
import { Empty } from '@/ui/Empty'
import { displayName, fieldsOfView } from '../model/draft'
import { useContactActions } from '../state/actions'
import { useContacts } from '../state/context'
import { ContactAvatar } from './ContactAvatar'
import { ScreenHeader, useBackToList } from './ScreenHeader'
import { CheckIcon, UsersIcon } from 'lucide-react'

const MAX_ABSORB = 20

function uidOf(id: string): string {
  return id.slice(id.indexOf('/') + 1)
}

function Column({ fields, view, title }: { fields: ContactFields; view: ContactView | null; title?: string }) {
  const name = displayName(fields)
  return (
    <Frame tone={title ? 'selected' : 'surface'} className="min-w-0 flex-1 bg-background p-3">
      {title ? <p className="mb-2 text-xs font-medium text-primary">{title}</p> : null}
      <div className="mb-2 flex items-center gap-2">
        <ContactAvatar name={name} size={24} photo={view?.hasPhoto ? { book: view.addressBookId, uid: view.uid, etag: view.etag } : null} />
        <span className="truncate text-sm font-medium">{name}</span>
      </div>
      {[fields.organization, ...fields.emails.map((entry) => entry.value), ...fields.phones.map((entry) => entry.value)].filter(Boolean).map((line) => (
        <p key={line} className="truncate text-sm text-muted-foreground">{line}</p>
      ))}
    </Frame>
  )
}

function GroupCard({ entry, onSkip }: { entry: BookDuplicates; onSkip: () => void }) {
  const { t } = useContacts()
  const actions = useContactActions()
  const [keep, ...rest] = entry.group.ids.map(uidOf)
  const reason = entry.group.reason === 'email' || entry.group.reason === 'phone' ? entry.group.reason : 'name'
  const merge = async () => {
    if (keep) await actions.merge(entry.book, keep, rest.slice(0, MAX_ABSORB), entry.group.suggestion)
  }
  return (
    <Card label={t('con.merge.group')} flush className="overflow-hidden rounded-lg">
      <header className="flex h-toolbar items-center gap-3 border-b border-border bg-sidebar px-3">
        <h2 className="text-sm font-semibold">{t('con.merge.group')}</h2>
        <span className="truncate text-sm text-subtle">{t(`con.merge.reason.${reason}`)}</span>
        <div className="ml-auto flex items-center gap-2">
          <Button variant="outlined" compact onClick={onSkip}>{t('con.merge.skip')}</Button>
          <Button variant="filled" compact icon={CheckIcon} onClick={() => void merge()}>{t('con.merge.do')}</Button>
        </div>
      </header>
      <div className="flex flex-col gap-3 p-3 md:flex-row">
        {entry.members.map((view) => <Column key={view.uid} fields={fieldsOfView(view)} view={view} />)}
        <Column fields={entry.group.suggestion} view={entry.members[0] ?? null} title={t('con.merge.result')} />
      </div>
    </Card>
  )
}

export function MergeScreen({ groups }: { groups: BookDuplicates[] }) {
  const { t } = useContacts()
  const back = useBackToList()
  const [skipped, skip] = useReducer((set: ReadonlySet<string>, key: string) => new Set([...set, key]), new Set<string>())
  const keyOf = (entry: BookDuplicates) => entry.group.ids.join('|')
  const shown = groups.filter((entry) => !skipped.has(keyOf(entry)))
  return (
    <div className="flex min-h-full flex-col">
      <ScreenHeader title={t('con.nav.merge')} back={back}>
        {shown.length > 0 ? <span className="text-sm text-muted-foreground" aria-live="polite">{t.plural('con.merge.count', shown.length)}</span> : null}
      </ScreenHeader>
      {shown.length === 0 ? (
        <Empty icon={UsersIcon} title={t('con.merge.none')} body={t('con.merge.none.body')} role="status" />
      ) : (
        <div className="flex max-w-240 flex-col gap-4 px-6 py-6">
          {shown.map((entry) => <GroupCard key={keyOf(entry)} entry={entry} onSkip={() => skip(keyOf(entry))} />)}
        </div>
      )}
    </div>
  )
}
