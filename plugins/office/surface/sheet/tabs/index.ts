import type { Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'
import { data } from './data.tsx'
import { formulas } from './formulas.tsx'
import { home } from './home.tsx'
import { insert } from './insert.tsx'
import { layout } from './page.tsx'
import { review } from './review.tsx'
import { sparklineTools } from './sparkline.tsx'
import { chartTools, objectTools, pivotTools, tableTools } from './tools.tsx'
import { view } from './view.tsx'

export function tabsOf(model: Model): Tab[] {
  const { state } = model
  const tabs = [home(model), insert(model), layout(model), formulas(model), data(model), review(model), view(model)]
  if (state.chosen?.kind === 'chart') tabs.push(chartTools(model))
  else if (state.chosen) tabs.push(objectTools(model))
  if (state.status.table) tabs.push(tableTools(model, state.status.table))
  if (state.status.spark) tabs.push(sparklineTools(model, state.status.spark))
  if (state.status.pivot) tabs.push(pivotTools(model, state.status.pivot))
  return tabs
}
