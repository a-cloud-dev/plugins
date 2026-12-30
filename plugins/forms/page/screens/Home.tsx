import { AppHeader, Button, Dialog, Empty, List, ListItem, Section, useAct, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import { post, remove } from '../generated.ts'
import { Frame, useStart, useStarters, type Offer } from '../shared/Frame.tsx'
import { START_SIGNS } from '../shared/designs.ts'
import type { State } from '../shared/types.ts'

type FormRow = { id: number; title: string; state: State; edited_at: string; mine: boolean }
export type HomeData = { part: string; q: string; from: number; total: number; forms: FormRow[] }

const SIGNALS: Record<State, 'gray' | 'green' | 'amber'> = { draft: 'gray', open: 'green', closed: 'amber' }

export function Home({ part, q, from, total, forms }: HomeData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const start = useStart(act)
  const starters = useStarters()
  const { when, fill } = useFormat()
  const [offer, setOffer] = useState<Offer>(null)
  const [erasing, setErasing] = useState<FormRow | null>(null)
  const isBin = part === 'bin'
  const title = t(isBin ? 'nav.bin' : 'nav.forms')
  const nameOf = (form: FormRow) => form.title || t('form.untitled')
  const bringBack = async ({ id }: FormRow) => {
    setOffer(null)
    await act.run('post', post(`/forms/${id}/back`), undefined, { done: t('form.back') })
  }
  const putAway = async (form: FormRow) => {
    if (await act.run('delete', remove(`/forms/${form.id}`))) setOffer({ words: t('form.away'), take: () => void bringBack(form) })
  }
  const erase = async () => {
    if (erasing && (await act.run('delete', remove(`/bin/${erasing.id}`), undefined, { done: t('form.erased') }))) setErasing(null)
  }
  const doing: Record<string, (form: FormRow) => void> = {
    copy: ({ id }) => void act.run('post', post(`/forms/${id}/copy`)),
    delete: (form) => void putAway(form),
    back: (form) => void bringBack(form),
    erase: setErasing,
  }
  const actionsOf = (form: FormRow) =>
    isBin
      ? [{ id: 'back', icon: 'restore' as const, label: t('form.bring') }, { id: 'erase', icon: 'trash' as const, label: t('form.erase'), danger: true }]
      : [{ id: 'copy', icon: 'copy' as const, label: t('copy') }, ...(form.mine ? [{ id: 'delete', icon: 'trash' as const, label: t('delete'), danger: true }] : [])]
  const count = forms.length
  const page = total > count ? { from: from + 1, to: from + count, total } : undefined
  const turn = (way: 'previous' | 'next') => void visit('get', '/', { ...(q && { q }), ...(part && { part }), from: Math.max(0, way === 'next' ? from + count : from - 50) })
  return (
    <Frame title={title} at={isBin ? 'bin' : 'forms'} act={act} search={q} offer={offer}>
      <AppHeader title={title} />
      {isBin || q !== '' || from > 0 ? null : (
        <Section title={t('home.start')}>
          <List label={t('home.start')} tiles="row">
            {starters.map(({ id, label }) => <ListItem key={id} title={label} leading={[{ kind: 'sign', ...START_SIGNS[id] }]} onPress={() => start(id)} />)}
          </List>
        </Section>
      )}
      {count === 0 && !isBin && q === '' ? (
        <Empty icon="checklist" title={t('home.empty')} body={t('home.empty.body')}>
          <Button variant="filled" onPress={() => start('blank')}>{t('form.new')}</Button>
        </Empty>
      ) : (
        <List label={title} empty={t(isBin ? 'bin.empty' : 'home.nothing')} page={page} onPage={turn}>
          {forms.map((form) => (
            <ListItem
              key={form.id}
              title={nameOf(form)}
              description={when(form.edited_at)}
              to={isBin ? undefined : `/forms/${form.id}`}
              trailing={isBin ? [] : [{ kind: 'chip', label: t(`state.${form.state}`), signal: SIGNALS[form.state] }]}
              actions={actionsOf(form)}
              onAction={(action) => doing[action]?.(form)}
            />
          ))}
        </List>
      )}
      <Dialog title={fill('form.erase.ask', { title: erasing ? nameOf(erasing) : '' })} description={t('form.erase.body')} open={erasing !== null} confirm={{ label: t('form.erase'), danger: true, disabled: act.busy }} onConfirm={() => void erase()} onClose={() => setErasing(null)} />
    </Frame>
  )
}
