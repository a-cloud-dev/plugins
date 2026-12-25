import { expect, test } from 'vitest'
import { sameAnswer } from './underway.ts'

function slow() {
  const answers: ((said: string) => void)[] = []
  const run = () => new Promise<string>((resolve) => answers.push(resolve))
  return { answers, run }
}

test('the same change is sent once until its answer is there, and everybody who asked gets it', async () => {
  const { answers, run } = slow()
  const asked = ['post', '/goals', { name: 'Open the pier' }]

  const both = [sameAnswer(asked, run), sameAnswer(asked, run)]
  expect(answers).toHaveLength(1)
  answers[0]?.('done')
  expect(await Promise.all(both)).toEqual(['done', 'done'])

  void sameAnswer(asked, run)
  expect(answers).toHaveLength(2)
})

test('another change goes at once, and a failed one can be sent again', async () => {
  const { answers, run } = slow()
  void sameAnswer(['put', '/projects/WEB/star', { starred: true }], run)
  void sameAnswer(['put', '/projects/WEB/star', { starred: false }], run)
  expect(answers).toHaveLength(2)

  const fails = () => Promise.reject(new Error('gone'))
  await expect(sameAnswer(['post', '/x'], fails)).rejects.toThrow('gone')
  expect(await sameAnswer(['post', '/x'], async () => 'done')).toBe('done')
})
