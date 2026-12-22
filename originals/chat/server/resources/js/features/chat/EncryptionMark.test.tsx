import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, test } from 'vitest'
import { AvatarPicker } from '@/ui/AvatarPicker'
import { EncryptionMark } from './EncryptionMark'
import { chatTranslator } from './messages'
import { MemberRow } from './MemberRow'
import { memberOf } from './fixtures'

const t = chatTranslator('en')

describe('encryption marker', () => {
  test('a room without end-to-end encryption shows an open lock and the words next to it when asked', () => {
    const html = renderToStaticMarkup(<EncryptionMark encrypted={false} t={t} label />)
    expect(html).toContain('data-plain')
    expect(html).toContain('Not end-to-end encrypted')
  })

  test('an encrypted room identifies its encryption status', () => {
    const html = renderToStaticMarkup(<EncryptionMark encrypted t={t} />)
    expect(html).not.toContain('data-plain')
    expect(html).toContain('End-to-end encrypted')
    expect(html).toContain('<svg')
  })
})

describe('room settings parts', () => {
  test('a manager gets a role select for another member, other people see a plain tag', () => {
    const anna = memberOf('Anna Weber', 'anna', { role: 'moderator' })
    const managed = renderToStaticMarkup(<ul><MemberRow roomId="!r" member={anna} self="bob" canManage t={t} /></ul>)
    expect(managed).toContain('Role of Anna Weber')
    expect(managed).toContain('Actions for Anna Weber')
    const plain = renderToStaticMarkup(<ul><MemberRow roomId="!r" member={anna} self="bob" canManage={false} t={t} /></ul>)
    expect(plain).not.toContain('Role of Anna Weber')
    expect(plain).toContain('Moderator')
  })

  test('you cannot change your own role or remove yourself', () => {
    const html = renderToStaticMarkup(<ul><MemberRow roomId="!r" member={memberOf('Bob Stone', 'bob', { role: 'admin' })} self="bob" canManage t={t} /></ul>)
    expect(html).not.toContain('Role of Bob Stone')
    expect(html).not.toContain('Actions for Bob Stone')
  })

  test('the avatar picker offers change and remove only when editing is allowed', () => {
    const open = renderToStaticMarkup(<AvatarPicker name="Design" src="/x.png" changeLabel="Change picture" removeLabel="Remove picture" onPick={() => undefined} onRemove={() => undefined} />)
    expect(open).toContain('Change picture')
    expect(open).toContain('Remove picture')
    const locked = renderToStaticMarkup(<AvatarPicker name="Design" src="/x.png" changeLabel="Change picture" removeLabel="Remove picture" disabled onPick={() => undefined} onRemove={() => undefined} />)
    expect(locked).not.toContain('Change picture')
  })
})
