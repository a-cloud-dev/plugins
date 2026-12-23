import type { Words } from '../../core/words.ts'

const LAYOUTS: Readonly<Record<string, string>> = {
  'title slide': 'Titelfolie', 'title and content': 'Titel und Inhalt', 'section header': 'Abschnittsüberschrift', 'two content': 'Zwei Inhalte', comparison: 'Vergleich', 'title only': 'Nur Titel', blank: 'Leer', 'content with caption': 'Inhalt mit Überschrift', 'picture with caption': 'Bild mit Überschrift', 'title and vertical text': 'Titel und vertikaler Text', 'vertical title and text': 'Vertikaler Titel und Text', 'custom layout': 'Benutzerdefiniertes Layout',
}

export const layoutWords = (name: string): Words => [name, LAYOUTS[name.toLowerCase()] ?? name]

const THEMES: Readonly<Record<string, Words>> = {
  DeckCraft: ['Plain', 'Schlicht'], Harbor: ['Harbour', 'Hafen'], Ember: ['Ember', 'Glut'], Meadow: ['Meadow', 'Wiese'], Nocturne: ['Nocturne', 'Nacht'], Paper: ['Paper', 'Papier'], 'Coral Reef': ['Coral reef', 'Korallenriff'], Slate: ['Slate', 'Schiefer'], Grayscale: ['Greyscale', 'Graustufen'], Ocean: ['Ocean', 'Ozean'], Sunset: ['Sunset', 'Sonnenuntergang'], Forest: ['Forest', 'Wald'], Berry: ['Berry', 'Beere'],
  Classic: ['Classic', 'Klassisch'], Geometric: ['Geometric', 'Geometrisch'], Editorial: ['Editorial', 'Redaktionell'], Humanist: ['Humanist', 'Humanistisch'], Friendly: ['Friendly', 'Freundlich'], Neutral: ['Neutral', 'Neutral'], 'Office Compatible': ['Office compatible', 'Office-kompatibel'], Soft: ['Soft', 'Weich'], Crisp: ['Crisp', 'Klar'], Lift: ['Lift', 'Schwebend'], Glow: ['Glow', 'Leuchtend'], Plain: ['No effects', 'Ohne Effekte'],
}

export const themeWords = (name: string): Words => THEMES[name] ?? [name, name]
