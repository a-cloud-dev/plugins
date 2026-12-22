import { Link, usePage } from '@inertiajs/react'

export function InstanceMark() {
  const instance = usePage().props.instance
  if (!instance?.logoVersion) return null
  return (
    <Link href="/home" aria-label={instance.name} className="flex h-control shrink-0 items-center rounded-md px-1 outline-none focus-visible:ring-2 focus-visible:ring-ring/40">
      <img src={`/instance/logo?v=${instance.logoVersion}`} alt="" className="size-6 object-contain" />
    </Link>
  )
}
