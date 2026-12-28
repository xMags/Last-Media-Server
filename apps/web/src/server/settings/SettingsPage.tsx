import { PasswordSetting } from '../../account/PasswordSetting'
import { SignOutSetting } from '../../account/SignOutSetting'
import { ThemeSetting } from '../../account/ThemeSetting'
import { VersionSetting } from '../../account/VersionSetting'
import type { Settings } from '../../api/types'
import { usePageWidth } from '../../app/page'
import { Problem } from '../../controls/Dialog'
import type { Choice } from '../../controls/fields'
import { ClockIcon, FolderIcon, NewFilesIcon, PlugIcon, ShieldIcon, TagIcon } from '../../controls/icons'
import { Section, Setting, SwitchSetting, TextSetting } from '../../controls/panels'
import { LONGEST_NAME } from '../../library/limits'
import { useIsAway } from '../../state/session'
import { changeSettings, useSettings } from '../../state/settings'
import { ChoiceSetting } from './ChoiceSetting'
import { MusicCountrySetting } from './MusicCountrySetting'
import { TmdbKeySetting } from './TmdbKeySetting'
import { useSettingChange } from './useSettingChange'

const FULL_SCANS: Array<Choice<number>> = [
  { value: 1, name: 'Every hour' },
  { value: 6, name: 'Every 6 hours' },
  { value: 12, name: 'Every 12 hours' },
  { value: 24, name: 'Every day' },
  { value: 168, name: 'Every week' },
  { value: 0, name: 'Only when I ask' },
]

export function SettingsPage() {
  const { settings, problem } = useSettings()
  const isAway = useIsAway()
  return (
    <>
      <Section isPage title="Settings">
        <Problem text={settings ? null : problem} />
        {settings && <ServerSettings settings={settings} isLocked={isAway} />}
      </Section>
      <Section title="You and this browser">
        <div className="box settings">
          <ThemeSetting />
          <PasswordSetting />
          <SignOutSetting />
        </div>
      </Section>
    </>
  )
}

/** Each one saves by itself. */
function ServerSettings({ settings, isLocked }: { settings: Settings; isLocked: boolean }) {
  const { isNarrow } = usePageWidth()
  return (
    <div className="box settings">
      <TextSetting
        icon={<TagIcon />}
        label="Server name"
        hint="Shown in apps"
        maxLength={LONGEST_NAME}
        value={settings.serverName}
        disabled={isLocked}
        onSave={(serverName) => changeSettings({ serverName })}
      />
      <WatchFolders isOn={settings.watchFolders} isLocked={isLocked} />
      <ChoiceSetting
        icon={<ClockIcon />}
        label="Full scan"
        hint="Finds changes on network drives that don't report them."
        choices={FULL_SCANS}
        value={settings.rescanHours}
        isLocked={isLocked}
        onSave={(rescanHours) => changeSettings({ rescanHours })}
      />
      <MusicCountrySetting />
      <TmdbKeySetting state={settings.tmdbKey} isLocked={isLocked} />
      <BehindProxy settings={settings} isLocked={isLocked} />
      {settings.mediaRoot && (
        <Setting icon={<FolderIcon size={18} />} label="Media folder">
          {settings.mediaRoot}
        </Setting>
      )}
      <Setting icon={<PlugIcon />} label="Port">
        {settings.port}
      </Setting>
      {/* In a wide window the list of the Server pages tells it. */}
      {isNarrow && <VersionSetting />}
    </div>
  )
}

function WatchFolders({ isOn, isLocked }: { isOn: boolean; isLocked: boolean }) {
  const { isBusy, problem, change } = useSettingChange()
  return (
    <SwitchSetting
      icon={<NewFilesIcon />}
      label="Notice new files straight away"
      isOn={isOn}
      problem={problem}
      disabled={isLocked || isBusy}
      onChange={(watchFolders) => change({ watchFolders })}
    />
  )
}

function BehindProxy({ settings, isLocked }: { settings: Settings; isLocked: boolean }) {
  const { isBusy, problem, change } = useSettingChange()
  // Choosing the owner's own proxy as the way in already says so.
  const isCertain = settings.outsideMode === 'proxy'
  return (
    <SwitchSetting
      icon={<ShieldIcon />}
      label="Behind a proxy at home"
      hint="Lets the server see the address of each visitor instead of the proxy's."
      isOn={settings.behindProxy || isCertain}
      problem={problem}
      disabled={isLocked || isBusy || isCertain}
      onChange={(behindProxy) => change({ behindProxy })}
    />
  )
}
