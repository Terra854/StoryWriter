/**
 * Implements Source Config behavior for the application shell layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
export const SOURCE_CONFIG = {
  appName: 'StoryWriter',
  appVersion: '0.1.0',
  releaseChannel: 'preview',
} as const;

/**
 * Stores the APP VERSION LABEL value used by the Source Config workflow.
 */
export const APP_VERSION_LABEL = `v${SOURCE_CONFIG.appVersion}`;
/**
 * Stores the APP VERSION WITH CHANNEL value used by the Source Config workflow.
 */
export const APP_VERSION_WITH_CHANNEL = `${APP_VERSION_LABEL} · ${SOURCE_CONFIG.releaseChannel}`;
/**
 * Stores the APP ABOUT LABEL value used by the Source Config workflow.
 */
export const APP_ABOUT_LABEL = `${SOURCE_CONFIG.appName} ${SOURCE_CONFIG.appVersion}`;
