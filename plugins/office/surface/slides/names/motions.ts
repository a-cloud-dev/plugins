import type { Words } from '../../core/words.ts'

const TRANSITIONS: Readonly<Record<string, string>> = {
  none: 'Ohne', morph: 'Morphen', fade: 'Verblassen', push: 'Schieben', wipe: 'Wischen', split: 'Teilen', reveal: 'Aufdecken', cut: 'Schnitt', randomBar: 'Zufällige Balken', shape: 'Form', uncover: 'Freigeben', cover: 'Überdecken', flash: 'Blitz',
  fallOver: 'Umfallen', drape: 'Tuch', curtains: 'Vorhang', wind: 'Wind', prestige: 'Verwandlung', fracture: 'Zerbrechen', crush: 'Zerknüllen', peelOff: 'Abziehen', pageCurlDouble: 'Umblättern', airplane: 'Papierflieger', origami: 'Origami', dissolve: 'Auflösen', checker: 'Schachbrett', blinds: 'Jalousie', clock: 'Uhr', ripple: 'Kräuseln', honeycomb: 'Bienenwabe', glitter: 'Glitzern', vortex: 'Strudel', shred: 'Schreddern', switch: 'Wechseln', flip: 'Umdrehen', gallery: 'Galerie', cube: 'Würfel', doors: 'Türen', box: 'Kasten', comb: 'Kamm', zoom: 'Zoom', random: 'Zufällig',
  pan: 'Schwenken', ferris: 'Riesenrad', conveyor: 'Förderband', rotate: 'Drehen', window: 'Fenster', orbit: 'Umkreisen', flythrough: 'Durchfliegen',
}

export const TRANSITION_KINDS: Readonly<Record<string, Words>> = {
  Subtle: ['Subtle', 'Dezent'],
  Exciting: ['Exciting', 'Spektakulär'],
  'Dynamic Content': ['Dynamic content', 'Dynamischer Inhalt'],
}

const EFFECTS: Readonly<Record<string, string>> = {
  appear: 'Erscheinen', fade: 'Verblassen', fly: 'Hineinfliegen', float: 'Hineinschweben', split: 'Teilen', wipe: 'Wischen', shape: 'Form', wheel: 'Rad', randomBars: 'Zufällige Balken', grow: 'Vergrößern und Drehen', zoom: 'Zoom', swivel: 'Schwenken', bounce: 'Springen', blinds: 'Jalousie', box: 'Kasten', checkerboard: 'Schachbrett', circle: 'Kreis', diamond: 'Raute', dissolve: 'Auflösen', peek: 'Hereinblicken', strips: 'Streifen', expand: 'Ausdehnen', rise: 'Aufsteigen', spinner: 'Wirbel',
  pulse: 'Impuls', colorPulse: 'Farbimpuls', teeter: 'Schwanken', spin: 'Rotieren', growShrink: 'Vergrößern/Verkleinern', desaturate: 'Entsättigen', darken: 'Abdunkeln', lighten: 'Aufhellen', transparency: 'Transparenz', objectColor: 'Objektfarbe', complementaryColor: 'Komplementärfarbe', lineColor: 'Linienfarbe', fillColor: 'Füllfarbe', fontColor: 'Schriftfarbe', underline: 'Unterstreichen', boldFlash: 'Fett blinken', wave: 'Welle',
  disappear: 'Verschwinden', fadeOut: 'Verblassen', flyOut: 'Hinausfliegen', floatOut: 'Hinausschweben', splitOut: 'Teilen', wipeOut: 'Wischen', shapeOut: 'Form', wheelOut: 'Rad', randomBarsOut: 'Zufällige Balken', shrinkTurn: 'Verkleinern und Drehen', zoomOut: 'Zoom', swivelOut: 'Schwenken', bounceOut: 'Springen', dissolveOut: 'Auflösen', blindsOut: 'Jalousie', boxOut: 'Kasten', checkerboardOut: 'Schachbrett', diamondOut: 'Raute', peekOut: 'Hinausblicken', stripsOut: 'Streifen', sinkDown: 'Absinken', spinnerOut: 'Wirbel', contract: 'Zusammenziehen',
  lines: 'Linien', arcs: 'Bögen', turns: 'Kurven', shapes: 'Formen', loops: 'Schleifen', diagonalDownRight: 'Diagonal nach rechts unten', diagonalUpRight: 'Diagonal nach rechts oben', zigzag: 'Zickzack', sineWave: 'Sinuswelle', pathWave: 'Welle', decayingWave: 'Abklingende Welle', heartbeat: 'Herzschlag', sCurve1: 'S-Kurve 1', sCurve2: 'S-Kurve 2', stairsDown: 'Treppe abwärts', bounceRight: 'Sprung nach rechts', bounceLeft: 'Sprung nach links', spiralRight: 'Spirale nach rechts', spiralLeft: 'Spirale nach links', spring: 'Feder', funnel: 'Trichter', swoosh: 'Schwung',
  star4: 'Stern mit 4 Zacken', star5: 'Stern mit 5 Zacken', star6: 'Stern mit 6 Zacken', star8: 'Stern mit 8 Zacken', heart: 'Herz', crescentMoon: 'Halbmond', teardrop: 'Tropfen', football: 'Football', plusPath: 'Plus', rightTriangle: 'Rechtwinkliges Dreieck', curvedSquare: 'Gebogenes Quadrat', figure8Horizontal: 'Liegende Acht', figure8Vertical: 'Stehende Acht', loopDeLoop: 'Looping', bean: 'Bohne', peanut: 'Erdnuss', neutron: 'Neutron', customPath: 'Eigener Pfad',
  play: 'Wiedergeben', pause: 'Anhalten', stop: 'Beenden',
}

export const EFFECT_KINDS: readonly (readonly [short: string, long: string, words: Words])[] = [
  ['entr', 'entrance', ['Entrance', 'Eingang']],
  ['emph', 'emphasis', ['Emphasis', 'Betont']],
  ['exit', 'exit', ['Exit', 'Ausgang']],
  ['path', 'path', ['Motion paths', 'Animationspfade']],
]

const OPTIONS: Readonly<Record<string, Words>> = {
  '': ['Straight', 'Ohne Zusatz'], l: ['From the left', 'Von links'], r: ['From the right', 'Von rechts'], u: ['From the top', 'Von oben'], d: ['From the bottom', 'Von unten'], t: ['From the top', 'Von oben'], b: ['From the bottom', 'Von unten'],
  lu: ['From the top left', 'Von links oben'], ru: ['From the top right', 'Von rechts oben'], ld: ['From the bottom left', 'Von links unten'], rd: ['From the bottom right', 'Von rechts unten'], lt: ['From the top left', 'Von links oben'], rt: ['From the top right', 'Von rechts oben'], lb: ['From the bottom left', 'Von links unten'], rb: ['From the bottom right', 'Von rechts unten'],
  objects: ['Objects', 'Objekte'], words: ['Words', 'Wörter'], characters: ['Characters', 'Zeichen'], smoothly: ['Smoothly', 'Gleitend'], throughBlack: ['Through black', 'Über Schwarz'], vert: ['Vertical', 'Vertikal'], horz: ['Horizontal', 'Horizontal'],
  vertOut: ['Vertical out', 'Vertikal nach außen'], vertIn: ['Vertical in', 'Vertikal nach innen'], horzOut: ['Horizontal out', 'Horizontal nach außen'], horzIn: ['Horizontal in', 'Horizontal nach innen'], smoothlyLeft: ['Smoothly from the left', 'Gleitend von links'], smoothlyRight: ['Smoothly from the right', 'Gleitend von rechts'], blackLeft: ['Through black from the left', 'Über Schwarz von links'], blackRight: ['Through black from the right', 'Über Schwarz von rechts'],
  circle: ['Circle', 'Kreis'], diamond: ['Diamond', 'Raute'], plus: ['Plus', 'Plus'], in: ['In', 'Nach innen'], out: ['Out', 'Nach außen'], rotate: ['Zoom and rotate', 'Zoom und Drehung'], singleL: ['Single page from the left', 'Einzelne Seite von links'], singleR: ['Single page from the right', 'Einzelne Seite von rechts'], clockwise: ['Clockwise', 'Im Uhrzeigersinn'], counterClockwise: ['Counter-clockwise', 'Gegen den Uhrzeigersinn'], wedge: ['Wedge', 'Keil'], center: ['From the centre', 'Von der Mitte'],
  hexL: ['Hexagons from the left', 'Sechsecke von links'], hexR: ['Hexagons from the right', 'Sechsecke von rechts'], hexU: ['Hexagons from the top', 'Sechsecke von oben'], hexD: ['Hexagons from the bottom', 'Sechsecke von unten'], stripsIn: ['Strips in', 'Streifen nach innen'], stripsOut: ['Strips out', 'Streifen nach außen'], particlesIn: ['Particles in', 'Teilchen nach innen'], particlesOut: ['Particles out', 'Teilchen nach außen'], inBounce: ['In with a bounce', 'Nach innen mit Sprung'], outBounce: ['Out with a bounce', 'Nach außen mit Sprung'],
  circleIn: ['Circle in', 'Kreis nach innen'], circleOut: ['Circle out', 'Kreis nach außen'], boxIn: ['Box in', 'Kasten nach innen'], boxOut: ['Box out', 'Kasten nach außen'], diamondIn: ['Diamond in', 'Raute nach innen'], diamondOut: ['Diamond out', 'Raute nach außen'], plusIn: ['Plus in', 'Plus nach innen'], plusOut: ['Plus out', 'Plus nach außen'], across: ['Across', 'Quer'], both: ['Both ways', 'Beide Richtungen'],
  up: ['Up', 'Nach oben'], down: ['Down', 'Nach unten'], left: ['Left', 'Nach links'], right: ['Right', 'Nach rechts'], hexagon: ['Hexagon', 'Sechseck'], triangle: ['Triangle', 'Dreieck'], square: ['Square', 'Quadrat'], trapezoid: ['Trapezoid', 'Trapez'], octagon: ['Octagon', 'Achteck'], parallelogram: ['Parallelogram', 'Parallelogramm'], pentagon: ['Pentagon', 'Fünfeck'],
}

const british = (label: string): string => label.replace('Color', 'Colour')

export const transitionWords = (id: string, label: string): Words => [label, TRANSITIONS[id] ?? label]
export const effectWords = (id: string, label: string): Words => [british(label), EFFECTS[id] ?? label]
export const optionWords = (option: string): Words => OPTIONS[option] ?? (/^\d+$/.test(option) ? [`${option} spokes`, `${option} Speichen`] : [option, option])
