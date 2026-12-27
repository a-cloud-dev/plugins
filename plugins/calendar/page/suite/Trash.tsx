import { Button, Callout, Empty, List, ListItem, Row, Section, SidePanel, Stack, Text, Dialog, useEffect, useState } from '@a-cloud/ui'
import { trashApi } from '@/data/trash'
import { nearest } from '@/engine/nearest'
import { dayNumberOf, zoneTable } from '@/engine/time'
import { useEnv, type CalendarEnv } from '@/state/env'
import { dueWords } from '@/state/taskWords'
import type { Thrown } from '@/host/api'
import { saidOf } from '@/views/said'

type Listed = { thrown: Thrown[]; next: number | null }
type State = Listed | 'loading' | 'failed'
type Aim = Thrown | 'all'
type Props = { tell: (message: string) => void; onClose: () => void }

const NOTHING: Listed = { thrown: [], next: null }
const LONGEST = 500

const dayOf = ({ at }: Thrown, zone: string) => dayNumberOf(zoneTable(zone).instantToLocal(Date.parse(at)))

const titleOf = ({ event, task }: Thrown, { t }: CalendarEnv) => ((event ?? task)?.title || t('cal.noTitle')).slice(0, 300)

function aboutOf({ at, event, task }: Thrown, env: CalendarEnv): string {
  const { t, fmt, displayZone, myAddresses } = env
  const thrownAt = Date.parse(at)
  const stood = event ? nearest(event, thrownAt, { displayZone, myAddresses }) : null
  const when = stood === null ? '' : stood.allDay ? fmt.dayMedium(stood.startDay) : `${fmt.dayMedium(stood.startDay)}, ${fmt.time(stood.startMs)}`
  const parts = task ? [t('cal.tasks.name'), task.due ? dueWords(task.due, env) : ''] : [when]
  return parts.filter(Boolean).join(' · ').slice(0, LONGEST)
}

function useTrash(tell: Props['tell']) {
  const env = useEnv()
  const { t, store, tasks } = env
  const [state, setState] = useState<State>('loading')
  const without = (gone: Aim) => setState((known) => (typeof known === 'string' ? known : gone === 'all' ? NOTHING : { ...known, thrown: known.thrown.filter(({ id }) => id !== gone.id) }))
  const load = () => {
    setState('loading')
    trashApi.page(null).then(setState, () => setState('failed'))
  }
  const more = ({ thrown, next }: Listed) => trashApi.page(next).then((page) => setState({ thrown: [...thrown, ...page.thrown], next: page.next }), () => tell(t('cal.load.failed')))
  const restore = (one: Thrown) => {
    without(one)
    const { event } = one
    if (event) return store.commit('restored', [{ id: event.id, before: null, after: event }], { kind: 'restore', event, from: one.id }, saidOf('restored', event.title, env))
    const refused = () => {
      tell(t('cal.toast.failed'))
      load()
    }
    trashApi.restore(one.id).then(() => tasks.load()).then(() => tell(t('cal.tasks.restored')), refused)
  }
  const drop = (aim: Aim) => void trashApi.drop(aim === 'all' ? null : aim.id).then(() => without(aim), () => tell(t('cal.toast.failed')))
  useEffect(load, [])
  return { state, load, more, restore, drop }
}

export function Trash({ tell, onClose }: Props) {
  const env = useEnv()
  const { t } = env
  const { state, load, more, restore, drop } = useTrash(tell)
  const [aim, setAim] = useState<Aim | null>(null)
  const listed = typeof state === 'string' ? NOTHING : state
  const days = [...new Set(listed.thrown.map((one) => dayOf(one, env.displayZone)))]
  const isEmpty = typeof state !== 'string' && listed.thrown.length === 0
  const dropAimed = () => {
    if (aim) drop(aim)
    setAim(null)
  }
  return (
    <SidePanel label={t('cal.trash')} onClose={onClose}>
      <Stack gap={3}>
        {isEmpty ? <Empty icon="trash" title={t('cal.trash.none')} body={t('cal.trash.hint')} /> : <Text tone="muted" size="small">{t('cal.trash.hint')}</Text>}
        {state === 'loading' ? <List loading label={t('cal.loading')} /> : null}
        {state === 'failed' ? (
          <Callout tone="danger" title={t('cal.load.failed')}>
            <Button onPress={load}>{t('cal.load.retry')}</Button>
          </Callout>
        ) : null}
        {days.map((day) => (
          <Section key={day} title={t('cal.trash.at', { when: env.fmt.dayMonth(day) })}>
            <List label={t('cal.trash.at', { when: env.fmt.dayMonth(day) })}>
              {listed.thrown.filter((one) => dayOf(one, env.displayZone) === day).map((one) => (
                <ListItem
                  key={one.id}
                  title={titleOf(one, env)}
                  description={aboutOf(one, env)}
                  actions={[{ id: 'restore', icon: 'restore', text: t('cal.trash.back'), label: t('cal.trash.restore', { title: titleOf(one, env) }) }, { id: 'drop', icon: 'trash', danger: true, label: t('cal.trash.drop', { title: titleOf(one, env) }) }]}
                  onAction={(id) => (id === 'restore' ? restore(one) : setAim(one))}
                />
              ))}
            </List>
          </Section>
        ))}
        <Row gap={2} align="between">
          {listed.next === null ? null : <Button onPress={() => void more(listed)}>{t('cal.trash.more')}</Button>}
          {listed.thrown.length > 0 ? <Button onPress={() => setAim('all')}>{t('cal.trash.empty')}</Button> : null}
        </Row>
      </Stack>
      <Dialog open={aim !== null} title={aim === null || aim === 'all' ? t('cal.trash.empty') : t('cal.trash.drop', { title: titleOf(aim, env) })} description={t('cal.trash.sure')} onClose={() => setAim(null)}>
        <Row align="end" gap={2}>
          <Button onPress={() => setAim(null)}>{t('cal.cancel')}</Button>
          <Button variant="danger" onPress={dropAimed}>{t('cal.delete')}</Button>
        </Row>
      </Dialog>
    </SidePanel>
  )
}
