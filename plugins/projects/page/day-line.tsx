import { IconButton, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { minutesText, parseMinutes, useText } from './model.ts'

type Day = { date: string; label: string; minutes: number }

type DayLineProps = { title: string; days: Day[]; onLog: (date: string, minutes: number) => Promise<boolean>; onClose: () => void }

function DayField({ day, isFirst, onLog }: { day: Day; isFirst: boolean; onLog: DayLineProps['onLog'] }) {
  const t = useText()
  const [text, setText] = useState('')
  const [isWrong, setWrong] = useState(false)
  const commit = async (typed: string) => {
    if (typed.trim() === '') return setWrong(false)
    const minutes = parseMinutes(typed)
    setWrong(!minutes)
    if (minutes && (await onLog(day.date, minutes))) setText('')
  }
  return <TextField label={day.minutes === 0 ? day.label : `${day.label} · ${minutesText(day.minutes)}`} autoFocus={isFirst} value={text} error={isWrong ? t('prj.time.wrong') : undefined} onChange={setText} onCommit={(typed) => void commit(typed)} />
}

export function DayLine({ title, days, onLog, onClose }: DayLineProps) {
  const t = useText()
  return (
    <Stack gap={1}>
      <Row gap={2} align="between">
        <Text>{title}</Text>
        <IconButton icon="close" label={t('prj.quick.close')} onPress={onClose} />
      </Row>
      <Stack gap={2} columns={3}>
        {days.map((day, at) => <DayField key={day.date} day={day} isFirst={at === 0} onLog={onLog} />)}
      </Stack>
    </Stack>
  )
}
