import { useReducer } from 'react'
import { usePage } from '@inertiajs/react'
import type { MailRuleView, MailVacationView, MailboxView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { NavItem } from '@/ui/NavItem'
import { ConfirmDialog } from '@/ui/ConfirmDialog'
import type { LucideIcon } from '@/ui/Icon'
import { NavSection } from '@/ui/kit'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { mailApi } from '../data/mailApi'
import { destinationOf, hasChildren, leafOf } from '../model/folders'
import { go, mailUrl, mailboxLabel, reload } from '../model/nav'
import { useMailT } from '../messages'
import { FolderDialog } from './FolderDialog'
import { FolderItem } from './FolderItem'
import { labelTitle } from '../model/labels'
import { RulesDialog } from './RulesDialog'
import { ArchiveIcon, FileIcon, FilterIcon, FlameIcon, FolderIcon, InboxIcon, PlusIcon, SendIcon, TagIcon, Trash2Icon } from 'lucide-react'

const ICONS: Record<string, LucideIcon> = { inbox: InboxIcon, drafts: FileIcon, sent: SendIcon, archive: ArchiveIcon, junk: FlameIcon, trash: Trash2Icon }

type Dialog = { kind: 'new'; parent: string } | { kind: 'rename'; mailbox: MailboxView } | { kind: 'delete'; mailbox: MailboxView } | { kind: 'rules' } | null

type Props = { mailboxes: MailboxView[]; folder: number | null; canCompose: boolean; rules: MailRuleView[]; vacation: MailVacationView; labels: string[] }

type Payload = { mailboxId: number; uids: number[]; threadId: number | null }

function isPayload(value: unknown): value is Payload {
  return typeof value === 'object' && value !== null && 'mailboxId' in value && 'uids' in value
}

export function MailNav({ mailboxes, folder, canCompose, rules, vacation, labels }: Props) {
  const t = useMailT()
  const { url } = usePage()
  const [dialog, setDialog] = useReducer((_: Dialog, next: Dialog) => next, null)
  const path = new URL(url, 'http://local').pathname
  const system = mailboxes.filter((mailbox) => mailbox.role)
  const custom = mailboxes.filter((mailbox) => !mailbox.role)

  async function drop(payload: unknown, target: MailboxView): Promise<void> {
    const to = destinationOf(target)
    if (!isPayload(payload) || to === null || payload.mailboxId === target.id) return
    try {
      await mailApi.move({ ...payload, to, targetId: target.id })
      reload()
      notify(t('mail.moved', { folder: mailboxLabel(target, t) }))
    } catch {
      notifyError(t('mail.error.network'))
    }
  }
  async function remove(mailbox: MailboxView): Promise<void> {
    setDialog(null)
    try {
      await mailApi.deleteFolder(mailbox.id)
      notify(t('mail.folder.deleted'))
      go(mailUrl({ folder: system[0]?.id ?? null, query: '', offset: 0 }))
    } catch {
      notifyError(t('mail.folder.notEmpty'))
    }
  }
  const row = (mailbox: MailboxView) => (
    <FolderItem
      key={mailbox.id}
      mailbox={mailbox}
      icon={ICONS[mailbox.role ?? ''] ?? FolderIcon}
      active={folder === mailbox.id && path !== '/mail/search'}
      onDropped={(payload, target) => void drop(payload, target)}
      onNewChild={(parent) => setDialog({ kind: 'new', parent: parent.name })}
      onRename={(target) => setDialog({ kind: 'rename', mailbox: target })}
      onDelete={(target) => setDialog({ kind: 'delete', mailbox: target })}
    />
  )
  return (
    <nav aria-label={t('mail.folders')} className="flex flex-col gap-2">
      {canCompose ? null : <p className="px-1 text-sm text-muted-foreground">{t('mail.noAddress')}</p>}
      <NavSection>{system.map(row)}</NavSection>
      <NavSection title={t('mail.labels')} action={<IconButton small icon={PlusIcon} label={t('mail.folder.new')} onClick={() => setDialog({ kind: 'new', parent: '' })} />}>
        {custom.map(row)}
      </NavSection>
      {labels.length > 0 ? (
        <NavSection title={t('mail.label.title')}>
          {labels.map((name) => (
            <NavItem key={name} icon={TagIcon} label={labelTitle(name)} href={`/mail/search?label=${encodeURIComponent(name)}`} active={url.includes(`label=${encodeURIComponent(name)}`)} />
          ))}
        </NavSection>
      ) : null}
      <Button variant="text" align="start" icon={FilterIcon} block onClick={() => setDialog({ kind: 'rules' })}>
        {t('mail.rules.button')}
      </Button>
      {dialog?.kind === 'rules' ? <RulesDialog rules={rules} vacation={vacation} mailboxes={mailboxes} onClose={() => setDialog(null)} /> : null}
      {dialog?.kind === 'new' ? <FolderDialog parent={dialog.parent} renaming={null} onClose={() => setDialog(null)} /> : null}
      {dialog?.kind === 'rename' ? <FolderDialog parent={dialog.mailbox.name.split('/').slice(0, -1).join('/')} renaming={{ id: dialog.mailbox.id, leaf: leafOf(dialog.mailbox) }} onClose={() => setDialog(null)} /> : null}
      {dialog?.kind === 'delete' ? (
        <ConfirmDialog
          title={t('mail.folder.deleteTitle', { name: leafOf(dialog.mailbox) })}
          description={hasChildren(dialog.mailbox, mailboxes) || dialog.mailbox.total > 0 ? t('mail.folder.notEmpty') : t('mail.folder.deleteBody')}
          confirmLabel={t('mail.folder.delete')}
          cancelLabel={t('mail.cancel')}
          onConfirm={() => void remove(dialog.mailbox)}
          onCancel={() => setDialog(null)}
        />
      ) : null}
    </nav>
  )
}
