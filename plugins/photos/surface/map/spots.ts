import { divIcon, marker, type Map, type Marker } from 'leaflet'
import { make } from '../timeline/types.ts'
import { loadingOf } from './loading.ts'
import type { Area, Spot } from './types.ts'

const SIDE = 52

export type Spots = { show: () => void }

export function spotsOf(map: Map, surface: Area, onChoose: (spot: Spot) => void): Spots {
  const shown = new globalThis.Map<string, Marker>()
  const loading = loadingOf(surface.read)
  const keyOf = ({ photo, version }: Spot) => `${photo}.${version}`

  const pictured = (spot: Spot, face: HTMLElement) => {
    const name = String(spot.photo)
    if (!surface.files.includes(name)) return
    const show = (address: string) => {
      const picture = make('img', '')
      picture.alt = ''
      picture.draggable = false
      picture.src = address
      face.prepend(picture)
    }
    loading.want({ key: keyOf(spot), name, show, isInSight: () => face.isConnected })
  }
  const drawn = (spot: Spot) => {
    const { words } = surface.data
    const count = spot.count.toLocaleString(surface.theme.locale)
    const face = make('span', 'face', ...(spot.count > 1 ? [make('span', 'count', count)] : []))
    pictured(spot, face)
    const pin = marker([spot.latitude, spot.longitude], { icon: divIcon({ html: face, className: 'spot', iconSize: [SIDE, SIDE] }), riseOnHover: true })
    pin.on('add', () => pin.getElement()?.setAttribute('aria-label', spot.count === 1 ? words.one : words.many.replace('{n}', count)))
    pin.on('click', () => onChoose(spot))
    pin.on('keypress', ({ originalEvent }) => ['Enter', ' '].includes(originalEvent.key) && onChoose(spot))
    return pin.addTo(map)
  }
  return {
    show: () => {
      const wanted = new globalThis.Map(surface.data.spots.map((spot) => [[keyOf(spot), spot.count, spot.latitude, spot.longitude, surface.files.includes(String(spot.photo))].join(), spot]))
      for (const [key, pin] of shown) {
        if (wanted.has(key)) continue
        pin.remove()
        shown.delete(key)
      }
      for (const [key, spot] of wanted) if (!shown.has(key)) shown.set(key, drawn(spot))
    },
  }
}
