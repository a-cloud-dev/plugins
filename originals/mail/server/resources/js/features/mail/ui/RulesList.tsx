import { useReducer } from 'react'
import type { MailRuleView, MailboxView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { SelectField, TextField } from '@/ui/Fields'
import { Item, List } from '@/ui/List'
import { notifyError } from '@/ui/hooks/snackbar'
import { mailApi } from '../data/mailApi'
import { mailboxLabel, reload } from '../model/nav'
import { useMailT, type MailKey } from '../messages'
import { PlusIcon, Trash2Icon } from 'lucide-react'

type Draft = { field: string; contains: string; action: string; target: string }

const FIELD_KEYS: Record<string, MailKey> = { from: 'mail.rules.field.from', to: 'mail.rules.field.to', subject: 'mail.rules.field.subject' }

const EMPTY: Draft = { field: 'subject', contains: '', action: 'move', target: '' }

export function RulesList({ rules, mailboxes }: { rules: MailRuleView[]; mailboxes: MailboxView[] }) {
  const t = useMailT()
  const [draft, patch] = useReducer((current: Draft, change: Partial<Draft>) => ({ ...current, ...change }), EMPTY)
  const folders = mailboxes.filter((mailbox) => mailbox.role !== 'drafts' && mailbox.role !== 'sent' && mailbox.role !== 'inbox')
  const targetOf = (id: number | null) => mailboxes.find((mailbox) => mailbox.id === id)
  const describe = (rule: MailRuleView) => {
    const target = targetOf(rule.targetId)
    const action = rule.action === 'move' ? t('mail.rules.moveTo', { folder: target ? mailboxLabel(target, t) : '?' }) : rule.action === 'read' ? t('mail.rules.markRead') : t('mail.rules.star')
    return `${t(FIELD_KEYS[rule.field] ?? 'mail.rules.field.subject')} ${t('mail.rules.contains')} “${rule.contains}” → ${action}`
  }
  async function add(): Promise<void> {
    const chosen = Number(draft.target || folders[0]?.id)
    try {
      await mailApi.createRule({ field: draft.field, contains: draft.contains.trim(), action: draft.action, targetId: draft.action === 'move' ? chosen : null, enabled: true })
      patch(EMPTY)
      reload(['rules'])
    } catch {
      notifyError(t('mail.rules.failed'))
    }
  }
  async function remove(rule: MailRuleView): Promise<void> {
    try {
      await mailApi.deleteRule(rule.id)
      reload(['rules'])
    } catch {
      notifyError(t('mail.rules.failed'))
    }
  }
  return (
    <section aria-label={t('mail.rules.title')} className="grid gap-3">
      <h3 className="text-md font-semibold">{t('mail.rules.title')}</h3>
      <p className="text-sm text-muted-foreground">{t('mail.rules.body')}</p>
      {rules.length === 0 ? <p className="text-sm text-muted-foreground">{t('mail.rules.none')}</p> : null}
      {rules.length > 0 ? (
        <List label={t('mail.rules.title')}>
          {rules.map((rule) => (
            <Item
              key={rule.id}
              title={describe(rule)}
              trailing={<IconButton small icon={Trash2Icon} label={t('mail.rules.remove')} onClick={() => void remove(rule)} />}
            />
          ))}
        </List>
      ) : null}
      <div className="grid grid-cols-2 gap-3">
        <SelectField label={t('mail.rules.field')} value={draft.field} onChange={(event) => patch({ field: event.target.value })}>
          <option value="subject">{t('mail.rules.field.subject')}</option>
          <option value="from">{t('mail.rules.field.from')}</option>
          <option value="to">{t('mail.rules.field.to')}</option>
        </SelectField>
        <TextField label={t('mail.rules.text')} value={draft.contains} onChange={(event) => patch({ contains: event.target.value })} />
        <SelectField label={t('mail.rules.action')} value={draft.action} onChange={(event) => patch({ action: event.target.value })}>
          <option value="move">{t('mail.rules.actionMove')}</option>
          <option value="read">{t('mail.rules.markRead')}</option>
          <option value="star">{t('mail.rules.star')}</option>
        </SelectField>
        {draft.action === 'move' ? (
          <SelectField label={t('mail.rules.folder')} value={draft.target || String(folders[0]?.id ?? '')} onChange={(event) => patch({ target: event.target.value })}>
            {folders.map((mailbox) => (
              <option key={mailbox.id} value={mailbox.id}>
                {mailboxLabel(mailbox, t)}
              </option>
            ))}
          </SelectField>
        ) : null}
      </div>
      <div>
        <Button variant="filled" icon={PlusIcon} disabled={draft.contains.trim() === ''} onClick={() => void add()}>
          {t('mail.rules.add')}
        </Button>
      </div>
    </section>
  )
}
