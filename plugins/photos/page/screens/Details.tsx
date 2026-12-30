import { Button, FileActions, FileLink, Property, Properties, SidePanel, Stack, Text, useFormat, useLocale, useT, useVisit } from '@a-cloud/ui'
import { get } from '../generated.ts'
import type { Picture } from '../picture.ts'

const lasting = (seconds: number): string => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`

export function Details({ picture, onClose }: { picture: Picture; onClose: () => void }) {
  const t = useT()
  const locale = useLocale()
  const visit = useVisit()
  const { size } = useFormat()
  const taken = new Intl.DateTimeFormat(locale, { dateStyle: 'full', timeStyle: 'short', timeZone: 'UTC' }).format(new Date(Number(picture.taken) * 1000))
  const degrees = (value: number) => new Intl.NumberFormat(locale, { maximumFractionDigits: 5 }).format(value)
  const place = picture.latitude != null && picture.longitude != null ? `${degrees(picture.latitude)}; ${degrees(picture.longitude)}` : ''
  const rows = [
    ['taken', taken],
    ['name', picture.name],
    ['size', size(Number(picture.size))],
    ['measure', picture.width > 0 ? `${picture.width} × ${picture.height}` : ''],
    ['length', picture.seconds > 0 ? lasting(picture.seconds) : ''],
    ['camera', picture.camera],
    ['lens', picture.lens],
    ['exposure', picture.exposure],
    ['place', locale.startsWith('de') ? picture.place_de : picture.place],
    ['coordinates', place],
  ] as const
  return (
    <SidePanel label={t('details')} onClose={onClose}>
      <Stack gap={3}>
        <Properties>
          {rows.map(([key, value]) => (value ? <Property key={key} label={t(`details.${key}`)}>{value}</Property> : null))}
        </Properties>
        {picture.mapped ? <Button onPress={() => void visit('get', get('/map'), { photo: Number(picture.id) })}>{t('details.map')}</Button> : null}
        {picture.readable ? null : <Text tone="muted">{t('details.odd')}</Text>}
        <Text tone="muted">{t('files.hint')}</Text>
        <FileLink node={Number(picture.file)} name={picture.name} label={t('files.show')} />
        <FileActions node={picture.file} actions={['share', 'versions', 'rename']} />
      </Stack>
    </SidePanel>
  )
}
