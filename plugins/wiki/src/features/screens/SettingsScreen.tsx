import { Head } from '@inertiajs/react'
import { useT } from '@/i18n'
import { Avatar } from '@/ui/Avatar'
import { Button, IconButton } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { Icon } from '@/ui/Icon'
import { ListSection } from '@/ui/ListSection'
import { Page } from '@/ui/Page'
import { Select } from '@/ui/kit'
import type { WikiGrant, WikiRole, WikiSpaceView, WikiTemplate } from '@/types/api'
import { EmojiField } from '../dialogs/EmojiField'
import { TemplateDialog } from '../dialogs/TemplateDialog'
import { PeoplePicker } from '../dialogs/PeoplePicker'
import { send } from '../data/api'
import { useDraft } from '../model/draft'
import { ArrowLeftIcon, PencilIcon, Trash2Icon, UsersRoundIcon, XIcon } from 'lucide-react'

type Props = { space: WikiSpaceView; grants: WikiGrant[]; templates: WikiTemplate[] }

const ROLES: readonly WikiRole[] = ['view', 'comment', 'edit', 'admin']
type DefaultRole = WikiRole | 'none'

export function SettingsScreen({ space, grants, templates }: Props) {
  const t = useT()
  const initial: { name: string; description: string; emoji: string; fallback: DefaultRole; editing: WikiTemplate | null } = { name: space.name, description: space.description, emoji: space.emoji, fallback: space.defaultRole ?? 'none', editing: null }
  const [{ name, description, emoji, fallback, editing }, edit] = useDraft(initial)
  const roleOptions = ROLES.map((value) => ({ value, label: t(`wiki.role.${value}`) }))
  const save = () => send('put', `/wiki/spaces/${space.id}`, { key: space.key, name: name.trim(), description, emoji, color: space.color, defaultRole: fallback === 'none' ? null : fallback, starter: null, locale: null })
  const grant = (userId: number | null, groupId: number | null, role: WikiRole | null) => send('put', `/wiki/spaces/${space.id}/grants`, { userId, groupId, role })
  return (
    <Page
      title={t('wiki.space.settings')}
     
      actions={
        <Button variant="text" icon={ArrowLeftIcon} href={space.homePageId ? `/wiki/pages/${space.homePageId}` : '/wiki'}>
          {space.name}
        </Button>
      }
    >
      <Head title={t('wiki.space.settings')} />
      <ListSection title={t('wiki.settings.details')}>
        <div className="grid gap-4 pt-3">
          <div className="flex items-end gap-3">
            <EmojiField value={emoji} onChange={(value) => edit({ emoji: value })} />
            <TextField label={t('wiki.space.name')} value={name} onChange={(event) => edit({ name: event.target.value })} />
          </div>
          <TextField label={t('wiki.space.description')} value={description} onChange={(event) => edit({ description: event.target.value })} />
          <div className="grid gap-1">
            <span className="text-xs font-medium text-muted-foreground">{t('wiki.settings.default')}</span>
            <Select label={t('wiki.settings.default')} field value={fallback} options={[{ value: 'none', label: t('wiki.settings.default.none') }, ...roleOptions.slice(0, 3)]} onChange={(value) => edit({ fallback: value })} />
          </div>
          <div>
            <Button variant="filled" disabled={!name.trim()} onClick={save}>
              {t('wiki.save')}
            </Button>
          </div>
        </div>
      </ListSection>
      <ListSection title={t('wiki.settings.access')}>
        <ul className="m-0 list-none p-0 mb-3">
          {grants.map((entry) => (
            <li key={entry.id} className="flex min-h-row items-center gap-3 border-b border-border">
              {entry.userId !== null ? <Avatar name={entry.name} id={entry.userId} size={24} /> : <Icon icon={UsersRoundIcon} size={16} className="text-muted-foreground" />}
              <span className="flex-1 truncate">{entry.name}</span>
              <Select label={t('wiki.settings.roleFor', { name: entry.name })} value={entry.role} options={roleOptions} width={130} onChange={(role) => grant(entry.userId, entry.groupId, role)} />
              <IconButton icon={XIcon} label={t('wiki.settings.remove')} onClick={() => grant(entry.userId, entry.groupId, null)} />
            </li>
          ))}
        </ul>
        <PeoplePicker exclude={(row) => grants.some((entry) => entry.userId === row.userId && entry.groupId === row.groupId)} onPick={(row) => grant(row.userId, row.groupId, 'view')} />
      </ListSection>
      <ListSection title={t('wiki.settings.templates')}>
        {templates.length === 0 ? <p className="py-2 text-sm text-muted-foreground">{t('wiki.settings.templates.empty')}</p> : null}
        <ul className="m-0 list-none p-0">
          {templates.map((entry) => (
            <li key={entry.id} className="flex min-h-row items-center gap-3 border-b border-border">
              <span aria-hidden className="w-5 text-center text-md">
                {entry.emoji || '📄'}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate">{entry.title}</span>
                {entry.description ? <span className="block truncate text-xs text-muted-foreground">{entry.description}</span> : null}
              </span>
              <IconButton icon={PencilIcon} label={t('wiki.settings.templates.edit')} onClick={() => edit({ editing: entry })} />
              <IconButton icon={Trash2Icon} label={t('wiki.settings.templates.delete')} onClick={() => send('delete', `/wiki/spaces/${space.id}/templates/${entry.id}`)} />
            </li>
          ))}
        </ul>
        {editing ? <TemplateDialog edit verb="put" url={`/wiki/spaces/${space.id}/templates/${editing.id}`} defaultTitle={editing.title} defaultDescription={editing.description} onClose={() => edit({ editing: null })} /> : null}
      </ListSection>
      <ListSection title={t('wiki.settings.danger')}>
        <div className="pt-3">
        <Button variant="danger" onClick={() => send('post', `/wiki/spaces/${space.id}/archive`, { on: !space.archived, emoji: null })}>
          {space.archived ? t('wiki.settings.unarchive') : t('wiki.settings.archive')}
        </Button>
        </div>
      </ListSection>
    </Page>
  )
}
