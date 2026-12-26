import { useEffect, useMemo, useState } from 'react'
import type { FeedRequest, FeedTrouble, Region } from '@/host/api'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { Checkbox, TextField } from '@/ui/Fields'
import { Combobox } from '@/ui/kit'
import { calendarsApi } from '../data/calendars'
import { feedsApi } from '../data/feeds'
import { countries, homeCountry } from '../engine/countries'
import { useEnv } from '../state/env'
import { ColorChoice } from './CalendarManager'
import { onEnter } from './keys'
import { CALENDAR_COLORS, DEFAULT_COLOR, signalFor } from './palette'

const WHOLE = 'all'

type Problem = FeedTrouble | 'failed' | null

function useSubscribe(onClose: () => void) {
  const { store, reload } = useEnv()
  const taken = new Set(store.getState().calendars.map((calendar) => signalFor(calendar.color)))
  const [color, setColor] = useState(() => CALENDAR_COLORS.find((one) => !taken.has(one.signal))?.hex ?? DEFAULT_COLOR)
  const [isBusy, setBusy] = useState(false)
  const [problem, setProblem] = useState<Problem>(null)
  const send = async (wanted: Omit<FeedRequest, 'color'>) => {
    setBusy(true)
    setProblem(null)
    try {
      const { trouble } = await feedsApi.create({ ...wanted, color })
      if (trouble === null) {
        store.setCalendars(await calendarsApi.list())
        reload()
        onClose()
        return
      }
      setProblem(trouble)
    } catch {
      setProblem('failed')
    }
    setBusy(false)
  }
  return { color, setColor, isBusy, problem, send }
}

type FrameProps = { title: string; hint: string; isReady: boolean; form: ReturnType<typeof useSubscribe>; onSend: () => void; onClose: () => void; children: React.ReactNode }

function Frame({ title, hint, isReady, form, onSend, onClose, children }: FrameProps) {
  const { t } = useEnv()
  const send = () => {
    if (isReady && !form.isBusy) onSend()
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={title}
      description={hint}
      width={420}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" disabled={!isReady || form.isBusy} onClick={send}>{t(form.isBusy ? 'cal.sub.reading' : 'cal.sub.add')}</Button>
        </>
      }
    >
      <div className="grid gap-4 pt-1" onKeyDown={onEnter(send)}>
        {children}
        <ColorChoice value={form.color} onChange={form.setColor} />
        {form.problem === null ? null : <p role="alert" className="text-sm text-destructive">{t(form.problem === 'failed' ? 'cal.toast.failed' : `cal.sub.${form.problem}`)}</p>}
      </div>
    </Dialog>
  )
}

export function AddressDialog({ onClose }: { onClose: () => void }) {
  const { t } = useEnv()
  const form = useSubscribe(onClose)
  const [address, setAddress] = useState('')
  const [name, setName] = useState('')
  return (
    <Frame title={t('cal.sub.address')} hint={t('cal.sub.address.hint')} isReady={address.trim().includes('.')} form={form} onSend={() => void form.send({ name, address })} onClose={onClose}>
      <TextField label={t('cal.sub.link')} type="url" value={address} onChange={(event) => setAddress(event.target.value)} autoFocus />
      <TextField label={t('cal.sub.name')} value={name} onChange={(event) => setName(event.target.value)} />
    </Frame>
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

export function HolidaysDialog({ onClose }: { onClose: () => void }) {
  const { t, locale, displayZone } = useEnv()
  const form = useSubscribe(onClose)
  const all = useMemo(() => countries(locale), [locale])
  const [country, setCountry] = useState(() => homeCountry(navigator.languages, displayZone))
  const [region, setRegion] = useState(WHOLE)
  const [hasSchool, setSchool] = useState(false)
  const regions = useRegions(country)
  const options = [{ value: WHOLE, label: t('cal.sub.whole'), text: t('cal.sub.whole') }, ...regions.map(({ code, name }) => ({ value: code, label: name, text: name }))]
  const place = regions.find(({ code }) => code === region)?.name ?? all.find(({ value }) => value === country)?.label ?? ''
  const isRegion = region !== WHOLE
  const pick = (next: string) => {
    setCountry(next)
    setRegion(WHOLE)
    setSchool(false)
  }
  const send = () => void form.send({ name: t('cal.sub.days.name', { place }), country, region: isRegion ? region : '', school: isRegion && hasSchool })
  return (
    <Frame title={t('cal.sub.days')} hint={t('cal.sub.days.hint')} isReady={country !== ''} form={form} onSend={send} onClose={onClose}>
      <Combobox width="100%" label={t('cal.sub.country')} value={country} options={all} onChange={pick} />
      {regions.length === 0 ? null : <Combobox width="100%" label={t('cal.sub.region')} value={region} options={options} onChange={setRegion} />}
      {isRegion ? <Checkbox label={t('cal.sub.school')} checked={hasSchool} onChange={(event) => setSchool(event.target.checked)} /> : null}
    </Frame>
  )
}
