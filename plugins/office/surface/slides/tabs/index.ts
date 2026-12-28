import type { Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'
import { chartTools, diagramTools } from './chart.tsx'
import { design } from './design.tsx'
import { home } from './home.tsx'
import { insert } from './insert.tsx'
import { mediaTools } from './media.tsx'
import { animations, transitions } from './motion.tsx'
import { pictureTools } from './picture.tsx'
import { shapeTools } from './shape.tsx'
import { draw, masterTools, review, show, view } from './show.tsx'
import { tableDesign, tableLayout } from './table.tsx'

function chosen(model: Model): readonly Tab[] {
  const { shape, diagram } = model.state.status
  if (!shape) return []
  if (diagram) return shape.data.diagram ? [diagramTools(model)] : [diagramTools(model), shapeTools(model)]
  if (shape.is === 'table') return [tableDesign(model), tableLayout(model)]
  if (shape.is === 'chart') return [chartTools(model)]
  if (shape.is === 'picture') return [pictureTools(model)]
  if (shape.is === 'video' || shape.is === 'audio') return [pictureTools(model), mediaTools(model)]
  return [shapeTools(model)]
}

export function tabsOf(model: Model): readonly Tab[] {
  const slides = model.state.view.target.kind === 'slides'
  const main = [home(model), insert(model), draw(model), design(model), transitions(model), animations(model), show(model), review(model), view(model)]
  return slides ? [...main, ...chosen(model)] : [masterTools(model), ...main.filter(({ key }) => key !== 'show'), ...chosen(model)]
}
