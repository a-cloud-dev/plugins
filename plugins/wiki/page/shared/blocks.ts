import { useEffect, useRef, useState, useT, type Doc } from '@a-cloud/ui'
import { useAsk } from './act.ts'
import type { Fill, Offer } from './types.ts'

const FIXED = ['children', 'tasks', 'late', 'below', 'mine', 'recent', 'posts']
const NAMED = ['label', 'include', 'excerpt', 'todo']
const MOST = 50

export type Block = { key: string; label: string; title?: string; links?: { title: string; to: string; note?: string }[]; doc?: Doc; empty?: string; offered?: boolean }

type Words = (key: string) => string

export const keysIn = (node: Doc | null): string[] => {
  if (node === null) return []
  const own = node.type === 'appBlock' ? [String(node.attrs?.key ?? '')] : []
  return [...new Set([...own, ...(node.content ?? []).flatMap(keysIn)])]
}

const signOf = (hex: string): string => {
  const code = Number.parseInt(hex, 16)
  return code <= 0x10ffff ? String.fromCodePoint(code) : ''
}

export function labelIn(key: string): string {
  const [kind = '', ...parts] = key.split(':')
  if (kind !== 'label' && kind !== 'todo') return ''
  return parts.map((part, at) => (at % 2 === 0 ? part : signOf(part))).join('')
}

function labelOf(t: Words, key: string, name: string): string {
  const [kind = ''] = key.split(':')
  if (FIXED.includes(key)) return t(`block.${key}`)
  if (NAMED.includes(kind)) return (name === '' ? t(`block.${kind}`) : `${t(`block.${kind}`)}: ${name}`).slice(0, 200)
  return key
}

function shown(t: Words, fill: Fill): Block {
  const links = fill.links.map(({ title, path, note }) => ({ title: (title || t('untitled')).slice(0, 200), to: path, ...(note && { note: note.slice(0, 200) }) }))
  const label = labelOf(t, fill.key, fill.name)
  if (!fill.is_there) return { key: fill.key, label: t('block.gone'), empty: t('block.gone.body'), offered: false }
  const isPage = /^(include|excerpt):/.test(fill.key)
  return { key: fill.key, label, ...(isPage && { title: fill.name || t('untitled') }), links: isPage && fill.doc ? [] : links, ...(fill.doc && { doc: fill.doc }), empty: t('block.empty') }
}

export function blocksOf(t: Words, keys: string[], fills: Fill[], offers: Offer[] = []): Block[] {
  const known = new Set(fills.map((fill) => fill.key))
  const waiting = keys.filter((key) => !known.has(key)).map((key) => ({ key, label: labelOf(t, key, offers.find((one) => one.key === key)?.name ?? labelIn(key)), offered: false }))
  const taken = new Set([...known, ...keys])
  const free = [...FIXED.map((key) => ({ key, name: '' })), ...offers].filter((one) => !taken.has(one.key))
  const open = free.map(({ key, name }) => ({ key, label: labelOf(t, key, name || t('untitled')) }))
  return [...fills.map((fill) => shown(t, fill)), ...waiting, ...open].slice(0, MOST)
}

export function useBlocks(page: number, doc: Doc | null, start: Fill[], offers: Offer[]): Block[] {
  const t = useT()
  const { ask } = useAsk()
  const [fills, setFills] = useState(start)
  const asked = useRef(new Set(start.map((fill) => fill.key)))
  const keys = keysIn(doc)
  const fresh = keys.filter((key) => !asked.current.has(key))
  useEffect(() => {
    if (fresh.length === 0) return
    for (const key of fresh) asked.current.add(key)
    void ask<Fill[]>(`/pages/${page}/blocks?keys=${encodeURIComponent(fresh.join(','))}`, []).then((found) => setFills((held) => [...held, ...found]))
  }, [fresh.join(',')])
  return blocksOf(t, keys, fills, offers)
}
