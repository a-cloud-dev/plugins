import { Form, IconButton, Menu, MomentPicker, Row, Stack, TextField, useState } from '@a-cloud/ui'
import { dayNumberOf, formatLocalDate, MS_DAY, MS_MINUTE, zoneTable } from '@/engine/time'
import type { QuickParse } from '@/nlp/parse'
import { useEnv } from '@/state/env'
import { ruleText } from '@/state/repeatText'
import type { TaskActions } from '@/state/taskActions'
import { dueOn, momentOf, wishFrom } from '@/state/taskTimes'
import { dueWords } from '@/state/taskWords'

export type AddProps = {
  typed: string
  actions: TaskActions
  parse: (text: string) => QuickParse
  onType: (text: string) => void
}

const LONGEST = 500
const AHEAD = { today: 0, tomorrow: 1, nextWeek: 7 } as const

type Picked = { day: string; minutes: number | null }

function useSigns() {
  const { t, now, displayZone } = useEnv()
  const [picked, setPicked] = useState<Picked | null>(null)
  const zone = zoneTable(displayZone)
  const today = dayNumberOf(zone.instantToLocal(now))
  const days = (['today', 'tomorrow', 'nextWeek'] as const).map((id) => ({ id, label: t(`cal.tasks.${id}`) }))
  const pickDay = (id: string) => {
    const ahead = id === 'today' ? AHEAD.today : id === 'tomorrow' ? AHEAD.tomorrow : id === 'nextWeek' ? AHEAD.nextWeek : null
    setPicked(ahead === null ? null : { day: formatLocalDate(today + ahead), minutes: null })
  }
  const pickMoment = (iso: string) => {
    const local = zone.instantToLocal(Date.parse(iso))
    setPicked({ day: formatLocalDate(dayNumberOf(local)), minutes: Math.floor((((local % MS_DAY) + MS_DAY) % MS_DAY) / MS_MINUTE) })
  }
  const items = [...days, ...(picked ? [{ id: 'none', label: t('cal.tasks.noDay') }] : [])]
  return { picked, items, pickDay, pickMoment, clear: () => setPicked(null) }
}

export function AddLine({ list, onClose, typed, actions, parse, onType }: AddProps & { list: string; onClose: () => void }) {
  const env = useEnv()
  const { t, fmt, locale, displayZone } = env
  const [isStarred, setStarred] = useState(false)
  const signs = useSigns()
  const words = typed.trim() ? wishFrom(parse(typed), typed, displayZone) : null
  const due = signs.picked ? dueOn(signs.picked.day, signs.picked.minutes, displayZone) : (words?.due ?? null)
  const wish = words ? { ...words, ...(due ? { due } : {}), ...(isStarred ? { isStarred } : {}) } : null
  const [rule] = wish?.rules ?? []
  const day = due ? formatLocalDate(momentOf(due, displayZone).day) : ''
  const repeats = rule ? ` · ${ruleText(rule, day, { t, fmt, locale })}` : ''
  const hint = due ? `${t('cal.tasks.adding', { when: dueWords(due, env) })}${repeats}` : t('cal.tasks.hint')
  const add = () => {
    if (!wish) return
    actions.add(list, wish)
    onType('')
    setStarred(false)
    signs.clear()
  }
  return (
    <Form label={t('cal.tasks.add')} onSubmit={add}>
      <Stack gap={1}>
        <TextField autoFocus label={t('cal.tasks.add')} hint={hint.slice(0, LONGEST)} value={typed} maxLength={LONGEST} onChange={onType} />
        <Row gap={1}>
          <Menu icon="calendar" label={t('cal.tasks.day')} items={signs.items} onChoose={signs.pickDay} />
          <MomentPicker icon="clock" label={t('cal.tasks.time')} clock={env.prefs.clock} onChoose={signs.pickMoment} />
          <IconButton icon="star" label={t(isStarred ? 'cal.tasks.unstar' : 'cal.tasks.star')} pressed={isStarred} onPress={() => setStarred(!isStarred)} />
          <IconButton icon="close" label={t('cal.tasks.closeLine')} onPress={onClose} />
        </Row>
      </Stack>
    </Form>
  )
}
