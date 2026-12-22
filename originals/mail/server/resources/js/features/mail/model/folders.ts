import type { MailDestination, MailboxView } from '@/types/api'

const DROPPABLE: Record<string, MailDestination> = { inbox: 'inbox', archive: 'archive', junk: 'junk', trash: 'trash' }

export function depthOf(mailbox: MailboxView): number {
  return mailbox.name.split('/').length - 1
}

export function leafOf(mailbox: MailboxView): string {
  return mailbox.name.split('/').pop() ?? mailbox.name
}

export function parentOf(mailbox: MailboxView): string {
  return mailbox.name.split('/').slice(0, -1).join('/')
}

export function joinName(parent: string, leaf: string): string {
  const clean = leaf.trim().replaceAll('/', ' ')
  return parent ? `${parent}/${clean}` : clean
}

export function destinationOf(mailbox: MailboxView): MailDestination | null {
  if (mailbox.role === null) return 'folder'
  return DROPPABLE[mailbox.role] ?? null
}

export function hasChildren(mailbox: MailboxView, all: readonly MailboxView[]): boolean {
  return all.some((other) => other.name.startsWith(`${mailbox.name}/`))
}
