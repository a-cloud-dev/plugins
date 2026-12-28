import { Button, Dialog, IconButton, List, ListItem, Row, Section, Stack, Text, useState, useT } from '@a-cloud/ui'
import { post, type Frame, type Talk } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { calledOf } from '../shared/rooms.ts'

type Props = { data: Talk; frame: Frame; act: Act; onNewKey: () => void }
type Station = { device: string; label: string; since: string; seen_at: string }
type Listed = { devices: Station[] }

const SAID = ['lock.only', 'lock.server', 'lock.page', 'lock.calls', 'lock.absent']

export function Lock({ data, frame, act, onNewKey }: Props) {
  const t = useT()
  const [devices, setDevices] = useState<Station[] | null>(null)
  const look = async () => {
    const { ok, value, reason } = await act.ask<Listed>(post('/sealed/devices'))
    if (!ok) act.say(reason)
    setDevices(value?.devices ?? [])
  }
  const end = async (device: string) => {
    if (await act.run(post('/sealed/devices/end'), { device }, t('lock.removed'))) await look()
  }
  const close = () => setDevices(null)
  const name = calledOf(data.room, frame.name, t)
  return (
    <>
      <IconButton icon="lock" label={t('lock.label')} onPress={() => void look()} />
      <Dialog title={t('lock.title')} open={devices !== null} onClose={close}>
        <Stack gap={3}>
          {SAID.map((key) => <Text key={key}>{t(key).replace('{name}', name)}</Text>)}
          <Section title={t('lock.devices')}>
            <List label={t('lock.devices')}>
              {(devices ?? []).map((one) => <ListItem key={one.device} title={one.label || one.device} description={t('lock.used').replace('{when}', whenOf(one.seen_at, t('locale')))} actions={[{ id: 'end', icon: 'trash', label: t('lock.remove'), danger: true }]} onAction={() => void end(one.device)} />)}
            </List>
          </Section>
          <Row align="end" gap={2}>
            <Button onPress={() => { close(); onNewKey() }}>{t('lock.newKey')}</Button>
            <Button variant="filled" onPress={close}>{t('done')}</Button>
          </Row>
        </Stack>
      </Dialog>
    </>
  )
}
