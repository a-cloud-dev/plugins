import assert from 'node:assert/strict'
import { test } from 'node:test'
import { basename, join } from 'node:path'
import { pathToFileURL } from 'node:url'

const directory = process.env.PLUGIN_SMOKE_DIR

if (basename(directory) === 'projects') {
  const { suggest } = await import(pathToFileURL(join(directory, 'src/features/model/suggest.ts')))
  const config = { statuses: [{ name: 'To Do' }, { name: 'In Progress' }], types: [], sprints: [], versions: [], components: [] }

  test('completes project query fields and values', () => {
    assert.deepEqual(suggest('sta', config).map((item) => item.label), ['status', 'statusCategory', 'start'])
    assert.deepEqual(suggest('project = WEB AND status = In', config), [
      { label: 'In Progress', text: 'project = WEB AND status = "In Progress" ' },
    ])
  })

  test('skips selected values in a query list', () => {
    assert.deepEqual(suggest('status in ("To Do", In', config), [
      { label: 'In Progress', text: 'status in ("To Do", "In Progress"' },
    ])
    assert.deepEqual(suggest('colour = re', config), [])
  })
}

if (basename(directory) === 'wiki') {
  const { diffLines, linesOf } = await import(pathToFileURL(join(directory, 'src/features/model/diff.ts')))

  test('compares document lines', () => {
    assert.deepEqual(diffLines(['a', 'b', 'c'], ['a', 'c', 'd']), [
      { kind: 'same', text: 'a' },
      { kind: 'removed', text: 'b' },
      { kind: 'same', text: 'c' },
      { kind: 'added', text: 'd' },
    ])
  })

  test('extracts text from nested document blocks', () => {
    const model = { doc: { type: 'doc', content: [
      { type: 'paragraph', content: [{ type: 'text', text: 'Hello' }] },
      { type: 'panel', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Inside' }] }] },
    ] } }
    assert.deepEqual(linesOf(model), ['Hello', 'Inside'])
  })
}
