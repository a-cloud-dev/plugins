import { AppHeader, Button, IconButton, Menu, Spacer, useT } from '@a-cloud/ui'
import { VIEWS, type Shown } from './shown.ts'

type Props = { shown: Shown; onCommand: (id: string) => void; onBack: () => void }

export function Bar({ shown, onCommand, onBack }: Props) {
  const t = useT()
  return (
    <AppHeader title={shown.title} back={t('cal.title')} onBack={onBack}>
      <Button onPress={() => onCommand('today')}>{t('cal.bar.today')}</Button>
      <IconButton icon="arrow-left" label={t('cal.previous')} onPress={() => onCommand('previous')} />
      <IconButton icon="arrow-right" label={t('cal.next')} onPress={() => onCommand('next')} />
      <Spacer />
      <Menu label={t(`cal.view.${shown.view}`)} items={VIEWS.map((view) => ({ id: view, label: t(`cal.view.${view}`), checked: view === shown.view }))} onChoose={(view) => onCommand(`view:${view}`)} />
      <IconButton icon="checklist" label={t('cal.side')} pressed={shown.isSideOpen} onPress={() => onCommand('side')} />
      <IconButton icon="undo" label={t('cal.undo')} disabled={!shown.canUndo} onPress={() => onCommand('undo')} />
      <IconButton icon="redo" label={t('cal.redo')} disabled={!shown.canRedo} onPress={() => onCommand('redo')} />
    </AppHeader>
  )
}
