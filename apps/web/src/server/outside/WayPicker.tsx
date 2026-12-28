import type { OutsideMode, OutsideView } from '../../api/types'
import { pausedLine } from '../../library/outside'

const WAYS: Array<{ mode: OutsideMode; name: string; about: string }> = [
  { mode: 'off', name: 'Home network only', about: 'Apps reach this server only at home.' },
  {
    mode: 'tunnel',
    name: 'Cloudflare Tunnel',
    about: 'No changes to your router. Needs a domain on Cloudflare, which may limit streaming of large videos.',
  },
  {
    mode: 'proxy',
    name: 'My own reverse proxy',
    about: 'Your router forwards ports 80 and 443 to Caddy or Nginx.',
  },
]

interface WayPickerProps {
  view: OutsideView
  chosen: OutsideMode
  disabled: boolean
  onChange: (mode: OutsideMode) => void
}

/** Every way in with what it asks for, because all three have to be read to choose one. */
export function WayPicker({ view, chosen, disabled, onChange }: WayPickerProps) {
  return (
    <div className="box settings" role="radiogroup" aria-label="Outside access">
      {WAYS.map(({ mode, name, about }) => {
        const paused = pausedLine(view, mode)
        return (
          <label key={mode} className="way">
            <input
              type="radio"
              name="way-in"
              checked={chosen === mode}
              disabled={disabled}
              onChange={() => onChange(mode)}
            />
            <span>
              {name}
              <span className="hint">{about}</span>
            </span>
            {paused && <span className="way-paused">{paused}</span>}
          </label>
        )
      })}
    </div>
  )
}
