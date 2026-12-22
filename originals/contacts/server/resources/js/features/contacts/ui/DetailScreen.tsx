import { useState } from 'react'
import type { ContactView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { CommitInput } from '@/ui/CommitInput'
import { Icon } from '@/ui/Icon'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { Properties } from '@/ui/kit'
import { focusFirst, useHotkeys } from '@/ui/hooks/useHotkeys'
import { useContactsT } from '../messages'
import { companyLine } from '../model/display'
import { displayName } from '../model/draft'
import { listView } from '../model/route'
import { useContactActions } from '../state/actions'
import { useContacts } from '../state/context'
import { useInlineSave } from '../state/inline'
import { ContactAvatar } from './ContactAvatar'
import { LabelsRow, SimpleRows } from './DetailFields'
import { AddressRows, ValueRows, type Kind } from './InlineRows'
import { Missing } from './Missing'
import { PhotoField } from './PhotoField'
import { QuickActions } from './QuickActions'
import { ScreenHeader } from './ScreenHeader'
import { DownloadIcon, EllipsisVerticalIcon, PencilIcon, PlusIcon, StarIcon, Trash2Icon } from 'lucide-react'

export function DetailScreen({ contact }: { contact: ContactView | null }) {
  return contact ? <Detail view={contact} /> : <Missing />
}

function nameParts(text: string) {
  const words = text.trim().split(/\s+/).filter(Boolean)
  const family = words.length > 1 ? (words[words.length - 1] ?? '') : ''
  return { prefix: '', middleName: '', suffix: '', givenName: words.length > 1 ? words.slice(0, -1).join(' ') : (words[0] ?? ''), familyName: family }
}

function AddField({ onPick }: { onPick: (kind: Kind) => void }) {
  const t = useContactsT()
  const entries: MenuEntry[] = [
    { id: 'emails', label: t('con.email.add'), onSelect: () => onPick('emails') },
    { id: 'phones', label: t('con.phone.add'), onSelect: () => onPick('phones') },
    { id: 'addresses', label: t('con.address.add'), onSelect: () => onPick('addresses') },
    { id: 'urls', label: t('con.website.add'), onSelect: () => onPick('urls') },
  ]
  return <Menu trigger={<Button variant="quiet" compact icon={PlusIcon}>{t('con.field.add')}</Button>} entries={entries} />
}

function Detail({ view }: { view: ContactView }) {
  const { t, go, canWrite } = useContacts()
  const writable = canWrite(view.addressBookId)
  const actions = useContactActions()
  const { fields, save } = useInlineSave(view)
  const [adding, setAdding] = useState<Kind | null>(null)
  const name = displayName(fields) || t('con.noName')
  const line = companyLine(view.organization, view.jobTitle)
  const back = () => go(listView())
  const edit = () => go({ kind: 'edit', book: view.addressBookId, uid: view.uid })
  useHotkeys((event) => {
    if (event.metaKey || event.ctrlKey) return
    if (event.key === 'Escape') back()
    else if (event.key === 'e' && writable) {
      event.preventDefault()
      focusFirst('[data-contact-name] textarea, [data-contact-name] input')
    }
  })
  const entries: MenuEntry[] = [
    { id: 'export', label: t('con.export.one'), icon: <Icon icon={DownloadIcon} size={16} />, onSelect: () => actions.exportSelection([view]) },
    ...(writable ? [{ kind: 'separator', id: 'sep' } satisfies MenuEntry, { id: 'delete', label: t('con.delete'), icon: <Icon icon={Trash2Icon} size={16} />, danger: true, onSelect: () => void actions.remove([view], false).then((done) => (done ? back() : undefined)) } satisfies MenuEntry] : []),
  ]
  const actionBar = (
    <>
      {writable ? <IconButton small icon={StarIcon} filled={view.isFavorite} aria-pressed={view.isFavorite} label={view.isFavorite ? t('con.favorite.remove') : t('con.favorite.add')} onClick={() => void actions.setFavorite(view, !view.isFavorite)} className={view.isFavorite ? 'text-signal-amber hover:text-signal-amber [&_svg]:text-signal-amber' : undefined} /> : null}
      {writable ? <Button variant="outlined" icon={PencilIcon} onClick={edit}>{t('con.editAll')}</Button> : null}
      <Menu align="end" trigger={<IconButton small icon={EllipsisVerticalIcon} label={t('con.moreFor', { name })} />} entries={entries} />
    </>
  )
  const props = { fields, save, writable }
  const row = (kind: Exclude<Kind, 'addresses'>) => <ValueRows kind={kind} {...props} adding={adding === kind} onAdded={() => setAdding(null)} />
  return (
    <div className="flex min-h-full flex-col">
      <ScreenHeader title={t('con.nav.all')} back={back} actions={actionBar} />
      <div className="flex max-w-panel flex-col gap-4 px-4 py-6 pb-20 md:px-6 md:pb-6">
        <div className="flex items-center gap-4">
          {writable ? (
            <PhotoField name={name} existing={view.hasPhoto ? { book: view.addressBookId, uid: view.uid, etag: view.etag } : null} photo={undefined} onChange={(photo) => void save({}, photo)} />
          ) : (
            <ContactAvatar name={name} size={64} photo={view.hasPhoto ? { book: view.addressBookId, uid: view.uid, etag: view.etag } : null} />
          )}
          <div className="flex min-w-0 flex-1 flex-col gap-1">
            <div data-contact-name>
              <CommitInput wrap variant="title" label={t('con.col.name')} placeholder={t('con.noName')} readOnly={!writable} value={displayName(fields)} onCommit={(text) => void save(nameParts(text))} />
            </div>
            {line ? <p className="px-0 text-sm text-muted-foreground">{line}</p> : null}
          </div>
        </div>
        {writable ? null : <p role="note" className="text-sm text-muted-foreground">{t('con.readonly')}</p>}
        <QuickActions view={view} />
        <section aria-label={t('con.detail.info')} className="border-t border-border pt-4">
          <Properties top label={t('con.detail.info')}>
            {row('emails')}
            {row('phones')}
            <AddressRows {...props} adding={adding === 'addresses'} onAdded={() => setAdding(null)} />
            {row('urls')}
            <SimpleRows {...props} />
            <LabelsRow {...props} />
          </Properties>
          {writable ? <div className="pt-2"><AddField onPick={setAdding} /></div> : null}
        </section>
      </div>
    </div>
  )
}
