import type { Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'
import { chartTools } from './chart.tsx'
import { draw } from './draw.tsx'
import { home } from './home.tsx'
import { insert } from './insert.tsx'
import { mailings } from './mail.tsx'
import { groupTools, objectTools, pictureTools, shapeTools, tableDesign, tableLayout } from './objects.tsx'
import { design, headerTools, layout } from './page.tsx'
import { references } from './references.tsx'
import { review } from './review.tsx'
import { view } from './view.tsx'

export function tabsOf(model: Model): Tab[] {
  const possible = (id: string) => model.session.commands.has(id) && !model.state.disabled.has(id)
  const chart = model.state.view.held?.chart
  const tabs = [home(model), insert(model), draw(model), design(model), layout(model), references(), mailings(model), review(model), view(model)]
  if (model.state.view.story === 'header') tabs.push(headerTools(model))
  if (possible('table.deleteTable')) tabs.push(tableDesign(model), tableLayout(model))
  if (possible('picture.corrections')) tabs.push(pictureTools(model))
  else if (possible('shape.size')) tabs.push(shapeTools(model))
  else if (possible('arrange.ungroup')) tabs.push(groupTools(model))
  else if (possible('picture.size')) tabs.push(...(chart ? [chartTools(model, chart)] : []), objectTools(model))
  return tabs
}
