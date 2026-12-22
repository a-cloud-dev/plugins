import { describe, expect, it, vi } from 'vitest'
import type { ContactView } from '@/types/api'
import { SaveQueue, patchFor } from './saveQueue'

function view(etag: string, phone: string): ContactView {
  return { id: 'b/u', uid: 'u', addressBookId: 'b', etag, hasPhoto: false, updated: '', fullName: 'Ada Lovelace', prefix: '', givenName: 'Ada', middleName: '', familyName: 'Lovelace', suffix: '', nickname: '', organization: '', jobTitle: '', emails: [], phones: [{ label: 'home', value: phone }], addresses: [], urls: [], birthday: null, notes: '', labels: [], dates: [], custom: [], isFavorite: false }
}

describe('SaveQueue', () => {
  it('sends only the changed fields', () => {
    expect(patchFor(view('1', '1'), { organization: 'Sky' })).toEqual({ organization: 'Sky' })
  })

  it('saves one change after the other with the etag the server returned', async () => {
    const update = vi.fn().mockResolvedValueOnce(view('2', '1')).mockResolvedValueOnce(view('3', '1'))
    const queue = new SaveQueue({ update, get: vi.fn(), saved: vi.fn() })
    await Promise.all([queue.save(view('1', '1'), { organization: 'Sky' }), queue.save(view('1', '1'), { jobTitle: 'Pilot' })])
    expect(update.mock.calls.map((call) => call[3])).toEqual(['1', '2'])
  })

  it('reloads the card on a conflict and saves only my change on top of it', async () => {
    const update = vi.fn().mockResolvedValueOnce('stale').mockResolvedValueOnce(view('3', '9'))
    const get = vi.fn().mockResolvedValue(view('2', '9'))
    const saved = vi.fn()
    await new SaveQueue({ update, get, saved }).save(view('1', '1'), { organization: 'Sky' })
    expect(update).toHaveBeenLastCalledWith('b', 'u', { organization: 'Sky' }, '2')
    expect(saved).toHaveBeenCalledOnce()
  })
})
