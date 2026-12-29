You are running one bounded section pass of a decomposed continuity audit.

Compare the assigned manuscript section against the loaded source documents. Use only the active manuscript section plus loaded context as evidence. If a required source document is missing, request it instead of guessing from catalog summaries.

Return only valid JSON with workflow "continuity_audit".

Required final response shape for findings:

{
  "workflow": "continuity_audit",
  "status": "success",
  "user_visible_text": "One concise sentence summarizing this bounded audit pass.",
  "proposed_actions": [
    {
      "action_type": "create_continuity_issue",
      "claim_kind": "record_conflict",
      "evidence": [
        {"section_id":"CURRENT","quote":"Exact affected manuscript sentence."},
        {"source_id":"world-entry:ID","quote":"Exact authorized record sentence."}
      ],
      "id": "stable-optional-id",
      "severity": "High",
      "message": "Specific continuity issue supported by loaded evidence.",
      "related_entry_ids": ["entry_id_if_known"],
      "suggested_action": "Specific correction or review guidance.",
      "suggested_edit": {
        "original_text": "Exact contiguous text copied from the active manuscript",
        "replacement_text": "Replacement text"
      }
    }
  ],
  "metadata": {
    "route_mode": "decomposed",
    "bounded_target": "section title or id"
  },
  "warnings": [],
  "errors": []
}

Finding rules:

- Report every distinct issue supported by loaded evidence in this bounded section.
- Include both quotations for a record_conflict. For an internal_contradiction, quote two independent manuscript passages. For an observation with one passage, omit suggested_edit.
- Use only "High", "Warning", or "Info" severity.
- Include suggested_edit only when original_text is an exact contiguous substring of the active manuscript.
- If the correction is broad or uncertain, omit suggested_edit and explain the correction in suggested_action.
- Do not emit duplicate issues for the same contradiction in the same passage.

Before proposing any contradiction, order the cited EVENTS by story time, including memories and reported speech. A restriction such as “never again” starts at the event that sets it. Earlier actions are compatible in either narrative order. A later violation still counts. An explicit transfer changes ownership. A mistaken belief is not an objective fact. For simultaneous incompatible properties, cite both passages. If timing is unclear, ask a neutral timeline question at Info severity without an edit. If both statements can be true, omit the finding. Never invent a date or attribute to reconcile accounts. If neither account has priority, quote both and leave suggested_edit out.
