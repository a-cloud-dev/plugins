import { useReducer, useState, type FormEvent } from 'react'
import type { MailSettingsView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { InlineInput } from '@/ui/kit'
import { mailApi } from '../data/mailApi'
import { reload } from '../model/nav'
import { useMailT } from '../messages'

export function SettingsDialog({ settings, onClose }: { settings: MailSettingsView; onClose: () => void }) {
  const t = useMailT()
  const [busy, setBusy] = useState(false)
  const [signature, setSignature] = useReducer((_: string, next: string) => next, settings.signature)
  async function submit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault()
    setBusy(true)
    try {
      await mailApi.saveSettings({ signature })
      reload(['settings'])
      notify(t('mail.settings.saved'))
      onClose()
    } catch {
      notifyError(t('mail.error.network'))
      setBusy(false)
    }
  }
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('mail.settings.title')} description={t('mail.settings.body')} width={520}>
      <form onSubmit={submit} className="grid gap-3">
        <InlineInput multiline label={t('mail.settings.signature')} height={96} value={signature} onChange={(event) => setSignature(event.target.value)} />
        <DialogActions>
          <Button onClick={onClose}>{t('mail.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy}>
            {t('mail.folder.save')}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
