import { useEffect, useState } from 'react'
import type { CalendarOffer } from '@/host/api'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { Checkbox, TextField } from '@/ui/Fields'
import { notifyError } from '@/ui/hooks/snackbar'
import { calendarsApi } from '../data/calendars'
import { offersApi, offersWith } from '../data/offers'
import { useEnv } from '../state/env'

const SEARCHED_FROM = 8

type Offers = CalendarOffer[] | 'loading' | 'failed'

export function OfferedCalendars({ onClose }: { onClose: () => void }) {
  const { t, store, reload } = useEnv()
  const [offers, setOffers] = useState<Offers>('loading')
  const [words, setWords] = useState('')
  const load = () => {
    setOffers('loading')
    offersApi.all().then(setOffers, () => setOffers('failed'))
  }
  useEffect(load, [])
  const mark = (id: string, isListed: boolean) => setOffers((known) => (typeof known === 'string' ? known : known.map((offer) => (offer.id === id ? { ...offer, isListed } : offer))))
  const take = (id: string, isListed: boolean) => {
    mark(id, isListed)
    offersApi
      .list(id, isListed)
      .then(() => calendarsApi.list())
      .then((calendars) => {
        store.setCalendars(calendars)
        reload()
      })
      .catch(() => {
        mark(id, !isListed)
        notifyError(t('cal.toast.failed'))
      })
  }
  const known = typeof offers === 'string' ? [] : offers
  const found = offersWith(known, words)
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('cal.offers')} description={t('cal.offers.hint')} width={420} actions={<Button variant="filled" onClick={onClose}>{t('cal.share.done')}</Button>}>
      <div className="grid gap-3 pt-1">
        {known.length < SEARCHED_FROM ? null : <TextField label={t('cal.offers.search')} value={words} onChange={(event) => setWords(event.target.value)} autoFocus />}
        {offers === 'loading' ? <p role="status" className="text-sm text-muted-foreground">{t('cal.loading')}</p> : null}
        {offers === 'failed' ? (
          <div role="alert" className="flex items-center justify-between gap-2 text-sm">
            {t('cal.toast.failed')}
            <Button onClick={load}>{t('cal.load.retry')}</Button>
          </div>
        ) : null}
        {typeof offers !== 'string' && found.length === 0 ? <p className="text-sm text-muted-foreground">{t(known.length === 0 ? 'cal.offers.none' : 'cal.share.noMatches')}</p> : null}
        <ul className="grid max-h-80 gap-1 overflow-y-auto">
          {found.map((offer) => (
            <li key={offer.id}>
              <Checkbox className="w-full" label={`${offer.name} (${offer.owner})`} checked={offer.isListed} onChange={(event) => take(offer.id, event.target.checked)} />
            </li>
          ))}
        </ul>
      </div>
    </Dialog>
  )
}
