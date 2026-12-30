import { divIcon, layerGroup, marker, type Map } from 'leaflet'
import world from 'world-atlas/countries-50m.json'
import type { Town } from './types.ts'
import { countriesOf, naming } from './world.ts'

const LETTER = 8
const TOWNS_FROM = 5
const LARGE = 50

const labelled = (text: string, className: string, at: [number, number]) => {
  const label = document.createElement('span')
  label.textContent = text
  return marker(at, { icon: divIcon({ html: label, className, iconSize: [0, 0] }), interactive: false, keyboard: false, pane: 'labels' })
}

export type Labels = { show: (towns: readonly Town[], locale: string) => void }

export function labelsOf(map: Map): Labels {
  const pane = map.createPane('labels')
  pane.style.zIndex = '450'
  pane.style.pointerEvents = 'none'
  pane.setAttribute('aria-hidden', 'true')
  const countries = countriesOf(world)
  const group = layerGroup([], { pane: 'labels' }).addTo(map)

  return {
    show: (towns, locale) => {
      group.clearLayers()
      const zoom = map.getZoom()
      if (zoom >= TOWNS_FROM) {
        const isGerman = locale.startsWith('de')
        for (const { english, german, latitude, longitude, size } of towns) labelled(isGerman ? german : english, size >= LARGE ? 'town large-town' : 'town', [latitude, longitude]).addTo(group)
        return
      }
      const nameOf = naming(locale)
      const degree = (256 * 2 ** zoom) / 360
      for (const country of countries) {
        const name = nameOf(country)
        if (country.width * degree > name.length * LETTER) labelled(name, 'country', [country.latitude, country.longitude]).addTo(group)
      }
    },
  }
}
