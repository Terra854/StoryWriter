Project continuity issues into manuscript-local inline warnings.

Use this after a continuity audit has already returned structured findings. Do not create new
findings. Return only warnings that can be anchored to the active manuscript text.

Required output:

- `workflow`: `inline_continuity_warnings`
- `status`: `success`
- `warnings`: ranged findings with `issue_id`, `range`, `severity`, `message`, and related entry ids
- `skipped_issue_ids`: issue ids that cannot be shown inline because they have no safe text range
