const command = (method, id, params = {}) => [method, id, JSON.stringify(params)]
const fonts = ['Carlito-Regular', 'Carlito-Bold', 'LiberationSerif-Italic'].map((name) => ['dress', { font: name }])
const spelling = [['wanted'], ['teach', 'german', { list: 'german' }], ['wanted']]
const letters = ['N', 'eu', ' ', 'Sonnenblumenkern', 'e ', 'Fehlerrr', ' ', 'teh ']
const still = { shift: false, alt: false, cmd: false }
const key = (name, mods = {}) => command('run', 'office.key', { key: name, mods: { ...still, ...mods } })
const point = (kind, x, y) => command('run', 'office.point', { events: [{ kind, x: x + Math.SQRT1_2, y: y - Math.SQRT1_2, mods: still, tol: Math.PI }] })
const clicks = [[104, 108], [480, 270], [700, 420], [20, 20]].flatMap(([x, y]) => [point('down', x, y), point('up', x, y)])
const presses = [[150, 112, 1], [150, 112, 2], [400, 400, 1], [300, 700, 1]].map(([x, y, count]) => command('run', 'surface.press', { page: 0, x: x + Math.SQRT1_2, y: y - 0.5, extend: false, count, locked: false }))
const seen = [['view'], ['disabled'], ['status']]
const asked = (method, ids) => ids.map((id) => command(method, id))
const signed = command('run', 'spell.learn', { words: ['Blorix'] })

const strips = [[0, 384, 512], [384, 384, 512], [768, 74, 99]]
const sheetOfPaper = [false, true].flatMap((isDark) => strips.map(([top, height, pixels]) => ['paint', 0, [0, top, 595.5, height], [794, pixels], isDark]))
const slideView = [['stage', 1.12, -83, -28, 1245, 663], ['small', 0, 148], ['small', 1, 148], ['small', 2, 148], ['small', 3, 148]]
const cells = ['window', 0, 0, 3240, 2079]

export const STARTS = {
  word: {
    ending: '.docx',
    after: [...seen, ['lacks'], ...asked('run', ['format.state', 'layout.section', 'view.state', 'design.themes', 'surface.styles']), command('run', 'spell.waves', { first: 0, last: 0 }), ...sheetOfPaper, command('run', 'surface.tables', { page: 0 })],
    steps: [
      ['lacks'],
      ...fonts,
      ['commands'],
      ...presses,
      command('run', 'tools.autocorrect', { add: { from: 'mfg', to: 'Mit freundlichen Grüßen' } }),
      command('run', 'font.list', { all: true }),
      command('run', 'file.setAuthor', { name: 'Ada Muster' }),
      signed,
      ['words'],
      ...spelling,
      ...presses,
      ...letters.map((text) => command('run', 'text.insert', { text })),
      command('run', 'text.newParagraph'),
      command('run', 'caret.down'),
      command('run', 'caret.up', { extend: true }),
      command('run', 'text.delete'),
      command('run', 'format.bold'),
      command('run', 'edit.undo'),
    ],
  },
  grid: {
    ending: '.xlsx',
    after: [...seen, cells, ['prepared'], ...asked('ask', ['formulas.functions', 'formulas.recentlyUsed', 'pageLayout.pageSetup'])],
    steps: [
      ['speak', 'de'],
      ['commands'],
      signed,
      command('ask', 'edit.goTo', { list: true }),
      command('run', 'selection.set', { range: 'A4', active: 'A4' }),
      command('run', 'surface.enter', { text: 'Ab ', then: 'down', check: true }),
      command('run', 'surface.enter', { text: '=SUM(A1:B3)', then: 'down', check: true }),
      command('run', 'selection.move', { dr: -1, dc: 0, extend: true, jump: false }),
      command('run', 'edit.clearContents'),
      command('run', 'home.bold'),
      command('run', 'edit.undo'),
      ...spelling,
    ],
  },
  deck: {
    ending: '.pptx',
    after: [...seen, ['lacks'], ['outline'], ...slideView, ...asked('ask', ['spell.waves', 'transition.list', 'animation.list', 'animation.get', 'slide.inspect', 'design.themes', 'design.variants'])],
    steps: [
      ['speak', 'de'],
      ['lacks'],
      ...fonts,
      ['fonts'],
      ['commands'],
      ...clicks,
      command('run', 'office.sign', { name: 'Ada Muster' }),
      command('run', 'text.autocorrect', { add: ['mfg', 'Mit freundlichen Grüßen'] }),
      signed,
      ...spelling,
      ['prepared', true],
      ['prepared', false],
      ['under', 104, 108, 4],
      ...clicks,
      ...letters.map((text) => command('run', 'office.type', { text })),
      key('Enter'),
      key('ArrowUp', { shift: true }),
      key('Delete'),
      key('b', { cmd: true }),
      key('z', { cmd: true }),
    ],
  },
}
