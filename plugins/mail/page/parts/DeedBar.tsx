import { IconButton, Menu, Popover, Button, Checkbox, Form, SearchField, Stack, useState, useT, type IconName } from '@a-cloud/ui'
import { snoozes } from '../shared/moments.ts'
import { soon } from '../shared/format.ts'
import type { Act, Frame, LabelRow } from '../shared/types.ts'
import { actsFor } from '../state/deeds.ts'
import { LabelDialog } from './LabelDialog.tsx'
import { MomentDialog } from './MomentDialog.tsx'
import type { Teller } from '../shared/act.ts'

export type Asked = '' | 'label' | 'move' | 'snooze' | 'moment' | 'new'
export type Run = (act: Act, value?: string, name?: string) => void
type Props = { frame: Frame; place: string; labels: string[]; unread: boolean; muted: boolean; asked: Asked; ask: (asked: Asked) => void; run: Run; teller: Teller; here: string }
type MenuItems = Parameters<typeof Menu>[0]['items']

const ICONS: Partial<Record<Act, IconName>> = { archive: 'package', trash: 'trash', delete: 'trash', inbox: 'inbox', unsnooze: 'inbox' }

function LabelPicker({ frame, labels, run, onNew, onClose }: Pick<Props, 'frame' | 'labels' | 'run'> & { onNew: () => void; onClose: () => void }) {
  const t = useT()
  const [text, setText] = useState('')
  const [given, setGiven] = useState(labels)
  const found = frame.labels.filter((label) => label.name.toLowerCase().includes(text.trim().toLowerCase()))
  const flip = (label: LabelRow) => {
    const has = given.includes(label.keyword)
    setGiven(has ? given.filter((one) => one !== label.keyword) : [...given, label.keyword])
    run(has ? 'unlabel' : 'label', label.keyword, label.name)
  }
  return (
    <Popover label={t('act.label')} onClose={onClose}>
      <Stack gap={2}>
        <Form onSubmit={() => (found[0] ? flip(found[0]) : onNew())}>
          <SearchField label={t('label.find')} value={text} autoFocus onChange={setText} onSubmit={() => (found[0] ? flip(found[0]) : onNew())} />
        </Form>
        {found.slice(0, 12).map((label) => (
          <Checkbox key={label.keyword} label={label.name} checked={given.includes(label.keyword)} onChange={() => flip(label)} />
        ))}
        <Button variant="text" onPress={onNew}>{t('label.new')}</Button>
      </Stack>
    </Popover>
  )
}

function MovePicker({ frame, place, run, onClose }: Pick<Props, 'frame' | 'place' | 'run'> & { onClose: () => void }) {
  const t = useT()
  const folders = frame.folders.filter((folder) => folder.kind === 'folder' && place !== `folder:${folder.id}`)
  const go = (act: Act, value = '', name = '') => {
    onClose()
    run(act, value, name)
  }
  return (
    <Popover label={t('act.move')} onClose={onClose}>
      <Stack gap={1}>
        {place === 'inbox' ? null : <Button variant="text" stretch onPress={() => go('inbox')}>{t('place.inbox')}</Button>}
        {folders.map((folder) => (
          <Button key={folder.id} variant="text" stretch onPress={() => go('move', folder.id, folder.name)}>{folder.name}</Button>
        ))}
        {place === 'spam' ? null : <Button variant="text" stretch onPress={() => go('spam')}>{t('place.spam')}</Button>}
        {place === 'trash' ? null : <Button variant="text" stretch onPress={() => go('trash')}>{t('place.trash')}</Button>}
      </Stack>
    </Popover>
  )
}

function SnoozeMenu({ run, ask }: Pick<Props, 'run' | 'ask'>) {
  const t = useT()
  const moments = snoozes(t)
  const items: MenuItems = [...moments.map(({ id, label, at }) => ({ id, label: `${label} · ${soon(t, at.toISOString())}` })), { id: 'other', label: t('when.other'), separator: true }]
  const choose = (id: string) => {
    const found = moments.find((one) => one.id === id)
    if (found) run('snooze', found.at.toISOString(), soon(t, found.at.toISOString()))
    else ask('moment')
  }
  return <Menu label={t('act.snooze')} icon="clock" items={items} onChoose={choose} />
}

function SnoozePicker({ run, ask, onClose }: Pick<Props, 'run' | 'ask'> & { onClose: () => void }) {
  const t = useT()
  return (
    <Popover label={t('act.snooze')} onClose={onClose}>
      <Stack gap={1}>
        {snoozes(t).map(({ id, label, at }) => (
          <Button
            key={id}
            variant="text"
            stretch
            onPress={() => {
              onClose()
              run('snooze', at.toISOString(), soon(t, at.toISOString()))
            }}
          >
            {`${label} · ${soon(t, at.toISOString())}`}
          </Button>
        ))}
        <Button variant="text" stretch onPress={() => ask('moment')}>{t('when.other')}</Button>
      </Stack>
    </Popover>
  )
}

export function DeedBar({ frame, place, labels, unread, muted, asked, ask, run, teller, here }: Props) {
  const t = useT()
  const close = () => ask('')
  const direct = actsFor(place).filter((act) => act !== 'read' && act !== 'snooze')
  const isAway = place === 'spam' || place === 'trash'
  const more: MenuItems = [
    { id: 'star', label: t('act.star'), icon: 'star' },
    { id: 'unstar', label: t('act.unstar'), icon: 'star' },
    { id: muted ? 'unmute' : 'mute', label: t(muted ? 'act.unmute' : 'act.mute'), icon: 'bell' },
  ]
  return (
    <>
      {direct.map((act) => (
        <IconButton key={act} icon={ICONS[act] ?? 'check'} label={t(`act.${act}`)} onPress={() => run(act)} />
      ))}
      {isAway ? null : <IconButton icon="flag" label={t('act.spam')} onPress={() => run('spam')} />}
      <IconButton icon="eye" label={unread ? t('act.read') : t('act.unread')} onPress={() => run(unread ? 'read' : 'unread')} />
      {isAway || place === 'snoozed' ? null : <SnoozeMenu run={run} ask={ask} />}
      <IconButton icon="folder" label={t('act.move')} pressed={asked === 'move'} onPress={() => ask(asked === 'move' ? '' : 'move')} />
      <IconButton icon="tag" label={t('act.label')} pressed={asked === 'label'} onPress={() => ask(asked === 'label' ? '' : 'label')} />
      <Menu label={t('more')} icon="more" items={more} onChoose={(id) => run(id as Act)} />
      {asked === 'label' ? <LabelPicker frame={frame} labels={labels} run={run} onNew={() => ask('new')} onClose={close} /> : null}
      {asked === 'move' ? <MovePicker frame={frame} place={place} run={run} onClose={close} /> : null}
      {asked === 'snooze' ? <SnoozePicker run={run} ask={ask} onClose={close} /> : null}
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
