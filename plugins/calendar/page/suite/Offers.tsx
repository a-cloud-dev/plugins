import { Button, Callout, Dialog, List, ListItem, Row, SearchField, Stack, Text, useEffect, useState } from '@a-cloud/ui'
import type { CalendarOffer } from '@/host/api'
import { offersApi, offersWith } from '@/app/data/offers'
import { useEnv } from '@/app/state/env'
import type { FormProps } from './CalendarForms.tsx'

const SEARCHED_FROM = 8
const MOST_SHOWN = 100

type Offered = CalendarOffer[] | 'loading' | 'failed'

export function Offers({ reload, tell, onClose }: FormProps & { tell: (message: string) => void }) {
  const { t } = useEnv()
  const [offers, setOffers] = useState<Offered>('loading')
  const [words, setWords] = useState('')
  const load = () => {
    setOffers('loading')
    offersApi.all().then(setOffers, () => setOffers('failed'))
  }
  useEffect(load, [])
  const mark = (id: string, isListed: boolean) => setOffers((known) => (typeof known === 'string' ? known : known.map((offer) => (offer.id === id ? { ...offer, isListed } : offer))))
  const take = (id: string, isListed: boolean) => {
    mark(id, isListed)
    const refused = () => {
      mark(id, !isListed)
      tell(t('cal.toast.failed'))
    }
    offersApi.list(id, isListed).then(reload).catch(refused)
  }
  const known = typeof offers === 'string' ? [] : offers
  const found = offersWith(known, words).slice(0, MOST_SHOWN)
  return (
    <Dialog open title={t('cal.offers')} description={t('cal.offers.hint')} onClose={onClose}>
      <Stack gap={3}>
        {known.length < SEARCHED_FROM ? null : <SearchField autoFocus wide label={t('cal.offers.search')} value={words} onChange={setWords} />}
        {offers === 'loading' ? <Text tone="muted">{t('cal.loading')}</Text> : null}
        {offers === 'failed' ? (
          <Callout tone="danger" title={t('cal.toast.failed')}>
            <Button onPress={load}>{t('cal.load.retry')}</Button>
          </Callout>
        ) : null}
        {typeof offers !== 'string' && found.length === 0 ? <Text tone="muted">{t(known.length === 0 ? 'cal.offers.none' : 'cal.share.noMatches')}</Text> : null}
        {found.length > 0 ? (
          <List label={t('cal.offers')}>
            {found.map(({ id, name, owner, isListed }) => <ListItem key={id} title={name.slice(0, 500)} description={owner.slice(0, 500)} checked={isListed} onCheck={(isOn) => take(id, isOn)} />)}
          </List>
        ) : null}
        <Row align="end">
          <Button variant="filled" onPress={onClose}>{t('cal.share.done')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
