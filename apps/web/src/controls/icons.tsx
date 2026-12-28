import type { ReactNode } from 'react'

/** Drawn on a grid of 24, in the colour of the text around them. */
interface IconProps {
  size?: number
}

function Outline({ size = 16, width = 1.7, children }: IconProps & { width?: number; children: ReactNode }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={width}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  )
}

export const SearchIcon = () => (
  <Outline size={15} width={1.9}>
    <circle cx="10.5" cy="10.5" r="6.5" />
    <path d="M15.5 15.5L21 21" />
  </Outline>
)

export const BackIcon = () => (
  <Outline size={14} width={2}>
    <path d="M15 5L8 12L15 19" />
  </Outline>
)

export const ForwardIcon = () => (
  <Outline size={14} width={2}>
    <path d="M9 5L16 12L9 19" />
  </Outline>
)

export const PostersIcon = () => (
  <Outline width={2}>
    <rect x="3" y="3" width="7.5" height="7.5" rx="1.5" />
    <rect x="13.5" y="3" width="7.5" height="7.5" rx="1.5" />
    <rect x="3" y="13.5" width="7.5" height="7.5" rx="1.5" />
    <rect x="13.5" y="13.5" width="7.5" height="7.5" rx="1.5" />
  </Outline>
)

export const ListIcon = () => (
  <Outline width={2}>
    <path d="M3 6H21M3 12H21M3 18H21" />
  </Outline>
)

export const ScanIcon = () => (
  <Outline>
    <path d="M20 12A8 8 0 1 1 17.6 6.3M20 4V8.5H15.5" />
  </Outline>
)

export const StopIcon = () => (
  <Outline>
    <rect x="6" y="6" width="12" height="12" rx="2" />
  </Outline>
)

export const EditIcon = () => (
  <Outline>
    <path d="M4 20H8L19 9L15 5L4 16V20M12.5 7.5L16.5 11.5" />
  </Outline>
)

export const TrashIcon = () => (
  <Outline>
    <path d="M4 7H20M9 7V4.5H15V7M6.5 7L7.5 20H16.5L17.5 7M10 11V16M14 11V16" />
  </Outline>
)

export const UpIcon = ({ size }: IconProps) => (
  <Outline size={size} width={2}>
    <path d="M12 20V4M5 11L12 4L19 11" />
  </Outline>
)

export const DownIcon = ({ size }: IconProps) => (
  <Outline size={size} width={2}>
    <path d="M12 4V20M5 13L12 20L19 13" />
  </Outline>
)

export const ChevronIcon = () => (
  <Outline size={12} width={2.6}>
    <path d="M4 9L12 17L20 9" />
  </Outline>
)

export const CheckIcon = ({ size }: IconProps) => (
  <Outline size={size} width={2.4}>
    <path d="M5 12.7L9.8 18L19.5 6.7" />
  </Outline>
)

export const CloseIcon = () => (
  <Outline>
    <path d="M6 6L18 18M18 6L6 18" />
  </Outline>
)

export const FolderIcon = ({ size }: IconProps) => (
  <Outline size={size}>
    <path d="M3 6.5C3 5.7 3.7 5 4.5 5H9L11.5 7.5H19.5C20.3 7.5 21 8.2 21 9V17.5C21 18.3 20.3 19 19.5 19H4.5C3.7 19 3 18.3 3 17.5V6.5Z" />
  </Outline>
)

export const KeyIcon = ({ size }: IconProps) => (
  <Outline size={size}>
    <circle cx="8" cy="15.5" r="4" />
    <path d="M11 12.5L19.5 4M16 7.5L19 10.5" />
  </Outline>
)

export const LibrariesIcon = () => (
  <Outline size={18}>
    <path d="M4 4V20M9 4V20M14 4.8L18.5 19.6" />
  </Outline>
)

export const PeopleIcon = () => (
  <Outline size={18}>
    <circle cx="9" cy="8" r="3.5" />
    <path d="M2.5 19.5C2.5 16 5.3 13.8 9 13.8S15.5 16 15.5 19.5M15.5 4.8A3.5 3.5 0 0 1 15.5 11.2M18 14.4C20.2 15.2 21.5 17 21.5 19.5" />
  </Outline>
)

export const AddonsIcon = () => (
  <Outline size={18}>
    <rect x="3.5" y="3.5" width="7" height="7" rx="1.5" />
    <rect x="3.5" y="13.5" width="7" height="7" rx="1.5" />
    <rect x="13.5" y="13.5" width="7" height="7" rx="1.5" />
    <path d="M17 3.5V10.5M13.5 7H20.5" />
  </Outline>
)

export const GlobeIcon = () => (
  <Outline size={18}>
    <circle cx="12" cy="12" r="8.5" />
    <path d="M3.5 12H20.5M12 3.5C14.6 6 15.8 9 15.8 12S14.6 18 12 20.5C9.4 18 8.2 15 8.2 12S9.4 6 12 3.5Z" />
  </Outline>
)

export const SettingsIcon = () => (
  <Outline size={18}>
    <path d="M4 7H13M19 7H20M4 17H5M11 17H20" />
    <circle cx="16" cy="7" r="3" />
    <circle cx="8" cy="17" r="3" />
  </Outline>
)

/** Beside the options of the settings, all of one size. */
export const ChartsIcon = () => (
  <Outline size={18}>
    <path d="M5 20V13M12 20V4.5M19 20V9" />
  </Outline>
)

export const ClockIcon = () => (
  <Outline size={18}>
    <circle cx="12" cy="12" r="8.5" />
    <path d="M12 7V12L15.5 14" />
  </Outline>
)

export const HomeIcon = () => (
  <Outline size={18}>
    <path d="M3.5 11.5L12 4.5L20.5 11.5M6 9.5V19.5H18V9.5" />
  </Outline>
)

export const InfoIcon = () => (
  <Outline size={18}>
    <circle cx="12" cy="12" r="8.5" />
    <path d="M12 11V16M12 7.9V8" />
  </Outline>
)

export const LockIcon = () => (
  <Outline size={18}>
    <rect x="5" y="10.5" width="14" height="9.5" rx="2" />
    <path d="M8 10.5V8A4 4 0 0 1 16 8V10.5" />
  </Outline>
)

export const MoonIcon = () => (
  <Outline size={18}>
    <path d="M19.5 14.2A8 8 0 1 1 9.8 4.5A6.3 6.3 0 0 0 19.5 14.2Z" />
  </Outline>
)

export const NewFilesIcon = () => (
  <Outline size={18}>
    <path d="M3 6.5C3 5.7 3.7 5 4.5 5H9L11.5 7.5H19.5C20.3 7.5 21 8.2 21 9V17.5C21 18.3 20.3 19 19.5 19H4.5C3.7 19 3 18.3 3 17.5V6.5ZM12 10.5V16M9.2 13.25H14.8" />
  </Outline>
)

export const PersonIcon = () => (
  <Outline size={18}>
    <circle cx="12" cy="8" r="3.7" />
    <path d="M5 20C5 16.3 8 14 12 14S19 16.3 19 20" />
  </Outline>
)

export const PictureIcon = () => (
  <Outline size={18}>
    <rect x="3.5" y="5" width="17" height="14" rx="2" />
    <circle cx="8.8" cy="9.8" r="1.5" />
    <path d="M4 17.5L10 12.5L13.5 15.5L16.5 13L20.5 16.5" />
  </Outline>
)

export const PlugIcon = () => (
  <Outline size={18}>
    <path d="M9 3.5V8M15 3.5V8M6.5 8H17.5V11A5.5 5.5 0 0 1 6.5 11ZM12 16.5V20.5" />
  </Outline>
)

export const PowerIcon = () => (
  <Outline size={18}>
    <path d="M12 3.5V11.5M7.2 6.5A7.7 7.7 0 1 0 16.8 6.5" />
  </Outline>
)

export const ServerIcon = () => (
  <Outline size={18}>
    <rect x="4" y="4.5" width="16" height="6.5" rx="1.5" />
    <rect x="4" y="13" width="16" height="6.5" rx="1.5" />
    <path d="M7.7 7.75H7.8M7.7 16.25H7.8" />
  </Outline>
)

export const ShieldIcon = () => (
  <Outline size={18}>
    <path d="M12 3.5L19 6V11.5C19 16 16 19 12 20.5C8 19 5 16 5 11.5V6Z" />
  </Outline>
)

export const TagIcon = () => (
  <Outline size={18}>
    <path d="M4 5V11.2L12.8 20L20 12.8L11.2 4H5A1 1 0 0 0 4 5Z" />
    <circle cx="8.3" cy="8.3" r="1.2" />
  </Outline>
)

export const GripIcon = () => (
  <svg width="10" height="16" viewBox="0 0 10 16" fill="currentColor" aria-hidden="true">
    <circle cx="2.5" cy="3" r="1.3" />
    <circle cx="7.5" cy="3" r="1.3" />
    <circle cx="2.5" cy="8" r="1.3" />
    <circle cx="7.5" cy="8" r="1.3" />
    <circle cx="2.5" cy="13" r="1.3" />
    <circle cx="7.5" cy="13" r="1.3" />
  </svg>
)

export const PlayIcon = () => (
  <svg width="11" height="12" viewBox="0 0 11 12" fill="currentColor" aria-hidden="true">
    <path d="M1 .8V11.2L10.2 6Z" />
  </svg>
)
