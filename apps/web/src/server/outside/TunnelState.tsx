import type { OutsideView } from '../../api/types'

type Tunnel = OutsideView['tunnel']

const STATES: Record<Tunnel['state'], { text: string; tone: 'plain' | 'warn' | 'problem' }> = {
  off: { text: 'Off', tone: 'plain' },
  starting: { text: 'Connecting', tone: 'warn' },
  connected: { text: 'Connected', tone: 'plain' },
  retrying: { text: 'Not connected', tone: 'problem' },
  failed: { text: "Can't start", tone: 'problem' },
}

export function TunnelState({ tunnel }: { tunnel: Tunnel }) {
  if (!tunnel.isAllowed) return <span className="warn">Needs your permission</span>
  const { text, tone } = STATES[tunnel.state]
  return <span className={tone}>{text}</span>
}
