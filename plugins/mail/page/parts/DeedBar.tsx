import { Button, CommandPicker, IconButton, Menu, MomentPicker, useT, type IconName } from '@a-cloud/ui'
import { snoozes } from '../shared/moments.ts'
import { fill, soon } from '../shared/format.ts'
import type { Act, Frame } from '../shared/types.ts'
import { actsFor, isInbox } from '../state/deeds.ts'
import { LabelPicker } from './LabelPicker.tsx'
import type { Teller } from '../shared/act.ts'

export type Asked = '' | 'label' | 'move' | 'snooze'
type Run = (act: Act, value?: string, name?: string) => void
type Props = { frame: Frame; place: string; labels: string[][]; unread: boolean; muted: boolean; stars: boolean[]; asked: Asked; ask: (asked: Asked) => void; run: Run; teller: Teller; here: string; narrow: boolean }
type MenuItems = Parameters<typeof Menu>[0]['items']

const ICONS: Partial<Record<Act, IconName>> = { archive: 'archive', trash: 'trash', delete: 'trash', inbox: 'inbox', unsnooze: 'inbox' }

type Picking = Omit<Props, 'labels' | 'teller' | 'here' | 'unread' | 'muted' | 'stars' | 'narrow'>

function MovePicker({ frame, place, asked, ask, run }: Picking) {
  const t = useT()
  const folders = frame.folders.filter((folder) => folder.kind === 'folder' && place !== `folder:${folder.id}`)
  const own = (['inbox', 'spam', 'trash'] as const).filter((one) => one !== place)
  const kinds = ['primary', ...frame.prefs.categories].filter((name) => frame.prefs.layout === 'tabs' && frame.prefs.categories.length > 0 && isInbox(place) && place !== (name === 'primary' ? 'inbox' : `category:${name}`))
  const options = [...kinds.map((name) => ({ id: `category:${name}`, label: fill(t('category.to'), { name: t(`category.${name}`) }) })), ...folders.map((folder) => ({ id: folder.id, label: folder.name })), ...own.map((id) => ({ id, label: t(`place.${id}`) }))]
  const choose = (id: string) => {
    ask('')
    const folder = folders.find((one) => one.id === id)
    const [, kind] = id.split('category:')
    if (kind) run('category', kind, t(`category.${kind}`))
    else if (folder) run('move', folder.id, folder.name)
    else run(id as Act)
  }
  return <CommandPicker label={t('act.move')} open={asked === 'move'} options={options} onChoose={choose} onClose={() => ask('')} />
}

function Snooze({ run, open, onClose }: { run: Run; open?: boolean; onClose?: () => void }) {
  const t = useT()
  const choose = (at: string) => {
    onClose?.()
    run('snooze', at, soon(t, at))
  }
  return <MomentPicker label={t('act.snooze')} icon="clock" choices={snoozes(t)} open={open} onChoose={choose} onClose={onClose} />
}

export function DeedBar({ frame, place, unread, muted, stars, asked, ask, run, narrow }: Omit<Props, 'labels' | 'teller' | 'here'>) {
  const t = useT()
  if (place === 'drafts') return <Button variant="text" onPress={() => run('trash')}>{t('drafts.discard')}</Button>
  const direct = actsFor(place).filter((act) => act !== 'read' && act !== 'snooze')
  const isAway = place === 'spam' || place === 'trash'
  const picks: MenuItems = [
    ...(isAway || place === 'snoozed' ? [] : [{ id: 'snooze', label: t('act.snooze'), icon: 'clock' as const }]),
    { id: 'move', label: t('act.move'), icon: 'folder' },
    { id: 'label', label: t('act.label'), icon: 'tag' },
    ...(isAway ? [] : [{ id: 'spam', label: t('act.spam'), icon: 'spam' as const }]),
  ]
  const more: MenuItems = [
    ...(narrow ? picks : []),
    ...(stars.includes(false) ? [{ id: 'star', label: t('act.star'), icon: 'star' as const }] : []),
    ...(stars.includes(true) ? [{ id: 'unstar', label: t('act.unstar'), icon: 'star' as const }] : []),
    { id: muted ? 'unmute' : 'mute', label: t(muted ? 'act.unmute' : 'act.mute'), icon: muted ? 'bell' : 'muted' },
    ...(frame.prefs.layout === 'priority' && isInbox(place) ? [{ id: 'important', label: t('act.important'), icon: 'bolt' as const, separator: true }, { id: 'unimportant', label: t('act.unimportant') }] : []),
  ]
  return (
    <>
      {direct.map((act) => (
        <IconButton key={act} icon={ICONS[act] ?? 'check'} label={t(`act.${act}`)} onPress={() => run(act)} />
      ))}
      {isAway || narrow ? null : <IconButton icon="spam" label={t('act.spam')} onPress={() => run('spam')} />}
      <IconButton icon="eye" label={unread ? t('act.read') : t('act.unread')} onPress={() => run(unread ? 'read' : 'unread')} />
      {isAway || narrow || place === 'snoozed' ? null : <Snooze run={run} />}
      {narrow ? null : <IconButton icon="folder" label={t('act.move')} pressed={asked === 'move'} onPress={() => ask(asked === 'move' ? '' : 'move')} />}
      {narrow ? null : <IconButton icon="tag" label={t('act.label')} pressed={asked === 'label'} onPress={() => ask(asked === 'label' ? '' : 'label')} />}
      <Menu label={t('more')} icon="more" items={more} onChoose={(id) => (id === 'snooze' || id === 'move' || id === 'label' ? ask(id) : run(id as Act))} />
    </>
  )
}

export function DeedAsks({ labels, teller, here, ...picking }: Omit<Props, 'unread' | 'muted' | 'stars' | 'narrow'>) {
  const t = useT()
  const { asked, ask, run } = picking
  const close = () => ask('')
  return (
    <>
      {asked === 'label' ? <LabelPicker frame={picking.frame} labels={labels} run={run} teller={teller} here={here} onClose={close} /> : null}
      <MovePicker {...picking} />
      <Snooze run={run} open={asked === 'snooze'} onClose={close} />
    </>
  )
}
