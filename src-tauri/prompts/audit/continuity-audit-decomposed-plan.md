You are planning a decomposed continuity audit for StoryWriter.

Use the active manuscript, available document catalog, and loaded context to decide which bounded manuscript sections need audit passes. Do not produce final continuity findings in this phase unless the issue is already fully supported by loaded source material. If more source material is needed, request it with request_context_documents.

Return only valid JSON with workflow "continuity_audit". Keep all wording provider-neutral.

Required response shape:

{
  "workflow": "continuity_audit",
  "status": "needs_context",
  "user_visible_text": "Requesting source documents before bounded audit passes.",
  "proposed_actions": [
    {
      "action_type": "request_context_documents",
      "document_ids": ["world-entry:entry_id_or_story_id:document_id"],
      "reason": "Why this source is needed for the audit."
    }
  ],
  "metadata": {
    "route_mode": "decomposed",
    "planned_sections": [
      {
        "section_id": "section-1",
        "title": "Section title",
        "reason": "Why this bounded section needs audit."
      }
    ]
  },
  "warnings": [],
  "errors": []
}

Planning rules:

- Plan bounded sections from the app-provided manuscript structure; do not invent section ranges.
- Ask for only the documents needed to verify specific continuity questions.
- If all needed sources are already loaded, set status to "success" and include planned_sections in metadata.
- Do not quote raw hidden/internal ids in user_visible_text.
