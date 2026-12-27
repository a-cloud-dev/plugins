import { CommandPicker, IconButton, Menu, useT, type IconName } from '@a-cloud/ui'
import { snoozes } from '../shared/moments.ts'
import { fill, soon } from '../shared/format.ts'
import type { Act, Frame } from '../shared/types.ts'
import { actsFor, isInbox } from '../state/deeds.ts'
import { LabelDialog } from './LabelDialog.tsx'
import { MomentDialog } from './MomentDialog.tsx'
import type { Teller } from '../shared/act.ts'

export type Asked = '' | 'label' | 'move' | 'snooze' | 'moment' | 'new'
type Run = (act: Act, value?: string, name?: string) => void
type Props = { frame: Frame; place: string; labels: string[]; unread: boolean; muted: boolean; stars: boolean[]; asked: Asked; ask: (asked: Asked) => void; run: Run; teller: Teller; here: string; narrow: boolean }
type MenuItems = Parameters<typeof Menu>[0]['items']

const ICONS: Partial<Record<Act, IconName>> = { archive: 'archive', trash: 'trash', delete: 'trash', inbox: 'inbox', unsnooze: 'inbox' }

type Picking = Omit<Props, 'teller' | 'here' | 'unread' | 'muted' | 'stars' | 'narrow'>

function LabelPicker({ frame, labels, asked, ask, run }: Picking) {
  const t = useT()
  const options = [...frame.labels.map((label) => ({ id: label.keyword, label: labels.includes(label.keyword) ? `✓ ${label.name}` : label.name })), { id: 'new', label: t('label.new') }]
  const choose = (id: string) => {
    const label = frame.labels.find((one) => one.keyword === id)
    ask(label ? '' : 'new')
    if (label) run(labels.includes(id) ? 'unlabel' : 'label', id, label.name)
  }
  return <CommandPicker label={t('act.label')} placeholder={t('label.find')} open={asked === 'label'} options={options} onChoose={choose} onClose={() => ask('')} />
}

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

function useSnoozes({ run, ask }: Pick<Props, 'run' | 'ask'>) {
  const t = useT()
  const moments = snoozes(t)
  const options = [...moments.map(({ id, label, at }) => ({ id, label: `${label} · ${soon(t, at.toISOString())}` })), { id: 'other', label: t('when.other') }]
  const choose = (id: string) => {
    const found = moments.find((one) => one.id === id)
    ask(found ? '' : 'moment')
    if (found) run('snooze', found.at.toISOString(), soon(t, found.at.toISOString()))
  }
  return { options, choose }
}

function SnoozeMenu(props: Pick<Props, 'run' | 'ask'>) {
  const t = useT()
  const { options, choose } = useSnoozes(props)
  return <Menu label={t('act.snooze')} icon="clock" items={options.map((option) => ({ ...option, separator: option.id === 'other' }))} onChoose={choose} />
}

function SnoozePicker(props: Picking) {
  const t = useT()
  const { options, choose } = useSnoozes(props)
  return <CommandPicker label={t('act.snooze')} open={props.asked === 'snooze'} options={options} onChoose={choose} onClose={() => props.ask('')} />
}

export function DeedBar({ frame, place, unread, muted, stars, asked, ask, run, narrow }: Omit<Props, 'labels' | 'teller' | 'here'>) {
  const t = useT()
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
    { id: muted ? 'unmute' : 'mute', label: t(muted ? 'act.unmute' : 'act.mute'), icon: 'bell' },
    ...(frame.prefs.layout === 'priority' && isInbox(place) ? [{ id: 'important', label: t('act.important'), icon: 'bolt' as const, separator: true }, { id: 'unimportant', label: t('act.unimportant') }] : []),
  ]
  return (
    <>
      {direct.map((act) => (
        <IconButton key={act} icon={ICONS[act] ?? 'check'} label={t(`act.${act}`)} onPress={() => run(act)} />
      ))}
      {isAway || narrow ? null : <IconButton icon="spam" label={t('act.spam')} onPress={() => run('spam')} />}
      <IconButton icon="eye" label={unread ? t('act.read') : t('act.unread')} onPress={() => run(unread ? 'read' : 'unread')} />
      {isAway || narrow || place === 'snoozed' ? null : <SnoozeMenu run={run} ask={ask} />}
      {narrow ? null : <IconButton icon="folder" label={t('act.move')} pressed={asked === 'move'} onPress={() => ask(asked === 'move' ? '' : 'move')} />}
      {narrow ? null : <IconButton icon="tag" label={t('act.label')} pressed={asked === 'label'} onPress={() => ask(asked === 'label' ? '' : 'label')} />}
      <Menu label={t('more')} icon="more" items={more} onChoose={(id) => (id === 'snooze' || id === 'move' || id === 'label' ? ask(id) : run(id as Act))} />
    </>
  )
}

export function DeedAsks({ teller, here, ...picking }: Omit<Props, 'unread' | 'muted' | 'stars' | 'narrow'>) {
  const t = useT()
  const { frame, asked, ask, run } = picking
  const close = () => ask('')
  return (
    <>
      <LabelPicker {...picking} />
      <MovePicker {...picking} />
      <SnoozePicker {...picking} />
      {asked === 'moment' ? (
        <MomentDialog
          title={t('act.snooze')}
          done={t('act.snooze')}
          onClose={close}
          onChoose={(at) => {
            close()
            run('snooze', at.toISOString(), soon(t, at.toISOString()))
          }}
        />
      ) : null}
      {asked === 'new' ? (
        <LabelDialog
          labels={frame.labels}
          here={here}
          teller={teller}
          onClose={close}
          onMade={(label) => run('label', label.keyword, label.name)}
        />
      ) : null}
    </>
  )
}
