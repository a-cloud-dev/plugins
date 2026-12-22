import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { useContactsT } from '../messages'

type Props = { open: boolean; title: string; body: string; confirm: string; danger?: boolean; onClose: () => void; onConfirm: () => void }

export function ConfirmDialog({ open, title, body, confirm, danger = true, onClose, onConfirm }: Props) {
  const t = useContactsT()
  return (
    <Dialog open={open} onOpenChange={(next) => (next ? undefined : onClose())} title={title} description={body} width={420}>
      <DialogActions>
        <Button variant="text" onClick={onClose}>{t('con.cancel')}</Button>
        <Button variant={danger ? 'danger' : 'filled'} onClick={onConfirm}>{confirm}</Button>
      </DialogActions>
    </Dialog>
  )
}
