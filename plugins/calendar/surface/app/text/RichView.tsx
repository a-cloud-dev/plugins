import { createElement, type ReactNode } from 'react'
import { CopyIcon, ExternalLinkIcon } from 'lucide-react'
import { openAddress } from '@/host/link'
import { useEnv } from '../state/env'
import { copyText } from '../ui/copy'
import { canOpen, piecesOf } from '../ui/links'
import { parseRich, type Rich } from './rich'

const LISTS: Readonly<Record<string, string>> = { ul: 'list-disc pl-5', ol: 'list-decimal pl-5' }

export function OpenLink({ address, children }: { address: string; children: ReactNode }) {
  const { t } = useEnv()
  const isOpened = canOpen(address)
  const follow = () => (isOpened ? void openAddress(address).catch(() => copyText(address, t)) : copyText(address, t))
  const IconOf = isOpened ? ExternalLinkIcon : CopyIcon
  return (
    <button type="button" role={isOpened ? 'link' : undefined} title={address} aria-label={`${t(isOpened ? 'cal.openLink' : 'cal.copyLink')}: ${address}`} onClick={follow} className="cursor-pointer rounded-sm text-left break-all text-primary underline underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-ring/40">
      {children}
      <IconOf className="ml-1 inline size-3" aria-hidden />
    </button>
  )
}

export function Linked({ text }: { text: string }) {
  return piecesOf(text).map((piece, index) => (piece.isLink ? <OpenLink key={index} address={piece.text}>{piece.text}</OpenLink> : <span key={index}>{piece.text}</span>))
}

function drawn(nodes: readonly Rich[]): ReactNode[] {
  return nodes.map((node, index) => {
    if (typeof node === 'string') return <Linked key={index} text={node} />
    if (node.tag === 'br') return <br key={index} />
    if (node.tag === 'a') return node.href ? <OpenLink key={index} address={node.href}>{node.children.length > 0 ? plain(node.children) : node.href}</OpenLink> : <span key={index}>{drawn(node.children)}</span>
    return createElement(node.tag, { key: index, className: LISTS[node.tag] }, ...drawn(node.children))
  })
}

function plain(nodes: readonly Rich[]): string {
  return nodes.map((node) => (typeof node === 'string' ? node : plain(node.children))).join('')
}

export function RichView({ html }: { html: string }) {
  return <div className="min-w-0 break-words">{drawn(parseRich(html))}</div>
}
