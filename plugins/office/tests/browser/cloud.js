const make = (tag, given = {}, ...inside) => {
  const made = Object.assign(document.createElement(tag), given)
  made.append(...inside)
  return made
}
const german = (value) => String(value).replace('.', ',')
const readers = {
  checkbox: (input) => input.checked,
  number: (input) => (input.value.trim() === '' ? null : Number(input.value.replace(',', '.'))),
}

function inputFor({ kind, value, options, example = '' }) {
  if (kind === 'checkbox') return make('input', { type: 'checkbox', checked: value === true, indeterminate: value === null })
  if (kind === 'textarea') return make('textarea', { value: value ?? '' })
  if (kind === 'password') return make('input', { type: 'password' })
  if (kind !== 'select') return make('input', { type: 'text', placeholder: example, value: kind === 'number' ? german(value ?? '') : (value ?? '') })
  const select = make('select', {}, ...options.map((option) => make('option', { value: option.value, textContent: option.label })))
  select.value = value ?? ''
  return select
}

const LENGTHS = ['mm', 'cm', 'in', 'pt']
const isBetweenSteps = ({ kind, unit, between, step = 1, least = 0 }, value) => kind === 'number' && !between && value !== null && !LENGTHS.includes(unit) && !Number.isInteger(Math.round(((value - least) / step) * 1e6) / 1e6)

const fieldsOf = (fields) => Object.entries(fields).flatMap(([key, part]) => (part.kind === 'section' ? [make('h3', { textContent: part.title }), ...fieldsOf(part.fields)] : part.kind === 'fact' ? [make('p', {}, part.label, ' ', make('output', { textContent: part.value }))] : [[key, part]]))

export function dialog({ title, description = '', confirm, fields, error = '', errors = {} }) {
  const drawn = fieldsOf(fields).map((part) => (Array.isArray(part) ? { key: part[0], field: part[1], input: inputFor(part[1]) } : part))
  const inputs = drawn.filter((part) => part.input)
  const touched = new Set()
  inputs.forEach(({ key, input }) => input.addEventListener('input', () => touched.add(key)))
  const rows = drawn.map((part) => (part.input ? make('label', {}, make('span', { textContent: part.field.label }), part.input, make('p', { role: 'alert', textContent: errors[part.key] ?? '' })) : part))
  const cancel = make('button', { type: 'button', textContent: 'Abbrechen' })
  const form = make('form', { method: 'dialog' }, make('h2', { textContent: title }), make('p', { textContent: description }), make('p', { role: 'alert', textContent: error }), ...rows, ...(confirm ? [cancel] : []), make('button', { type: 'submit', className: 'ac-button ac-filled', textContent: confirm ?? 'Schließen' }))
  const box = make('dialog', { className: 'dialog', ariaLabel: title }, form)
  document.body.append(box)
  box.showModal()
  inputs[0]?.input.focus()
  return new Promise((answered) => {
    const leave = (answer) => (box.remove(), answered(answer))
    cancel.addEventListener('click', () => leave(null))
    box.addEventListener('cancel', () => leave(null))
    box.addEventListener('keydown', (event) => event.stopPropagation())
    form.addEventListener('submit', (event) => {
      event.preventDefault()
      const between = inputs.find(({ key, field, input }) => touched.has(key) && isBetweenSteps(field, readers.number(input)))
      if (between) return void (between.input.nextElementSibling.textContent = 'Nur ganze Schritte')
      const values = Object.fromEntries(inputs.map(({ key, field, input }) => [key, touched.has(key) ? (readers[field.kind] ?? (() => input.value))(input) : (field.value ?? null)]))
      leave({ values, changed: [...touched].filter((key) => inputs.find((one) => one.key === key).field.kind !== 'password') })
    })
  })
}
