import React, { useId } from 'react';
import './kit-icons.css';

export interface KitIconProps extends React.SVGProps<SVGSVGElement> {
  size?: number;
  active?: boolean;
  loading?: boolean;
  dragHover?: boolean;
}

export function LogoDropIcon({ size = 20, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  const uid = useId();
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <defs><linearGradient id={`kf-logo-grad-${uid}`} x1="4" y1="2" x2="20" y2="22" gradientUnits="userSpaceOnUse"><stop offset="0%" stopColor="#22D3EE"/><stop offset="52%" stopColor="#06B6D4"/><stop offset="100%" stopColor="#6366F1"/></linearGradient><clipPath id={`kf-logo-clip-${uid}`}><path d="M12 2.5C12 2.5 5 10.2 5 14.8C5 18.7 8.13 21.5 12 21.5C15.87 21.5 19 18.7 19 14.8C19 10.2 12 2.5 12 2.5Z"/></clipPath></defs><path d="M12 2.5C12 2.5 5 10.2 5 14.8C5 18.7 8.13 21.5 12 21.5C15.87 21.5 19 18.7 19 14.8C19 10.2 12 2.5 12 2.5Z" fill={`url(#kf-logo-grad-${uid})`} fillOpacity="0.22" stroke={`url(#kf-logo-grad-${uid})`}/><g clipPath={`url(#kf-logo-clip-${uid})`}><path className="kf-part kf-logo-wave" d="M2.5 15.2C5.2 13.4 7.8 13.4 10.5 15.2C13.2 17 15.8 17 18.5 15.2C20.2 14.1 21.5 14.1 22.5 14.8" stroke={`url(#kf-logo-grad-${uid})`} strokeWidth="1.75"/><path className="kf-part kf-logo-glint" d="M9.2 10.4C8.4 11.7 8 13.1 8.1 14.4" stroke="#ECFEFF" strokeOpacity="0.7" strokeWidth="1.4"/></g>
    </svg>
  );
}

export function PinIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-pin-body"><path className="kf-part kf-pin-head" d="M9 3.5H15L14 9.5L17.5 13V14.5H6.5V13L10 9.5L9 3.5Z" fill="currentColor" fillOpacity="0.16"/><path d="M12 14.5V21"/></g>
    </svg>
  );
}

export function PinOffIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M9.5 3.5H15L14.2 8.5" fill="currentColor" fillOpacity="0.12"/><path d="M16.4 14.5H6.5V13L9.6 9.9"/><path d="M12 14.5V21"/><path className="kf-part kf-pin-slash" d="M3.5 3.5L20.5 20.5"/>
    </svg>
  );
}

export function ScreenOcrIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor" fillOpacity="0.14" stroke="none"/><path className="kf-part kf-ocr-tl" d="M3 7.5V5C3 3.9 3.9 3 5 3H7.5"/><path className="kf-part kf-ocr-tr" d="M16.5 3H19C20.1 3 21 3.9 21 5V7.5"/><path className="kf-part kf-ocr-bl" d="M3 16.5V19C3 20.1 3.9 21 5 21H7.5"/><path className="kf-part kf-ocr-br" d="M16.5 21H19C20.1 21 21 20.1 21 19V16.5"/><path d="M8.5 8.5H15.5M12 8.5V15.5M10.2 15.5H13.8"/><line className="kf-part kf-ocr-beam" x1="5.5" y1="12" x2="18.5" y2="12" stroke="#22D3EE" strokeWidth="1.6"/>
    </svg>
  );
}

export function ChangelogIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-changelog-body"><path d="M7 3.5H17C18.1 3.5 19 4.4 19 5.5V18.5C19 19.6 18.1 20.5 17 20.5H7C5.9 20.5 5 19.6 5 18.5V5.5C5 4.4 5.9 3.5 7 3.5Z" fill="currentColor" fillOpacity="0.16"/><line className="kf-part kf-changelog-top" x1="8.5" y1="8.2" x2="15.5" y2="8.2"/><line x1="8.5" y1="12" x2="15.5" y2="12"/><line x1="8.5" y1="15.8" x2="12.8" y2="15.8"/></g>
    </svg>
  );
}

export function SettingsIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-gear"><path d="M12 3L13.5 4.8L15.8 4.4L16.6 6.6L18.8 7.4L18.4 9.7L20.2 11.2V12.8L18.4 14.3L18.8 16.6L16.6 17.4L15.8 19.6L13.5 19.2L12 21L10.5 19.2L8.2 19.6L7.4 17.4L5.2 16.6L5.6 14.3L3.8 12.8V11.2L5.6 9.7L5.2 7.4L7.4 6.6L8.2 4.4L10.5 4.8L12 3Z" fill="currentColor" fillOpacity="0.16"/><path d="M12 9C12 9 9.7 11.4 9.7 12.8C9.7 14.1 10.7 15 12 15C13.3 15 14.3 14.1 14.3 12.8C14.3 11.4 12 9 12 9Z"/></g>
    </svg>
  );
}

export function SupportHeartIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path className="kf-part kf-heart" d="M12 20.2C12 20.2 4 14.9 4 9.4C4 6.7 6.1 4.6 8.7 4.6C10.2 4.6 11.4 5.4 12 6.5C12.6 5.4 13.8 4.6 15.3 4.6C17.9 4.6 20 6.7 20 9.4C20 14.9 12 20.2 12 20.2Z" fill="currentColor" fillOpacity="0.22"/>
    </svg>
  );
}

export function WinMinimizeIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <line className="kf-part kf-min-bar" x1="5" y1="12" x2="19" y2="12"/>
    </svg>
  );
}

export function WinCloseIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-close-x"><path d="M6 6L18 18"/><path d="M18 6L6 18"/></g>
    </svg>
  );
}

export function DropzoneHeroIcon({ size = 48, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  const uid = useId();
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 48 48"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <defs><linearGradient id={`kf-hero-grad-${uid}`} x1="8" y1="6" x2="40" y2="42" gradientUnits="userSpaceOnUse"><stop offset="0%" stopColor="#22D3EE"/><stop offset="55%" stopColor="#06B6D4"/><stop offset="100%" stopColor="#6366F1"/></linearGradient></defs><circle className="kf-part kf-drop-orbit" cx="24" cy="24" r="20.5" stroke={`url(#kf-hero-grad-${uid})`} strokeOpacity="0.45" strokeDasharray="4 5" strokeWidth="1.4"/><g className="kf-part kf-drop-float"><path className="kf-part kf-drop-glow" d="M24 8.5C24 8.5 12 20.8 12 28.2C12 34.8 17.4 40 24 40C30.6 40 36 34.8 36 28.2C36 20.8 24 8.5 24 8.5Z" fill={`url(#kf-hero-grad-${uid})`} fillOpacity="0.16" stroke="none"/><path className="kf-part kf-drop-shell" d="M24 8.5C24 8.5 12 20.8 12 28.2C12 34.8 17.4 40 24 40C30.6 40 36 34.8 36 28.2C36 20.8 24 8.5 24 8.5Z" stroke={`url(#kf-hero-grad-${uid})`} strokeWidth="1.9"/><g className="kf-part kf-drop-arrow"><path d="M24 20V31.5" stroke="#ECFEFF" strokeWidth="2"/><path d="M19.5 27.5L24 32L28.5 27.5" stroke="#22D3EE" strokeWidth="2"/></g></g>
    </svg>
  );
}

export function FolderOpenIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M3 7.5C3 6.4 3.9 5.5 5 5.5H9.2L11 7.8H18.5C19.6 7.8 20.5 8.7 20.5 9.8V11.5H3V7.5Z"/><path className="kf-part kf-folder-flap" d="M3 11H21L19.6 18.2C19.4 19.2 18.6 19.8 17.6 19.8H5.8C4.8 19.8 4 19.1 3.8 18.1L3 11Z" fill="currentColor" fillOpacity="0.16"/>
    </svg>
  );
}

export function PlusIcon({ size = 12, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-plus"><path d="M12 5V19"/><path d="M5 12H19"/></g>
    </svg>
  );
}

export function TrashIcon({ size = 12, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-trash-lid"><path d="M4.5 6.5H19.5"/><path d="M9.5 6.5V4.8C9.5 4.1 10.1 3.5 10.8 3.5H13.2C13.9 3.5 14.5 4.1 14.5 4.8V6.5"/></g><path d="M6.5 6.5L7.4 18.8C7.5 19.8 8.3 20.5 9.3 20.5H14.7C15.7 20.5 16.5 19.8 16.6 18.8L17.5 6.5" fill="currentColor" fillOpacity="0.16"/><path d="M10.2 10.5V16.5M13.8 10.5V16.5"/>
    </svg>
  );
}

export function GripHandleIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-grip-top" fill="currentColor" stroke="none"><circle cx="9" cy="6.5" r="1.4"/><circle cx="15" cy="6.5" r="1.4"/></g><g fill="currentColor" stroke="none"><circle cx="9" cy="12" r="1.4"/><circle cx="15" cy="12" r="1.4"/></g><g className="kf-part kf-grip-bot" fill="currentColor" stroke="none"><circle cx="9" cy="17.5" r="1.4"/><circle cx="15" cy="17.5" r="1.4"/></g>
    </svg>
  );
}

export function ArrowUpIcon({ size = 12, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-arrow-up"><path d="M12 18.5V6"/><path d="M7 10.5L12 5.5L17 10.5"/></g>
    </svg>
  );
}

export function ArrowDownIcon({ size = 12, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-arrow-down"><path d="M12 5.5V18"/><path d="M7 13.5L12 18.5L17 13.5"/></g>
    </svg>
  );
}

export function FilePdfIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M6.5 3H14L18.5 7.5V19C18.5 20.1 17.6 21 16.5 21H6.5C5.4 21 4.5 20.1 4.5 19V5C4.5 3.9 5.4 3 6.5 3Z" fill="currentColor" fillOpacity="0.16"/><path d="M14 3V7.5H18.5"/><rect className="kf-part kf-file-badge" x="7.5" y="12.5" width="8" height="4.2" rx="1.2" fill="currentColor" fillOpacity="0.32"/>
    </svg>
  );
}

export function FileImageIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="3.5" y="4" width="17" height="16" rx="2.5" fill="currentColor" fillOpacity="0.14"/><circle className="kf-part kf-img-sun" cx="9" cy="9.2" r="1.6" fill="currentColor" fillOpacity="0.35"/><path d="M4.2 17.8L9.6 12.6L13 15.8L15.6 13.2L19.8 17.5"/>
    </svg>
  );
}

export function FileVideoIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="3" y="4.5" width="18" height="15" rx="2.5" fill="currentColor" fillOpacity="0.14"/><path d="M7 4.5V19.5M17 4.5V19.5M3.5 9.5H7M3.5 14.5H7M17 9.5H20.5M17 14.5H20.5" strokeOpacity="0.6"/><polygon className="kf-part kf-vid-play" points="10.4,9.2 15,12 10.4,14.8" fill="currentColor" fillOpacity="0.35"/>
    </svg>
  );
}

export function CompressIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-comp-top"><path d="M12 2.5V8"/><path d="M9 5.5L12 8.5L15 5.5"/></g><rect className="kf-part kf-comp-core" x="4.5" y="10.2" width="15" height="3.6" rx="1.2" fill="currentColor" fillOpacity="0.24"/><g className="kf-part kf-comp-bot"><path d="M12 21.5V16"/><path d="M9 18.5L12 15.5L15 18.5"/></g>
    </svg>
  );
}

export function WatermarkShieldIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M12 2.8L19.5 5.8V11.8C19.5 16.4 16.3 19.8 12 21.2C7.7 19.8 4.5 16.4 4.5 11.8V5.8L12 2.8Z" fill="currentColor" fillOpacity="0.16"/><path className="kf-part kf-wm-sheen" d="M8.5 14.8L15.5 7.8"/><path d="M9.2 9.4L11.2 7.4M12.8 15.6L15.2 13.2" strokeOpacity="0.65"/>
    </svg>
  );
}

export function PdfSplitIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <circle cx="6.2" cy="7.2" r="2.3" fill="currentColor" fillOpacity="0.18"/><circle cx="6.2" cy="16.8" r="2.3" fill="currentColor" fillOpacity="0.18"/><path className="kf-part kf-blade-top" d="M8.2 8.4L19.5 15.2"/><path className="kf-part kf-blade-bot" d="M8.2 15.6L19.5 8.8"/><path d="M13 3.5V5.5M13 18.5V20.5" strokeDasharray="2 2" strokeOpacity="0.65"/>
    </svg>
  );
}

export function PdfMergeIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M12 3.5L20 7.8L12 12.1L4 7.8L12 3.5Z" fill="currentColor" fillOpacity="0.22"/><path className="kf-part kf-merge-mid" d="M4.5 12.4L12 16.4L19.5 12.4"/><path className="kf-part kf-merge-bot" d="M4.5 16.6L12 20.5L19.5 16.6"/>
    </svg>
  );
}

export function AiBgRemoveIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="3.5" y="5" width="13.5" height="14.5" rx="2.5" fill="currentColor" fillOpacity="0.12"/><rect x="6" y="7.5" width="2.5" height="2.5" rx="0.4" fill="currentColor" fillOpacity="0.35" stroke="none"/><rect x="11" y="7.5" width="2.5" height="2.5" rx="0.4" fill="currentColor" fillOpacity="0.35" stroke="none"/><rect x="8.5" y="10" width="2.5" height="2.5" rx="0.4" fill="currentColor" fillOpacity="0.35" stroke="none"/><rect x="6" y="12.5" width="2.5" height="2.5" rx="0.4" fill="currentColor" fillOpacity="0.35" stroke="none"/><rect x="11" y="12.5" width="2.5" height="2.5" rx="0.4" fill="currentColor" fillOpacity="0.35" stroke="none"/><path className="kf-part kf-spark-1" d="M19 3L19.7 5.3L22 6L19.7 6.7L19 9L18.3 6.7L16 6L18.3 5.3L19 3Z" fill="currentColor" stroke="none"/><path className="kf-part kf-spark-2" d="M19.5 13.5L20 15L21.5 15.5L20 16L19.5 17.5L19 16L17.5 15.5L19 15L19.5 13.5Z" fill="currentColor" stroke="none"/>
    </svg>
  );
}

export function AiBgWhiteIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-white-card"><rect x="4" y="4" width="16" height="16" rx="2.5" fill="currentColor" fillOpacity="0.16"/><circle cx="12" cy="10" r="2.3"/><path d="M8 17C8.4 14.8 10 13.8 12 13.8C14 13.8 15.6 14.8 16 17"/></g>
    </svg>
  );
}

export function ConvertIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-convert-ring"><path d="M19.5 9.5C18.4 6.3 15.5 4 12 4C8.4 4 5.4 6.4 4.5 9.8"/><path d="M16.8 9.8H20V6.6"/><path d="M4.5 14.5C5.6 17.7 8.5 20 12 20C15.6 20 18.6 17.6 19.5 14.2"/><path d="M7.2 14.2H4V17.4"/><circle cx="12" cy="12" r="2.2" fill="currentColor" fillOpacity="0.22" stroke="none"/></g>
    </svg>
  );
}

export function ImagesToPdfIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M13 3.5H6.5C5.4 3.5 4.5 4.4 4.5 5.5V18.5C4.5 19.6 5.4 20.5 6.5 20.5H17.5C18.6 20.5 19.5 19.6 19.5 18.5V11" fill="currentColor" fillOpacity="0.14"/><path d="M7.5 16.5L10.2 13.5L12.5 15.8L14.5 13.8L16.5 16.5" strokeOpacity="0.7"/><g className="kf-part kf-pack-arrow"><path d="M14.5 9.5L20 4"/><path d="M16 4H20V8"/></g>
    </svg>
  );
}

export function StripExifIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-eraser"><path d="M14.2 4.2L19.8 9.8C20.5 10.5 20.5 11.7 19.8 12.4L12.8 19.4H7.6L4.2 16C3.5 15.3 3.5 14.1 4.2 13.4L11.6 4.2C12.3 3.5 13.5 3.5 14.2 4.2Z" fill="currentColor" fillOpacity="0.16"/><path d="M9.2 9.2L14.8 14.8"/></g><g className="kf-part kf-exif-dots"><path d="M14.5 19.5H20"/><circle cx="17.5" cy="16.8" r="1" fill="currentColor" stroke="none"/></g>
    </svg>
  );
}

export function VideoMp4Icon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-clapper-top"><path d="M4 9.2L19.5 6.4L18.8 3.6C18.6 2.9 17.9 2.5 17.2 2.7L4.4 5.2C3.7 5.4 3.3 6.1 3.5 6.8L4 9.2Z" fill="currentColor" fillOpacity="0.22"/><path d="M8.5 4.4L9.8 8M13.5 3.4L14.8 7"/></g><rect x="4" y="9.5" width="16" height="11" rx="2" fill="currentColor" fillOpacity="0.14"/><polygon points="10.8,12.8 14.5,15 10.8,17.2" fill="currentColor" fillOpacity="0.35"/>
    </svg>
  );
}

export function AudioMp3Icon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="3.5" y="4" width="17" height="16" rx="3" fill="currentColor" fillOpacity="0.1" stroke="none"/><line className="kf-part kf-eq-1" x1="7.5" y1="18.5" x2="7.5" y2="10.5" strokeWidth="2.2"/><line className="kf-part kf-eq-2" x1="12" y1="18.5" x2="12" y2="5.5" strokeWidth="2.2"/><line className="kf-part kf-eq-3" x1="16.5" y1="18.5" x2="16.5" y2="9" strokeWidth="2.2"/><path d="M4.5 18.5H19.5" strokeOpacity="0.5"/>
    </svg>
  );
}

export function VideoGifIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="3" y="5" width="18" height="14" rx="2.5" fill="currentColor" fillOpacity="0.14"/><g className="kf-part kf-gif-frame"><path d="M9.5 9.5H7.2V14.5H9.5V12.2H8.4" strokeWidth="1.6"/><path d="M12.2 9.5V14.5" strokeWidth="1.6"/><path d="M17.2 9.5H14.8V14.5M14.8 12H16.8" strokeWidth="1.6"/></g>
    </svg>
  );
}

export function DownloadCloudIcon({ size = 20, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M7 16.5H5.8C3.9 16.5 2.5 15.1 2.5 13.3C2.5 11.7 3.7 10.3 5.3 10.1C5.9 7 8.6 4.8 11.8 4.8C15.2 4.8 18 7.3 18.4 10.6C20.1 10.9 21.5 12.3 21.5 14.1C21.5 15.5 20.4 16.5 19 16.5H17" fill="currentColor" fillOpacity="0.16"/><g className="kf-part kf-cloud-arrow"><path d="M12 11.5V19.5"/><path d="M9 16.8L12 19.8L15 16.8"/></g>
    </svg>
  );
}

export function UpdateArrowIcon({ size = 12, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-upd-arrow"><path d="M12 4V15"/><path d="M7.5 11L12 15.5L16.5 11"/></g><path d="M5 19.5H19"/>
    </svg>
  );
}

export function StatusSuccessIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <circle cx="12" cy="12" r="9" fill="currentColor" fillOpacity="0.16"/><path className="kf-part kf-check-path" d="M8.2 12.2L10.8 14.8L16 9.4"/>
    </svg>
  );
}

export function StatusErrorIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <g className="kf-part kf-error-shake"><circle cx="12" cy="12" r="9" fill="currentColor" fillOpacity="0.16"/><path d="M9 9L15 15M15 9L9 15"/></g>
    </svg>
  );
}

export function WarningTriangleIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M10.6 4.2L3.1 17.5C2.5 18.6 3.3 20 4.5 20H19.5C20.7 20 21.5 18.6 20.9 17.5L13.4 4.2C12.8 3.1 11.2 3.1 10.6 4.2Z" fill="currentColor" fillOpacity="0.16"/><g className="kf-part kf-warn-mark"><path d="M12 9.5V13.8"/><circle cx="12" cy="16.8" r="0.9" fill="currentColor" stroke="none"/></g>
    </svg>
  );
}

export function WarningCircleIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <circle cx="12" cy="12" r="9" fill="currentColor" fillOpacity="0.16"/><g className="kf-part kf-warn-mark"><path d="M12 8V12.8"/><circle cx="12" cy="16.2" r="0.95" fill="currentColor" stroke="none"/></g>
    </svg>
  );
}

export function ClipboardFilesIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M9 3.5H15C15.6 3.5 16 3.9 16 4.5V6H8V4.5C8 3.9 8.4 3.5 9 3.5Z" fill="currentColor" fillOpacity="0.25"/><path d="M8 5H6C4.9 5 4 5.9 4 7V19C4 20.1 4.9 21 6 21H18C19.1 21 20 20.1 20 19V7C20 5.9 19.1 5 18 5H16"/><rect className="kf-part kf-clip-sheet" x="7.5" y="9.5" width="9" height="8" rx="1.2" fill="currentColor" fillOpacity="0.18"/>
    </svg>
  );
}

export function CopyIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <rect x="4" y="8" width="11.5" height="12" rx="2" fill="currentColor" fillOpacity="0.14"/><path className="kf-part kf-copy-front" d="M8.5 8V6C8.5 4.9 9.4 4 10.5 4H18C19.1 4 20 4.9 20 6V14.5C20 15.6 19.1 16.5 18 16.5H15.5"/>
    </svg>
  );
}

export function CheckIcon({ size = 14, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path className="kf-part kf-check-path" d="M5 12.5L9.8 17.3L19.2 7.2"/>
    </svg>
  );
}

export function ExternalLinkIcon({ size = 12, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M14 4.5H6.5C5.4 4.5 4.5 5.4 4.5 6.5V17.5C4.5 18.6 5.4 19.5 6.5 19.5H17.5C18.6 19.5 19.5 18.6 19.5 17.5V10" fill="currentColor" fillOpacity="0.12"/><g className="kf-part kf-ext-arrow"><path d="M11.5 12.5L19.5 4.5"/><path d="M14.5 4.5H19.5V9.5"/></g>
    </svg>
  );
}

export function SmartScreenShieldIcon({ size = 16, className = '', active, loading, dragHover, ...rest }: KitIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      data-active={active ? 'true' : undefined}
      data-loading={loading ? 'true' : undefined}
      data-drag-hover={dragHover ? 'true' : undefined}
      className={`kf-icon ${className}`.trim()}
      {...rest}
    >
      <path d="M12 2.8L19.5 5.8V11.8C19.5 16.4 16.3 19.8 12 21.2C7.7 19.8 4.5 16.4 4.5 11.8V5.8L12 2.8Z" fill="currentColor" fillOpacity="0.18"/><g className="kf-part kf-warn-mark"><path d="M12 8V12.5"/><circle cx="12" cy="15.8" r="0.95" fill="currentColor" stroke="none"/></g>
    </svg>
  );
}
