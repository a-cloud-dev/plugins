import { GridLayer, type Coords, type GridLayerOptions, type Map } from 'leaflet'
import world from 'world-atlas/countries-50m.json'
import { draw, slicing, type Slices, type World } from './world.ts'

const CLOSE = 5
const SIDE = 256

export type Ground = { repaint: () => void }

export function groundOf(map: Map, assets: string): Ground {
  let slices: Slices = slicing(world)
  let isFine = false

  const paint = (canvas: HTMLCanvasElement, { x, y, z }: Coords) => {
    const context = canvas.getContext('2d')
    if (!context) return
    const look = getComputedStyle(document.documentElement)
    const colour = (name: string) => look.getPropertyValue(`--map-${name}`).trim()
    draw(context, canvas.width, slices(z, x, y), { land: colour('land'), coast: colour('coast'), border: colour('border') })
  }
  const Tiles = GridLayer.extend({
    createTile(at: Coords) {
      const canvas = document.createElement('canvas')
      canvas.width = canvas.height = SIDE * Math.min(2, Math.ceil(devicePixelRatio))
      paint(canvas, at)
      return canvas
    },
  })
  const wishes: GridLayerOptions = { noWrap: true, tileSize: SIDE, updateWhenIdle: false, keepBuffer: 1 }
  const layer: GridLayer = new Tiles()
  Object.assign(layer.options, wishes)
  layer.addTo(map)

  const refine = async () => {
    if (isFine || map.getZoom() < CLOSE) return
    isFine = true
    const answer = await fetch(new URL('coast.json', assets))
    if (!answer.ok) return
    const fine: World = await answer.json()
    slices = slicing(fine)
    layer.redraw()
  }
  const follow = () => void refine().catch(() => undefined)
  map.on('zoomend', follow)
  follow()
  return { repaint: () => void layer.redraw() }
}
