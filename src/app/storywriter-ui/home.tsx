/**
 * Renders the Home interface for the application shell feature. Components here translate
 * props and store state into author-facing controls.
 */
/* eslint-disable */
// @ts-nocheck
import { Icon } from './icons';
import { APP_VERSION_WITH_CHANNEL } from '../sourceConfig';
import { ACCENT_OPTIONS } from './workspaceTheme';

// ----- home.jsx -----
// ---------- helpers ----------
function timeAgo(mins) {
  if (mins < 1) return 'just now';
  if (mins < 60) return mins + ' min ago';
  const h = Math.floor(mins / 60);
  if (h < 24) return h + (h === 1 ? ' hour ago' : ' hours ago');
  const d = Math.floor(h / 24);
  if (d < 7) return d + (d === 1 ? ' day ago' : ' days ago');
  const w = Math.floor(d / 7);
  if (w < 5) return w + (w === 1 ? ' week ago' : ' weeks ago');
  const mo = Math.floor(d / 30);
  return mo + (mo === 1 ? ' month ago' : ' months ago');
}

/**
 * Renders or coordinates greeting for the Home UI flow.
 */
function greeting() {
  const h = new Date().getHours();
  if (h < 5) return 'Burning the midnight oil';
  if (h < 12) return 'Good morning';
  if (h < 17) return 'Good afternoon';
  if (h < 21) return 'Good evening';
  return 'Late hours, again';
}

/**
 * Renders or coordinates today Line for the Home UI flow.
 */
function todayLine() {
  const d = new Date();
  const days = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
  const months = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
  ];
  return days[d.getDay()] + ' · ' + months[d.getMonth()] + ' ' + d.getDate();
}

/**
 * Renders or coordinates home Project Color for the Home UI flow.
 */
function homeProjectColor(path) {
  const seed = String(path || 'StoryWriter')
    .split('')
    .reduce((sum, ch) => sum + ch.charCodeAt(0), 0);
  return ACCENT_OPTIONS[seed % ACCENT_OPTIONS.length][0];
}

/**
 * Renders or coordinates minutes Since for the Home UI flow.
 */
function minutesSince(iso) {
  const ts = Date.parse(iso || '');
  if (Number.isNaN(ts)) return 0;
  return Math.max(0, Math.floor((Date.now() - ts) / 60000));
}

/**
 * Renders or coordinates normalize Recent Project for the Home UI flow.
 */
function normalizeRecentProject(p) {
  const workspaceMode = p.last_workspace_mode
    ? String(p.last_workspace_mode).replace(/_/g, ' ')
    : 'files';
  return {
    id: p.project_id || p.root_path || p.name,
    name: p.name || 'Untitled project',
    kind: p.missing ? 'Missing local project' : 'StoryWriter project',
    books: p.story_count || 0,
    words: p.word_count || 0,
    mins: minutesSince(p.last_opened_at),
    spine: homeProjectColor(p.root_path),
    branch: p.active_branch || 'local',
    workspaceMode,
    activeStoryId: p.last_active_story_id,
    activeDocumentId: p.last_active_document_id,
    current: false,
    missing: Boolean(p.missing),
    rootPath: p.root_path,
  };
}

/**
 * Renders or coordinates plural for the Home UI flow.
 */
function plural(count, singular, pluralWord) {
  return count === 1 ? singular : pluralWord;
}

/**
 * Renders or coordinates resume Target for the Home UI flow.
 */
function resumeTarget(current) {
  if (!current) return 'Choose where to begin';
  if (current.activeDocumentId) return 'Saved document';
  if (current.activeStoryId) return 'Saved story';
  return 'Saved workspace';
}

// ---------- subcomponents ----------
function HeroProjectCard({ current, onContinue, onNewStory, onOpenProject }) {
  const hasProject = Boolean(current);
  const totalWords = current?.words || 0;
  const storyCount = current?.books || 0;

  return (
    <div className="home-hero">
      <div className="home-hero-spine" style={{ background: current?.spine || 'var(--accent)' }} />
      <div className="home-hero-body">
        <div className="home-eyebrow">
          <span className="home-eyebrow-dot" />
          {hasProject ? 'Pick up where you left off' : 'Ready for a local project'}
        </div>

        <h1 className="home-hero-title">
          {hasProject ? current.name : 'Create or open a project'}
        </h1>
        <div className="home-hero-sub">
          {hasProject ? current.kind : 'No project is open'}
          <span className="home-sep">·</span>
          {hasProject ? (
            <>
              <span style={{ color: 'var(--accent)' }}>{current.branch}</span>
              <span className="home-sep">·</span>
              <span>Last opened {timeAgo(current.mins)}</span>
            </>
          ) : (
            <span style={{ color: 'var(--accent)' }}>standard files on disk</span>
          )}
        </div>

        <div className="home-resume">
          <div className="home-resume-main">
            <div className="home-resume-label">
              {hasProject ? 'Resume workspace' : 'Project workspace'}
            </div>
            <div className="home-resume-title">{resumeTarget(current)}</div>
            <div className="home-resume-note">
              {hasProject
                ? 'Open the project and restore the workspace state saved on disk.'
                : 'Create a local project folder or open an existing StoryWriter project.'}
            </div>
            <div className="home-resume-path">
              <Icon name={hasProject ? 'folder' : 'files'} size={13} />
              <span>{hasProject ? current.rootPath : 'Local files stay on your machine.'}</span>
            </div>
          </div>

          <div
            className="home-resume-stats"
            aria-label={hasProject ? 'Project summary' : 'Project options'}
          >
            <div className="home-resume-stat">
              <b>{totalWords.toLocaleString()}</b>
              <span>{plural(totalWords, 'word', 'words')}</span>
            </div>
            <div className="home-resume-stat">
              <b>{storyCount.toLocaleString()}</b>
              <span>{plural(storyCount, 'story', 'stories')}</span>
            </div>
            <div className="home-resume-stat">
              <b>{hasProject ? current.workspaceMode : 'local'}</b>
              <span>{hasProject ? 'mode' : 'storage'}</span>
            </div>
          </div>
        </div>

        <div className="home-hero-bottom">
          <div className="home-resume-status">
            {hasProject
              ? `Last opened ${timeAgo(current.mins)}. Continue restores this project from its saved state.`
              : 'Start with a new local project or open an existing folder.'}
          </div>

          <div className="home-hero-actions">
            <button className="home-btn primary big" onClick={hasProject ? onContinue : onNewStory}>
              <Icon name="feather" size={14} />
              {hasProject ? 'Continue writing' : 'New project'}
              <span className="home-btn-kbd">↵</span>
            </button>
            <button
              className="home-icon-btn-q"
              title="More actions are available after opening a project"
              disabled
            >
              <Icon name="more" size={13} />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Recent Card for the Home UI flow.
 */
function RecentCard({ p, onOpen, onLocate, onRemove }) {
  const handleRemove = () => onRemove?.(p.rootPath);
  return (
    <article className={'home-recent' + (p.missing ? ' missing' : '')}>
      <span className="home-recent-spine" style={{ background: p.spine }} />
      <div className="home-recent-body">
        <div className="home-recent-top">
          <div className="home-recent-heading">
            <div className="home-recent-name">{p.name}</div>
            <div className="home-recent-kind">{p.kind}</div>
          </div>
          <button
            type="button"
            className="home-recent-remove"
            title={`Remove ${p.name} from Recent Projects`}
            onClick={handleRemove}
          >
            <Icon name="x" size={12} />
          </button>
        </div>
        <div className="home-recent-stats">
          <span>{p.words.toLocaleString()} words</span>
          {p.books > 0 && <span className="home-sep">·</span>}
          {p.books > 0 && (
            <span>
              {p.books} {p.books === 1 ? 'book' : 'books'}
            </span>
          )}
        </div>
        <div className="home-recent-actions">
          {p.missing ? (
            <button type="button" className="home-recent-action" onClick={onLocate}>
              <Icon name="folder" size={12} /> Locate…
            </button>
          ) : (
            <button type="button" className="home-recent-action" onClick={() => onOpen(p)}>
              <Icon name="folder" size={12} /> Open
            </button>
          )}
        </div>
        <div className="home-recent-foot">
          <span>{p.missing ? 'Folder missing' : timeAgo(p.mins)}</span>
          <span className="home-recent-branch">{p.branch}</span>
        </div>
      </div>
    </article>
  );
}

// ---------- main screen ----------
export function HomeScreen({
  recentProjects = [],
  recentProjectsError = false,
  onRetryRecentProjects,
  onOpenProject,
  onOpenRecentProject,
  onRemoveRecentProject,
  onNewStory,
  onOpenSettings,
  onOpenHelp,
}) {
  const normalizedRecent = recentProjects.map(normalizeRecentProject);
  const current = normalizedRecent.find((p) => !p.missing) || null;
  const recent = normalizedRecent;
  return (
    <main className="home">
      <div className="home-canvas">
        <header className="home-header">
          <div className="home-mark">
            <span className="home-mark-feather">
              <Icon name="feather" size={22} />
            </span>
            <div>
              <div className="home-mark-name">StoryWriter</div>
              <div className="home-mark-ver">{APP_VERSION_WITH_CHANNEL}</div>
            </div>
          </div>
          <div className="home-greet">
            <h2 className="home-greet-h">{greeting()}.</h2>
            <div className="home-greet-sub">{todayLine()}</div>
          </div>
          <div className="home-header-actions">
            <button className="home-icon-btn" title="Settings" onClick={onOpenSettings}>
              <Icon name="gear" size={14} />
            </button>
            <button className="home-icon-btn" title="Open help" aria-label="Open help" onClick={onOpenHelp}>
              <Icon name="info" size={14} />
            </button>
          </div>
        </header>

        <section className="home-top">
          <HeroProjectCard
            current={current}
            onContinue={() => current && onOpenRecentProject?.(current.rootPath)}
            onNewStory={onNewStory}
            onOpenProject={onOpenProject}
          />
        </section>

        <section className="home-section">
          <div className="home-section-head">
            <h3>Recent projects</h3>
            <div className="home-section-actions">
              <button className="home-quick-new" onClick={onNewStory}>
                <Icon name="plus" size={12} /> New
              </button>
              <button className="home-quick-new ghost" onClick={onOpenProject}>
                <Icon name="folder" size={12} /> Open…
              </button>
              <button
                className="home-quick-new ghost"
                title="Cloning is not available until a Git remote is configured"
                disabled
              >
                <Icon name="globe" size={12} /> Clone
              </button>
            </div>
          </div>
          {/* A failed refresh leaves earlier shortcuts useful. Keep the error separate
              from the empty state and never echo a native error or file path here. */}
          {recentProjectsError && (
            <div role="alert">
              Could not load recent projects.{' '}
              {recent.length > 0 && 'Showing the previous list. '}
              You can still open a project folder.{' '}
              {onRetryRecentProjects && (
                <button type="button" className="btn-action" onClick={onRetryRecentProjects}>
                  Retry recent projects
                </button>
              )}
            </div>
          )}
          <div className="home-recent-grid">
            {recent.length > 0 ? (
              recent.map((p) => (
                <RecentCard
                  key={p.id}
                  p={p}
                  onOpen={(project) => onOpenRecentProject?.(project.rootPath)}
                  onLocate={onOpenProject}
                  onRemove={onRemoveRecentProject}
                />
              ))
            ) : recentProjectsError ? null : (
              <button className="home-recent empty" onClick={onOpenProject}>
                <span className="home-recent-spine" style={{ background: 'var(--accent)' }} />
                <div className="home-recent-body">
                  <div className="home-recent-name">No recent projects</div>
                  <div className="home-recent-kind">
                    Open a folder or create a project to populate this list.
                  </div>
                  <div className="home-recent-foot">
                    <span>Local files only</span>
                    <span className="home-recent-branch">local</span>
                  </div>
                </div>
              </button>
            )}
          </div>
        </section>
      </div>
    </main>
  );
}
