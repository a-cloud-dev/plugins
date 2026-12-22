import { useState } from 'react'
import { useT } from '@/i18n'
import { ColorPicker, Surface, ToolbarButton } from '@/ui/kit'
import { OfficeIcon } from '../icons/OfficeIcon'
import { useRovingProps } from './RovingContext'
import type { ToolItem } from './types'

type Item = Extract<ToolItem, { kind: 'color' }>

export function ColorTool({ item }: { item: Item }) {
  const t = useT()
  const roving = useRovingProps(item.id)
  const [anchor, setAnchor] = useState<HTMLElement | null>(null)
  const pick = (color: string | null) => {
    setAnchor(null)
    item.onPick(color)
  }
  return (
    <>
      <ToolbarButton
        {...roving}
        label={item.label}
        menu
        aria-haspopup="true"
        icon={
          <span className="relative flex">
            <OfficeIcon name={item.icon} size={18} />
            <span className={item.value ? 'absolute inset-x-0.5 -bottom-0.5 h-1 rounded-sm' : 'absolute inset-x-0.5 -bottom-0.5 h-1 rounded-sm border border-border'} style={item.value ? { backgroundColor: item.value } : undefined} />
          </span>
        }
        onClick={(event) => setAnchor(event.currentTarget)}
      />
      <Surface open={anchor !== null} anchor={anchor} onClose={() => setAnchor(null)} label={item.label} restoreFocus={false}>
        <ColorPicker
          value={item.value}
          documentColors={anchor ? item.documentColors?.() : undefined}
          resetLabel={item.resetLabel}
          documentLabel={t('office.color.document')}
          customLabel={t('office.color.custom')}
          addLabel={t('office.color.add')}
          onPick={pick}
        />
      </Surface>
    </>
  )
}
