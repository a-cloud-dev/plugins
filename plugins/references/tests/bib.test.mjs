import test from 'node:test'
import assert from 'node:assert/strict'
import { balancedBraces, fieldValue, newEntry, parse, updateField } from '../web/src/bib.ts'

test('structured values retain groups and TeX escapes', () => {
  const source = '@article{key, title={An {XML} Study}, author={García}, year=2024, custom={Keep {This}}}'
  const entry = parse(source).entries[0]
  assert.equal(fieldValue(entry, 'title'), 'An {XML} Study')
  const next = updateField(source, entry, 'title', 'An {XML} Study of \\LaTeX')
  assert.match(next, /custom=\{Keep \{This\}\}/)
  assert.equal(fieldValue(parse(next).entries[0], 'title'), 'An {XML} Study of \\LaTeX')
})

test('new entries retain grouping', () => {
  const source = newEntry('key', 'article', 'An {XML} Study', 'A and B', '2024')
  assert.equal(fieldValue(parse(source).entries[0], 'title'), 'An {XML} Study')
})

test('brace validation respects escaped braces', () => {
  assert.equal(balancedBraces('An {XML} Study'), true)
  assert.equal(balancedBraces('\\{literal\\}'), true)
  assert.equal(balancedBraces('An {XML'), false)
  assert.equal(balancedBraces('}'), false)
})

test('adding a missing field preserves whitespace and unknown fields', () => {
  const source = '@misc{key  , custom={Value}}'
  const next = updateField(source, parse(source).entries[0], 'title', 'Title')
  assert.equal(fieldValue(parse(next).entries[0], 'title'), 'Title')
  assert.ok(next.includes('custom={Value}'))
})
