import { useEffect, useRef, useState } from 'react'
import { useLink } from './context.ts'
import { Face } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { Choices, type Choice } from './Popup.tsx'

type Props = { title: string; filters: { id: string; label: string }[]; chosen: string[]; onFilter: (id: string) => void; make?: { label: string; does: string } }

export function Own() {
  const { t, tell, rail } = useLink()
  const [isOpen, setOpen] = useState(false)
  const place = useRef<HTMLDivElement>(null)
  const { name, presence, words, due } = rail.own
  const state = words || t(`presence.${presence}`)
  const items: Choice[] = [
    { id: 'status', label: t('status.set') },
    { id: 'later', label: due > 0 ? `${t('nav.later')} (${due})` : t('nav.later') },
    { id: 'shelf', label: t('shelf.new'), apart: true },
    ...(matchMedia('(pointer: coarse)').matches ? [] : [{ id: 'shortcuts', label: t('keys.title') }]),
  ]
  return (
    <div ref={place}>
      <button type="button" className="own" title={state} aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}><Face name={name} small /><span className={`presence ${presence}`} /><span className="spoken">{`${name}: ${state}`}</span></button>
      {isOpen ? <Choices anchor={place} label={name} items={items} onChoose={(id) => (id === 'later' ? tell('go', '/later') : tell('key', id))} onClose={() => setOpen(false)} /> : null}
    </div>
  )
}

export function ListHead({ title, filters, chosen, onFilter, make }: Props) {
  const { t, tell } = useLink()
  const [isOpen, setOpen] = useState(false)
  const place = useRef<HTMLDivElement>(null)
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
        <h1>{title}</h1>
        <div ref={place}><Tool icon="filter" label={t('list.filter')} pressed={chosen.length > 0} expanded={isOpen} onPress={() => setOpen(!isOpen)} /></div>
        {make ? <span className={make.does === 'message' ? 'wide' : undefined}><Tool icon={make.does === 'message' ? 'edit' : 'plus'} label={make.label} onPress={() => tell('key', make.does)} /></span> : null}
        {isOpen ? <Choices anchor={place} label={t('list.filter')} items={filters.map((one) => ({ ...one, checked: chosen.includes(one.id) }))} onChoose={onFilter} onClose={() => setOpen(false)} /> : null}
      </header>
      {shown.length === 0 ? null : <div className="filters">{shown.map((one) => <button key={one.id} type="button" className="chip" aria-label={`${t('list.unfilter')}: ${one.label}`} onClick={() => onFilter(one.id)}>{one.label} <Icon name="close" /></button>)}</div>}
    </>
  )
}
