import { Button, Callout, Form, List, Row, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { canEdit, type CalendarInfo } from '@/engine/model'
import { formatLocalDate } from '@/engine/time'
import type { QuickParse } from '@/nlp/parse'
import { useEnv, useTaskState } from '@/state/env'
import { ruleText } from '@/state/repeatText'
import type { TaskActions } from '@/state/taskActions'
import { momentOf, wishFrom } from '@/state/taskTimes'
import type { TaskSort } from '@/state/taskTree'
import { dueWords } from '@/state/taskWords'

type AddProps = {
  lists: readonly CalendarInfo[]
  home: string
  typed: string
  actions: TaskActions
  parse: (text: string) => QuickParse
  onType: (text: string) => void
}

const LONGEST = 500

export function AddTask({ lists, home, typed, actions, parse, onType }: AddProps) {
  const env = useEnv()
  const { t, fmt, locale, displayZone } = env
  const [picked, setPicked] = useState<string | null>(null)
  const writable = lists.filter(canEdit)
  const list = writable.find((one) => one.id === picked) ?? writable.find((one) => one.id === home) ?? writable[0]
  const wish = typed.trim() ? wishFrom(parse(typed), typed, displayZone) : null
  const [rule] = wish?.rules ?? []
  const day = wish?.due ? formatLocalDate(momentOf(wish.due, displayZone).day) : ''
  const repeats = rule ? ` · ${ruleText(rule, day, { t, fmt, locale })}` : ''
  const hint = wish?.due ? `${t('cal.tasks.adding', { when: dueWords(wish.due, env) })}${repeats}` : t('cal.tasks.hint')
  if (!list) return null
  const add = () => {
    if (!wish) return
    actions.add(list.id, wish)
    onType('')
  }
  return (
    <Form label={t('cal.tasks.add')} onSubmit={add}>
      <Stack gap={2}>
        <TextField autoFocus label={t('cal.tasks.add')} hint={hint.slice(0, LONGEST)} value={typed} maxLength={LONGEST} onChange={onType} />
        {writable.length > 1 ? <Select label={t('cal.tasks.list')} value={list.id} options={writable.map(({ id, name }) => ({ value: id, label: name.slice(0, LONGEST) }))} onChange={setPicked} /> : null}
        {wish === null ? null : <Row align="end"><Button variant="filled" type="submit">{t('cal.sub.add')}</Button></Row>}
      </Stack>
    </Form>
  )
}

export function SortSelect({ sort, onSort }: { sort: TaskSort; onSort: (sort: TaskSort) => void }) {
  const { t } = useEnv()
  return <Select label={t('cal.tasks.sort')} value={sort} options={(['manual', 'date'] as const).map((value) => ({ value, label: t(`cal.tasks.sort.${value}`) }))} onChange={(value) => onSort(value === 'date' ? 'date' : 'manual')} />
}

export function TaskLoading() {
  const { t, tasks: store } = useEnv()
  const { tasks, loading } = useTaskState(store)
  if (loading === 'loading' && tasks.length === 0) return <List loading label={t('cal.loading')} />
  if (loading !== 'failed') return null
  return (
    <Callout tone="danger" title={t('cal.tasks.failed')}>
      <Button onPress={() => void store.load()}>{t('cal.load.retry')}</Button>
    </Callout>
  )
}
