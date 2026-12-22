import { useState, type FormEvent } from 'react'
import { HttpFailure } from '@/http/client'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { notify } from '@/ui/hooks/snackbar'
import { mailApi } from '../data/mailApi'
import { joinName } from '../model/folders'
import { reload } from '../model/nav'
import { useMailT } from '../messages'

type Props = { parent: string; renaming: { id: number; leaf: string } | null; onClose: () => void }

export function FolderDialog({ parent, renaming, onClose }: Props) {
  const t = useMailT()
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  async function submit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault()
    const leaf = String(new FormData(event.currentTarget).get('name') ?? '').trim()
    if (!leaf) return
    setBusy(true)
    try {
      const name = joinName(parent, leaf)
      await (renaming ? mailApi.renameFolder(renaming.id, name) : mailApi.createFolder(name))
      reload()
      notify(t(renaming ? 'mail.folder.renamed' : 'mail.folder.created'))
      onClose()
    } catch (failure) {
      setError(failure instanceof HttpFailure && failure.code === 'already_exists' ? t('mail.folder.exists') : t('mail.error.network'))
      setBusy(false)
    }
  }
  const title = renaming ? t('mail.folder.rename') : parent ? t('mail.folder.newIn', { parent }) : t('mail.folder.new')
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={title} width={400}>
      <form onSubmit={submit} className="grid gap-3">
        <TextField name="name" label={t('mail.folder.name')} defaultValue={renaming?.leaf ?? ''} error={error} autoFocus required autoComplete="off" />
        <DialogActions>
          <Button onClick={onClose}>{t('mail.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy}>
            {renaming ? t('mail.folder.save') : t('mail.folder.create')}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
