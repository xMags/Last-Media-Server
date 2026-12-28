import { type FormEvent, useEffect, useState } from 'react'
import type { OutsideView } from '../../api/types'
import { Button, OutsideLink } from '../../controls/buttons'
import { CopyButton } from '../../controls/CopyButton'
import { Confirm, Problem, useSaving } from '../../controls/Dialog'
import { AddressField, CheckAddress, type GuideProps, MoreHelp, Step, Values } from './guide'
import { TunnelState } from './TunnelState'
import type { Outside } from './useOutside'

const CLOUDFLARE = 'https://dash.cloudflare.com/'
const LONGEST_COMMAND = 8192

export function TunnelGuide(props: GuideProps) {
  const { view, outside, isLocked, showsCheck, address, onAddress } = props
  const target = `localhost:${view.port}`
  const service = `http://${target}`
  return (
    <ol className="steps">
      <Step title="Create a tunnel">
        <p>
          In the <OutsideLink href={CLOUDFLARE}>Cloudflare dashboard</OutsideLink>, go to <b>Networking</b>, then{' '}
          <b>Tunnels</b>, and create a <b>Cloudflared</b> tunnel. Every server needs a tunnel of its own.
        </p>
      </Step>
      <Step title="Paste its install command">
        <p>Any of the commands Cloudflare shows. This server takes the token from it and runs the tunnel itself.</p>
        <Token view={view} outside={outside} isLocked={isLocked} />
        <Problem text={view.tunnel.error} />
      </Step>
      <Step title="Add a route">
        <p>
          Open the tunnel, choose <b>Add route</b>, then <b>Published application</b>, and fill it in:
        </p>
        <Values
          values={[
            ['Subdomain', 'media, or any other name'],
            ['Domain', 'Your domain'],
            [
              'Service URL',
              <>
                <span className="code">{service}</span>
                <CopyButton text={service} of="Service URL" />
              </>,
            ],
          ]}
        />
        <MoreHelp>
          <li>If the form has a separate Type, choose HTTP and enter {target} as the URL.</li>
          <li>
            Use one name in front of your domain. A longer one, such as media.home.example.com, needs a paid
            certificate.
          </li>
          <li>Don't put a Cloudflare Access login in front of it. Apps sign in to this server themselves.</li>
        </MoreHelp>
      </Step>
      {showsCheck && (
        <Step title="Check your address">
          <CheckAddress {...props}>
            <AddressField label="Your address" address={address} onAddress={onAddress} />
          </CheckAddress>
        </Step>
      )}
    </ol>
  )
}

interface TokenProps {
  view: OutsideView
  outside: Outside
  isLocked: boolean
}

function Token({ view: { tunnel }, outside, isLocked }: TokenProps) {
  const [isReplacing, setIsReplacing] = useState(false)
  const [isRemoving, setIsRemoving] = useState(false)
  useEffect(() => setIsReplacing(false), [tunnel.tunnelId])

  if (!tunnel.tokenSet || isReplacing) {
    return (
      <TokenForm
        isLocked={isLocked}
        onSave={outside.saveToken}
        onSaved={() => setIsReplacing(false)}
        onCancel={tunnel.tokenSet ? () => setIsReplacing(false) : null}
      />
    )
  }
  return (
    <div className="step-row">
      <TunnelState tunnel={tunnel} />
      {tunnel.tunnelId && <span className="quiet">Tunnel {tunnel.tunnelId.slice(0, 8)}</span>}
      <Button onClick={() => setIsReplacing(true)} disabled={isLocked}>
        Replace
      </Button>
      <Button look="danger" onClick={() => setIsRemoving(true)} disabled={isLocked}>
        Remove
      </Button>
      {isRemoving && (
        <Confirm
          title="Remove this tunnel?"
          text="Nobody reaches this server from outside then. The tunnel stays in your Cloudflare account."
          action="Remove tunnel"
          onConfirm={outside.removeToken}
          onClose={() => setIsRemoving(false)}
        />
      )}
    </div>
  )
}

interface TokenFormProps {
  isLocked: boolean
  onSave: (token: string) => Promise<void>
  onSaved: () => void
  /** Null when there is no token to go back to. */
  onCancel: (() => void) | null
}

function TokenForm({ isLocked, onSave, onSaved, onCancel }: TokenFormProps) {
  const [token, setToken] = useState('')
  const { isBusy, problem, run } = useSaving()
  const save = (event: FormEvent) => {
    event.preventDefault()
    if (token.trim()) void run(() => onSave(token.trim()), onSaved)
  }
  return (
    <form onSubmit={save}>
      <textarea
        className="field code"
        aria-label="Install command or token"
        placeholder="cloudflared service install eyJhIjoi…"
        rows={3}
        maxLength={LONGEST_COMMAND}
        autoComplete="off"
        spellCheck={false}
        value={token}
        onChange={(event) => setToken(event.target.value)}
      />
      <Problem text={problem} />
      <div className="step-row">
        <Button look="main" type="submit" disabled={isLocked || isBusy || !token.trim()}>
          {isBusy ? 'Saving…' : 'Save and connect'}
        </Button>
        {onCancel && <Button onClick={onCancel}>Cancel</Button>}
      </div>
    </form>
  )
}
