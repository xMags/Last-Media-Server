import { useEffect, useState } from 'react'
import type { OutsideMode, OutsideView } from '../../api/types'
import { usePlace } from '../../app/router'
import { Button, TextLink } from '../../controls/buttons'
import { Problem, useSaving } from '../../controls/Dialog'
import { Section } from '../../controls/panels'
import { FILL_IN_HERE, domainHere, withoutScheme } from '../../library/outside'
import { useIsAway } from '../../state/session'
import { ProxyGuide } from './ProxyGuide'
import { TunnelGuide } from './TunnelGuide'
import { type Outside, useOutside } from './useOutside'
import { WayPicker } from './WayPicker'
import { WorkingAddress } from './WorkingAddress'

export function OutsidePage() {
  const outside = useOutside()
  const { view } = outside
  const { isBusy, problem, run } = useSaving()
  const isAway = useIsAway()
  /** Marked at once, while the server still changes over to it. */
  const [chosen, setChosen] = useState<OutsideMode | null>(null)

  const choose = async (mode: OutsideMode) => {
    if (isBusy) return
    setChosen(mode)
    await run(() => outside.setMode(mode))
    setChosen(null)
  }
  return (
    <Section
      isPage
      title="Outside access"
      about="Use this server away from home, at a domain of your own."
    >
      <Problem text={outside.problem ?? problem} />
      {view && (
        <>
          <WayPicker
            view={view}
            chosen={chosen ?? view.mode}
            disabled={isAway}
            onChange={(mode) => void choose(mode)}
          />
          {view.mode !== 'off' && <Way key={view.mode} view={view} outside={outside} isLocked={isAway} />}
        </>
      )}
    </Section>
  )
}

interface WayProps {
  view: OutsideView
  outside: Outside
  isLocked: boolean
}

/** The address when there is one, and the steps to get there, which are folded away by then. */
function Way({ view, outside, isLocked }: WayProps) {
  const [address, setAddress] = useAddressField(view.outsideUrl)
  const [isChanging, setIsChanging] = useState(false)
  const [isOpen, setIsOpen] = useState(false)

  const isWorking = view.outsideUrl !== '' && !isChanging
  // The steps are done once the address changes, whoever changed it.
  useEffect(() => {
    setIsChanging(false)
    setIsOpen(false)
  }, [view.outsideUrl])

  const Guide = view.mode === 'tunnel' ? TunnelGuide : ProxyGuide
  return (
    <>
      {isWorking && (
        <WorkingAddress
          view={view}
          outside={outside}
          isLocked={isLocked}
          onChange={() => setIsChanging(true)}
        />
      )}
      {view.outsideUrl !== '' && (
        <div className="steps-toggle">
          {isWorking ? (
            <TextLink aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
              {isOpen ? 'Hide the setup steps' : 'Show the setup steps'}
            </TextLink>
          ) : (
            <Button onClick={() => setIsChanging(false)}>Keep the current address</Button>
          )}
        </div>
      )}
      {(!isWorking || isOpen) && (
        <>
          <h2 className="steps-heading">
            {view.mode === 'tunnel' ? 'Set up the Cloudflare Tunnel' : 'Set up your reverse proxy'}
          </h2>
          <Guide
            view={view}
            outside={outside}
            isLocked={isLocked}
            address={address}
            onAddress={setAddress}
            showsCheck={!isWorking}
            onChecked={() => setIsChanging(false)}
          />
        </>
      )}
    </>
  )
}

/** Starts with the address in use, or with the domain this page is open at when a link asks for that. */
function useAddressField(inUse: string) {
  const asksForHere = new URLSearchParams(usePlace().query).has(FILL_IN_HERE)
  const here = asksForHere ? domainHere(window.location) : null
  const [address, setAddress] = useState(withoutScheme(here ?? inUse))
  useEffect(() => {
    if (inUse) setAddress((typed) => typed || withoutScheme(inUse))
  }, [inUse])
  return [address, setAddress] as const
}
