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

export const FolderIcon = () => (
  <Outline>
    <path d="M3 6.5C3 5.7 3.7 5 4.5 5H9L11.5 7.5H19.5C20.3 7.5 21 8.2 21 9V17.5C21 18.3 20.3 19 19.5 19H4.5C3.7 19 3 18.3 3 17.5V6.5Z" />
  </Outline>
)

export const KeyIcon = () => (
  <Outline>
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
