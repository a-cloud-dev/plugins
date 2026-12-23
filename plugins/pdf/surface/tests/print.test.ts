import { expect, test } from 'vitest'
import { papers } from '../pdf/print.ts'

test('every page is printed on paper of its own size', () => {
  const tall = { width: 595, height: 842 }
  const wide = { width: 842, height: 595 }

  const { names, rules } = papers([tall, wide, tall])

  expect(names).toEqual(['sheet0', 'sheet1', 'sheet0'])
  expect(rules).toContain('@page sheet1 { size: 842pt 595pt; margin: 0 }')
})
