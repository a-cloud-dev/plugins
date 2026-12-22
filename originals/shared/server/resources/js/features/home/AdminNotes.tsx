import { useT } from '@/i18n'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { Icon } from '@/ui/Icon'
import { SIGNAL_TEXT } from '@/ui/theme/signal'
import type { AdminNote } from './types'
import { TriangleAlertIcon } from 'lucide-react'

function noteText(note: AdminNote, t: ReturnType<typeof useT>): string | null {
  switch (note.kind) {
    case 'backup_old':
      return note.details.days === 'never' ? t('home.admin.backup_never') : t('home.admin.backup_old', note.details)
    case 'update_available':
      return t('home.admin.update_available', note.details)
    case 'storage_low':
      return t('home.admin.storage_low', note.details)
    default:
      return null
  }
}

export function AdminNotes({ notes }: { notes: AdminNote[] }) {
  const t = useT()
  const text = notes.flatMap((note) => {
    const line = noteText(note, t)
    return line ? [line] : []
  })
  return (
    <Frame role="status" className="mb-6 flex min-h-row items-center gap-3 px-3 py-1 text-sm">
      <Icon icon={TriangleAlertIcon} size={16} className={SIGNAL_TEXT.amber} />
      <p className="min-w-0 flex-1">{text.join(' · ')}</p>
      <Button variant="neutral" compact href="/admin">
        {t('home.admin.open')}
      </Button>
    </Frame>
  )
}
