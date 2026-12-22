import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { useEnv } from '../state/env'
import type { CalendarMessageKey } from '../messages'

const ROWS: ReadonlyArray<readonly [string, CalendarMessageKey]> = [
  ['n  /  c', 'cal.shortcut.create'],
  ['t', 'cal.shortcut.today'],
  ['d  4  w  5  m  a', 'cal.shortcut.views'],
  ['j  /  k', 'cal.shortcut.period'],
  ['Ctrl+Z  /  Ctrl+Shift+Z', 'cal.shortcut.undo'],
  ['Tab, ↑ ↓ ← →', 'cal.shortcut.open'],
  ['Enter', 'cal.shortcut.open'],
  ['Shift + ← → ↑ ↓', 'cal.shortcut.move'],
  ['Alt + Shift + ↑ ↓', 'cal.shortcut.resize'],
  ['Delete', 'cal.shortcut.delete'],
  ['Esc', 'cal.shortcut.escape'],
  ['?', 'cal.shortcut.help'],
]

export function ShortcutsDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useEnv()
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()} title={t('cal.shortcuts')} actions={<Button onClick={onClose}>{t('cal.close')}</Button>}>
      <dl>
        {ROWS.map(([keys, label], index) => (
          <div key={`${keys}${index}`} className="flex min-h-row items-center gap-6 border-b border-border last:border-0">
            <dt className="w-44 flex-none text-sm font-medium whitespace-nowrap">
              <kbd className="font-sans">{keys}</kbd>
            </dt>
            <dd className="m-0 text-sm text-muted-foreground">{t(label)}</dd>
          </div>
        ))}
      </dl>
    </Dialog>
  )
}
