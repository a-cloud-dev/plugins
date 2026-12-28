import { useRef } from 'react'
import type { Grid } from './grips.ts'
import type { WordSession } from '../session.ts'

const NOTHING: Grid = { tables: [], grips: [] }

type Grids = { ask: (page: number) => Promise<Grid>; known: (page: number) => Grid | undefined }

export function useGrids(session: WordSession, drawn: string): Grids {
  const held = useRef({ drawn, pages: new Map<number, Grid>(), asked: new Map<number, Promise<Grid>>() })
  if (held.current.drawn !== drawn) held.current = { drawn, pages: new Map(), asked: new Map() }
  const ask = (page: number): Promise<Grid> => {
    const { pages, asked } = held.current
    const before = asked.get(page)
    if (before) return before
    const coming = session.ask<Grid>('surface.tables', { page }).then((grid) => {
      if (grid) pages.set(page, grid)
      else asked.delete(page)
      return grid ?? NOTHING
    })
    asked.set(page, coming)
    return coming
  }
  return { ask, known: (page) => held.current.pages.get(page) }
}
