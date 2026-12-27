import { expect, test } from 'vitest'
import { foundAgain, newestOf, type Comment } from '../pdf/model.ts'

const comment = (page: number, index: number, kind = 'Text') => ({ page, index, kind }) as Comment

test('the newest comment is the last one made, wherever it stands on the page', () => {
  const inReadingOrder = [comment(0, 0), comment(0, 10), comment(0, 9), comment(0, 11, 'Highlight'), comment(1, 12)]
  expect(newestOf(inReadingOrder, 'Text', 0)?.index).toBe(10)
  expect(newestOf(inReadingOrder, 'Text', 2)).toBeNull()
})

test('a comment is found again after the changes of others, by name or by its place', () => {
  const held = (index: number, name: string, author: string, x: number) => ({ ...comment(0, index), name, author, text: null, box: [x, 10, 20, 20] }) as Comment
  const mine = held(1, 'a', 'Ada', 50)
  expect(foundAgain(mine, [held(1, 'b', 'Pia', 50), held(2, 'a', 'Ada', 50)])?.index).toBe(2)
  expect(foundAgain(mine, [held(1, 'b', 'Pia', 50), held(2, 'new', 'Ada', 50)])?.index).toBe(2)
  expect(foundAgain(mine, [held(1, 'b', 'Pia', 50), held(2, 'new', 'Ada', 90)])).toBeNull()
  expect(foundAgain(undefined, [mine])).toBeNull()
})
