import '@a-cloud/ui/surface.css'
import './map.css'
import { icon, type IconName } from '@a-cloud/ui/surface'
import { control, map as mapOf } from 'leaflet'
import { FARTHEST_IN, fitting, middleOf, stepTo } from './map/going.ts'
import { groundOf } from './map/ground.ts'
import { labelsOf } from './map/labels.ts'
import { spotsOf } from './map/spots.ts'
import { sidesOf, type Area, type Frame, type Spot } from './map/types.ts'
import { calmly } from './timeline/held.ts'
import { make } from './timeline/types.ts'

const PAUSE_MS = 150
const NEAREST_AT_FIRST = 12
const EDGE = 112
const SMALL = 700

export default function draw(surface: Area): void {
  const root = make('main', 'map')
  const [here, tools, note] = [make('button', 'ac-button here'), make('div', 'tools'), make('p', 'note')]
  document.body.append(root, here, tools, note)
  const farthestOut = root.clientWidth < SMALL ? 1 : 2
  const map = mapOf(root, { attributionControl: false, zoomControl: false, minZoom: farthestOut, maxZoom: FARTHEST_IN, maxBounds: [[-85, -180], [85, 180]], maxBoundsViscosity: 1 })

  control.scale({ imperial: false, position: 'bottomleft' }).addTo(map)

  const roomOf = () => ({ width: Math.max(EDGE, root.clientWidth - EDGE), height: Math.max(EDGE, root.clientHeight - EDGE) })
  const seeAll = () => {
    const { all } = surface.data
    if (all) map.setView(middleOf(all), Math.max(farthestOut, Math.min(NEAREST_AT_FIRST, fitting(all, roomOf()))))
  }
  const tool = (name: IconName, act: () => void) => {
    const button = make('button', 'ac-button tool', icon(name))
    button.type = 'button'
    button.addEventListener('click', act)
    tools.append(button)
    return button
  }
  const [closer, farther, everything] = [tool('zoom-in', () => map.zoomIn()), tool('zoom-out', () => map.zoomOut()), tool('flag', seeAll)]

  const frameNow = (): Frame => {
    const bounds = map.getBounds()
    return { south: Math.max(-90, bounds.getSouth()), west: Math.max(-180, bounds.getWest()), north: Math.min(90, bounds.getNorth()), east: Math.min(180, bounds.getEast()), zoom: map.getZoom() }
  }
  const choose = (spot: Spot) => {
    const step = stepTo(spot, map.getZoom(), roomOf())
    if (step === 'open') surface.send('open', sidesOf(spot))
    else map.setView(middleOf(spot), step)
  }

  const { frame } = surface.data
  if (frame) map.setView(middleOf(frame), frame.zoom)
  else map.setView([25, 0], farthestOut)
  if (!frame) seeAll()

  const ground = groundOf(map, surface.assets)
  const labels = labelsOf(map)
  const spots = spotsOf(map, surface, choose)
  const name = (button: HTMLElement, label: string) => {
    button.title = label
    button.setAttribute('aria-label', label)
  }
  const take = () => {
    const { words, here: count, towns } = surface.data
    name(closer, words.closer)
    name(farther, words.farther)
    name(everything, words.everything)
    here.textContent = count === 1 ? words.one : words.many.replace('{n}', count.toLocaleString(surface.theme.locale))
    here.hidden = count === 0
    note.textContent = [surface.data.note, words.source].filter(Boolean).join(' · ')
    labels.show(towns, surface.theme.locale)
    spots.show()
  }
  const ask = calmly(PAUSE_MS, (now: Frame) => surface.send('moved', now))
  map.on('moveend', () => ask(frameNow()))
  root.addEventListener('keydown', () => root.classList.add('by-keys'))
  here.type = 'button'
  here.addEventListener('click', () => surface.send('open', sidesOf(frameNow())))
  new ResizeObserver(() => map.invalidateSize()).observe(root)

  surface.onData(take)
  surface.onFiles(spots.show)
  surface.onTheme(() => {
    ground.repaint()
    take()
  })
  surface.onFocus(() => root.focus())
  take()
  if (!frame) ask(frameNow())
}
