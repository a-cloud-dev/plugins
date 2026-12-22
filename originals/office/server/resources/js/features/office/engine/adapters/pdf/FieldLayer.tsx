import { useState } from 'react'
import { PlainInput } from '@/ui/Fields'
import { RowCheck } from '@/ui/RowCheck'
import { Select } from '@/ui/kit'
import { cn } from '@/ui/cn'
import type { EngineSession } from '@/ui/editor/engine/session'
import { runCommand } from '@/ui/editor/model/run'
import type { FieldWidget, PdfField } from './types'

type Props = { fields: readonly PdfField[]; page: number; css: number; session: EngineSession; readOnly: boolean }

function place(widget: FieldWidget, css: number) {
  return { left: widget.x * css, top: widget.y * css, width: widget.w * css, height: widget.h * css }
}

function fill(session: EngineSession, name: string, value: string | boolean | string[]): void {
  runCommand(session, 'form.fill', { name, value })
}

function TextWidget({ field, session, locked }: { field: PdfField; session: EngineSession; locked: boolean }) {
  const [draft, setDraft] = useState<string | null>(null)
  const shown = draft ?? field.value[0] ?? ''
  return (
    <PlainInput
      aria-label={field.tooltip || field.name}
      data-field={field.name}
      value={shown}
      disabled={locked}
      maxLength={field.maxLen ?? undefined}
      className="h-full rounded-sm border-signal-blue bg-signal-blue/10 px-1 py-0 text-sm"
      onChange={(event) => setDraft(event.target.value)}
      onBlur={() => {
        if (draft !== null && draft !== (field.value[0] ?? '')) fill(session, field.name, draft)
        setDraft(null)
      }}
      onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
    />
  )
}

function ChoiceWidget({ field, session, locked }: { field: PdfField; session: EngineSession; locked: boolean }) {
  const options = [{ value: '', label: '' }, ...field.options.map(([exported, shown]) => ({ value: exported, label: shown }))]
  return <Select label={field.tooltip || field.name} value={field.value[0] ?? ''} options={options} field onChange={(next) => !locked && fill(session, field.name, [next])} />
}

function WidgetControl({ field, widget, session, locked }: { field: PdfField; widget: FieldWidget; session: EngineSession; locked: boolean }) {
  if (field.kind === 'text') return <TextWidget field={field} session={session} locked={locked} />
  if (field.kind === 'combo' || field.kind === 'list') return <ChoiceWidget field={field} session={session} locked={locked} />
  if (field.kind === 'checkbox') {
    const checked = field.value.length > 0 && field.value[0] !== 'Off'
    return <RowCheck label={field.tooltip || field.name} checked={checked} disabled={locked} className="size-full border-signal-blue bg-signal-blue/10" onChange={(next) => fill(session, field.name, next)} />
  }
  if (field.kind === 'radio') {
    const selected = field.value[0] === widget.on
    return <RowCheck label={`${field.tooltip || field.name}: ${widget.on ?? ''}`} checked={selected} disabled={locked} className="size-full rounded-full border-signal-blue bg-signal-blue/10" onChange={() => fill(session, field.name, widget.on ?? '')} />
  }
  return null
}

export function FieldLayer({ fields, page, css, session, readOnly }: Props) {
  return (
    <>
      {fields.flatMap((field) =>
        field.widgets
          .filter((widget) => widget.page === page)
          .map((widget, index) => (
            <div key={`${field.name}:${index}`} data-pdf-control data-field={field.name} data-testid="pdf-field" className={cn('absolute')} style={place(widget, css)}>
              <WidgetControl field={field} widget={widget} session={session} locked={readOnly || field.readOnly} />
            </div>
          )),
      )}
    </>
  )
}
