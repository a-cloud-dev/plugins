import { describe, expect, test } from 'vitest'
import { memberOf } from '../fixtures'
import { canChangeRole, canModerate, groupMembers, notifyModeOf, roleOf } from './roles'

describe('member roles', () => {
  test('an unknown role is shown as member', () => {
    expect(roleOf({ role: 'admin' })).toBe('admin')
    expect(roleOf({ role: 'king' })).toBe('member')
  })

  test('only managers change roles, never their own and never of people who are not in the room', () => {
    const anna = memberOf('Anna Weber', 'anna')
    expect(canChangeRole(anna, 'bob', true)).toBe(true)
    expect(canChangeRole(anna, 'bob', false)).toBe(false)
    expect(canChangeRole(anna, 'anna', true)).toBe(false)
    expect(canChangeRole({ ...anna, membership: 'invite' }, 'bob', true)).toBe(false)
  })

  test('removing and banning is offered for others but not for already banned people', () => {
    const anna = memberOf('Anna Weber', 'anna')
    expect(canModerate(anna, 'bob', true)).toBe(true)
    expect(canModerate({ ...anna, membership: 'ban' }, 'bob', true)).toBe(false)
    expect(canModerate(anna, 'anna', true)).toBe(false)
  })

  test('banned members are listed apart from people in the room and invited people', () => {
    const split = groupMembers([memberOf('A', 'a'), memberOf('B', 'b', { membership: 'invite' }), memberOf('C', 'c', { membership: 'ban' }), memberOf('D', 'd', { membership: 'leave' })])
    expect(split.active.map((member) => member.username)).toEqual(['a', 'b'])
    expect(split.banned.map((member) => member.username)).toEqual(['c'])
  })

  test('the notification mode falls back to all messages', () => {
    expect(notifyModeOf('mute')).toBe('mute')
    expect(notifyModeOf('mentions')).toBe('mentions')
    expect(notifyModeOf('')).toBe('all')
  })
})
