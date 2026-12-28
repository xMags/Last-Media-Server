import { useState } from 'react'
import type { LinkedService } from '../../api/types'

/** The picture an add-on calls its own, or its first letter. */
export function AddonLogo({ addon, size }: { addon: LinkedService; size: number }) {
  const [failed, setFailed] = useState<string | null>(null)
  const style = { width: size, height: size }
  if (!addon.logo || failed === addon.logo) {
    return (
      <span className="addon-logo" style={style} aria-hidden="true">
        {addon.name.trim().charAt(0).toUpperCase()}
      </span>
    )
  }
  return (
    <img
      className="addon-logo"
      style={style}
      src={addon.logo}
      alt=""
      loading="lazy"
      draggable={false}
      referrerPolicy="no-referrer"
      onError={() => setFailed(addon.logo)}
    />
  )
}
