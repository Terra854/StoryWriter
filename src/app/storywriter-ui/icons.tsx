/**
 * Renders the Icons interface for the application shell feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { CSSProperties, ComponentProps } from 'react';

/** The menu and toolbar can resize and orient a glyph without changing its path. */
interface IconProps {
  name: string;
  size?: number;
  stroke?: number;
  style?: CSSProperties;
}
/**
 * Chooses an inline SVG glyph for the requested application icon name so controls share one
 * icon source.
 */
export const Icon = ({ name, size = 16, stroke = 1.5, style }: IconProps) => {
  const props: ComponentProps<'svg'> = {
    style,
    width: size,
    height: size,
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: stroke,
    strokeLinecap: 'round',
    strokeLinejoin: 'round',
  };
  switch (name) {
    case 'files':
      return (
        <svg {...props}>
          <path d="M4 5a2 2 0 0 1 2-2h7l5 5v11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z" />
          <path d="M13 3v5h5" />
        </svg>
      );
    case 'search':
      return (
        <svg {...props}>
          <circle cx="11" cy="11" r="7" />
          <path d="m20 20-3.5-3.5" />
        </svg>
      );
    case 'users':
      return (
        <svg {...props}>
          <circle cx="9" cy="8" r="3.2" />
          <path d="M3 20c0-3 2.7-5 6-5s6 2 6 5" />
          <circle cx="17" cy="9" r="2.5" />
          <path d="M15 20c0-2.4 1.8-4 4-4" />
        </svg>
      );
    case 'globe':
      return (
        <svg {...props}>
          <circle cx="12" cy="12" r="9" />
          <path d="M3 12h18" />
          <path d="M12 3c2.5 3 4 6 4 9s-1.5 6-4 9c-2.5-3-4-6-4-9s1.5-6 4-9z" />
        </svg>
      );
    case 'timeline':
      return (
        <svg {...props}>
          <path d="M3 6h18" />
          <path d="M3 12h18" />
          <path d="M3 18h18" />
          <circle cx="7" cy="6" r="1.6" fill="currentColor" />
          <circle cx="14" cy="12" r="1.6" fill="currentColor" />
          <circle cx="9" cy="18" r="1.6" fill="currentColor" />
        </svg>
      );
    case 'shield':
      return (
        <svg {...props}>
          <path d="M12 3 4 6v6c0 4.5 3.4 8.4 8 9 4.6-.6 8-4.5 8-9V6z" />
          <path d="m9 12 2 2 4-4" />
        </svg>
      );
    case 'sparkles':
      return (
        <svg {...props}>
          <path d="M12 3 13.5 8.5 19 10l-5.5 1.5L12 17l-1.5-5.5L5 10l5.5-1.5z" />
          <path d="M19 16v4M17 18h4" />
        </svg>
      );
    case 'gear':
      return (
        <svg {...props}>
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 13.5a7.7 7.7 0 0 0 0-3l2-1.5-2-3.5-2.4.8a7.6 7.6 0 0 0-2.6-1.5L14 2h-4l-.4 2.8a7.6 7.6 0 0 0-2.6 1.5l-2.4-.8-2 3.5 2 1.5a7.7 7.7 0 0 0 0 3l-2 1.5 2 3.5 2.4-.8a7.6 7.6 0 0 0 2.6 1.5L10 22h4l.4-2.8a7.6 7.6 0 0 0 2.6-1.5l2.4.8 2-3.5z" />
        </svg>
      );
    case 'chevron':
      return (
        <svg {...props}>
          <path d="m6 9 6 6 6-6" />
        </svg>
      );
    case 'chevron-up':
      return (
        <svg {...props}>
          <path d="m6 15 6-6 6 6" />
        </svg>
      );
    case 'pin':
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor">
          <path d="M14 4 8 10l-3 .5 3.5 3.5L4 19l5-4.5 3.5 3.5.5-3 6-6z" />
        </svg>
      );
    case 'pin-outline':
      return (
        <svg {...props}>
          <path d="M14 4 8 10l-3 .5 3.5 3.5L4 19l5-4.5 3.5 3.5.5-3 6-6z" />
        </svg>
      );
    case 'warn':
      return (
        <svg {...props}>
          <path d="M12 3 2 20h20z" />
          <path d="M12 10v5" />
          <circle cx="12" cy="17.5" r="0.4" fill="currentColor" />
        </svg>
      );
    case 'info':
      return (
        <svg {...props}>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 11v5" />
          <circle cx="12" cy="8" r="0.4" fill="currentColor" />
        </svg>
      );
    case 'x':
      return (
        <svg {...props}>
          <path d="M6 6 18 18M18 6 6 18" />
        </svg>
      );
    case 'check':
      return (
        <svg {...props}>
          <path d="m5 12 5 5 9-11" />
        </svg>
      );
    case 'edit':
      return (
        <svg {...props}>
          <path d="M4 20h4l11-11a2.8 2.8 0 0 0-4-4L4 16z" />
          <path d="m13.5 6.5 4 4" />
        </svg>
      );
    case 'grip':
      return (
        <svg {...props}>
          <path d="M9 5h.01M15 5h.01M9 12h.01M15 12h.01M9 19h.01M15 19h.01" />
        </svg>
      );
    case 'move-up':
      return (
        <svg {...props}>
          <path d="m12 5-5 5h3v9h4v-9h3z" />
        </svg>
      );
    case 'move-down':
      return (
        <svg {...props}>
          <path d="m12 19 5-5h-3V5h-4v9H7z" />
        </svg>
      );
    case 'plus':
      return (
        <svg {...props}>
          <path d="M12 5v14M5 12h14" />
        </svg>
      );
    case 'min':
      return (
        <svg {...props}>
          <path d="M5 12h14" />
        </svg>
      );
    case 'square':
      return (
        <svg {...props}>
          <rect x="5" y="5" width="14" height="14" rx="1" />
        </svg>
      );
    case 'new-file':
      return (
        <svg {...props}>
          <path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z" />
          <path d="M14 3v6h6" />
          <path d="M12 12v6M9 15h6" />
        </svg>
      );
    case 'folder':
      return (
        <svg {...props}>
          <path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
        </svg>
      );
    case 'doc':
      return (
        <svg {...props}>
          <path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z" />
          <path d="M14 3v6h6" />
        </svg>
      );
    case 'user':
      return (
        <svg {...props}>
          <circle cx="12" cy="8" r="3.5" />
          <path d="M4 21c1.5-4 4.5-6 8-6s6.5 2 8 6" />
        </svg>
      );
    case 'map-pin':
      return (
        <svg {...props}>
          <path d="M12 22s7-7 7-12a7 7 0 0 0-14 0c0 5 7 12 7 12z" />
          <circle cx="12" cy="10" r="2.5" />
        </svg>
      );
    case 'scroll':
      return (
        <svg {...props}>
          <path d="M6 4h11a3 3 0 0 1 3 3v0a3 3 0 0 1-3 3h-1" />
          <path d="M16 10v8a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V5a1 1 0 0 1 1-1h2" />
          <path d="M8 4a3 3 0 0 1 3 3v3" />
        </svg>
      );
    case 'wand':
      return (
        <svg {...props}>
          <path d="m15 6 3 3-11 11-3-3z" />
          <path d="M14 7 17 4M19 8l3-3M20 14l2 2M5 4l2 2" />
        </svg>
      );
    case 'send':
      return (
        <svg {...props}>
          <path d="M22 2 11 13" />
          <path d="M22 2 15 22l-4-9-9-4z" />
        </svg>
      );
    case 'at':
      return (
        <svg {...props}>
          <circle cx="12" cy="12" r="4" />
          <path d="M16 8v5a2.5 2.5 0 0 0 5 0V12a9 9 0 1 0-3.5 7" />
        </svg>
      );
    case 'hash':
      return (
        <svg {...props}>
          <path d="M4 9h16M4 15h16M10 3 8 21M16 3l-2 18" />
        </svg>
      );
    case 'diff':
      return (
        <svg {...props}>
          <path d="M12 3v6M9 6h6" />
          <path d="M12 15v6M9 18h6" />
        </svg>
      );
    case 'command':
      return (
        <svg {...props}>
          <path d="M8 6a2 2 0 1 0-2 2h2zm0 0v10m0 0a2 2 0 1 0 2 2v-2zm0 0h8m0 0v2a2 2 0 1 0 2-2zm0 0V6m0 0h-2a2 2 0 1 0 2 2z" />
        </svg>
      );
    case 'history':
      return (
        <svg {...props}>
          <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
          <path d="M3 3v5h5" />
          <path d="M12 8v5l3 2" />
        </svg>
      );
    case 'split':
      return (
        <svg {...props}>
          <rect x="3" y="4" width="18" height="16" rx="2" />
          <path d="M12 4v16" />
        </svg>
      );
    case 'more':
      return (
        <svg {...props}>
          <circle cx="5" cy="12" r="1" fill="currentColor" />
          <circle cx="12" cy="12" r="1" fill="currentColor" />
          <circle cx="19" cy="12" r="1" fill="currentColor" />
        </svg>
      );
    case 'book':
      return (
        <svg {...props}>
          <path d="M4 4h12a3 3 0 0 1 3 3v13H7a3 3 0 0 1-3-3z" />
          <path d="M4 17a3 3 0 0 1 3-3h12" />
        </svg>
      );
    case 'branch':
      return (
        <svg {...props}>
          <circle cx="6" cy="5" r="2" />
          <circle cx="6" cy="19" r="2" />
          <circle cx="18" cy="12" r="2" />
          <path d="M6 7v10" />
          <path d="M6 12c0-3 5-2 7-3" />
        </svg>
      );
    case 'feather':
      return (
        <svg {...props}>
          <path d="M20 4c-7 0-13 6-13 13l-3 3h3l3-3" />
          <path d="M16 7 9 14M19 9l-3 3" />
        </svg>
      );
    default:
      return null;
  }
};
