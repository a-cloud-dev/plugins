import { thingWords } from '../names/things.ts'
import { ArrowDown, ArrowUp, Clock, Eye, ListOrdered, Paintbrush, Play, Plus, Sparkles, Star, Volume2 } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { button, menu, type Control, type Entry, type Tab } from '../../ui/ribbon.ts'
import { looks, LookStrip, type Choice } from '../Gallery.tsx'
import type { Effect, Model, Named } from '../model.ts'
import { Motion } from '../Motion.tsx'
import { EFFECT_KINDS, effectWords, optionWords, transitionWords, TRANSITION_KINDS } from '../names/motions.ts'

const SOUNDS: readonly (readonly [string, Words])[] = [
  ['chime', ['Chime', 'Glocke']],
  ['click', ['Click', 'Klick']],
  ['camera', ['Camera', 'Kamera']],
  ['whoosh', ['Whoosh', 'Rauschen']],
  ['drumRoll', ['Drum roll', 'Trommelwirbel']],
  ['laser', ['Laser', 'Laser']],
]

const seconds = (words: Words, value: number, onChoose: (ms: number) => void, id: string): Control => ({ kind: 'own', key: words[0], words, draw: () => <Amount words={words} value={value / 1000} unit="seconds" step={0.25} least={0} id={id} onChoose={(next) => onChoose(Math.round(next * 1000))} /> })

function transitionChoices(model: Model): readonly Choice[] {
  const now = model.state.status.transition?.kind ?? 'none'
  return model.transitions.map(({ id, label, category }, at) => {
    const words = transitionWords(id, label)
    const before = model.transitions[at - 1]?.category
    return { key: id, id: 'transition.set', params: { kind: id }, words, on: now === id, named: true, picture: <Motion name={id} />, heading: category && category !== before ? TRANSITION_KINDS[category] : undefined }
  })
}

export const transitions = (model: Model): Tab => {
  const { transition } = model.state.status
  const options = model.transitions.find(({ id }) => id === transition?.kind)?.options ?? []
  const timing = (params: Record<string, unknown>, words: Words) => model.run({ id: 'transition.timing', params, words })
  return {
    key: 'transitions',
    words: ['Transitions', 'Übergänge'],
    groups: [
      { key: 'preview', words: ['Preview', 'Vorschau'], icon: Eye, blocks: [{ big: button('ui.preview', ['Preview', 'Vorschau'], Play) }] },
      {
        key: 'transition',
        words: ['Transition to this slide', 'Übergang zu dieser Folie'],
        icon: Sparkles,
        blocks: [
          { wide: { kind: 'own', key: 'kinds', words: ['Transitions', 'Übergänge'], draw: () => <LookStrip model={model} words={['Transitions', 'Übergänge']} choices={transitionChoices(model)} width={56} columns={8} /> } },
          { big: menu('ui.options', ['Effect options', 'Effektoptionen'], Star, options.map((option) => ({ id: 'transition.options', params: { option }, words: optionWords(option), on: () => transition?.option === option }))) },
        ],
      },
      {
        key: 'timing',
        words: ['Timing', 'Anzeigedauer'],
        icon: Clock,
        blocks: [
          {
            stack: [
              menu('', ['Sound', 'Sound'], Volume2, [{ id: 'transition.sound', params: { none: true }, words: ['No sound', 'Ohne Sound'] }, ...SOUNDS.map(([builtin, words]) => ({ id: 'transition.sound', params: { builtin }, words })), { line: true }, { id: 'transition.sound', params: { stopPrevious: true }, words: ['Stop the last sound', 'Letzten Sound beenden'] }]),
              seconds(['Duration', 'Dauer'], transition?.duration ?? 0, (duration) => timing({ duration }, ['Duration', 'Dauer']), 'transition.timing'),
              button('transition.applyAll', ['Apply to all', 'Auf alle anwenden'], Sparkles),
            ],
          },
          {
            stack: [
              { kind: 'own', key: 'click', words: ['On mouse click', 'Bei Mausklick'], draw: () => <Tick words={['On mouse click', 'Bei Mausklick']} on={transition?.onClick ?? true} onChange={(onClick) => timing({ onClick }, ['On mouse click', 'Bei Mausklick'])} /> },
              { kind: 'own', key: 'after', words: ['After a time', 'Nach einer Zeit'], draw: () => <Tick words={['After', 'Nach']} on={typeof transition?.after === 'number'} onChange={(on) => timing({ after: on ? 5000 : null }, ['After', 'Nach'])} /> },
              seconds(['Next slide after', 'Nächste Folie nach'], transition?.after ?? 0, (after) => timing({ after }, ['After', 'Nach']), 'transition.timing'),
            ],
          },
        ],
      },
    ],
  }
}

const kindOf = ({ class: short }: Named) => EFFECT_KINDS.find(([one, long]) => one === short || long === short)

export function effectChoices(model: Model, id: 'animation.set' | 'animation.add', now: Effect | undefined): readonly Choice[] {
  const list = model.animations.filter((effect) => kindOf(effect))
  return list.map((effect, at) => {
    const kind = kindOf(effect)
    const before = list[at - 1]
    return {
      key: `${effect.class}:${effect.id}`,
      id,
      params: { effect: effect.id, class: kind?.[1] },
      words: effectWords(effect.id, effect.label),
      on: id === 'animation.set' && now?.effect === effect.id && now.class === kind?.[1],
      named: true,
      picture: <Star size={20} className={`motion ${kind?.[0]}`} aria-hidden />,
      heading: before && kindOf(before) === kind ? undefined : kind?.[2],
    }
  })
}

const STARTS: readonly (readonly [string, Words])[] = [
  ['onClick', ['On click', 'Beim Klicken']],
  ['withPrevious', ['With previous', 'Mit vorheriger']],
  ['afterPrevious', ['After previous', 'Nach vorheriger']],
]
const BUILDS: readonly (readonly [string, Words])[] = [
  ['asOne', ['As one object', 'Als einzelnes Objekt']],
  ['byParagraph', ['By paragraph', 'Nach Absatz']],
  ['byWord', ['By word', 'Nach Wort']],
  ['byLetter', ['By letter', 'Nach Buchstabe']],
]

export const animations = (model: Model): Tab => {
  const { effects, state, frame } = model
  const chosen = state.view.shapes.map(({ id }) => id)
  const now = effects.find(({ index }) => index === frame.effect) ?? effects.find(({ shape }) => chosen.includes(shape))
  const options = model.animations.find(({ id }) => id === now?.effect)?.options ?? []
  const at = now ? { index: now.index } : {}
  const timing = (params: Record<string, unknown>, words: Words) => model.run({ id: 'animation.timing', params: { ...at, ...params }, words })
  const optionEntries: readonly Entry[] = [
    ...options.map((option): Entry => ({ id: 'animation.options', params: { option, ...at }, words: optionWords(option), on: () => now?.option === option })),
    { heading: ['Sequence', 'Sequenz'] },
    ...BUILDS.map(([textBuild, words]): Entry => ({ id: 'animation.options', params: { textBuild, ...at }, words })),
  ]
  const choices = effectChoices(model, 'animation.set', now)
  const none: Choice = { key: 'none', id: 'animation.remove', params: { ids: chosen }, words: ['None', 'Ohne'], named: true, on: !now, picture: <Star size={20} className="motion" aria-hidden /> }
  return {
    key: 'animations',
    words: ['Animations', 'Animationen'],
    groups: [
      { key: 'preview', words: ['Preview', 'Vorschau'], icon: Eye, blocks: [{ big: button('ui.preview', ['Preview', 'Vorschau'], Play) }] },
      {
        key: 'animation',
        words: ['Animation', 'Animation'],
        icon: Star,
        blocks: [{ wide: { kind: 'own', key: 'kinds', words: ['Animations', 'Animationen'], draw: () => <LookStrip model={model} words={['Animations', 'Animationen']} choices={[none, ...choices]} width={56} columns={8} /> } }, { big: menu('ui.options', ['Effect options', 'Effektoptionen'], Sparkles, now ? optionEntries : []) }],
      },
      {
        key: 'advanced',
        words: ['Advanced animation', 'Erweiterte Animation'],
        icon: Plus,
        blocks: [
          { big: menu('animation.add', ['Add animation', 'Animation hinzufügen'], Plus, [looks({ model, choices: effectChoices(model, 'animation.add', undefined), width: 56, columns: 7 }, 'add')]) },
          { stack: [button('ui.animations', ['Animation pane', 'Animationsbereich'], ListOrdered, { on: () => frame.pane === 'animations' }), button('animation.painter', ['Animation painter', 'Animation übertragen'], Paintbrush, { on: () => state.view.drawing.animationPainter }), menu('', ['Trigger', 'Auslöser'], Clock, triggers(model, now))] },
        ],
      },
      {
        key: 'timing',
        words: ['Timing', 'Anzeigedauer'],
        icon: Clock,
        blocks: [
          { stack: [menu('', STARTS.find(([start]) => start === now?.start)?.[1] ?? ['Start', 'Start'], Play, STARTS.map(([start, words]) => ({ id: 'animation.timing', params: { start, ...at }, words, on: () => now?.start === start }))), seconds(['Duration', 'Dauer'], now?.duration ?? 0, (duration) => timing({ duration }, ['Duration', 'Dauer']), 'animation.timing'), seconds(['Delay', 'Verzögerung'], now?.delay ?? 0, (delay) => timing({ delay }, ['Delay', 'Verzögerung']), 'animation.timing')] },
          { stack: [button('ui.earlier', ['Move earlier', 'Früher'], ArrowUp), button('ui.later', ['Move later', 'Später'], ArrowDown)] },
        ],
      },
    ],
  }
}

const triggers = ({ items }: Model, now: Effect | undefined): readonly Entry[] => [
  { id: 'animation.timing', params: { index: now?.index, trigger: null }, words: ['In sequence', 'In der Reihenfolge'] },
  { heading: ['On click of', 'Beim Klicken auf'] },
  ...items.map((item): Entry => ({ id: 'animation.timing', params: { index: now?.index, trigger: item.id }, words: thingWords(item) })),
]
