import { NavAction, NavItem, NavSection, Page, Toast, useT, useVisit, type Act } from '@a-cloud/ui'
import type { Shown } from './node.ts'
import { post } from '../generated.ts'

export type Offer = { words: string; take: () => void } | null
type Choices = { items: NonNullable<Parameters<typeof NavAction>[0]['items']>; onChoose: (id: string) => void }
export type Main = { label: string } & (Choices | { onPress: () => void })
type Place = 'forms' | 'fill' | 'brands' | 'bin' | 'form'
type Props = { title: string; at: Place; act: Act; search?: string; titled?: boolean; unsaved?: boolean; offer?: Offer; main?: Main; children?: Shown }

const STARTERS = ['blank', 'feedback', 'registration', 'order', 'request', 'quiz'] as const

export function useStart(act: Act): (starter: string) => void {
  return (starter) => void act.run('post', post('/forms'), { starter })
}

export const useStarters = () => {
  const t = useT()
  return STARTERS.map((id) => ({ id, label: t(`starter.${id}`), icon: id === 'blank' ? ('plus' as const) : ('note' as const) }))
}

export function Frame({ title, at, act, search, titled = false, unsaved, offer = null, main, children }: Props) {
  const t = useT()
  const visit = useVisit()
  const start = useStart(act)
  const starters = useStarters()
  const finder = search === undefined ? {} : { search: { placeholder: t('home.search'), value: search }, onSearch: (q: string) => void visit('get', '/', q === '' ? {} : { q }) }
  return (
    <Page title={title} width="readable" heading={titled ? 'content' : undefined} unsaved={unsaved} {...finder}>
      <NavAction icon="plus" {...(main ?? { label: t('form.new'), items: starters, onChoose: start })} />
      <NavSection>
        <NavItem label={t('nav.forms')} icon="checklist" to="/" active={at === 'forms'} />
        <NavItem label={t('nav.me')} icon="inbox" to="/for-me" active={at === 'fill'} />
        <NavItem label={t('nav.brands')} icon="picture" to="/brands" active={at === 'brands'} />
        <NavItem label={t('nav.bin')} icon="trash" to="/?part=bin" active={at === 'bin'} />
      </NavSection>
      {children}
      {offer === null ? null : <Toast message={offer.words} action={t('undo')} onAction={offer.take} />}
      {act.message === '' || offer !== null ? null : <Toast message={act.message} />}
    </Page>
  )
}
