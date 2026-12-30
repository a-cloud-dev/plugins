import { AppHeader, Dialog, Menu, NavItem, NavSection, Page, TextField, useAct, useState, useT, useVisit, type IconName } from '@a-cloud/ui'
import { boardPath, type Frame as FrameData, type Place } from './types.ts'

type PageProps = Parameters<typeof Page>[0]
type Props = Pick<PageProps, 'search' | 'onSearch' | 'onSearchChange' | 'onCommand' | 'children' | 'fill' | 'unsaved'> & { frame: FrameData; at: Place; actions?: PageProps['children']; readable?: boolean }

const MOST = 48
const NEW = 'new'

export function NewChart({ onClose }: { onClose: () => void }) {
  const t = useT()
  const act = useAct()
  const [name, setName] = useState('')
  const save = () => void act.run('post', '/charts', { name })
  return (
    <Dialog title={t('chart.new')} open onClose={onClose} confirm={{ label: t('chart.create'), disabled: name.trim() === '' || act.busy }} onConfirm={save}>
      <TextField label={t('chart.name')} value={name} maxLength={100} autoFocus error={act.message || undefined} placeholder={t('chart.name.example')} onChange={setName} onCommit={name.trim() === '' ? undefined : save} />
    </Dialog>
  )
}

export function Frame({ frame, at, actions, readable = false, children, ...page }: Props) {
  const t = useT()
  const visit = useVisit()
  const [isNew, setNew] = useState(false)
  const base = `/c/${frame.id}`
  const places: { at: Place; icon: IconName; to: string; shown: boolean }[] = [
    { at: 'chart', icon: 'layout', to: base, shown: true },
    { at: 'departments', icon: 'folder', to: boardPath(frame.id, 'departments'), shown: true },
    { at: 'people', icon: 'people', to: boardPath(frame.id, 'people'), shown: true },
    { at: 'changes', icon: 'clock', to: `${base}/changes`, shown: frame.part !== 'nothing' },
    { at: 'exchange', icon: 'upload', to: `${base}/import`, shown: frame.may_edit },
    { at: 'export', icon: 'print', to: `${base}/export`, shown: true },
  ]
  const charts = frame.charts.slice(0, MOST).map((chart) => ({ id: String(chart.id), label: chart.name, checked: chart.id === frame.id }))
  const fresh = frame.is_administrator ? [{ id: NEW, label: t('chart.new'), icon: 'plus' as const, separator: charts.length > 1 }] : []
  const items = [...(charts.length > 1 ? charts : []), ...fresh]
  const beside = (
    <>
      {actions}
      {items.length > 0 ? <Menu label={t('charts')} items={items} onChoose={(id) => (id === NEW ? setNew(true) : void visit('get', `/c/${id}`))} /> : null}
    </>
  )
  return (
    <Page title={frame.name} nav="strip" width={readable ? 'readable' : 'full'} settings={frame.may_share ? `${base}/settings` : undefined} {...page}>
      <AppHeader title={frame.name} actions={beside} />
      <NavSection>
        {places.filter((place) => place.shown).map((place) => (
          <NavItem key={place.at} label={t(`nav.${place.at}`)} icon={place.icon} to={place.to} active={at === place.at} />
        ))}
      </NavSection>
      {children}
      {isNew ? <NewChart onClose={() => setNew(false)} /> : null}
    </Page>
  )
}
