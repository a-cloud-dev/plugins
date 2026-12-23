import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { useEnv } from '../state/env'
import type { CalendarMessageKey } from '../messages'

const ROWS: ReadonlyArray<readonly [string, CalendarMessageKey]> = [
  ['c', 'cal.shortcut.create'],
  ['e', 'cal.shortcut.edit'],
  ['Ctrl+S  /  Enter', 'cal.shortcut.save'],
  ['Delete  /  Backspace', 'cal.shortcut.delete'],
  ['z  /  Ctrl+Shift+Z', 'cal.shortcut.undo'],
  ['j, n  /  k, p', 'cal.shortcut.period'],
  ['t', 'cal.shortcut.today'],
  ['g', 'cal.goto'],
  ['1 – 6  d w m x a y', 'cal.shortcut.views'],
  ['/', 'cal.search'],
  ['+', 'cal.manage.create'],
  ['r', 'cal.shortcut.reload'],
  ['Ctrl+P', 'cal.print'],
  ['s', 'cal.settings.open'],
  ['Enter', 'cal.shortcut.open'],
  ['Shift + ← → ↑ ↓', 'cal.shortcut.move'],
  ['Alt + Shift + ↑ ↓', 'cal.shortcut.resize'],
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
