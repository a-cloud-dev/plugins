import type { enConnect } from '../en/connect'

export const deConnect: Record<keyof typeof enConnect, string> = {
  'connect.title': 'Weiter mit',
  'connect.chat': 'Nachricht schreiben',
  'connect.video': 'Videoanruf',
  'connect.audio': 'Audioanruf',
  'connect.mail': 'E-Mail schreiben',
  'connect.meet': 'Termin vereinbaren',
  'connect.contact': 'Zu Kontakten hinzufügen',
  'connect.event': 'Termin daraus machen',
  'connect.issue': 'Ticket daraus machen',
  'connect.discuss': 'Termin dazu planen',
  'connect.file.mail': 'Per E-Mail senden',
  'connect.file.chat': 'Im Chat teilen',
  'connect.share.chat': 'Im Chat teilen',
  'connect.share.mail': 'Per E-Mail senden',
  'connect.wiki': 'Im Wiki festhalten',
  'connect.room.title': 'Im Chat teilen',
  'connect.room.search': 'Chat suchen…',
  'connect.room.empty': 'Keine passenden Chats',
  'connect.room.new': 'Neuen Chat starten',
  'connect.room.continue': 'Im Chat weiter',
}
