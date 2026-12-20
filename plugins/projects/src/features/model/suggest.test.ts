import { describe, expect, it } from 'vitest'
import { suggest, type Known } from './suggest'

const config: Known = { statuses: [{ name: 'To Do' }, { name: 'In Progress' }], types: [], sprints: [], versions: [], components: [] }

describe('suggest', () => {
  it('completes a field name from the typed prefix', () => {
    expect(suggest('sta', config).map((entry) => entry.label)).toEqual(['status', 'statusCategory', 'start'])
  })

  it('offers the values of a field and keeps the text before it', () => {
    const found = suggest('project = WEB AND status = In', config)
    expect(found).toEqual([{ label: 'In Progress', text: 'project = WEB AND status = "In Progress" ' }])
  })

  it('offers the connecting words after a finished clause', () => {
    expect(suggest('status = Done ', config).map((entry) => entry.label)).toEqual(['AND', 'OR', 'ORDER BY'])
  })

  it('completes values inside an IN list and skips the ones already named', () => {
    expect(suggest('status in (', config).map((entry) => entry.text)).toEqual(['status in ("To Do"', 'status in ("In Progress"'])
    expect(suggest('status in ("To Do", In', config)).toEqual([{ label: 'In Progress', text: 'status in ("To Do", "In Progress"' }])
  })

  it('stays quiet for an empty query and for unknown fields', () => {
    expect(suggest('', config)).toEqual([])
    expect(suggest('colour = re', config)).toEqual([])
  })
})
