import { expect, test } from 'vitest'
import { mail } from './testkit.ts'

test('every key is told by name under its heading in the window of the kit', async () => {
  const page = await mail()
  const told = page.all('Hotkey').map(({ props }) => `${props.group}: ${props.label} ${props.keys}`).sort()
  expect(told).toEqual([
    'Act: Archive e', 'Act: Delete #', 'Act: Forward f', 'Act: Label l', 'Act: Mark as read I', 'Act: Mark as unread U', 'Act: Move to v', 'Act: Mute m', 'Act: Reply r', 'Act: Reply to all a', 'Act: Report spam !', 'Act: Snooze b', 'Act: Star s', 'Act: Undo z', 'Act: Write c',
    'Go to: All mail g a', 'Go to: Drafts g d', 'Go to: Inbox g i', 'Go to: Sent g t', 'Go to: Snoozed g b', 'Go to: Starred g s',
    'In the list: Back u', 'In the list: Next conversation j', 'In the list: Next conversation n', 'In the list: Open enter', 'In the list: Open o', 'In the list: Previous conversation k', 'In the list: Previous conversation p',
    'In the list: Select all * a', 'In the list: Select none * n', 'In the list: Select read * r', 'In the list: Select starred * s', 'In the list: Select unread * u', 'In the list: Select without star * t', 'In the list: Select x',
  ].sort())
})
