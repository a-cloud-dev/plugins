import { expect, test, vi } from 'vitest'
import { toast } from 'sonner'
import { notify, notifyError } from './snackbar'

const titles = () => toast.getToasts().map((shown) => ('title' in shown ? shown.title : null))

test('a new message takes the place of the last one', () => {
  vi.stubGlobal('requestAnimationFrame', (paint: () => void) => paint())
  notify('Saved')
  notify('Moved')
  expect(titles()).toEqual(['Moved'])
  notifyError('Not saved')
  expect(titles()).toEqual(['Not saved'])
})
