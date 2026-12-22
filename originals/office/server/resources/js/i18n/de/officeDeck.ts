import type { enOfficeDeck } from '../en/officeDeck'

export const deOfficeDeck: Record<keyof typeof enOfficeDeck, string> = {
  'office.deck.slides': 'Folien',
  'office.deck.slide': 'Folie',
  'office.deck.newSlide': 'Neue Folie',
  'office.deck.duplicateSlide': 'Folie duplizieren',
  'office.deck.deleteSlide': 'Folie löschen',
  'office.deck.hideSlide': 'Folie ausblenden',
  'office.deck.showSlide': 'Folie einblenden',
  'office.deck.slideN': 'Folie {n}',
  'office.deck.slideOf': 'Folie {n} von {total}',
  'office.deck.selected': '{n} ausgewählt',
  'office.deck.shapeText': 'Formtext',
  'office.deck.previous': 'Vorherige Folie',
  'office.deck.next': 'Nächste Folie',
  'office.deck.exit': 'Präsentation beenden',
  'office.deck.present': 'Präsentieren',
  'office.deck.rotate': 'Nach rechts drehen',
  'office.deck.drawTextBox': 'Textfeld zeichnen',
  'office.deck.notes': 'Sprechernotizen',
}
