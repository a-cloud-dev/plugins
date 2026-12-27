import { expect, test } from 'vitest'
import type { Comment } from '../pdf/model.ts'
import { summaryOf, withWords } from '../pdf/summary.ts'

const comment = (part: Partial<Comment>): Comment => ({ page: 0, index: 0, kind: 'Highlight', author: 'Ada Example', text: 'Too <low>?\nAsk again', changed: "D:20261224093000Z", name: null, answers: null, grouped: false, box: [10, 10, 80, 12], color: null, state: null, quads: [[10, 10, 80, 12]], points: [], locked: false, intent: null, filled: false, ...part })
const about = { name: 'Lease.pdf', at: new Date(2026, 11, 24, 9, 30) }

test('every comment stands there with its page, marked words and answers', () => {
  const told = [
    { comment: comment({}), answers: [comment({ author: 'Bo Example', text: 'Yes' })], heading: 'Page 1', words: 'the rent' },
    { comment: comment({ page: 4, kind: 'Text', state: 'Completed', quads: [] }), answers: [], heading: 'Page 5' },
  ]
  const page = summaryOf(told, about, (words) => words[0])

  expect(page.match(/(?<=<h2>)[^<]+/g)).toEqual(['Page 1 (1)', 'Page 5 (1)'])
  expect(page).toContain('<blockquote>the rent</blockquote>')
  expect(page).toContain('Too &#60;low&#62;?<br>Ask again')
  expect(page).toMatch(/<li>.*Bo Example.*Yes.*<\/li>/)
  expect(page.match(/Done/g)).toHaveLength(1)
  expect(page).toContain('2 comments')
})

test('the marked words are read from the first to the last line of the mark', async () => {
  const asked: Record<string, unknown>[] = []
  const ask = async (question: Record<string, unknown>) => (asked.push(question), { parts: [], text: 'the\nrent ' } as never)
  const one = { comment: comment({ page: 2, quads: [[10, 10, 80, 12], [5, 24, 40, 12]] }), answers: [], heading: '' }

  expect((await withWords({ ask }, [one]))[0]?.words).toBe('the rent')
  expect(asked[0]).toMatchObject({ from: { page: 2, x: 11, y: 16 }, to: { page: 2, x: 44, y: 30 } })
})
