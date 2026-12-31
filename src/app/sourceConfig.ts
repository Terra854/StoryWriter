/** Share the packaged frontend's identity across Home, Settings and offline Help. */
import { version } from '../../package.json';

/** The project file format has its own lifecycle, independent of the application release. */
export const SOURCE_CONFIG = {
  appName: 'StoryWriter',
  appVersion: version,
  releaseChannel: 'preview',
  projectFormat: '1.0.0',
} as const;

/** Compact version label for Settings. */
export const APP_VERSION_LABEL = `v${SOURCE_CONFIG.appVersion}`;
/** Home includes the channel so that preview builds are recognizable at launch. */
export const APP_VERSION_WITH_CHANNEL = `${APP_VERSION_LABEL} · ${SOURCE_CONFIG.releaseChannel}`;
/** Human-readable identity for offline Help and the reviewed support summary. */
export const APP_ABOUT_LABEL = `${SOURCE_CONFIG.appName} ${SOURCE_CONFIG.appVersion} (${SOURCE_CONFIG.releaseChannel})`;
