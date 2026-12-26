import { useRef, useState } from 'react'
import { useLink } from './context.ts'
import { Icon, Tool } from './icons.tsx'
import { MOST_ALSO } from './link.ts'
import { Popup } from './Popup.tsx'

const MANY = 8

export function AlsoIn({ chosen, onChange }: { chosen: string[]; onChange: (rooms: string[]) => void }) {
  const { data, t } = useLink()
  const [isOpen, setOpen] = useState(false)
  const [typed, setTyped] = useState('')
  const place = useRef<HTMLButtonElement>(null)
  if (data.others.length === 0) return null
  const names = data.others.filter((one) => chosen.includes(one.id)).map((one) => one.name)
  const found = data.others.filter((one) => `${one.name} ${one.team}`.toLowerCase().includes(typed.trim().toLowerCase()))
  const turn = (id: string, on: boolean) => onChange(on ? [...chosen, id] : chosen.filter((one) => one !== id))
  return (
    <div className="also">
      <button ref={place} type="button" className="also-in" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>
        <Icon name="channel" /> <span>{names.length === 0 ? t('also.pick') : `${t('also.in')} ${names.join(', ')}`}</span>
      </button>
      {names.length === 0 ? null : <Tool icon="close" label={t('also.none')} onPress={() => onChange([])} />}
      {isOpen ? (
        <Popup anchor={place} label={t('also.pick')} onClose={() => setOpen(false)}>
          <div className="also-list">
            {data.others.length > MANY ? <input type="search" autoFocus value={typed} placeholder={t('also.search')} aria-label={t('also.search')} onChange={(event) => setTyped(event.target.value)} /> : null}
            {found.map((one, at) => (
              <label key={one.id}>
                <input type="checkbox" autoFocus={at === 0 && data.others.length <= MANY} checked={chosen.includes(one.id)} disabled={!chosen.includes(one.id) && chosen.length >= MOST_ALSO} onChange={(event) => turn(one.id, event.target.checked)} />
                <span>{one.name}</span> <span className="quiet">{one.team}</span>
              </label>
            ))}
          </div>
        </Popup>
      ) : null}
    </div>
  )
}
