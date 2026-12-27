import { IconButton, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { minutesText, parseMinutes, useText } from './model.ts'

type Day = { date: string; label: string; minutes: number }

const LONGEST = 1440

type DayLineProps = { title: string; days: Day[]; today: string; onLog: (date: string, minutes: number) => Promise<boolean>; onClose: () => void }

function DayField({ day, isFirst, onLog }: { day: Day; isFirst: boolean; onLog: DayLineProps['onLog'] }) {
  const t = useText()
  const [text, setText] = useState('')
  const [isWrong, setWrong] = useState(false)
  const commit = async (typed: string) => {
    if (typed.trim() === '') return setWrong(false)
    const minutes = parseMinutes(typed)
    const fits = Boolean(minutes) && Number(minutes) <= LONGEST
    setWrong(!fits)
    if (minutes && fits && (await onLog(day.date, minutes))) setText('')
  }
  return <TextField label={day.minutes === 0 ? day.label : `${day.label} · ${minutesText(day.minutes)}`} autoFocus={isFirst} value={text} error={isWrong ? t('prj.time.wrong') : undefined} onChange={setText} onCommit={(typed) => void commit(typed)} />
}

export function DayLine({ title, days, today, onLog, onClose }: DayLineProps) {
  const t = useText()
  const first = Math.max(0, days.findIndex((day) => day.date === today))
  return (
    <Stack gap={1}>
      <Row gap={2} align="between">
        <Text>{title}</Text>
        <IconButton icon="close" label={t('prj.quick.close')} onPress={onClose} />
      </Row>
      <Stack gap={2} columns={3}>
        {days.map((day, at) => <DayField key={day.date} day={day} isFirst={at === first} onLog={onLog} />)}
      </Stack>
    </Stack>
  )
}
