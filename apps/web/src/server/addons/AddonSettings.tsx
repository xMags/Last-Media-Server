import { useState } from 'react'
import type { LinkedServiceDetail } from '../../api/types'
import { Button, OutsideLink, TextLink } from '../../controls/buttons'
import { GlobeIcon, HomeIcon, PictureIcon, PowerIcon, ServerIcon, TagIcon } from '../../controls/icons'
import { Setting, SwitchSetting, TextSetting } from '../../controls/panels'
import { hasLinks, homeRows, takesKey } from '../../library/addons'
import { LONGEST_ADDRESS, LONGEST_NAME } from '../../library/limits'
import { AddressDialog } from './AddressDialog'

type Turned = { enabled: boolean } | { hideCatalogs: boolean } | { relayed: boolean } | { logo: '' }
type Typed = { name: string } | { logo: string }

interface AddonSettingsProps {
  addon: LinkedServiceDetail
  isLocked: boolean
  /** For switches, which wait while a change is saved. */
  onTurn: (change: Turned) => void
  /** For text, which says itself what is wrong with it. */
  onSave: (change: Typed) => Promise<void>
  /** After its address changed. */
  onChanged: () => Promise<void>
}

export function AddonSettings({ addon, isLocked, onTurn, onSave, onChanged }: AddonSettingsProps) {
  const [isMoving, setIsMoving] = useState(false)
  const rows = homeRows(addon)
  return (
    <div className="box settings">
      <SwitchSetting
        icon={<PowerIcon />}
        label="Use this add-on"
        isOn={addon.enabled}
        disabled={isLocked}
        onChange={(enabled) => onTurn({ enabled })}
      />
      {rows && (
        <SwitchSetting
          icon={<HomeIcon />}
          label="Show on Home"
          hint={rows === 'catalogues' ? 'Its catalogues, as rows in Halo' : 'Its rows, below your own music'}
          isOn={!addon.hideCatalogs}
          disabled={isLocked}
          onChange={(isShown) => onTurn({ hideCatalogs: !isShown })}
        />
      )}
      {hasLinks(addon) && (
        <SwitchSetting
          icon={<ServerIcon />}
          label="Play through this server"
          hint="Apps never see its links, which may hold a personal key. Uses this server's internet connection."
          isOn={addon.relayed}
          disabled={isLocked}
          onChange={(relayed) => onTurn({ relayed })}
        />
      )}
      <TextSetting
        icon={<TagIcon />}
        label="Name"
        value={addon.name}
        maxLength={LONGEST_NAME}
        disabled={isLocked}
        onSave={(name) => onSave({ name })}
      />
      <TextSetting
        icon={<PictureIcon />}
        label="Logo"
        hint={addon.customLogo && <OwnLogo addon={addon} isLocked={isLocked} onTurn={onTurn} />}
        placeholder="Address of a picture"
        inputMode="url"
        maxLength={LONGEST_ADDRESS}
        value={addon.customLogo ? (addon.logo ?? '') : ''}
        disabled={isLocked}
        onSave={(logo) => onSave({ logo })}
      />
      <Setting icon={<GlobeIcon />} label="Address" hint={addon.address}>
        {addon.configureUrl && <OutsideLink href={addon.configureUrl}>Configure</OutsideLink>}
        <Button onClick={() => setIsMoving(true)} disabled={isLocked}>
          {takesKey(addon) ? 'Change address or key' : 'Change address'}
        </Button>
      </Setting>
      {isMoving && (
        <AddressDialog addon={addon} onChanged={onChanged} onClose={() => setIsMoving(false)} />
      )}
    </div>
  )
}

type OwnLogoProps = Pick<AddonSettingsProps, 'addon' | 'isLocked' | 'onTurn'>

function OwnLogo({ addon, isLocked, onTurn }: OwnLogoProps) {
  return (
    <TextLink disabled={isLocked} onClick={() => onTurn({ logo: '' })}>
      {addon.addon?.logo ? "Use the add-on's own" : 'Remove'}
    </TextLink>
  )
}
