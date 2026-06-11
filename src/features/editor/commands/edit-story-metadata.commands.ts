/**
 * Registers command-palette metadata for Edit story metadata. The shell reads this declarative
 * list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the edit story metadata workflow available from
 * menus and shortcuts.
 */
export const editStoryMetadataCommand = {
  id: 'story.editMetadata',
  action: 'editStory',
  title: 'Edit Story Metadata',
};
