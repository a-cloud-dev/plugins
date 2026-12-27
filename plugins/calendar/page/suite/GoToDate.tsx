import { Button, DateField, Dialog, Form, Row, useState } from '@a-cloud/ui'
import { dayOfIso, formatLocalDate } from '@/app/engine/time'
import { useEnv } from '@/app/state/env'

export function GoToDate({ day, onGo, onClose }: { day: number; onGo: (day: number) => void; onClose: () => void }) {
  const { t } = useEnv()
  const [date, setDate] = useState(formatLocalDate(day))
  const go = () => {
    if (date === '') return
    onGo(dayOfIso(date))
    onClose()
  }
  return (
    <Dialog open title={t('cal.goto')} onClose={onClose}>
      <Form label={t('cal.goto')} onSubmit={go}>
        <DateField label={t('cal.goto.date')} value={date} onChange={setDate} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={date === ''}>{t('cal.goto.go')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
