import { createElement, type ReactNode } from 'react'
import { CopyIcon } from 'lucide-react'
import { useEnv } from '../state/env'
import { copyText } from '../ui/copy'
import { piecesOf } from '../ui/links'
import { parseRich, type Rich } from './rich'

const LISTS: Readonly<Record<string, string>> = { ul: 'list-disc pl-5', ol: 'list-decimal pl-5' }

export function CopyLink({ address, children }: { address: string; children: ReactNode }) {
  const { t } = useEnv()
  return (
    <button type="button" title={address} aria-label={`${t('cal.copyLink')}: ${address}`} onClick={() => copyText(address, t)} className="cursor-pointer rounded-sm text-left break-all text-primary underline underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-ring/40">
      {children}
      <CopyIcon className="ml-1 inline size-3" aria-hidden />
    </button>
  )
}

export function Linked({ text }: { text: string }) {
  return piecesOf(text).map((piece, index) => (piece.isLink ? <CopyLink key={index} address={piece.text}>{piece.text}</CopyLink> : <span key={index}>{piece.text}</span>))
}

function drawn(nodes: readonly Rich[]): ReactNode[] {
  return nodes.map((node, index) => {
    if (typeof node === 'string') return <Linked key={index} text={node} />
    if (node.tag === 'br') return <br key={index} />
    if (node.tag === 'a') return node.href ? <CopyLink key={index} address={node.href}>{node.children.length > 0 ? plain(node.children) : node.href}</CopyLink> : <span key={index}>{drawn(node.children)}</span>
    return createElement(node.tag, { key: index, className: LISTS[node.tag] }, ...drawn(node.children))
  })
}

function plain(nodes: readonly Rich[]): string {
  return nodes.map((node) => (typeof node === 'string' ? node : plain(node.children))).join('')
}

export function RichView({ html }: { html: string }) {
  return <div className="min-w-0 break-words">{drawn(parseRich(html))}</div>
}
