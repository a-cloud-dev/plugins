import { Checkbox, Dialog, Form, Select, TextField, useEffect, useState } from '@a-cloud/ui'
import type { FeedRequest, FeedTrouble, Region } from '@/host/api'
import { feedsApi } from '@/app/data/feeds'
import type { CalendarInfo } from '@/app/engine/model'
import { countries, homeCountry } from '@/app/engine/countries'
import { useEnv } from '@/app/state/env'
import { Buttons, ColourSelect, type FormProps } from './CalendarForms.tsx'
import { freeColour } from './colours.ts'

type Props = FormProps & { calendars: readonly CalendarInfo[] }

const WHOLE = 'all'
const LONGEST_ADDRESS = 2000
const LONGEST_NAME = 200

function useSubscribe({ calendars, reload, onClose }: Props) {
  const { t } = useEnv()
  const [color, setColor] = useState(() => freeColour(calendars))
  const [isBusy, setBusy] = useState(false)
  const [problem, setProblem] = useState<FeedTrouble | 'failed' | null>(null)
  const send = async (wanted: Omit<FeedRequest, 'color'>) => {
    if (isBusy) return
    setBusy(true)
    setProblem(null)
    const trouble = await feedsApi.create({ ...wanted, color }).then((made) => made.trouble, () => 'failed' as const)
    setBusy(false)
    if (trouble !== null) return setProblem(trouble)
    await reload().catch(() => undefined)
    onClose()
  }
  const error = problem === null ? {} : { error: t(problem === 'failed' ? 'cal.toast.failed' : `cal.sub.${problem}`) }
  return { color, setColor, isBusy, error, send, label: t(isBusy ? 'cal.sub.reading' : 'cal.sub.add') }
}

export function ByAddress(props: Props) {
  const { t } = useEnv()
  const form = useSubscribe(props)
  const [address, setAddress] = useState('')
  const [name, setName] = useState('')
  const isReady = address.trim().includes('.') && !form.isBusy
  return (
    <Dialog open title={t('cal.sub.address')} description={t('cal.sub.address.hint')} onClose={props.onClose}>
      <Form label={t('cal.sub.address')} onSubmit={() => (isReady ? void form.send({ name, address: address.trim() }) : undefined)} {...form.error}>
        <TextField autoFocus label={t('cal.sub.link')} value={address} maxLength={LONGEST_ADDRESS} onChange={setAddress} />
        <TextField label={t('cal.sub.name')} value={name} maxLength={LONGEST_NAME} onChange={setName} />
        <ColourSelect value={form.color} onChange={form.setColor} />
        <Buttons label={form.label} isReady={isReady} onClose={props.onClose} />
      </Form>
    </Dialog>
  )
}

function useRegions(country: string): Region[] {
  const [found, setFound] = useState<{ country: string; regions: Region[] }>({ country: '', regions: [] })
  useEffect(() => {
    let isHere = true
    if (country) feedsApi.regions(country).then((regions) => isHere && setFound({ country, regions }), () => undefined)
    return () => {
      isHere = false
    }
  }, [country])
  return found.country === country ? found.regions : []
}

export function Holidays(props: Props) {
  const { t, locale, displayZone } = useEnv()
  const form = useSubscribe(props)
  const [all] = useState(() => countries(locale).map(({ value, label }) => ({ value, label })))
  const [country, setCountry] = useState(() => homeCountry([locale], displayZone))
  const [region, setRegion] = useState(WHOLE)
  const [hasSchool, setSchool] = useState(false)
  const regions = useRegions(country)
  const isRegion = region !== WHOLE
  const place = regions.find(({ code }) => code === region)?.name ?? all.find(({ value }) => value === country)?.label ?? ''
  const isReady = country !== '' && !form.isBusy
  const pick = (next: string) => {
    setCountry(next)
    setRegion(WHOLE)
    setSchool(false)
  }
  const send = () => (isReady ? void form.send({ name: t('cal.sub.days.name', { place }), country, region: isRegion ? region : '', school: isRegion && hasSchool }) : undefined)
  return (
    <Dialog open title={t('cal.sub.days')} description={t('cal.sub.days.hint')} onClose={props.onClose}>
      <Form label={t('cal.sub.days')} onSubmit={send} {...form.error}>
        <Select search label={t('cal.sub.country')} value={country} options={all} onChange={pick} />
        {regions.length === 0 ? null : <Select search label={t('cal.sub.region')} value={region} options={[{ value: WHOLE, label: t('cal.sub.whole') }, ...regions.map(({ code, name }) => ({ value: code, label: name }))]} onChange={setRegion} />}
        {isRegion ? <Checkbox label={t('cal.sub.school')} checked={hasSchool} onChange={setSchool} /> : null}
        <ColourSelect value={form.color} onChange={form.setColor} />
        <Buttons label={form.label} isReady={isReady} onClose={props.onClose} />
      </Form>
    </Dialog>
  )
}
