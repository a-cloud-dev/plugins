import type { SurfaceEntry } from '@a-cloud/ui/surface'
import { useEffect, useRef } from 'react'
import { useLink, useMenu } from './context.ts'
import { Face } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'

type Props = { title: string; filters: { id: string; label: string }[]; chosen: string[]; onFilter: (id: string) => void; make?: { label: string; does: string } }

export function Own() {
  const { t, tell, rail } = useLink()
  const menu = useMenu()
  const { name, presence, words, due } = rail.own
  const state = words || t(`presence.${presence}`)
  const items: SurfaceEntry[] = [
    { id: 'status', label: t('status.set'), icon: 'user' },
    { id: 'later', label: due > 0 ? `${t('nav.later')} (${due})` : t('nav.later'), icon: 'bookmark' },
    { id: 'shelf', label: t('shelf.new'), icon: 'folder', separator: true },
    ...(matchMedia('(pointer: coarse)').matches ? [] : [{ id: 'shortcuts', label: t('keys.title'), icon: 'settings' } as const]),
  ]
  return (
    <button type="button" className="own" title={state} aria-haspopup="menu" onClick={(event) => void menu(name, items, event.currentTarget, (id) => (id === 'later' ? tell('go', '/later') : tell('key', id)))}><Face name={name} small /><span className={`presence ${presence}`} /><span className="spoken">{`${name}: ${state}`}</span></button>
  )
}

export function ListHead({ title, filters, chosen, onFilter, make }: Props) {
  const { t, tell, beside } = useLink()
  const menu = useMenu()
  const latest = useRef(onFilter)
  latest.current = onFilter
  useEffect(() => {
    const only = () => latest.current('unread')
    addEventListener('only-unread', only)
    return () => removeEventListener('only-unread', only)
  }, [])
  const shown = filters.filter((one) => chosen.includes(one.id))
  return (
    <>
      <header className="list-head">
        <Own />
        {beside !== null ? <i /> : <h1>{title}</h1>}
        <Tool icon="filter" label={t('list.filter')} pressed={chosen.length > 0} opens onPress={(event) => void menu(t('list.filter'), filters.map((one) => ({ ...one, checked: chosen.includes(one.id) })), event.currentTarget, onFilter)} />
        {make ? <span className={make.does === 'message' ? 'wide' : undefined}><Tool icon={make.does === 'message' ? 'edit' : 'plus'} label={make.label} onPress={() => tell('key', make.does)} /></span> : null}
      </header>
      {shown.length === 0 ? null : <div className="filters">{shown.map((one) => <button key={one.id} type="button" className="chip" aria-label={`${t('list.unfilter')}: ${one.label}`} onClick={() => onFilter(one.id)}>{one.label} <Icon name="close" /></button>)}</div>}
    </>
  )
}
