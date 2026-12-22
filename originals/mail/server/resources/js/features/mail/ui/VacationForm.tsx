import { useReducer, useState } from 'react'
import type { MailVacationView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Switch, TextField } from '@/ui/Fields'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { InlineInput } from '@/ui/kit'
import { mailApi } from '../data/mailApi'
import { dayText, endOfDay, startOfDay } from '../model/dates'
import { reload } from '../model/nav'
import { useMailT } from '../messages'

type Form = { enabled: boolean; subject: string; body: string; from: string; to: string }

function start(vacation: MailVacationView): Form {
  return { enabled: vacation.enabled, subject: vacation.subject, body: vacation.body, from: dayText(vacation.startsAt), to: dayText(vacation.endsAt) }
}

export function VacationForm({ vacation }: { vacation: MailVacationView }) {
  const t = useMailT()
  const [form, patch] = useReducer((current: Form, change: Partial<Form>) => ({ ...current, ...change }), vacation, start)
  const [busy, setBusy] = useState(false)
  async function save(): Promise<void> {
    setBusy(true)
    try {
      await mailApi.saveVacation({ enabled: form.enabled, subject: form.subject, body: form.body, startsAt: startOfDay(form.from), endsAt: endOfDay(form.to) })
      reload(['vacation'])
      notify(t('mail.vacation.saved'))
    } catch {
      notifyError(t('mail.vacation.failed'))
    }
    setBusy(false)
  }
  return (
    <section aria-label={t('mail.vacation.title')} className="grid gap-3">
      <h3 className="text-md font-semibold">{t('mail.vacation.title')}</h3>
      <p className="text-sm text-muted-foreground">{t('mail.vacation.body')}</p>
      <Switch checked={form.enabled} label={t('mail.vacation.enable')} onChange={(enabled) => patch({ enabled })} />
      <TextField label={t('mail.vacation.subject')} value={form.subject} onChange={(event) => patch({ subject: event.target.value })} />
      <InlineInput multiline label={t('mail.vacation.message')} height={72} value={form.body} onChange={(event) => patch({ body: event.target.value })} />
      <div className="grid grid-cols-2 gap-3">
        <TextField type="date" label={t('mail.vacation.from')} value={form.from} onChange={(event) => patch({ from: event.target.value })} />
        <TextField type="date" label={t('mail.vacation.to')} value={form.to} onChange={(event) => patch({ to: event.target.value })} />
      </div>
      <div>
        <Button variant="filled" disabled={busy} onClick={() => void save()}>
          {t('mail.folder.save')}
        </Button>
      </div>
    </section>
  )
}
