import { expect, test } from 'vitest'
import { Store } from '../core/store.ts'
import type { Comment, Order } from '../pdf/model.ts'
import { Remark } from '../pdf/remark.ts'

const comment = (index: number, more: Partial<Comment> = {}) => ({ page: 0, index, kind: 'Text', author: 'Ada', text: 'Old', name: `n${index}`, answers: null, box: [10, 20, 20, 20], state: null, ...more }) as Comment

function pages(...first: Comment[]) {
  const store = new Store({ view: { comments: first } })
  const orders: string[] = []
  let refuses = false
  const put = (comments: Comment[]) => store.set({ view: { comments } })
  const change = (order: Order) => {
    const all = store.get().view.comments
    const { do: what, index, text } = order as Order & { index: number; text: string }
    if (what === 'write') return all.map((one) => (one.index === index ? { ...one, text } : one))
    if (what === 'remove') return all.filter((one) => one.index !== index)
    const made = comment(all.length, { text, answers: what === 'answer' ? { page: 0, index } : null })
    return [...all, made]
  }
  const session = {
    store,
    act: async (make: () => Order | null) => {
      const order = make()
      if (!order || refuses) return null
      orders.push([order.do, order.index, order.text].filter((part) => part !== undefined).join(' '))
      put(change(order))
      return { changed: true, redraw: [], notices: [], view: store.get().view }
    },
  }
  return { session: session as never, orders, put, all: () => store.get().view.comments, refuse: (to: boolean) => (refuses = to) }
}

test('a comment is written again and again while one types', async () => {
  const { session, orders, all } = pages(comment(0))
  const remark = new Remark(session, all()[0]!, 'text')
  expect(await remark.write('New')).toBe(true)
  expect(await remark.write('New words ')).toBe(true)

  expect(orders).toEqual(['write 0 New', 'write 0 New words'])
})

test('an answer is made once and then written on', async () => {
  const { session, orders, all } = pages(comment(0))
  const remark = new Remark(session, all()[0]!, 'answer')
  await remark.write('')
  await remark.write('Yes')
  await remark.write('Yes, please')

  expect(orders).toEqual(['answer 0 Yes', 'write 1 Yes, please'])
  expect(remark.held).toMatchObject({ index: 1, text: 'Yes, please' })
})

test('Cancel puts back what stood there, as a step of its own that can be undone', async () => {
  const { session, orders, all } = pages(comment(0))
  const [text, answer] = [new Remark(session, all()[0]!, 'text'), new Remark(session, all()[0]!, 'answer')]
  await text.takeBack()
  await text.write('New')
  await text.takeBack()
  await answer.write('Yes')
  await answer.takeBack()

  expect(orders).toEqual(['write 0 New', 'write 0 Old', 'answer 0 Yes', 'remove 1'])
})

test('a comment that moved in the list is found again', async () => {
  const { session, orders, put, all } = pages(comment(0))
  const remark = new Remark(session, all()[0]!, 'text')
  await remark.write('New')
  put([comment(0, { name: 'other', text: 'Theirs' }), comment(1, { name: 'n0', text: 'New' })])
  await remark.write('New words')

  expect(orders).toEqual(['write 0 New', 'write 1 New words'])
})

test('words for a comment somebody else changed or removed are never dropped', async () => {
  const changed = pages(comment(0))
  const one = new Remark(changed.session, changed.all()[0]!, 'text')
  changed.put([comment(0, { text: 'Theirs' })])
  await one.write('Mine')
  await one.write('Mine too')
  expect(changed.orders).toEqual(['answer 0 Mine', 'write 1 Mine too'])

  const removed = pages(comment(0))
  const two = new Remark(removed.session, removed.all()[0]!, 'text')
  removed.put([])
  await two.write('Mine')
  expect(removed.orders).toEqual(['note Mine'])
})

test('words that could not be written are told so', async () => {
  const { session, all, refuse } = pages(comment(0))
  const remark = new Remark(session, all()[0]!, 'text')
  refuse(true)
  expect(await remark.write('New')).toBe(false)
  refuse(false)
  expect(await remark.write('New')).toBe(true)
})
